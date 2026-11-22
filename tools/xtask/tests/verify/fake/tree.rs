// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the clean machine's tree holds: the texts of its manifests, its
//! toolchain file, its map, its ledger, its report, its hubs and its table
//! of surfaces, and what `cargo metadata` answers of it. The machine itself
//! is `super`'s.

pub(crate) const MANIFEST: &str = "/r/tools/xtask/Cargo.toml";

/// What `cargo metadata --no-deps` prints of the tree: `xtask` alone, with
/// its library, its binary and its test binary, and `uv_pin` as `uv`'s pin
/// beside the others.
pub(crate) fn metadata(uv_pin: &str) -> String {
    format!(
        r#"{{"packages":[{{"name":"xtask","manifest_path":"{MANIFEST}","dependencies":[],"targets":[{{"name":"xtask","kind":["lib"]}},{{"name":"xtask","kind":["bin"]}},{{"name":"verify","kind":["test"]}}],"metadata":{{"pins":{{"cargo-nextest":"0.9.152","uv":"{uv_pin}","reuse":"6.3.0","cargo-deny":"0.21.0","ast-grep":"0.51.3","perch":"0.5.2","maturin":"1.16.0","zizmor":"1.32.0","gitleaks":"8.30.1","cargo-about":"0.9.3","dist":"0.34.0","zig":"0.15.1"}}}}}}],"workspace_root":"/r","target_directory":"/r/target","version":1}}"#
    )
}

pub(crate) fn manifest(uv_pin: &str) -> String {
    format!(
        "[package]\nname = \"xtask\"\n\n[package.metadata.pins]\ncargo-nextest = \"0.9.152\"\nuv = \"{uv_pin}\"\nreuse = \"6.3.0\"\ncargo-deny = \"0.21.0\"\nast-grep = \"0.51.3\"\nmaturin = \"1.16.0\"\nzizmor = \"1.32.0\"\ngitleaks = \"8.30.1\"\ncargo-about = \"0.9.3\"\ndist = \"0.34.0\"\nzig = \"0.15.1\"\n{}{}\n[package.metadata.needs]\ngh = \"2.92.0\"\n",
        archives(uv_pin),
        released()
    )
}

/// The rows of the archives that CI installs the pinned tools from, after
/// the pins: one for each tool that has one, at its pin, with `uv_pin` as
/// the version of `uv`'s. Each digest is a stand-in of the right form.
fn archives(uv_pin: &str) -> String {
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

/// The rows of the archives that the release alone fetches its tools from,
/// after those of CI: one for each, at its pin, with one archive for Linux
/// x86-64. Each digest is a stand-in of the right form.
fn released() -> String {
    [
        ("cargo-about", "0.9.3", "cargo-about"),
        ("dist", "0.34.0", "dist"),
        ("zig", "0.15.1", "zig"),
    ]
    .iter()
    .map(|(name, version, program)| {
        format!(
            "\n[package.metadata.release-archives.{name}]\nversion = \"{version}\"\nprograms = [\"{program}\"]\n\n[package.metadata.release-archives.{name}.x86_64-unknown-linux-gnu]\naddress = \"https://example.org/{name}/{version}/{name}.tar.xz\"\nsha256 = \"{}\"\nkind = \"tar.xz\"\n",
            "0".repeat(64)
        )
    })
    .collect::<Vec<String>>()
    .concat()
}

/// The toolchain file, the compiler's one pin.
pub(crate) const TOOLCHAIN: &str = "/r/rust-toolchain.toml";

pub(crate) fn toolchain(channel: &str) -> String {
    format!("# The compiler's pin.\n[toolchain]\nchannel = \"{channel}\"\n")
}

/// The root manifest and the map, as the tree holds them, which the map lint
/// reads.
pub(crate) const ROOT_MANIFEST: (&str, &str) =
    ("/r/Cargo.toml", include_str!("../../../../../Cargo.toml"));
pub(crate) const MAP: (&str, &str) = (
    "/r/crates/map.toml",
    include_str!("../../../../../crates/map.toml"),
);

/// The ledger of the upstream tests, which the upstream lint reads: on the
/// clean machine it holds no row, and `upstream/` holds no copy.
pub(crate) const LEDGER: (&str, &str) = ("/r/upstream/ledger.toml", "");

/// The report that pytest writes of the Python member's suite: where
/// `verify` reads it, and the text of one whose one case passed. The clean
/// machine holds no Python member, and so no report.
pub(crate) const PYTEST_REPORT: (&str, &str) = (
    "/r/target/xtask/pytest/python.xml",
    r#"<?xml version="1.0" encoding="utf-8"?><testsuites name="pytest tests"><testsuite name="pytest" errors="0" failures="0" skipped="0" tests="1"><testcase classname="tests.test_one" name="test_one" file="tests/test_one.py" line="3" /></testsuite></testsuites>"#,
);

/// The hubs of the fake tree, each in the form that the lints on hubs hold:
/// the root, the members `crates`, `tools` and `upstream` that the tree
/// holds, and the tool, with the first doc line of the tool, which its hub
/// and the map above it take.
pub(crate) const HUBS: [(&str, &str); 6] = [
    (
        "/r/AGENTS.md",
        "The fake tree.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the workspace.\n- [`tools/`](tools/AGENTS.md): the tools.\n- [`upstream/`](upstream/AGENTS.md): the upstream tests.\n<!-- end generated map -->\n",
    ),
    (
        "/r/upstream/AGENTS.md",
        "The upstream tests.\n\n## Language\n\nOwns: no word.\n",
    ),
    (
        "/r/crates/AGENTS.md",
        "The workspace.\n\n## Language\n\nOwns: no word.\n",
    ),
    (
        "/r/tools/AGENTS.md",
        "The tools.\n\n## Map\n\n<!-- begin generated map -->\n- [`xtask/`](xtask/AGENTS.md): the tool.\n<!-- end generated map -->\n",
    ),
    (
        "/r/tools/xtask/AGENTS.md",
        "The tool.\n\n## Language\n\nOwns: no word.\n",
    ),
    ("/r/tools/xtask/src/lib.rs", "//! The tool.\n"),
];

/// The table of surfaces, which the stage `changelog` reads: on the clean
/// machine it holds no row, and `changes/` holds no file.
pub(crate) const SURFACES: (&str, &str) = ("/r/tools/xtask/surfaces.toml", "");
