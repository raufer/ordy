// SPDX-License-Identifier: MIT OR Apache-2.0
//! The crate that holds a file: the innermost whose folder holds it.

use super::stage::owner;
use super::walk::Target;
/// A file belongs to the innermost crate whose folder holds it.
///
/// Scenario: the folders of four crates, one of them inside another and
/// one at the root, the inner one and the one at the root with cargo's
/// own target directory; then the same without the crate at the root.
/// Files are asked for: one of the inner crate, one of the outer, one
/// in a folder whose name only opens like the outer crate's, and one in
/// no crate's folder.
///
/// Expected behavior:
/// - the file of the inner crate is the inner crate's, and the outer
///   crate's file its own, each with what its crate says of its target
///   directory;
/// - the file in the folder of a like name is the root crate's, and no
///   crate's where no crate is at the root, as is the file in no
///   crate's folder: no crate, and no target directory.
#[test]
fn a_file_belongs_to_the_innermost_crate_whose_folder_holds_it() {
    let crates = [
        ("tools/xtask".to_owned(), Target::Source),
        ("tools/xtask/inner".to_owned(), Target::Cargo),
        ("crates/formats".to_owned(), Target::Source),
        (String::new(), Target::Cargo),
    ];
    let below: Vec<(String, Target)> = crates.iter().take(3).cloned().collect();

    assert_eq!(
        owner(&crates, "tools/xtask/inner/src/lib.rs"),
        ("tools/xtask/inner", Target::Cargo)
    );
    assert_eq!(
        owner(&crates, "tools/xtask/src/lib.rs"),
        ("tools/xtask", Target::Source)
    );
    assert_eq!(
        owner(&crates, "tools/xtaskly/src/lib.rs"),
        ("", Target::Cargo)
    );
    assert_eq!(
        owner(&below, "tools/xtaskly/src/lib.rs"),
        ("", Target::Source)
    );
    assert_eq!(owner(&below, "docs/probe.rs"), ("", Target::Source));
}
