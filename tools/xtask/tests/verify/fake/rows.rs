// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rows of the archives in the fake machine's manifest of the tool.

/// The rows of the archives that CI installs the pinned tools from, after
/// the pins: one for each tool that has one, at its pin, with `uv_pin` as
/// the version of `uv`'s. Each digest is a stand-in of the right form.
pub(super) fn archives(uv_pin: &str) -> String {
    [
        ("cargo-nextest", "0.9.152", "tar.gz", "\"cargo-nextest\""),
        ("uv", uv_pin, "tar.gz", "\"uv\", \"uvx\""),
        ("cargo-deny", "0.21.0", "tar.gz", "\"cargo-deny\""),
        ("ast-grep", "0.51.3", "zip", "\"ast-grep\""),
        ("zizmor", "1.32.0", "tar.gz", "\"zizmor\""),
        ("gitleaks", "8.30.1", "tar.gz", "\"gitleaks\""),
    ]
    .iter()
    .map(|(name, version, kind, programs)| {
        format!(
            "\n[package.metadata.archives.{name}]\nversion = \"{version}\"\naddress = \"https://example.org/{name}/{version}/{name}.{kind}\"\nsha256 = \"{}\"\nkind = \"{kind}\"\nprograms = [{programs}]\n",
            "0".repeat(64)
        )
    })
    .collect::<Vec<String>>()
    .concat()
}
