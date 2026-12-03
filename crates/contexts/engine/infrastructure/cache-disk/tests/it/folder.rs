// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the cache's folder stands, on each system, by the variables that
//! a host reads.

use std::ffi::OsString;
use std::path::PathBuf;

use ordy_cache_disk::{System, Variables, folder};

/// Returns variables in which each named one is set as given.
fn variables(cache_dir: &str, xdg: &str, local: &str, home: &str) -> Variables {
    let set = |value: &str| (!value.is_empty()).then(|| OsString::from(value));
    Variables {
        cache_dir: set(cache_dir),
        xdg_cache_home: set(xdg),
        local_app_data: set(local),
        home: (!home.is_empty()).then(|| PathBuf::from(home)),
    }
}

/// The cache's folder is the one that the variable asks for, else the user's own place for caches on each system.
///
/// Scenario: the folder is asked on macOS, on Windows and on another system, with every variable set, with no `ORDY_CACHE_DIR`, with `XDG_CACHE_HOME` relative or unset, with an `ORDY_CACHE_DIR` that is empty, with one that is relative, with a relative home and `LOCALAPPDATA`, and with nothing known.
///
/// Expected behavior:
/// - `ORDY_CACHE_DIR`, where it is set and not empty, is the folder on every system;
/// - on macOS and another system, `ordy` in an absolute `XDG_CACHE_HOME` is the folder, and on Windows it is not read;
/// - where `XDG_CACHE_HOME` is relative or unset, the folder is `~/Library/Caches/ordy` on macOS and `~/.cache/ordy` on another system;
/// - on Windows, it is `ordy\cache` in `LOCALAPPDATA`;
/// - an empty `ORDY_CACHE_DIR` is read as unset;
/// - a relative `ORDY_CACHE_DIR` gives no folder on any system, and a relative home or `LOCALAPPDATA` gives none where the folder is under it;
/// - where nothing is known, there is no folder.
#[test]
fn the_cache_s_folder_is_the_one_asked_else_the_user_s_place_for_caches() {
    let every = variables("/asked", "/xdg", "/local", "/home/one");
    let no_cache_dir = variables("", "/xdg", "/local", "/home/one");
    let relative = variables("", "xdg", "/local", "/home/one");
    let empty = Variables {
        cache_dir: Some(OsString::new()),
        ..variables("", "", "/local", "/home/one")
    };
    let relative_asked = variables("asked", "/xdg", "/local", "/home/one");
    let relative_home = variables("", "", "local", "home/one");
    let systems = [System::MacOs, System::Windows, System::Other];
    let of = |asked: &Variables| systems.map(|system| folder(asked, system));
    let path = |text: &str| Some(PathBuf::from(text));

    assert_eq!(
        of(&every),
        [path("/asked"), path("/asked"), path("/asked")],
        "the variable asked"
    );
    assert_eq!(
        of(&no_cache_dir),
        [
            path("/xdg/ordy"),
            Some(PathBuf::from("/local").join("ordy").join("cache")),
            path("/xdg/ordy")
        ],
        "`ordy` in an absolute `XDG_CACHE_HOME`, but on Windows"
    );
    assert_eq!(
        of(&relative),
        [
            path("/home/one/Library/Caches/ordy"),
            Some(PathBuf::from("/local").join("ordy").join("cache")),
            path("/home/one/.cache/ordy")
        ],
        "the system's own place where `XDG_CACHE_HOME` is relative"
    );
    assert_eq!(
        of(&empty),
        of(&variables("", "", "/local", "/home/one")),
        "an empty `ORDY_CACHE_DIR` is unset"
    );
    assert_eq!(
        of(&relative_asked),
        [None, None, None],
        "a relative `ORDY_CACHE_DIR`, no folder"
    );
    assert_eq!(
        of(&relative_home),
        [None, None, None],
        "a relative home or `LOCALAPPDATA`, no folder"
    );
    assert_eq!(
        of(&Variables::default()),
        [None, None, None],
        "nothing known, no folder"
    );
}
