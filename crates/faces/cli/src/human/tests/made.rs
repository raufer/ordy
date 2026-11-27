// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profiles that the rendering's tests make: one of a few files, what was not read whole, a package, two roots with a root dropped and a project passed over, and a profile with one of each part.

/// Returns a profile that `ordy 1.2.3` wrote of the files as they stand: `source` source files and `test` test files, read under the top, inferred, with no project passed over and no statement naming anything outside the graph, with `cycles` cycles whose largest holds `largest` and none that only possible edges close, and what is `unread`.
pub(super) fn profile(
    (source, test): (u64, u64),
    cycles: u64,
    largest: &[String],
    unread: formats::Unread,
) -> formats::Profile {
    formats::Profile {
        producer: "ordy 1.2.3".to_owned(),
        revision: formats::Revision::Working,
        files: formats::Files { source, test },
        roots: formats::Roots {
            used: formats::Bounded::of(vec![formats::UsedRoot {
                folder: ".".to_owned(),
                source: formats::RootSource::Inferred,
            }]),
            dropped: formats::Bounded::of(Vec::new()),
            passed_over: formats::Bounded::of(Vec::new()),
        },
        imports: formats::Imports {
            external: formats::External {
                statements: 0,
                packages: formats::Bounded::of(Vec::new()),
            },
            missing: formats::Missing {
                statements: 0,
                names: 0,
            },
        },
        cycles: formats::Cycles {
            count: cycles,
            largest: (cycles > 0).then(|| formats::Listed::of(largest)),
            possible: formats::Possible {
                count: 0,
                largest: None,
            },
        },
        unread,
    }
}

/// Returns what was not read whole: the files at `not_admitted` and at `capped`; nothing left out.
pub(super) fn unread(not_admitted: &[String], capped: &[String]) -> formats::Unread {
    formats::Unread {
        not_admitted: formats::Listed::of(not_admitted),
        capped: formats::Listed::of(capped),
        left_out: formats::LeftOut {
            links: formats::Listed::of(&[]),
            nested: formats::Listed::of(&[]),
            not_text: formats::Listed::of(&[]),
        },
    }
}

/// Returns the package `name`, named by `statements` statements, which is not of the standard library.
pub(super) fn package(name: &str, statements: u64) -> formats::Package {
    formats::Package {
        name: name.to_owned(),
        statements,
        standard_library: false,
    }
}

/// Returns the roots `src`, stated by `pyproject.toml`, and `lib`, inferred, with `plugins`, stated by `pyproject.toml`, dropped, and `lib/pyproject.toml` passed over for its invalid file, `no TOML`.
pub(super) fn two_roots() -> formats::Roots {
    formats::Roots {
        used: formats::Bounded::of(vec![
            formats::UsedRoot {
                folder: "src".to_owned(),
                source: formats::RootSource::Stated {
                    file: "pyproject.toml".to_owned(),
                },
            },
            formats::UsedRoot {
                folder: "lib".to_owned(),
                source: formats::RootSource::Inferred,
            },
        ]),
        dropped: formats::Bounded::of(vec![formats::DroppedRoot {
            folder: "plugins".to_owned(),
            file: "pyproject.toml".to_owned(),
            judged: None,
        }]),
        passed_over: formats::Bounded::of(vec![formats::PassedOver {
            file: "lib/pyproject.toml".to_owned(),
            why: formats::Why::Invalid {
                detail: "no TOML".to_owned(),
            },
        }]),
    }
}

/// Returns `profile` with its top's project passed over for a form that is not read, one statement into the one package `requests`, and one statement writing one missing import.
pub(super) fn singular(mut profile: formats::Profile) -> formats::Profile {
    profile.roots.passed_over = formats::Bounded::of(vec![formats::PassedOver {
        file: "pyproject.toml".to_owned(),
        why: formats::Why::Form,
    }]);
    profile.imports = formats::Imports {
        external: formats::External {
            statements: 1,
            packages: formats::Bounded::of(vec![package("requests", 1)]),
        },
        missing: formats::Missing {
            statements: 1,
            names: 1,
        },
    };
    profile
}
