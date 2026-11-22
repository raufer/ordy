// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the committed workflow of the release, whole, each under
//! the name of its step. The table of the steps (`table.rs`) names each,
//! and the tests hold the workflow's scripts equal to them, line for line.

/// The script of the step "Refuse every ref but main".
pub(super) const REFUSE_EVERY_REF_BUT_MAIN: &str = r#"set -euo pipefail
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

/// The script of the step "Install the pinned Rust toolchain".
pub(super) const INSTALL_THE_PINNED_RUST_TOOLCHAIN: &str = r"set -euo pipefail
rustup toolchain install
";

/// The script of the step "Install uv from its row of the table".
pub(super) const INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE: &str = r#"set -euo pipefail
mkdir -p "$RUNNER_TEMP/bin" "$RUNNER_TEMP/uv"
row=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.archives.uv
      | [.address, .sha256, .kind] | @tsv')
test -n "$row"
IFS=$'\t' read -r address sha256 kind <<< "$row"
test "$kind" = tar.gz
curl --fail --silent --show-error --location --retry 3 --output "$RUNNER_TEMP/uv.tar.gz" "$address"
echo "$sha256  $RUNNER_TEMP/uv.tar.gz" | sha256sum --check --strict --quiet
tar -xzf "$RUNNER_TEMP/uv.tar.gz" -C "$RUNNER_TEMP/uv"
for program in uv uvx; do
  found=$(find "$RUNNER_TEMP/uv" -type f -name "$program" | head -n 1)
  test -n "$found"
  install -m 0755 "$found" "$RUNNER_TEMP/bin/$program"
done
echo "$RUNNER_TEMP/bin" >> "$GITHUB_PATH"
"#;

/// The script of the step "Build the four distributions".
pub(super) const BUILD_THE_FOUR_DISTRIBUTIONS: &str = r#"set -euo pipefail
pin=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.pins.maturin // empty')
test -n "$pin"
export RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$GITHUB_WORKSPACE=."
out="$RUNNER_TEMP/dist"
mkdir -p "$out"
uvx --from "maturin==$pin" maturin sdist --out "$out"
uvx --from "maturin==$pin" maturin build --locked --out "$out"
cd python
uvx --from "maturin==$pin" maturin sdist --out "$out"
uvx --from "maturin==$pin" maturin build --locked --release --out "$out"
ls -l "$out"
"#;

/// The script of the step "Hold every artefact free of the runner's paths".
pub(super) const HOLD_EVERY_ARTEFACT_FREE_OF_THE_RUNNER_S_PATHS: &str = r#"set -euo pipefail
unpacked="$RUNNER_TEMP/unpacked"
rm -rf "$unpacked"
mkdir -p "$unpacked"
count=0
for artefact in "$RUNNER_TEMP"/dist/*; do
  name=$(basename "$artefact")
  mkdir "$unpacked/$name"
  case "$name" in
    *.whl) unzip -q "$artefact" -d "$unpacked/$name" ;;
    *.tar.gz) tar -xzf "$artefact" -C "$unpacked/$name" ;;
    *)
      echo "::error title=release::$name is neither a wheel nor a source distribution"
      exit 1
      ;;
  esac
  count=$((count + 1))
done
if [ "$count" != 4 ]; then
  echo "::error title=release::the build made $count artefacts, and a release on one platform has four: two wheels and two source distributions"
  exit 1
fi
python3 -I - "$unpacked" "$GITHUB_WORKSPACE" "$HOME" "$RUNNER_TEMP" <<'PY'
import gzip, json, os, shutil, sys, tarfile, zipfile

root, paths = sys.argv[1], sys.argv[2:]
if sys.version_info < (3, 12):
    sys.exit(f"::error title=release::the path check needs Python 3.12 or later, whose tarfile refuses a member that leaves its folder, and {sys.version.split()[0]} runs it")


def unpack(path, into):
    with open(path, "rb") as file:
        head = file.read(262)
    if zipfile.is_zipfile(path):
        with zipfile.ZipFile(path) as archive:
            archive.extractall(into)
    elif head[257:262] == b"ustar":
        with tarfile.open(path) as archive:
            archive.extractall(into, filter="data")
    elif head[:2] == b"\x1f\x8b":
        os.makedirs(into)
        with gzip.open(path) as packed, open(os.path.join(into, "member"), "wb") as out:
            shutil.copyfileobj(packed, out)
    else:
        return False
    return True


for depth in range(16):
    more = False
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
held = []
for folder, _, names in os.walk(root):
    for name in names:
        with open(os.path.join(folder, name), "rb") as file:
            text = file.read()
        if any(form in text for form in forms):
            held.append(os.path.relpath(os.path.join(folder, name), root))
if held:
    print("::error title=release::these files of the artefacts hold the path of the checkout, of the home folder or of the runner's temporary folder, plain, escaped as JSON or in UTF-16LE:")
    print("\n".join(sorted(held)))
    sys.exit(1)
print(f"No file of the artefacts, unpacked to any depth, holds {', '.join(paths)}, plain, escaped as JSON or in UTF-16LE.")
PY
"#;

/// The script of the step "Hold every artefact to the workspace's version".
pub(super) const HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION: &str = r#"set -euo pipefail
version=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "importa") | .version')
py=$(printf '%s' "$version" | sed -e 's/-alpha\./a/' -e 's/-beta\./b/' -e 's/-rc\./rc/')
unpacked="$RUNNER_TEMP/unpacked"
stated() {
  grep -m 1 "^$2: " "$1" | cut -d' ' -f2- | tr -d '\r'
}
held() {
  if [ "$(stated "$1" "$2")" != "$3" ]; then
    echo "::error title=release::$1 states $2 '$(stated "$1" "$2")', where the workspace gives '$3'"
    exit 1
  fi
}
for name in importa_cli importa_api; do
  wheels=$(find "$unpacked" -maxdepth 1 -type d -name "$name-$py-*.whl" | grep -c . || true)
  if [ "$wheels" != 1 ] || [ ! -d "$unpacked/$name-$py.tar.gz" ]; then
    echo "::error title=release::the build made $wheels wheel(s) of $name at $py, and a source distribution $name-$py.tar.gz: $(ls "$RUNNER_TEMP/dist" | tr '\n' ' ')"
    exit 1
  fi
done
cli=$(find "$unpacked" -maxdepth 1 -type d -name "importa_cli-$py-*.whl")
api=$(find "$unpacked" -maxdepth 1 -type d -name "importa_api-$py-*.whl")
for metadata in "$cli/importa_cli-$py.dist-info/METADATA" "$unpacked/importa_cli-$py.tar.gz/importa_cli-$py/PKG-INFO"; do
  held "$metadata" Name importa-cli
  held "$metadata" Version "$py"
done
for metadata in "$api/importa_api-$py.dist-info/METADATA" "$unpacked/importa_api-$py.tar.gz/importa_api-$py/PKG-INFO"; do
  held "$metadata" Name importa-api
  held "$metadata" Version "$py"
  held "$metadata" Requires-Dist "importa-cli==$py"
done
program="$cli/importa_cli-$py.data/scripts/importa"
chmod +x "$program"
said=$("$program" --version | jq -r '.result.version')
if [ "$said" != "$version" ]; then
  echo "::error title=release::importa --version gives '$said', where the workspace gives '$version'"
  exit 1
fi
echo "The workspace, importa --version, both wheels and both source distributions state $version ($py on the index)."
"#;

/// The script of the step "Build a wheel from each source distribution".
pub(super) const BUILD_A_WHEEL_FROM_EACH_SOURCE_DISTRIBUTION: &str = r#"set -euo pipefail
pin=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.pins.maturin // empty')
test -n "$pin"
RUSTUP_TOOLCHAIN=$(rustup show active-toolchain | cut -d' ' -f1)
test -n "$RUSTUP_TOOLCHAIN"
export RUSTUP_TOOLCHAIN
again="$RUNNER_TEMP/from-sdist"
rm -rf "$again"
mkdir -p "$again/wheels"
count=0
for sdist in "$RUNNER_TEMP"/dist/*.tar.gz; do
  name=$(basename "$sdist" .tar.gz)
  mkdir "$again/$name"
  tar -xzf "$sdist" -C "$again/$name"
  (cd "$again/$name/$name" && uvx --from "maturin==$pin" maturin build --offline --out "$again/wheels/$name")
  built=$(find "$again/wheels/$name" -name '*.whl')
  shipped="$RUNNER_TEMP/dist/$(basename "$built")"
  if [ ! -f "$shipped" ]; then
    echo "::error title=release::the source distribution $name builds $(basename "$built"), which is no wheel that the build made"
    exit 1
  fi
  if ! cmp -s <(unzip -p "$built" '*.dist-info/METADATA') <(unzip -p "$shipped" '*.dist-info/METADATA'); then
    echo "::error title=release::the wheel built from $name states other metadata than $(basename "$shipped"):"
    diff <(unzip -p "$built" '*.dist-info/METADATA') <(unzip -p "$shipped" '*.dist-info/METADATA') || true
    exit 1
  fi
  count=$((count + 1))
done
test "$count" = 2
echo "The wheel built from each of the $count source distributions states what the built wheel states."
"#;

/// The script of the step "Install each wheel into an environment of its own and run it".
pub(super) const INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT: &str = r#"set -euo pipefail
version=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "importa") | .version')
py=$(printf '%s' "$version" | sed -e 's/-alpha\./a/' -e 's/-beta\./b/' -e 's/-rc\./rc/')
smoke="$RUNNER_TEMP/smoke"
rm -rf "$smoke"
uv venv --quiet --python '>=3.11' "$smoke/cli"
VIRTUAL_ENV="$smoke/cli" uv pip install --quiet --no-index --only-binary :all: --find-links "$RUNNER_TEMP/dist" "importa-cli==$py"
said=$("$smoke/cli/bin/importa" --version | jq -r '.result.version')
test "$said" = "$version"
"$smoke/cli/bin/importa" describe > "$smoke/describe.json"
test "$(jq -r '.ok' "$smoke/describe.json")" = true
uv venv --quiet --python '>=3.11' "$smoke/api"
VIRTUAL_ENV="$smoke/api" uv pip install --quiet --no-index --only-binary :all: --find-links "$RUNNER_TEMP/dist" "importa-api==$py"
built=$("$smoke/api/bin/python" -I -c 'import importa.native; print(importa.native.built())')
test "$built" = "$version"
said=$("$smoke/api/bin/importa" --version | jq -r '.result.version')
test "$said" = "$version"
echo "importa-cli runs importa --version and importa describe; importa-api imports, its module was built from $built, and it brought the program at $said."
"#;

/// The script of the step "Say what the run built, and that it published nothing".
pub(super) const SAY_WHAT_THE_RUN_BUILT_AND_THAT_IT_PUBLISHED_NOTHING: &str = r###"set -euo pipefail
{
  echo "## A dry run: nothing was published"
  echo
  echo "This run built the release's distributions for Linux x86-64 from $GITHUB_SHA and held them. It uploaded nothing to any index, made no tag and no release, and kept no artefact."
  echo
  echo "| Artefact | SHA-256 |"
  echo "|---|---|"
  for artefact in "$RUNNER_TEMP"/dist/*; do
    if [ -f "$artefact" ]; then
      echo "| \`$(basename "$artefact")\` | \`$(sha256sum "$artefact" | cut -d' ' -f1)\` |"
    fi
  done
} >> "$GITHUB_STEP_SUMMARY"
"###;
