// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build: which entries of a tree are the codebase's files and which are left out, what their facts say was not read, its projects, and the roots that the codebase is linked under.

use std::num::NonZeroU32;

use facts::{
    Cap, ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place, Unparsed,
};
use ports::{MemoryParser, MemoryTree, Parser, Revision, TreePath};

use super::{linked, profiled, read, rooted};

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
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// The codebase's files are the tree's files whose name ends in `.py` and whose path is text, and a link, a nested tree and such a file whose path is no text are left out, each by its written path.
///
/// Scenario: a tree holds the files `pkg/core.py`, `app.py`, `README.md`, `bin/mypy`, whose name ends in `py` with no dot, `odd\xff.py` and `odd\xfe.txt`, the last two named by a byte that is no UTF-8; the links `venv`, `alias.py` and `back\slash`, whose name holds a backslash; and the nested tree `vendor/lib`. It is read with a parser that reads every file as saying nothing.
///
/// Expected behavior:
/// - the codebase's files are `app.py` and `pkg/core.py`, in that order, each with the facts that the parser gives for its bytes;
/// - the links left out are `alias.py`, `back\\slash` and `venv`, the backslash written as two;
/// - the nested tree left out is `vendor/lib`;
/// - the file left out for its path is `odd\xff.py`, its byte written as `\xff`, and `odd\xfe.txt` and `bin/mypy` are neither read nor left out.
#[test]
fn the_codebase_s_files_are_the_tree_s_files_ending_in_py_whose_path_is_text() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pkg/core.py"), "import app\n")
        .and_then(|tree| tree.with_file(at(b"app.py"), "x = 1\n"))
        .and_then(|tree| tree.with_file(at(b"README.md"), "# app\n"))
        .and_then(|tree| tree.with_file(at(b"bin/mypy"), "import sys\n"))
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

/// A file is not admitted when its bytes are not UTF-8, it declares another encoding or the grammar refuses it, and capped when a statement of it was left out at a cap.
///
/// Scenario: a tree holds `ok.py`, which the parser reads whole; `broken.py`, which it reads as refused at line 1; `latin.py`, whose bytes are no UTF-8; `old.py`, which it reads as declaring the encoding `latin-1`; and `deep.py`, which it reads with a statement left out at a cap of depth, and `both.py`, as refused and with a statement left out at a cap.
///
/// Expected behavior:
/// - the files not admitted are `both.py`, `broken.py`, `latin.py` and `old.py`, in that order;
/// - the files capped are `both.py` and `deep.py`, in that order.
#[test]
fn a_file_is_not_admitted_when_the_grammar_refuses_it_and_capped_when_a_statement_is_left_out() {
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
    let mut encoded = blank();
    encoded.header.parse = ParseStatus::Encoded {
        encoding: "latin-1".to_owned(),
    };
    let parser = MemoryParser::new(blank())
        .with(b"# coding: latin-1\n", encoded)
        .with(b"def (\n", broken)
        .with(b"if a:\n  pass\n", deep)
        .with(b"def (:\n", both);
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"ok.py"), "x = 1\n")
        .and_then(|tree| tree.with_file(at(b"broken.py"), "def (\n"))
        .and_then(|tree| tree.with_file(at(b"latin.py"), b"x = '\xe9'\n".to_vec()))
        .and_then(|tree| tree.with_file(at(b"deep.py"), "if a:\n  pass\n"))
        .and_then(|tree| tree.with_file(at(b"both.py"), "def (:\n"))
        .and_then(|tree| tree.with_file(at(b"old.py"), "# coding: latin-1\n"))
        .unwrap();

    let read = read(&tree, &parser).unwrap();

    assert_eq!(
        read.not_admitted(),
        ["both.py", "broken.py", "latin.py", "old.py"]
    );
    assert_eq!(read.capped(), ["both.py", "deep.py"]);
}

/// Returns the facts of a file that imports `module` at its top level.
fn importing(module: &str) -> Facts {
    let place = Place {
        line: NonZeroU32::MIN,
        column: NonZeroU32::MIN,
    };
    let mut facts = blank();
    facts.imports = vec![Import {
        imported: Imported::Module {
            module: module.to_owned(),
            alias: None,
        },
        place,
        within: None,
        lazy: false,
        used_while_loading: None,
    }];
    facts
}

/// Returns the codebase read from a tree of `files`, each with its text, each of whose facts import the modules that a line `import <module>` of its text names.
fn reading(files: &[(&[u8], &str)]) -> super::read::AsRead {
    let mut tree = MemoryTree::new(Revision::Working);
    let mut parser = MemoryParser::new(blank());
    for (path, text) in files {
        tree = tree.with_file(at(path), *text).unwrap();
        let mut facts = blank();
        for line in text.lines() {
            if let Some(module) = line.strip_prefix("import ") {
                facts.imports.extend(importing(module).imports);
            }
        }
        parser = parser.with(text.as_bytes(), facts);
    }
    read(&tree, &parser).unwrap()
}

/// Returns the cycles of `read` linked under the roots that `given` gives, or the reason it has none.
fn cycles(read: &super::read::AsRead, given: &[&str]) -> Result<Vec<Vec<String>>, graph::Unfound> {
    let given: Vec<String> = given.iter().map(|root| (*root).to_owned()).collect();
    let roots = rooted(read, &given)?;
    let snapshot = linked(read, &roots).unwrap().freeze().unwrap();
    let profile = profiled(&snapshot, read, Revision::Working);
    Ok(profile
        .cycles()
        .iter()
        .map(|cycle| cycle.files().to_vec())
        .collect())
}

/// Returns the statements of roots that the profile of `read`, linked under the roots inferred from its projects, says were not read.
fn stated(read: &super::read::AsRead) -> Vec<String> {
    let roots = rooted(read, &[]).unwrap();
    let snapshot = linked(read, &roots).unwrap().freeze().unwrap();
    profiled(&snapshot, read, Revision::Working)
        .unread()
        .stated_roots()
        .to_vec()
}

/// The codebase is linked under the roots given, or under those inferred from its projects, and a given root under which no file stands is named.
///
/// Scenario: a tree holds `pkg/a.py`, which imports `pkg.b`, and `pkg/b.py`, which imports `pkg.a`. It is linked with no root given, then with the root `pkg`, then with the roots `pkg` and `lib`, the root `.`, and the root `pk`.
///
/// Expected behavior:
/// - with no root given, its root is the top, and its one cycle holds `pkg/a.py` and `pkg/b.py`;
/// - under `pkg`, where `pkg.a` and `pkg.b` name an external package, it holds no cycle;
/// - under `pkg` and `lib`, the root `lib`, which holds no file, is named as given;
/// - under `.`, its one cycle is the same;
/// - under `pk`, the start of a folder's name and no folder, `pk` is named as given.
#[test]
fn the_codebase_is_linked_under_the_roots_given_or_inferred() {
    let read = reading(&[
        (b"pkg/a.py", "import pkg.b\n"),
        (b"pkg/b.py", "import pkg.a\n"),
    ]);
    let both = vec![vec!["pkg/a.py".to_owned(), "pkg/b.py".to_owned()]];
    let given = |root: &str| graph::Unfound::Given {
        root: root.to_owned(),
    };

    assert_eq!(cycles(&read, &[]), Ok(both.clone()));
    assert_eq!(cycles(&read, &["pkg"]), Ok(Vec::new()));
    assert_eq!(cycles(&read, &["pkg", "lib"]), Err(given("lib")));
    assert_eq!(cycles(&read, &["."]), Ok(both));
    assert_eq!(cycles(&read, &["pk"]), Err(given("pk")));
}

/// A folder that holds a `pyproject.toml` is a project, its root is its `src` where a file of it stands there, and what its file states of its roots is not read.
///
/// Scenario: a tree holds `pyproject.toml` at its top, `lib/pyproject.toml`, `odd\xff/pyproject.toml` under a folder named by a byte that is no UTF-8, and `lib/src/kit/a.py` and `lib/src/kit/b.py`, which import `kit.b` and `kit.a`; it is linked with no root given. Then the same tree with no `pyproject.toml` is linked so.
///
/// Expected behavior:
/// - the projects' folders are `lib` and `.`, the top, in the order of their files' paths, and the folder whose path is no text is none;
/// - with the project, its root is `lib/src`, and the one cycle holds `lib/src/kit/a.py` and `lib/src/kit/b.py`;
/// - with the project, the profile's statements of roots not read are `lib/pyproject.toml` and `pyproject.toml`, in that order;
/// - with no project, the top's root is the top, `kit` names an external package, and there is no cycle;
/// - with no project, the profile holds no statement of roots not read.
#[test]
fn a_folder_that_holds_a_pyproject_toml_is_a_project_whose_root_is_its_src() {
    let kit: [(&[u8], &str); 2] = [
        (b"lib/src/kit/a.py", "import kit.b\n"),
        (b"lib/src/kit/b.py", "import kit.a\n"),
    ];
    let project = reading(&[
        kit[0],
        kit[1],
        (b"lib/pyproject.toml", "[project]\n"),
        (b"odd\xff/pyproject.toml", "[project]\n"),
        (b"pyproject.toml", "[tool]\n"),
    ]);
    let none = reading(&kit);

    assert_eq!(project.projects, ["lib", "."]);
    assert_eq!(
        cycles(&project, &[]),
        Ok(vec![vec![
            "lib/src/kit/a.py".to_owned(),
            "lib/src/kit/b.py".to_owned()
        ]])
    );
    assert_eq!(
        stated(&project),
        ["lib/pyproject.toml".to_owned(), "pyproject.toml".to_owned()]
    );
    assert_eq!(cycles(&none, &[]), Ok(Vec::new()));
    assert_eq!(stated(&none), Vec::<String>::new());
}

/// The codebase is linked under the roots given in their order, which decides the file that a name gives.
///
/// Scenario: a tree holds `a/m.py`, which imports `n`, `a/n.py`, which imports `m`, and `b/m.py`, which imports nothing. It is linked under the roots `a` and `b`, given in that order, and then under `b` and `a`.
///
/// Expected behavior:
/// - under `a` and `b`, `m` gives `a/m.py`, and the one cycle holds `a/m.py` and `a/n.py`;
/// - under `b` and `a`, `m` gives `b/m.py`, and there is no cycle.
#[test]
fn the_codebase_is_linked_under_the_roots_given_in_their_order() {
    let read = reading(&[
        (b"a/m.py", "import n\n"),
        (b"a/n.py", "import m\n"),
        (b"b/m.py", "x = 1\n"),
    ]);

    assert_eq!(
        cycles(&read, &["a", "b"]),
        Ok(vec![vec!["a/m.py".to_owned(), "a/n.py".to_owned()]])
    );
    assert_eq!(cycles(&read, &["b", "a"]), Ok(Vec::new()));
}
