// SPDX-License-Identifier: MIT OR Apache-2.0
//! The findings that a `mod` line taken from its file gives, one for each
//! test of that file.

/// The eight tests of the file that the two cases of a `mod` line taken
/// from its file unhook, by the line of each one's `fn`.
pub(super) const UNHOOKED: [&str; 8] = [
    "[TEST-016] tools/xtask/src/known/list/tests.rs:33",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:71",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:99",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:132",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:161",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:198",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:223",
    "[TEST-016] tools/xtask/src/known/list/tests.rs:245",
];
