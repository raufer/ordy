// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fake machine holds of perch: the lock that pins it.

/// The three files that pin perch beside its version, as the tree holds
/// them, which `doctor` reads and `semantic` installs from.
pub(crate) const PERCH: [(&str, &str); 3] = [
    (
        "/r/tools/xtask/perch/package.json",
        include_str!("../../../perch/package.json"),
    ),
    (
        "/r/tools/xtask/perch/package-lock.json",
        include_str!("../../../perch/package-lock.json"),
    ),
    (
        "/r/tools/xtask/perch/parsers.json",
        include_str!("../../../perch/parsers.json"),
    ),
];
