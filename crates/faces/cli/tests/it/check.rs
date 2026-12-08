// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check` on the program's tree: the checks that the stand-in answers, its goldens in both forms, and its exit, import-linter's.

use std::path::PathBuf;

use ordy_cli::{Form, Stream, answer};
use run::compat::{Checked as Contract, Nominated, Pair, Report, Verdict};
use run::{Checked, InMemory, Unchecked};

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns a contract `id` of the type `kind`, with the verdict `verdict` and nothing else.
fn contract(id: &str, kind: &str, verdict: Verdict) -> Contract {
    Contract {
        id: id.to_owned(),
        name: format!("The {id} contract"),
        kind: kind.to_owned(),
        verdict,
        pairs: Vec::new(),
        cycles: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    }
}

/// Returns the check of `.importlinter` whose report holds `contracts`, with `twice` given twice.
fn checked(contracts: Vec<Contract>, twice: &[&str]) -> Checked {
    Checked {
        file: ".importlinter".to_owned(),
        report: Report {
            files: 7,
            dependencies: 9,
            contracts,
            twice: twice.iter().map(|id| (*id).to_owned()).collect(),
        },
    }
}

/// Returns a check whose contracts are broken: a `layers` contract by one pair with one chain, having left out an import, and an `acyclic_siblings` contract by one nominated import; and a custom one, not judged.
fn broken() -> Checked {
    let mut layers = contract("layered", "layers", Verdict::Broken);
    layers.ignored = 1;
    layers.pairs.push(Pair {
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        chains: vec![vec![
            "shop.db.rows".to_owned(),
            "shop.core".to_owned(),
            "shop.web.views".to_owned(),
        ]],
    });
    let mut siblings = contract("siblings", "acyclic_siblings", Verdict::Broken);
    siblings.cycles.push(Nominated {
        package: "shop".to_owned(),
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        imports: vec![("shop.db.rows".to_owned(), "shop.web.views".to_owned())],
    });
    let custom =
        Verdict::NotJudged("its type, `shop.Custom`, is no type of import-linter's own".to_owned());
    checked(
        vec![layers, siblings, contract("mine", "shop.Custom", custom)],
        &[],
    )
}

/// Returns `engine`, answering the checks that the leaf's examples and refusing lines ask, and `/work/broken` and `/work/twice`: the current folder's contracts are kept, whether `.importlinter` is named or not; `shop` holds no file of contracts; `app.py`, named, does not read as one; `/work/broken` gives [`broken`]; and `/work/twice` gives one id to two kept contracts.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let kept = || checked(vec![contract("alone", "independence", Verdict::Kept)], &[]);
    let looked = "setup.cfg .importlinter pyproject.toml";
    let twice = || contract("one", "forbidden", Verdict::Kept);
    engine
        .with_check(".", None, Ok(kept()))
        .with_check(".", Some(".importlinter"), Ok(kept()))
        .with_check(
            "shop",
            None,
            Err(Unchecked::NoFile {
                folder: "shop".to_owned(),
                file: looked.to_owned(),
            }),
        )
        .with_check(
            ".",
            Some("app.py"),
            Err(Unchecked::Unread {
                file: "app.py".to_owned(),
                why: "File contains no section headers.".to_owned(),
            }),
        )
        .with_check("/work/broken", None, Ok(broken()))
        .with_check(
            "/work/twice",
            None,
            Ok(checked(vec![twice(), twice()], &["one"])),
        )
}

/// Returns `line` as the words of a command line.
fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/check");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer of the leaf `check` is its golden, in the form of the line and in import-linter's report, and exits as import-linter exits.
///
/// Scenario: on the program's tree, six cases are answered twice, as they are and with `--human`: `check --compat`, whose one contract is kept; `check --compat /work/broken`, two contracts broken and one not judged; `check --compat /work/twice`, one id given to two kept contracts; `check --compat shop`, which holds no file of contracts; `check`, with no reading chosen; and `describe check`; each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/check/json/`, and the rendering the golden under `goldens/check/human/`, to the byte;
/// - the exit is `0` where every contract is kept and no id is given twice, `1` for `/work/broken` and `/work/twice`, though each is a result, `3` for the repository with no file of contracts, and `2` with no reading chosen, in both forms;
/// - the line goes to standard output, and the rendering to standard output for a result and to standard error for the refusal.
#[test]
fn every_answer_of_the_leaf_check_is_its_golden_and_exits_as_import_linter_exits() {
    let tree = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let cases: [(&str, &[&str], u8, bool); 6] = [
        ("kept", &["check", "--compat"], 0, false),
        ("broken", &["check", "--compat", "/work/broken"], 1, false),
        ("twice", &["check", "--compat", "/work/twice"], 1, false),
        ("no-contract-file", &["check", "--compat", "shop"], 3, true),
        ("no-reading", &["check"], 2, true),
        ("described", &["describe", "check"], 0, false),
    ];
    let mut differ = Vec::new();

    for (case, line, exit, refusal) in cases {
        for form in [Form::Json, Form::Human] {
            let mut line = words(line);
            if form == Form::Human {
                line.push("--human".to_owned());
            }
            let answered = answer(&tree, &line, None, AT);
            let stream = if form == Form::Human && refusal {
                Stream::Error
            } else {
                Stream::Output
            };
            assert_eq!(
                (answered.exit(), answered.stream()),
                (exit, stream),
                "{case}"
            );
            let path = golden(case, form);
            if overwrite {
                std::fs::write(&path, answered.text()).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref()
                != Some(answered.text().as_str())
            {
                differ.push(path.display().to_string());
            }
        }
    }

    assert!(
        differ.is_empty(),
        "These goldens differ from what the leaf answers: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
}
