// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders under which perch reads no file, and says nothing of it.
//!
//! perch leaves out, in every scan, each file that has a folder of one of
//! these names above it, at any depth: where dependencies, builds and
//! caches are kept in most languages. No setting of a view lifts that for a
//! source file, so a file that a rule covers and that lies under such a
//! folder is a failed tool, which names the folder: it is never put to the
//! rule and read as passing it.
//!
//! The names are those of the pinned version, [`OF`], taken from the
//! program itself. A test holds [`OF`] to the pin: the change that moves the
//! pin reads the names of the release it moves to, and moves [`OF`] with it.

/// The version of perch that these names are of.
pub const OF: &str = "0.5.2";

/// The folders of one name.
pub const FOLDERS: [&str; 73] = [
    ".git",
    ".perch",
    ".lakeday",
    "vendor",
    "node_modules",
    "dist",
    "target",
    "build",
    "coverage",
    "out",
    "third_party",
    "third-party",
    "thirdparty",
    "3rdparty",
    ".cache",
    ".next",
    ".nuxt",
    ".output",
    ".svelte-kit",
    ".angular",
    ".parcel-cache",
    ".turbo",
    ".vite",
    ".npm",
    ".pnpm-store",
    "bower_components",
    "jspm_packages",
    "web_modules",
    "storybook-static",
    ".docusaurus",
    ".nyc_output",
    ".venv",
    "venv",
    "site-packages",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".tox",
    ".nox",
    ".eggs",
    "htmlcov",
    ".gradle",
    ".bloop",
    ".metals",
    ".scala-build",
    ".cxx",
    ".externalNativeBuild",
    "CMakeFiles",
    "_deps",
    "bazel-bin",
    "bazel-out",
    "bazel-testlogs",
    ".build",
    "Pods",
    "DerivedData",
    ".zig-cache",
    "zig-cache",
    "zig-out",
    ".dart_tool",
    ".pub-cache",
    ".pub",
    ".stack-work",
    "dist-newstyle",
    ".cabal-sandbox",
    "_build",
    ".elixir_ls",
    "lua_modules",
    "blib",
    ".precomp",
    ".cpcache",
    ".godot",
    ".import",
];

/// The folders known by two names, one in the other.
pub const NESTED: [&str; 12] = [
    ".yarn/cache",
    ".yarn/unplugged",
    ".vitepress/cache",
    ".vitepress/dist",
    "Carthage/Build",
    "Carthage/Checkouts",
    "renv/library",
    "renv/staging",
    "packrat/lib",
    "packrat/lib-ext",
    ".clj-kondo/.cache",
    "Godeps/_workspace",
];

/// What opens the name of a folder that `CMake` builds in.
pub const CMAKE: &str = "cmake-build-";

/// Returns the folder above the file at `path`, a path from the root, under
/// which perch reads nothing: the first such part of the path, or `None`
/// when perch reads the file.
#[must_use]
pub fn above(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let folders = parts.len().saturating_sub(1);
    let mut before = "";
    for part in parts.iter().take(folders) {
        let nested = format!("{before}/{part}");
        if FOLDERS.contains(part) || (part.len() > CMAKE.len() && part.starts_with(CMAKE)) {
            return Some((*part).to_owned());
        }
        if NESTED.contains(&nested.as_str()) {
            return Some(nested);
        }
        before = part;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{FOLDERS, NESTED, OF, above};

    /// The names of the folders that perch skips are those of the pinned
    /// version.
    ///
    /// Scenario: the pin of perch is read from this crate's manifest, as
    /// committed.
    ///
    /// Expected behavior:
    /// - the pin is the version that the names are of, `0.5.2`;
    /// - the names are 73 of one part and 12 of two, as that version holds.
    #[test]
    fn the_names_of_the_folders_that_perch_skips_are_those_of_the_pinned_version() {
        let manifest = include_str!("../../../Cargo.toml");
        let pin = manifest
            .lines()
            .find_map(|line| line.strip_prefix("perch = \"")?.strip_suffix('"'));

        assert_eq!(pin, Some("0.5.2"));
        assert_eq!(pin, Some(OF));
        assert_eq!((FOLDERS.len(), NESTED.len()), (73, 12));
    }

    /// A file under a folder that perch skips is known by that folder, at
    /// any depth, and a file that only resembles one is read.
    ///
    /// Scenario: the members are paths of ten files: under `build` one and
    /// three folders down, under `node_modules` at the top, under
    /// `cmake-build-debug`, under `.yarn/cache`; and five that perch reads:
    /// a file named `build`, a file in `builds`, a file in `cache` outside
    /// `.yarn`, a file in a folder named `cmake-build-` and no more, and a
    /// file at the top.
    ///
    /// Expected behavior:
    /// - each of the first five gives the folder that hides it: `build`,
    ///   `build`, `node_modules`, `cmake-build-debug` and `.yarn/cache`;
    /// - each of the other five gives none.
    #[test]
    fn a_file_under_a_folder_that_perch_skips_is_known_by_that_folder() {
        for (path, folder) in [
            ("build/gen.rs", "build"),
            ("crates/a/src/build/deep/gen.rs", "build"),
            ("node_modules/x/a.py", "node_modules"),
            ("cmake-build-debug/a.rs", "cmake-build-debug"),
            ("web/.yarn/cache/a.py", ".yarn/cache"),
        ] {
            assert_eq!(above(path).as_deref(), Some(folder), "{path}");
        }
        for path in [
            "src/build",
            "src/builds/gen.rs",
            "src/cache/a.py",
            "cmake-build-/a.rs",
            "lib.rs",
        ] {
            assert_eq!(above(path), None, "{path}");
        }
    }
}
