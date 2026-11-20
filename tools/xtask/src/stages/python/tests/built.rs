// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the wheel is built from, what a change to it asks of the tests, and
//! what the stage says of a wheel it built.

use std::path::PathBuf;
use std::time::Duration;

use super::{change, owned};
use crate::stages::python::selection::{Chosen, built_from, chosen};
use crate::stages::python::wheel::{Built, package};

/// The wheel may differ for a file of the extension module's crate and for a file of the workspace's build, and for no other.
///
/// Scenario: nine paths are asked: three of the extension module's crate,
/// three that every crate's build reads, and three that only look alike: a
/// document named for the crate, a file of a crate whose folder's name
/// opens with the crate's, and a file of the program's crate.
///
/// Expected behavior:
/// - the first six are what the wheel is built from;
/// - the last three are not.
#[test]
fn the_wheel_may_differ_for_a_file_of_the_extension_s_crate_or_of_the_workspace_s_build() {
    for path in [
        "crates/hosts/pymodule/src/lib.rs",
        "crates/hosts/pymodule/Cargo.toml",
        "crates/hosts/pymodule/pyo3-config.txt",
        "Cargo.lock",
        "Cargo.toml",
        ".cargo/config.toml",
    ] {
        assert!(built_from(path), "{path}");
    }
    for path in [
        "crates/hosts/pymodule.md",
        "crates/hosts/pymodules/src/lib.rs",
        "crates/hosts/importa/src/main.rs",
    ] {
        assert!(!built_from(path), "{path}");
    }
}

/// A change to what the wheel is built from asks for every test, whatever else it touches.
///
/// Scenario: the member holds the mirror of `version.py`. A change touches
/// `version.py` and a source file of the extension module's crate; a second
/// change touches the crate's file alone; a third, a file of the program's
/// crate alone.
///
/// Expected behavior:
/// - the first two ask for every test, and the reason names the crate's
///   file;
/// - the third touches nothing that the tests read, and asks for every test
///   for that reason: the stage is not woken for it.
#[test]
fn a_change_to_what_the_wheel_is_built_from_asks_for_every_test() {
    let held = owned(&["tests/test_version.py"]);
    let every = Chosen::Every(
        "the change touches `crates/hosts/pymodule/src/lib.rs`, a file of the extension module's crate or of the workspace's build."
            .to_owned(),
    );

    assert_eq!(
        chosen(
            &change(&[
                ("crates/hosts/pymodule/src/lib.rs", false),
                ("python/src/importa/version.py", false),
            ]),
            &held
        ),
        every
    );
    assert_eq!(
        chosen(
            &change(&[("crates/hosts/pymodule/src/lib.rs", false)]),
            &held
        ),
        every
    );
    assert_eq!(
        chosen(
            &change(&[("crates/hosts/importa/src/main.rs", false)]),
            &held
        ),
        Chosen::Every("the change touches no file of the member.".to_owned())
    );
}

/// maturin is asked of `uvx` at its pin, and the stage says which wheel it built and how long that took.
///
/// Scenario: the requirement is asked for the pin `1.16.0`; and a wheel
/// that took 1,234 milliseconds to build and install is described.
///
/// Expected behavior:
/// - the requirement is `maturin==1.16.0`;
/// - the sentence names the wheel's file and gives the time to a hundredth
///   of a second.
#[test]
fn maturin_is_asked_at_its_pin_and_the_stage_says_which_wheel_it_built() {
    let built = Built {
        site: PathBuf::from("/r/target/xtask/site/python"),
        wheel: "importa_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl".to_owned(),
        took: Duration::from_millis(1234),
    };

    assert_eq!(package("1.16.0"), "maturin==1.16.0");
    assert_eq!(
        built.said(),
        "It built `importa_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl` in 1.23 s, and ran the tests on it as installed."
    );
}
