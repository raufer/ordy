// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the release's workflow that holds or reports what was
//! built, whole, each under the name of its step. The tables of the jobs (`../table/`) name
//! each, and the tests hold the workflow's scripts equal to them, line
//! for line.

/// The script of the step "Hold every artefact free of each runner's paths".
pub(in crate::ci::release) const HOLD_EVERY_ARTEFACT_FREE_OF_EACH_RUNNER_S_PATHS: &str = r#"set -euo pipefail
rm -rf "$RUNNER_TEMP/check"
mkdir -p "$RUNNER_TEMP/check"
cp -R release-in release-out "$RUNNER_TEMP/check/"
: > "$RUNNER_TEMP/paths.txt"
for system in linux linux-arm macos-arm64 macos-x86_64 windows; do
  cat "release-in/$system/paths.txt" >> "$RUNNER_TEMP/paths.txt"
  rm "$RUNNER_TEMP/check/release-in/$system/paths.txt"
done
for root in "$GITHUB_WORKSPACE" "$HOME" "$RUNNER_TEMP" "${RUNNER_TOOL_CACHE:-}"; do
  if [ -n "$root" ]; then
    printf '%s\n' "$root"
    if [ -d "$root" ]; then
      (cd "$root" && pwd -P)
    fi
  fi
done >> "$RUNNER_TEMP/paths.txt"
sort -u -o "$RUNNER_TEMP/paths.txt" "$RUNNER_TEMP/paths.txt"
uv run --no-project --python 3.13 -- python -I - "$RUNNER_TEMP/paths.txt" "$RUNNER_TEMP/check/release-in" "$RUNNER_TEMP/check/release-out" <<'PY'
import gzip, json, lzma, os, shutil, sys, tarfile, zipfile

if sys.version_info < (3, 12):
    sys.exit(f"::error title=release::the path check needs Python 3.12 or later, whose tarfile refuses a member that leaves its folder, and {sys.version.split()[0]} runs it")
with open(sys.argv[1], encoding="utf-8") as listed:
    paths = sorted({line for line in listed.read().splitlines() if line})
roots = sys.argv[2:]


def unpack(path, into):
    with open(path, "rb") as file:
        head = file.read(262)
    if zipfile.is_zipfile(path):
        with zipfile.ZipFile(path) as archive:
            archive.extractall(into)
    elif head[257:262] == b"ustar":
        with tarfile.open(path) as archive:
            archive.extractall(into, filter="data")
    elif head[:2] == b"\x1f\x8b" or head[:6] == b"\xfd7zXZ\x00":
        os.makedirs(into)
        opened = gzip.open if head[:2] == b"\x1f\x8b" else lzma.open
        with opened(path) as packed, open(os.path.join(into, "member"), "wb") as out:
            shutil.copyfileobj(packed, out)
    else:
        return False
    return True


for depth in range(16):
    more = False
    for root in roots:
        for folder, folders, names in os.walk(root):
            for name in folders + names:
                path = os.path.join(folder, name)
                if os.path.islink(path):
                    sys.exit(f"::error title=release::{path} is a link, whose target is not read")
                if name in names and not os.path.exists(path + ".unpacked") and unpack(path, path + ".unpacked"):
                    more = True
    if not more:
        break
else:
    sys.exit("::error title=release::the artefacts hold archives nested more than 16 deep")
forms = set()
for path in paths:
    escaped = json.dumps(path)[1:-1]
    forms |= {path.encode(), escaped.encode(), escaped.replace("/", "\\/").encode(), path.encode("utf-16-le")}
forms = {form.lower() for form in forms}
held = []
for root in roots:
    for folder, _, names in os.walk(root):
        for name in names:
            with open(os.path.join(folder, name), "rb") as file:
                text = file.read().lower()
            if any(form in text for form in forms):
                held.append(os.path.join(folder, name))
if held:
    print("::error title=release::these files of the artefacts hold a path of a runner, plain, escaped as JSON or in UTF-16LE:")
    print("\n".join(sorted(held)))
    sys.exit(1)
print(f"No file of the artefacts, unpacked to any depth, holds any of the {len(paths)} paths that the runners noted, plain, escaped as JSON or in UTF-16LE.")
PY
"#;

/// The script of the step "Hold every artefact to the workspace's version and its floor".
pub(in crate::ci::release) const HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR:
    &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
version=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "ordy") | .version')
py=$(printf '%s' "$version" | sed -e 's/-alpha\./a/' -e 's/-beta\./b/' -e 's/-rc\./rc/')
held=0
refuse() {
  echo "::error title=release::$1"
  held=1
}
stated() {
  grep -m 1 "^$2: " "$1" | cut -d' ' -f2- | tr -d '\r'
}
expect() {
  if [ "$(stated "$1" "$2")" != "$3" ]; then
    refuse "$1 states $2 '$(stated "$1" "$2")', where '$3' is due"
  fi
}
sorted() {
  printf '%s\n' "$1" | tr '.' '\n' | LC_ALL=C sort | paste -s -d . -
}
meta="$work/meta"
rm -rf "$meta"
mkdir -p "$meta" release-out
wheels=0
for target in $(cat "$work/wheels"); do
  case "$target" in
    x86_64-unknown-linux-gnu) tags=manylinux2014_x86_64.manylinux_2_17_x86_64 ;;
    aarch64-unknown-linux-gnu) tags=manylinux2014_aarch64.manylinux_2_17_aarch64 ;;
    x86_64-unknown-linux-musl) tags=musllinux_1_2_x86_64 ;;
    aarch64-unknown-linux-musl) tags=musllinux_1_2_aarch64 ;;
    aarch64-apple-darwin) tags=macosx_11_0_arm64 ;;
    x86_64-apple-darwin) tags=macosx_10_12_x86_64 ;;
    x86_64-pc-windows-msvc) tags=win_amd64 ;;
    aarch64-pc-windows-msvc) tags=win_arm64 ;;
    *) tags=none ;;
  esac
  for wheel in "ordy-$py-py3-none" "ordy_api-$py-cp311-abi3"; do
    found=""
    for file in release-out/"$wheel"-*.whl; do
      platforms=${file#release-out/"$wheel"-}
      if [ "$(sorted "${platforms%.whl}")" = "$tags" ]; then
        found="$file"
      fi
    done
    if [ -z "$found" ]; then
      refuse "no wheel $wheel for $target carries exactly the platform tags $tags, at its floor"
      continue
    fi
    wheels=$((wheels + 1))
    python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))' "$found" > "$meta/METADATA"
    expect "$meta/METADATA" Version "$py"
    case "$wheel" in
      ordy-*) expect "$meta/METADATA" Name ordy ;;
      *)
        expect "$meta/METADATA" Name ordy-api
        expect "$meta/METADATA" Requires-Dist "ordy==$py"
        ;;
    esac
  done
done
if [ "$SYSTEM" = linux ]; then
  for file in release-out/ordy_api-"$py"-cp315-*.whl; do
    platforms=${file##*-}
    if [ "$(sorted "${platforms%.whl}")" != manylinux2014_x86_64.manylinux_2_17_x86_64 ]; then
      refuse "$file does not carry exactly the platform tags manylinux2014_x86_64.manylinux_2_17_x86_64, at its floor"
    fi
    python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))' "$file" > "$meta/METADATA"
    expect "$meta/METADATA" Name ordy-api
    expect "$meta/METADATA" Version "$py"
    expect "$meta/METADATA" Requires-Dist "ordy==$py"
    wheels=$((wheels + 1))
  done
  for name in ordy ordy_api; do
    mkdir -p "$meta/$name"
    tar -xzf "release-out/$name-$py.tar.gz" -C "$meta/$name"
    expect "$meta/$name/$name-$py/PKG-INFO" Version "$py"
  done
  expect "$meta/ordy/ordy-$py/PKG-INFO" Name ordy
  expect "$meta/ordy_api/ordy_api-$py/PKG-INFO" Name ordy-api
  expect "$meta/ordy_api/ordy_api-$py/PKG-INFO" Requires-Dist "ordy==$py"
fi
made=$(find release-out -maxdepth 1 -name '*.whl' | grep -c . || true)
if [ "$made" != "$wheels" ]; then
  refuse "the job made $made wheels, and $wheels of them are the ones that its targets owe"
fi
for target in $(cat "$work/archives"); do
  if [ -z "$(find release-out -maxdepth 1 \( -name "ordy-$target.tar.xz" -o -name "ordy-$target.zip" \))" ]; then
    refuse "dist made no archive for $target"
  fi
done
for target in $(cat "$work/native"); do
  archive=$(find release-out "$WHEELS" -maxdepth 1 \( -name "ordy-$target.tar.xz" -o -name "ordy-$target.zip" \) | head -n 1)
  if [ -z "$archive" ]; then
    refuse "no archive for $target is here to run"
    continue
  fi
  rm -rf "$meta/archive"
  mkdir -p "$meta/archive"
  case "$archive" in
    *.zip) python3 -I -m zipfile -e "$archive" "$meta/archive" ;;
    *) tar -xJf "$archive" -C "$meta/archive" ;;
  esac
  program=$(find "$meta/archive" -type f \( -name ordy -o -name ordy.exe \) | head -n 1)
  said=$("$program" --version | jq -r '.result.version')
  if [ "$said" != "$version" ]; then
    refuse "the program of $archive gives --version '$said', where the workspace gives '$version'"
  fi
done
if [ "$held" != 0 ]; then
  exit 1
fi
echo "Each wheel, source distribution and archive of $SYSTEM states $version ($py on the index), each wheel at its floor."
"#;

/// The script of the step "Install each wheel into an environment of its own and run it".
pub(in crate::ci::release) const INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT:
    &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
version=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "ordy") | .version')
py=$(printf '%s' "$version" | sed -e 's/-alpha\./a/' -e 's/-beta\./b/' -e 's/-rc\./rc/')
if [ -z "$(find "$WHEELS" -maxdepth 1 -name '*.whl')" ]; then
  echo "This system runs no wheel."
  exit 0
fi
python=$(command -v python3 || command -v python)
smoke="$work/smoke"
rm -rf "$smoke"
programs() {
  if [ -d "$1/Scripts" ]; then
    echo "$1/Scripts"
  else
    echo "$1/bin"
  fi
}
"$python" -m venv "$smoke/cli"
"$(programs "$smoke/cli")/python" -m pip install --quiet --no-index --only-binary :all: --find-links "$WHEELS" "ordy==$py"
said=$("$(programs "$smoke/cli")/ordy" --version | jq -r '.result.version')
test "$said" = "$version"
"$(programs "$smoke/cli")/ordy" describe > "$smoke/describe.json"
test "$(jq -r '.ok' "$smoke/describe.json")" = true
"$python" -m venv "$smoke/api"
"$(programs "$smoke/api")/python" -m pip install --quiet --no-index --only-binary :all: --find-links "$WHEELS" "ordy-api==$py"
built=$("$(programs "$smoke/api")/python" -I -c 'import ordy.native; print(ordy.native.built())' | tr -d '\r')
test "$built" = "$version"
echo "ordy runs ordy --version and ordy describe, and ordy-api imports and was built from $built, under $("$python" --version)."
"#;

/// The script of the step "Note the runner's paths for the check of every artefact".
pub(in crate::ci::release) const NOTE_THE_RUNNER_S_PATHS_FOR_THE_CHECK_OF_EVERY_ARTEFACT: &str = r#"set -euo pipefail
mkdir -p release-out
{
  for root in "$GITHUB_WORKSPACE" "$HOME" "${USERPROFILE:-}" "$RUNNER_TEMP" "${RUNNER_TOOL_CACHE:-}" \
      "${TMPDIR:-}" "${TEMP:-}" "${TMP:-}"; do
    if [ -z "$root" ]; then
      continue
    fi
    printf '%s\n' "$root" "${root%/}"
    if [ -d "$root" ]; then
      (cd "$root" && pwd -P)
    fi
    if command -v cygpath > /dev/null; then
      for form in -u -w -m -d -l; do
        cygpath "$form" "$root" 2>/dev/null || true
      done
      short=$(cygpath -d "$root" 2>/dev/null || true)
      if [ -n "$short" ]; then
        cygpath -m "$short"
        cygpath -u "$short"
      fi
    fi
  done
  if command -v cygpath > /dev/null; then
    for form in -w -m -d; do
      cygpath "$form" /tmp 2>/dev/null || true
    done
  fi
} | grep . | grep -vx /tmp | sort -u > release-out/paths.txt
cat release-out/paths.txt
"#;

/// The script of the step "Refuse every ref but main".
pub(in crate::ci::release) const REFUSE_EVERY_REF_BUT_MAIN: &str = r#"set -euo pipefail
case "$REF" in
  refs/heads/main)
    echo "The run is on $REF."
    ;;
  *)
    echo "::error title=release::the run is on $REF, and a release is made from main alone: start it again with --ref main"
    exit 1
    ;;
esac
"#;

/// The script of the step "Run the GIL's test on a free-threaded Python".
pub(in crate::ci::release) const RUN_THE_GIL_S_TEST_ON_A_FREE_THREADED_PYTHON: &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
ft=$(uv python find 3.15t)
uv venv --quiet --python "$ft" "$work/ft-env"
VIRTUAL_ENV="$work/ft-env" uv pip install --quiet --no-index --only-binary :all: --find-links release-out ordy-api
pins=$(uv export --directory python --frozen --only-group dev --no-hashes --no-header --no-annotate \
  | grep -E '^(pytest|pytest-timeout|iniconfig|packaging|pluggy|pygments)==')
VIRTUAL_ENV="$work/ft-env" uv pip install --quiet $pins
cd python
"$work/ft-env/bin/python" -W error -m pytest -p no:cacheprovider tests/test_native.py -k gil
"$work/ft-env/bin/python" -W error -I -c 'import sys, ordy.native; assert not sys._is_gil_enabled(), "the GIL is enabled"; print("The GIL stays disabled after the extension module loads.")'
"#;

/// The script of the step "Say what the run built".
pub(in crate::ci::release) const SAY_WHAT_THE_RUN_BUILT: &str = r###"set -euo pipefail
{
  echo "## What the run built"
  echo
  echo "This run built the release's distributions for every target from $GITHUB_SHA and held them, and kept its artefacts with the run for one day. Up to here it uploaded nothing, and made no tag and no release: only the job publish does, on a run from main that asks for it, once the environment release is approved, and its own summary then says what it published."
  echo
  if [ -f release-in/linux/free-threaded.txt ]; then
    cat release-in/linux/free-threaded.txt
    echo
  fi
  echo "| Artefact | SHA-256 |"
  echo "|---|---|"
  find release-in release-out -type f \( -name '*.whl' -o -name '*.tar.gz' -o -name '*.tar.xz' -o -name '*.zip' -o -name '*.sh' -o -name '*.ps1' -o -name '*.rb' -o -name '*.txt' \) \
    ! -name paths.txt ! -path '*.unpacked*' | sort | while read -r artefact; do
      echo "| \`${artefact#*/}\` | \`$(sha256sum "$artefact" | cut -d' ' -f1)\` |"
    done
} >> "$GITHUB_STEP_SUMMARY"
"###;
