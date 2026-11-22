// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what one file says: the content id, the name that an import
//! binds, and the bodies and guards that it stands in. An expected digest
//! is a vector of FIPS 180-2's examples for SHA-256, and an expected name
//! is the one that Python's grammar gives the form.

use std::num::NonZeroU32;

use super::{Body, Clause, ContentId, Guard, Import, Imported, Origin, Place, Within};

/// Returns an import of `imported`, at the top of its module, in `within`.
fn import(imported: Imported, within: Vec<Within>) -> Import {
    Import {
        imported,
        place: Place { line: 1, column: 1 },
        within,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns a text of `text`.
fn owned(text: &str) -> String {
    text.to_owned()
}

/// Facts are pure: the content id is the SHA-256 of the bytes, and of nothing else.
///
/// Scenario: the content ids of the three messages of FIPS 180-2's examples are taken: no bytes, `abc`, and the message of 56 bytes from `abcdbcde` to `nopq`; then of `abd`, one byte from `abc`; then of `abc` a second time.
///
/// Expected behavior:
/// - each of the three is written as the digest that the standard gives, in 64 digits in small letters;
/// - the id's bytes are those digits read two at a time, so the first of `abc` is `0xba` and the last `0xad`;
/// - `abd` has another id, and `abc` read twice has one id.
#[test]
fn facts_are_pure_the_content_id_is_the_sha_256_of_the_bytes_alone() {
    let messages: [&[u8]; 3] = [
        b"",
        b"abc",
        b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
    ];

    let ids = messages.map(ContentId::of);

    assert_eq!(
        ids.map(|id| id.to_string()),
        [
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ]
    );
    assert_eq!(
        (ids[1].bytes().first(), ids[1].bytes().last()),
        (Some(&0xba), Some(&0xad))
    );
    assert_ne!(ContentId::of(b"abd"), ids[1]);
    assert_eq!(ContentId::of(b"abc"), ids[1]);
}

/// An import binds its alias, else its module's first part, else its name, and a star import binds none.
///
/// Scenario: the bound name is asked of `import a.b.c`, `import a.b.c as d`, `import a`, `from a import b`, `from .a import b as c`, `from . import b`, and `from a import *`.
///
/// Expected behavior:
/// - `import a.b.c` binds `a`, and `import a` binds `a`;
/// - `import a.b.c as d` binds `d`;
/// - `from a import b` binds `b`, `from .a import b as c` binds `c`, and `from . import b` binds `b`;
/// - `from a import *` binds none.
#[test]
fn an_import_binds_its_alias_else_its_module_s_first_part_else_its_name() {
    let absolute = || Origin::Absolute { module: owned("a") };
    let relative = |module: Option<&str>| Origin::Relative {
        level: NonZeroU32::MIN,
        module: module.map(owned),
    };
    let imports = [
        Imported::Module {
            module: owned("a.b.c"),
            alias: None,
        },
        Imported::Module {
            module: owned("a.b.c"),
            alias: Some(owned("d")),
        },
        Imported::Module {
            module: owned("a"),
            alias: None,
        },
        Imported::Name {
            origin: absolute(),
            name: owned("b"),
            alias: None,
        },
        Imported::Name {
            origin: relative(Some("a")),
            name: owned("b"),
            alias: Some(owned("c")),
        },
        Imported::Name {
            origin: relative(None),
            name: owned("b"),
            alias: None,
        },
        Imported::Star { origin: absolute() },
    ]
    .map(|imported| import(imported, Vec::new()));

    let bound = imports.each_ref().map(Import::binds);

    assert_eq!(
        bound,
        [
            Some("a"),
            Some("d"),
            Some("a"),
            Some("b"),
            Some("c"),
            Some("b"),
            None
        ]
    );
}

/// An import's bodies and guards are each in the order that they stand, from the outside in.
///
/// Scenario: an import stands in a `try` clause, then a class body, then an `if`, then a method's body, then a `with`, then a function's body, then the `except` of a `try`.
///
/// Expected behavior:
/// - its bodies are the class, the method and the function, in that order;
/// - its guards are the `try` clause, the `if`, the `with` and the `except`, in that order.
#[test]
fn an_import_s_bodies_and_guards_are_each_in_the_order_that_they_stand() {
    let class = Body::Class {
        name: owned("Plugin"),
    };
    let method = Body::Method {
        name: owned("load"),
    };
    let function = Body::Function {
        name: owned("inner"),
    };
    let import = import(
        Imported::Module {
            module: owned("json"),
            alias: None,
        },
        vec![
            Within::Guard(Guard::Try(Clause::Try)),
            Within::Body(class.clone()),
            Within::Guard(Guard::If),
            Within::Body(method.clone()),
            Within::Guard(Guard::With),
            Within::Body(function.clone()),
            Within::Guard(Guard::Try(Clause::Except)),
        ],
    );

    let bodies: Vec<&Body> = import.bodies().collect();
    let guards: Vec<Guard> = import.guards().collect();

    assert_eq!(bodies, [&class, &method, &function]);
    assert_eq!(
        guards,
        [
            Guard::Try(Clause::Try),
            Guard::If,
            Guard::With,
            Guard::Try(Clause::Except)
        ]
    );
}
