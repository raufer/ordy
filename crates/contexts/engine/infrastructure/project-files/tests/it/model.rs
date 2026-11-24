// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader held equal to the reference model: each file is made as the model's values, written as TOML, and read by both.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use model::written::{Reading, Value, stated};
use ordy_project_files::ProjectFiles;
use ports::Projects;

/// The backends that the files name: none, each of the six, one that is not read, one of the six with a space after it, and a value that is no text.
fn backends() -> Vec<Option<Value>> {
    let named = [
        "setuptools.build_meta",
        "setuptools.build_meta:__legacy__",
        "hatchling.build",
        "flit_core.buildapi",
        "uv_build",
        "poetry.core.masonry.api",
        "pdm.backend",
        "maturin",
        "hatchling.build ",
    ];
    let mut backends: Vec<Option<Value>> = vec![None, Some(Value::Other)];
    backends.extend(named.iter().map(|name| Some(text(name))));
    backends
}

/// The keys that a backend reads or that make a form that is not read, and two tables on the way to them.
const KEYS: [&[&str]; 19] = [
    &["tool", "setuptools", "package-dir"],
    &["tool", "setuptools", "packages"],
    &["tool", "setuptools", "py-modules"],
    &["tool", "hatch", "build", "dev-mode-dirs"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "targets", "wheel", "packages"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "flit", "module", "name"],
    &["tool", "uv", "build-backend", "module-root"],
    &["tool", "poetry", "packages"],
    &["tool", "pdm", "build", "package-dir"],
    &["tool", "hatch", "build", "packages"],
    &["tool", "hatch", "build", "sources"],
    &[
        "tool",
        "hatch",
        "build",
        "targets",
        "wheel",
        "dev-mode-dirs",
    ],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
    &["tool"],
    &["build-system"],
    &["tool", "setuptools", "packages", "find", "where"],
];

/// Returns `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the list of `items` as a value.
fn list(items: Vec<Value>) -> Value {
    Value::List(items)
}

/// Returns the table of `pairs` as a value.
fn table(pairs: Vec<(&str, Value)>) -> Value {
    Value::Table(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// The values that a key is given: texts of each form of folder, lists of texts, of folders with parts `.`, `..` and none, of nothing and of other kinds, tables of folders and of `find`, and a value of another kind.
fn values() -> Vec<Value> {
    let texts = |items: &[&str]| list(items.iter().map(|item| text(item)).collect());
    vec![
        text("lib"),
        text("./src/"),
        text(""),
        text("pkg.sub"),
        text("a..b"),
        text("../x"),
        text("/x"),
        texts(&["lib/pkg", "src"]),
        texts(&["b", "a"]),
        texts(&[]),
        texts(&["../x"]),
        texts(&["."]),
        texts(&[""]),
        texts(&["lib/pkg/..", "data"]),
        texts(&["src", "./src"]),
        list(vec![Value::Other]),
        table(vec![("", text("lib"))]),
        table(vec![("pkg", text("code"))]),
        table(vec![(
            "find",
            table(vec![("where", texts(&["src", "lib"]))]),
        )]),
        table(vec![("find", table(Vec::new()))]),
        table(vec![("find", Value::Other)]),
        list(vec![
            table(vec![("include", text("pkg")), ("from", text("lib"))]),
            table(vec![("include", text("x"))]),
        ]),
        list(vec![table(vec![("from", Value::Other)])]),
        Value::Other,
    ]
}

/// The paths that the tree holds beside a project's file: none; a `setup.py`; a `setup.cfg`; modules named `lib` and `pkg.sub` under `src` and in the project's folder; a package `pkg` and a module `pkg` under `lib`, beside a folder `data` that holds no module; and packages under `src` and `lib`, beside a module under `-x`.
fn beside(folder: &str) -> Vec<Vec<String>> {
    let at = |path: &str| {
        if folder == "." {
            path.to_owned()
        } else {
            format!("{folder}/{path}")
        }
    };
    vec![
        Vec::new(),
        vec![at("setup.py")],
        vec![at("setup.cfg")],
        vec![at("src/lib/__init__.py"), at("pkg/sub.py")],
        vec![at("lib.py"), at("src/lib/__init__.py")],
        vec![
            at("lib/pkg/__init__.py"),
            at("lib/pkg.py"),
            at("data/x.json"),
        ],
        vec![
            at("src/lib/__init__.py"),
            at("lib/pkg/__init__.py"),
            at("-x/y.py"),
        ],
    ]
}

/// Returns `value` written as TOML, inline.
fn written(value: &Value) -> String {
    match value {
        Value::Text(text) => quoted(text),
        Value::List(items) => format!(
            "[{}]",
            items.iter().map(written).collect::<Vec<_>>().join(", ")
        ),
        Value::Table(fields) => format!(
            "{{{}}}",
            fields
                .iter()
                .map(|(key, value)| format!("{} = {}", quoted(key), written(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Other => "1".to_owned(),
    }
}

/// Returns `text` as a basic string of TOML.
fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            letter if letter.is_control() => {
                let _ = write!(quoted, "\\u{:04x}", u32::from(letter));
            }
            letter => quoted.push(letter),
        }
    }
    quoted.push('"');
    quoted
}

/// Returns the file of `fields`, each written as a key of the top table and its inline value.
fn document(fields: &BTreeMap<String, Value>) -> String {
    fields
        .iter()
        .fold(String::new(), |mut document, (key, value)| {
            let _ = writeln!(document, "{} = {}", quoted(key), written(value));
            document
        })
}

/// Puts `value` at `keys` of `fields`, making the tables on the way.
fn put(fields: &mut BTreeMap<String, Value>, keys: &[&str], value: Value) {
    let Some((first, rest)) = keys.split_first() else {
        return;
    };
    if rest.is_empty() {
        fields.insert((*first).to_owned(), value);
        return;
    }
    let inner = fields
        .entry((*first).to_owned())
        .or_insert_with(|| Value::Table(BTreeMap::new()));
    if let Value::Table(inner) = inner {
        put(inner, rest, value);
    }
}

/// Returns the file that names `backend`, or none, with each of `keyed` given its value.
fn file(backend: Option<&Value>, keyed: &[(&[&str], &Value)]) -> BTreeMap<String, Value> {
    let mut fields = BTreeMap::new();
    put(&mut fields, &["project", "name"], text("demo-pkg"));
    if let Some(backend) = backend {
        put(
            &mut fields,
            &["build-system", "build-backend"],
            backend.clone(),
        );
    }
    for (keys, value) in keyed {
        put(&mut fields, keys, (*value).clone());
    }
    fields
}

/// Returns the reading of the adapter in the model's words.
fn modelled(reading: ports::Reading) -> Reading {
    match reading {
        ports::Reading::Roots(folders) => Reading::Roots(folders),
        ports::Reading::Nothing => Reading::Nothing,
        ports::Reading::NotRead => Reading::NotRead,
        ports::Reading::Unread(_) => Reading::Unread,
    }
}

/// Returns each file, with its folder and paths, on which the adapter's reading differs from the model's, written as TOML.
fn differing(files: &[(String, BTreeMap<String, Value>, Vec<String>)]) -> Vec<String> {
    files
        .iter()
        .filter_map(|(folder, fields, paths)| {
            let toml = document(fields);
            let theirs = stated(folder, Some(&Value::Table(fields.clone())), paths);
            let ours = modelled(ProjectFiles.reading(folder, toml.as_bytes(), paths));
            (ours != theirs)
                .then(|| format!("{folder} {paths:?}\n{toml}{ours:?} against {theirs:?}"))
        })
        .collect()
}

/// The reader gives the model's reading of every file that one key of each backend makes.
///
/// Scenario: for projects at the top and at `p`, every file that names one of the ten backends, or none, and gives one of the nineteen keys one of the twenty-four values, is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 70,224 files are read;
/// - the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key() {
    let mut files = Vec::new();
    for folder in [".", "p"] {
        for backend in backends() {
            for keys in KEYS {
                for value in values() {
                    for paths in beside(folder) {
                        let fields = file(backend.as_ref(), &[(keys, &value)]);
                        files.push((folder.to_owned(), fields, paths));
                    }
                }
            }
        }
    }

    assert_eq!(files.len(), 70_224);
    assert_eq!(differing(&files), Vec::<String>::new());
}

/// The reader gives the model's reading of every file that two keys make, and of a file that is no TOML.
///
/// Scenario: for a project at `p`, every file that names one of the ten backends, or none, and gives two of the nineteen keys each one of three values, a folder `lib`, a list of two folders and a value of another kind, is written as TOML and read by the reader and by the model, with no path beside it; then the bytes `[project` are read by the reader, and no file by the model.
///
/// Expected behavior:
/// - 16,929 files are read, and the reader's reading of each is the model's;
/// - the bytes that are no TOML cannot be read, by the reader as by the model, the reader saying that the file is no TOML.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_two_keys() {
    let few = [text("lib"), list(vec![text("b"), text("a")]), Value::Other];
    let mut files = Vec::new();
    for backend in backends() {
        for (at, first) in KEYS.iter().enumerate() {
            for second in KEYS.iter().skip(at + 1) {
                for one in &few {
                    for other in &few[..3] {
                        let fields = file(backend.as_ref(), &[(first, one), (second, other)]);
                        files.push(("p".to_owned(), fields, Vec::new()));
                    }
                }
            }
        }
    }

    let broken = ProjectFiles.reading("p", b"[project", &[]);

    assert_eq!(files.len(), 16_929);
    assert_eq!(differing(&files), Vec::<String>::new());
    assert_eq!(stated("p", None, &[]), Reading::Unread);
    assert!(
        matches!(&broken, ports::Reading::Unread(why) if why.starts_with("the file is no TOML: ")),
        "{broken:?}"
    );
}

/// A key's path from a file's top, and the value that it is given.
type Statement = (&'static [&'static str], Value);

/// Returns the statements that two keys make together in the readings of setuptools and hatchling: each key that one reads beside another, of a form that states a folder, that is not read or that cannot be read.
fn statements() -> Vec<Statement> {
    let texts = |items: &[&str]| list(items.iter().map(|item| text(item)).collect());
    let package_dir: &'static [&'static str] = &["tool", "setuptools", "package-dir"];
    let packages: &'static [&'static str] = &["tool", "setuptools", "packages"];
    let modules: &'static [&'static str] = &["tool", "setuptools", "py-modules"];
    let wheel: &'static [&'static str] =
        &["tool", "hatch", "build", "targets", "wheel", "packages"];
    let dev_dirs: &'static [&'static str] = &["tool", "hatch", "build", "dev-mode-dirs"];
    vec![
        (package_dir, table(vec![("", text("lib"))])),
        (package_dir, table(vec![("pkg", text("code"))])),
        (package_dir, table(vec![("", text("../x"))])),
        (packages, texts(&["pkg"])),
        (packages, texts(&[])),
        (
            packages,
            table(vec![(
                "find",
                table(vec![("where", texts(&["src", "lib"]))]),
            )]),
        ),
        (packages, table(vec![("find", table(Vec::new()))])),
        (packages, table(Vec::new())),
        (packages, text("x")),
        (
            &["tool", "setuptools", "packages", "find", "where"],
            texts(&["../x"]),
        ),
        (modules, texts(&[])),
        (modules, texts(&["lib"])),
        (dev_dirs, texts(&["-x", "."])),
        (dev_dirs, texts(&[])),
        (wheel, texts(&["src", "lib/pkg"])),
        (wheel, texts(&["data"])),
        (wheel, texts(&["."])),
        (
            &["tool", "hatch", "build", "packages"],
            texts(&["lib/pkg.py"]),
        ),
        (
            &["tool", "hatch", "build", "targets", "wheel", "sources"],
            table(Vec::new()),
        ),
        (&["tool", "hatch"], Value::Other),
        (dev_dirs, texts(&["lib"])),
        (wheel, texts(&[""])),
        (wheel, texts(&[".."])),
        (wheel, texts(&["src/.."])),
        (&["tool", "hatch", "build", "packages"], text("x")),
        (&["tool", "hatch", "build", "dev-mode-exact"], Value::Other),
        (
            &[
                "tool",
                "hatch",
                "build",
                "targets",
                "wheel",
                "dev-mode-dirs",
            ],
            texts(&["src"]),
        ),
    ]
}

/// The reader gives the model's reading of every file that two statements make, where one key's reading turns on another's.
///
/// Scenario: for a project at the top, every file that names one of the ten backends, or none, and gives two of the twenty-seven statements of setuptools' and hatchling's keys, the second put after the first, is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 27,027 files are read, and the reader's reading of each is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_two_statements() {
    let statements = statements();
    let mut files = Vec::new();
    for backend in backends() {
        for (at, (first, one)) in statements.iter().enumerate() {
            for (second, other) in statements.iter().skip(at + 1) {
                for paths in beside(".") {
                    let fields = file(backend.as_ref(), &[(first, one), (second, other)]);
                    files.push((".".to_owned(), fields, paths));
                }
            }
        }
    }

    assert_eq!(files.len(), 27_027);
    assert_eq!(differing(&files), Vec::<String>::new());
}
