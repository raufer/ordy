// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build's reading of a tree: which entries are the codebase's files and which are left out, and what the facts of its files say was not read.

use std::num::NonZeroU32;

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus, Unparsed};
use ports::{MemoryParser, MemoryTree, Parser, Revision, TreePath};

use super::read;

/// Returns the path that `bytes` spell, which a test gives as a place inside a tree.
fn at(bytes: &[u8]) -> TreePath {
    TreePath::new(bytes).unwrap()
}

/// Returns the facts of a file that says nothing and that the grammar admits whole.
fn blank() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// The codebase's files are the tree's files whose name ends in `.py` and whose path is text, and a link, a nested tree and such a file whose path is no text are left out, each by its written path.
///
/// Scenario: a tree holds the files `pkg/core.py`, `app.py`, `README.md`, `odd\xff.py` and `odd\xfe.txt`, the last two named by a byte that is no UTF-8; the links `venv`, `alias.py` and `back\slash`, whose name holds a backslash; and the nested tree `vendor/lib`. It is read with a parser that reads every file as saying nothing.
///
/// Expected behavior:
/// - the codebase's files are `app.py` and `pkg/core.py`, in that order, each with the facts that the parser gives for its bytes;
/// - the links left out are `alias.py`, `back\\slash` and `venv`, the backslash written as two;
/// - the nested tree left out is `vendor/lib`;
/// - the file left out for its path is `odd\xff.py`, its byte written as `\xff`, and `odd\xfe.txt` is neither read nor left out.
#[test]
fn the_codebase_s_files_are_the_tree_s_files_ending_in_py_whose_path_is_text() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pkg/core.py"), "import app\n")
        .and_then(|tree| tree.with_file(at(b"app.py"), "x = 1\n"))
        .and_then(|tree| tree.with_file(at(b"README.md"), "# app\n"))
        .and_then(|tree| tree.with_file(at(b"odd\xff.py"), "y = 2\n"))
        .and_then(|tree| tree.with_file(at(b"odd\xfe.txt"), "z\n"))
        .and_then(|tree| tree.with_link(at(b"venv"), "/opt/env"))
        .and_then(|tree| tree.with_link(at(b"alias.py"), "app.py"))
        .and_then(|tree| tree.with_link(at(b"back\\slash"), "app.py"))
        .and_then(|tree| tree.with_nested(at(b"vendor/lib")))
        .unwrap();
    let parser = MemoryParser::new(blank());

    let read = read(&tree, &parser).unwrap();

    let expected = vec![
        ("app.py".to_owned(), parser.facts(b"x = 1\n")),
        ("pkg/core.py".to_owned(), parser.facts(b"import app\n")),
    ];
    assert_eq!(read.files, expected);
    assert_eq!(read.left_out.links(), ["alias.py", "back\\\\slash", "venv"]);
    assert_eq!(read.left_out.nested(), ["vendor/lib"]);
    assert_eq!(read.left_out.not_text(), ["odd\\xff.py"]);
}

/// A file is not admitted when its bytes are not UTF-8 or the grammar refuses it, and capped when its reading stopped at a cap.
///
/// Scenario: a tree holds `ok.py`, which the parser reads whole; `broken.py`, which it reads as refused at line 1; `latin.py`, whose bytes are no UTF-8; and `deep.py`, which it reads as stopped at a cap of depth, and `both.py`, as refused and stopped at a cap.
///
/// Expected behavior:
/// - the files not admitted are `both.py`, `broken.py` and `latin.py`, in that order;
/// - the files capped are `both.py` and `deep.py`, in that order.
#[test]
fn a_file_is_not_admitted_when_the_grammar_refuses_it_and_capped_when_its_reading_stopped() {
    let line = NonZeroU32::MIN;
    let refused = ParseStatus::Invalid(vec![Unparsed {
        line,
        message: "expected an expression".to_owned(),
    }]);
    let cap = Cap::Depth { bound: 64, line };
    let mut broken = blank();
    broken.header.parse = refused.clone();
    let mut deep = blank();
    deep.header.caps = vec![cap];
    let mut both = blank();
    both.header.parse = refused;
    both.header.caps = vec![cap];
    let parser = MemoryParser::new(blank())
        .with(b"def (\n", broken)
        .with(b"if a:\n  pass\n", deep)
        .with(b"def (:\n", both);
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"ok.py"), "x = 1\n")
        .and_then(|tree| tree.with_file(at(b"broken.py"), "def (\n"))
        .and_then(|tree| tree.with_file(at(b"latin.py"), b"x = '\xe9'\n".to_vec()))
        .and_then(|tree| tree.with_file(at(b"deep.py"), "if a:\n  pass\n"))
        .and_then(|tree| tree.with_file(at(b"both.py"), "def (:\n"))
        .unwrap();

    let read = read(&tree, &parser).unwrap();

    assert_eq!(read.not_admitted(), ["both.py", "broken.py", "latin.py"]);
    assert_eq!(read.capped(), ["both.py", "deep.py"]);
}
