// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the release's workflow that publishes, whole, each under
//! the name of its step: they run in the job `publish` alone. The table of
//! that job (`../table/publish.rs`) names each, and the tests hold the
//! workflow's scripts equal to them, line for line.

/// The script of the step "Gather what is published, and refuse a version that is no alpha or whose tag stands".
pub(in crate::ci::release) const GATHER_WHAT_IS_PUBLISHED_AND_REFUSE_A_VERSION_THAT_IS_NO_ALPHA_OR_WHOSE_TAG_STANDS: &str = r#"set -euo pipefail
version=$(jq -r '.releases[] | select(.app_name == "ordy") | .app_version' release-in/installers/dist-manifest-global.json)
case "$version" in
  [0-9]*.[0-9]*.[0-9]*-alpha.[0-9]*) ;;
  *)
    echo "::error title=release::the run is at '$version', and this job publishes an alpha alone, MAJOR.MINOR.PATCH-alpha.N, as docs/versioning.md says"
    exit 1
    ;;
esac
py="${version%-alpha.*}a${version##*-alpha.}"
found=0
git ls-remote --exit-code --tags "https://github.com/$GITHUB_REPOSITORY.git" "refs/tags/v$version" > /dev/null || found=$?
if [ "$found" != 2 ]; then
  echo "::error title=release::the tag v$version stands, or the repository could not be asked (git ls-remote ended with $found): a version number is never used twice"
  exit 1
fi
mkdir -p release-pypi release-github
for system in linux linux-arm macos-arm64 macos-x86_64 windows; do
  find "release-in/$system" -maxdepth 1 -type f \( -name "ordy-$py-py3-none-*.whl" -o -name "ordy-$py.tar.gz" \) -exec cp {} release-pypi/ \;
  find "release-in/$system" -maxdepth 1 -type f \( -name 'ordy-*.tar.xz' -o -name 'ordy-*.zip' \) -exec cp {} release-github/ \;
done
wheels=$(find release-pypi -name '*.whl' | grep -c . || true)
if [ "$wheels" != 8 ] || [ ! -f "release-pypi/ordy-$py.tar.gz" ]; then
  echo "::error title=release::the distribution ordy at $py is $wheels wheels and $(find release-pypi -name '*.tar.gz' | grep -c . || true) source distribution, where it is the eight wheels of its targets and its one"
  exit 1
fi
archives=$(find release-github -type f | sort)
if [ "$(printf '%s\n' "$archives" | grep -c .)" != 6 ]; then
  echo "::error title=release::the program has $(printf '%s\n' "$archives" | grep -c .) archives, where the six targets owe six"
  exit 1
fi
for archive in $archives; do
  name=$(basename "$archive")
  sum=$(sha256sum "$archive" | cut -d' ' -f1)
  if ! grep -qFx "$sum *$name" release-in/installers/sha256.sum; then
    echo "::error title=release::dist's sha256.sum does not give $name its SHA-256, $sum"
    exit 1
  fi
done
(cd release-github && sha256sum --binary ordy-* > sha256.sum)
printf '%s\n' "$version" > "$RUNNER_TEMP/version"
ls -l release-pypi release-github
"#;

/// The script of the step "Make the GitHub release, a pre-release, and its tag last".
pub(in crate::ci::release) const MAKE_THE_GITHUB_RELEASE_A_PRE_RELEASE_AND_ITS_TAG_LAST: &str = r###"set -euo pipefail
version=$(cat "$RUNNER_TEMP/version")
cp "$BUNDLE" "release-github/ordy-$version.attestation.jsonl"
gh release create "v$version" release-github/* --repo "$GITHUB_REPOSITORY" --target "$GITHUB_SHA" --draft --prerelease \
  --title "ordy $version" \
  --notes "An alpha of ordy: it promises nothing beyond what its reference pages state, and every surface is in preview. CHANGELOG.md says what it changed, and docs/versioning.md what an alpha promises."
gh release edit "v$version" --repo "$GITHUB_REPOSITORY" --draft=false
{
  echo "## ordy $version, published"
  echo
  echo "The distribution ordy went to Python's package index, and the GitHub release v$version, a pre-release, holds the program's archives, their checksums and their attestation. Its tag, made last, names $GITHUB_SHA."
} >> "$GITHUB_STEP_SUMMARY"
"###;
