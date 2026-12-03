// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pin of what the reader gives: a digest of the readings that
//! [`ProjectFiles`] gives over fixed inputs, held beside [`READER`], so that
//! a change to what it gives that does not raise [`READER`] fails, before a
//! cache keyed by the reader's number keeps a wrong reading.
//!
//! The inputs are the files that `model.rs` makes, every file of one key
//! and every file of two statements, each in the trees around it that
//! `model.rs` gives; the cases below, each written in the forms that
//! projects' files are written in, with tables, arrays of tables, dotted
//! keys, comments and literal strings; and bytes that are not UTF-8 and
//! bytes that are no TOML. The digest is the seal, the first 8 bytes of
//! the SHA-256, of each reading as Rust writes it for debugging, each after
//! its length. A census holds that the inputs reach every line of
//! `pinned/census.rs`, each backend, each key read, the trees around a file
//! and each reading, the words of every form not read and every invalid
//! file among them, so that a change to any of them can move the digest.
//!
//! The digest moves in two ways, and the pin is written again in each, as
//! the line that the test's message gives in place of `PINNED` below.
//! Where what the reader gives for some file has changed, [`READER`] is
//! raised first, so that the pin's number moves with it. Where nothing that
//! it gives has changed, and the digest moved because the toolchain, the
//! reader of TOML's own words, the seal or the inputs themselves did, the
//! pin is written again at the same number, in that change, which says why
//! for its reviewer to read.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use facts::seal;
use ordy_project_files::{ProjectFiles, READER};
use ports::{Beside, Projects};

use crate::model::{KEYS, around, backends, document, file, statements, values};

mod census;

use census::{CENSUS, census, of_file};

/// What the reader gives over the inputs below, as a digest, with the
/// number of the reader that gave it. A change to what it gives moves the
/// digest, and the test fails until [`READER`] is raised and this pin is
/// written again at the raised number, as the test's message gives it; a
/// digest moved with nothing that it gives changed, by the toolchain, the
/// reader of TOML's own words, the seal or the inputs, is written again at
/// the same number, with the reason in that change.
const PINNED: (u32, &str) = (1, "14d9ad1c877b55de");

/// The cases: each a project's file written in the forms that projects'
/// files are written in; the last two name a backend that is not read, by
/// a name longer than the reader quotes whole and by one that holds a
/// backtick and a backslash.
const CASES: [&str; 14] = [
    "# A project of setuptools that finds its packages.\n[build-system]\nrequires = [\"setuptools>=61\"]\nbuild-backend = \"setuptools.build_meta\"\n\n[project]\nname = \"demo\"\ndescription = \"Caf\u{e9} \u{2014} a demo\"\ndependencies = [\n    \"httpx>=0.27\",  # the client\n    'rich',\n]\n\n[tool.setuptools.packages.find]\nwhere = [\"src\"]\ninclude = [\"demo*\"]\n",
    "[project]\nname = \"demo\"\n\n[tool.setuptools]\npackages = [\"demo\", \"demo.sub\"]\npy-modules = ['single']\n",
    "[build-system]\nbuild-backend = 'setuptools.build_meta:__legacy__'\n[tool.setuptools.package-dir]\n\"\" = \"lib\"\n",
    "[build-system]\nrequires = [\"hatchling\"]\nbuild-backend = \"hatchling.build\"\n\n[tool.hatch.build.targets.wheel]\npackages = [\"src/demo\"]\n\n[tool.hatch.build.targets.sdist]\ninclude = [\"/src\"]\n",
    "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.version]\npath = \"src/demo/__init__.py\"\n",
    "[build-system]\nrequires = [\"flit_core >=3.2,<4\"]\nbuild-backend = \"flit_core.buildapi\"\n\n[tool.flit.module]\nname = \"lib\"\n",
    "[build-system]\nbuild-backend = \"poetry.core.masonry.api\"\n\n[tool.poetry]\nname = \"demo\"\n\n[[tool.poetry.packages]]\ninclude = \"pkg\"\nfrom = \"lib\"\n\n[[tool.poetry.packages]]\ninclude = \"tools\"\n",
    "[build-system]\nbuild-backend = \"uv_build\"\ntool.uv.build-backend.module-root = \"lib\"\n",
    "[build-system]\nbuild-backend = \"pdm.backend\"\n[tool.pdm.build]\npackage-dir = \"src\"\n",
    "[build-system]\nrequires = [\"maturin>=1.0\"]\nbuild-backend = \"maturin\"\n",
    "[tool.ruff]\nline-length = 100\n[tool.pytest.ini_options]\naddopts = \"-ra\"\n",
    "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build]\ndev-mode-dirs = [\".\", \"src\"]\n",
    "[build-system]\nbuild-backend = \"an.exceedingly.long.build.backend.that.no.reader.knows:build\"\n",
    "[build-system]\nbuild-backend = 'back`tick\\slash'\n",
];

/// One input: the project's folder, its file's bytes, and each tree around
/// it, the paths of its files and what stands beside the project's file.
type Input = (String, Vec<u8>, Vec<(Vec<String>, Vec<Beside>)>);

/// Returns `beside` in the port's words.
fn ported(beside: &[model::written::Beside]) -> Vec<Beside> {
    beside
        .iter()
        .map(|entry| match entry {
            model::written::Beside::File(name) => Beside::File(name.clone()),
            model::written::Beside::Link(name) => Beside::Link(name.clone()),
        })
        .collect()
}

/// Returns every input, in a fixed order: the files of one key and of two
/// statements, the cases, and bytes that are not UTF-8 and that are no
/// TOML, each in the trees around it.
fn inputs() -> Vec<Input> {
    let mut made: Vec<(String, Vec<u8>)> = Vec::new();
    for backend in backends() {
        for keys in KEYS {
            for value in values() {
                let fields = file(backend.as_ref(), &[(keys, &value)]);
                made.push(("p".to_owned(), document(&fields).into_bytes()));
            }
        }
        let statements = statements();
        for (at, (first, one)) in statements.iter().enumerate() {
            for (second, other) in statements.iter().skip(at + 1) {
                let fields = file(backend.as_ref(), &[(first, one), (second, other)]);
                made.push((".".to_owned(), document(&fields).into_bytes()));
            }
        }
    }
    for case in CASES {
        for folder in [".", "p"] {
            made.push((folder.to_owned(), case.as_bytes().to_vec()));
        }
    }
    made.push(("p".to_owned(), b"[project]\nname = \"\xff\"\n".to_vec()));
    made.push(("p".to_owned(), b"[project\n".to_vec()));
    made.into_iter()
        .map(|(folder, bytes)| {
            let trees = around(&folder);
            let trees = trees
                .into_iter()
                .map(|(paths, beside)| (paths, ported(&beside)));
            (folder, bytes, trees.collect())
        })
        .collect()
}

/// Returns the digest of `written`, in hexadecimal: the seal of each text,
/// each after its length.
fn digest(written: &[String]) -> String {
    let lengths: Vec<[u8; 8]> = written
        .iter()
        .map(|text| (text.len() as u64).to_le_bytes())
        .collect();
    let mut parts: Vec<&[u8]> = Vec::new();
    for (length, text) in lengths.iter().zip(written) {
        parts.push(length);
        parts.push(text.as_bytes());
    }
    seal(&parts).iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// What the reader gives over the fixed inputs moves only with the reader's number, as the pin beside `READER` holds them.
///
/// Scenario: the inputs are every file that names one of the eleven backends of `model.rs`, or none, and gives one of its nineteen keys one of its twenty-four values, for a project at `p`; every file of two of its twenty-seven statements, for a project at the top; fourteen cases written in the forms of projects' files, two of them naming a backend that is not read by a name past the length that the reader quotes and by one that holds a backtick and a backslash, at the top and at `p`; bytes that are not UTF-8 and bytes that are no TOML; each in each of the seven trees around its project that `model.rs` gives. Each is read, and each reading is written as Rust writes it for debugging, and sealed, each after its length.
///
/// Expected behavior:
/// - where the digest differs from the pin's and `READER` is the pin's number, the test fails, naming both digests and the number, and gives the two ways on: a raise where what the reader gives changed, or the line to write at the same number where nothing did, with the reason in the change;
/// - otherwise the pin is `READER`'s number and the digest, and the message gives the line to write where they differ;
/// - the inputs reach every line of the census: each backend, each key read, the trees around a file and each reading, the words of every form not read and of every invalid file among them.
#[test]
fn what_the_reader_gives_moves_only_with_its_number() {
    let mut written = Vec::new();
    let mut reached = BTreeSet::new();
    for (folder, bytes, trees) in inputs() {
        reached.extend(of_file(&bytes, &KEYS));
        for (paths, beside) in trees {
            let reading = ProjectFiles.reading(&folder, &bytes, &paths, &beside);
            reached.extend(census(&folder, &beside, &reading));
            written.push(format!("{reading:?}"));
        }
    }
    let lacking: Vec<&str> = CENSUS
        .iter()
        .copied()
        .filter(|line| !reached.contains(*line))
        .collect();
    let digest = digest(&written);
    let number = READER;
    let (pinned_number, pinned) = PINNED;
    let line = format!("const PINNED: (u32, &str) = ({number}, \"{digest}\");");

    assert!(
        digest == pinned || number != pinned_number,
        "What the reader gives over the pinned inputs has changed: its digest is {digest}, the pin's {pinned}, and `READER` is still {number}. Where what it gives for some file changed, raise `READER` in `src/files.rs`, then write the line that this test gives in place of `PINNED` in `tests/it/pinned.rs`. Where it gives the same and the digest moved with the toolchain, the reader of TOML's own words, the seal or the inputs, write `{line}` in place of `PINNED`, and say why in the change, for its reviewer to read."
    );
    assert_eq!(
        (number, digest.as_str()),
        PINNED,
        "`READER` is {number} and the pin was written at {pinned_number}: write `{line}` in place of `PINNED` in `tests/it/pinned.rs`."
    );
    assert!(
        lacking.is_empty(),
        "No input reaches {lacking:?}: add one that does."
    );
}
