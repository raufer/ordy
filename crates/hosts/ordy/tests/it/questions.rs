// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's questions over a working tree: `ordy why`, `ordy reach` and `ordy dependents` of a repository that `git` made, asked from its top and from a folder below it, read by the engine that the program composes, and following the edges by a string and by a declaration.

use std::path::Path;

use formats::Outcome;

use crate::profile::{fresh, placed, ran};

/// The files of the shop, each with its text: a project's `pyproject.toml`; a package `shop` whose `cart.py` imports the package `httpx`, which the codebase does not hold; `app.py`, which imports `shop.cart`; and a test, which imports `app`.
const SHOP: [(&str, &str); 5] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("shop/__init__.py", ""),
    ("shop/cart.py", "import httpx\n"),
    ("app.py", "import shop.cart\n"),
    ("tests/test_app.py", "import app\n"),
];

/// Returns what the program answers to `words` in `folder`, as the user whose home is `home`: the output of its one line, or what it printed where it printed none; and its exit status.
///
/// # Errors
///
/// Where the program cannot be started.
fn asked(
    words: &[&str],
    folder: &Path,
    home: &Path,
) -> std::io::Result<(Result<formats::Output, String>, Option<i32>)> {
    let printed = ran(env!("CARGO_BIN_EXE_ordy"), words, folder, &[("HOME", home)])?;
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line);
    Ok((output, printed.status.code()))
}

/// Returns the reason of the refusal that `output` carries, or nothing for a result.
fn reason(output: &formats::Output) -> Option<String> {
    match output.outcome() {
        Outcome::Result { .. } => None,
        Outcome::Refusal { refusal, .. } => Some(refusal.reason().to_owned()),
    }
}

/// Returns the result that `output` carries under `key`, written out, or nothing for a refusal.
fn field(output: &formats::Output, key: &str) -> Option<String> {
    match output.outcome() {
        Outcome::Result { result, .. } => result.get(key).map(ToString::to_string),
        Outcome::Refusal { .. } => None,
    }
}

/// Returns the members of the list `list` of the result that `output` carries, each as its `key` and its certainty, one space apart, in the list's order.
fn listed(output: &formats::Output, list: &str, key: &str) -> Vec<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return Vec::new();
    };
    result
        .get(list)
        .and_then(|listed| listed.get("members"))
        .and_then(|members| members.as_array().cloned())
        .into_iter()
        .flatten()
        .map(|member| {
            let text = |key: &str| {
                let text = member
                    .get(key)
                    .and_then(|text| text.as_str().map(str::to_owned));
                text.unwrap_or_default()
            };
            format!("{} {}", text(key), text("certainty"))
        })
        .collect()
}

/// The program answers each question of the working tree of a repository, from its top and from a folder below it, where relative paths are read from that folder.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds the shop's five files, none of them recorded. The program is run as the user whose home the test made: at the top, asked `why app.py --to ext:httpx` and `why app.py --to nope.py`; then in the folder `shop`, asked `reach cart.py`, `reach ../app.py --when at-import` and `dependents //shop/cart.py --only kind:source`.
///
/// Expected behavior:
/// - the repository is made;
/// - the chain from `app.py` to `httpx` is certain, at import, by two hops: `app.py` line 1 to `shop/cart.py`, and `shop/cart.py` line 1 to `ext:httpx`, each by an import statement, and exits `0`;
/// - `nope.py` names no file, and is refused `names_nothing`, exiting `6`;
/// - from `shop`, `cart.py` is read as `//shop/cart.py`, whose reach holds `shop/cart.py` and the package `httpx`, each certain, and exits `0`;
/// - from `shop`, `../app.py` climbs to `//app.py`, whose reach at import holds `app.py`, `shop/cart.py` and `httpx`, each certain;
/// - the source files that can load `shop/cart.py` are `app.py` and `shop/cart.py`, each certain: the test is dropped by `--only kind:source`.
#[test]
fn the_program_answers_each_question_from_the_top_and_from_a_folder_below_it() {
    let (top, home) = fresh("questions-shop").unwrap();
    for (path, text) in SHOP {
        placed(&top, path, text).unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let below = top.join("shop");

    let (chain, chained) = asked(&["why", "app.py", "--to", "ext:httpx"], &top, &home).unwrap();
    let (nothing, refused) = asked(&["why", "app.py", "--to", "nope.py"], &top, &home).unwrap();
    let (cart, carted) = asked(&["reach", "cart.py"], &below, &home).unwrap();
    let (app, _) = asked(
        &["reach", "../app.py", "--when", "at-import"],
        &below,
        &home,
    )
    .unwrap();
    let (sources, _) = asked(
        &["dependents", "//shop/cart.py", "--only", "kind:source"],
        &below,
        &home,
    )
    .unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let (chain, nothing) = (chain.unwrap(), nothing.unwrap());
    let (cart, app, sources) = (cart.unwrap(), app.unwrap(), sources.unwrap());
    assert_eq!(chained, Some(0));
    assert_eq!(
        field(&chain, "chain").as_deref(),
        Some(
            r#"{"certainty":"certain","weakest":"at import","start":"app.py","end":"ext:httpx","hops":[{"file":"app.py","line":1,"imports":"shop/cart.py","edge":"certain","when":"at import","mechanism":"import statement"},{"file":"shop/cart.py","line":1,"imports":"ext:httpx","edge":"certain","when":"at import","mechanism":"import statement"}]}"#
        )
    );
    assert_eq!(
        (reason(&nothing).as_deref(), refused),
        (Some("names_nothing"), Some(6))
    );
    assert_eq!(carted, Some(0));
    assert_eq!(
        field(&cart, "selector").as_deref(),
        Some(r#""reach(//shop/cart.py)""#)
    );
    assert_eq!(listed(&cart, "files", "path"), ["shop/cart.py certain"]);
    assert_eq!(listed(&cart, "packages", "name"), ["httpx certain"]);
    assert_eq!(
        field(&app, "selector").as_deref(),
        Some(r#""reach(//app.py, when=at-import)""#)
    );
    let files = listed(&app, "files", "path");
    assert!(files.contains(&"app.py certain".to_owned()), "{files:?}");
    assert!(
        files.contains(&"shop/cart.py certain".to_owned()),
        "{files:?}"
    );
    assert_eq!(listed(&app, "packages", "name"), ["httpx certain"]);
    assert_eq!(
        listed(&sources, "files", "path"),
        ["app.py certain", "shop/cart.py certain"]
    );
}

/// The files of a shop whose loads a string and a declaration alone give: `app.py` names `shop.plugins.a` in a string that it imports by `importlib`, and `shop/run.py` declares that a call of its loads `shop.cart`.
const LOADED: [(&str, &str); 6] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("shop/__init__.py", ""),
    ("shop/cart.py", ""),
    ("shop/plugins/__init__.py", ""),
    ("shop/plugins/a.py", ""),
    (
        "app.py",
        "import importlib\n\nimportlib.import_module(\"shop.plugins.a\")\n",
    ),
];

/// The questions follow the edges by a string and by a declaration, which the default rules and the compatible reading leave out.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds `LOADED` and `shop/run.py`, which imports `importlib` and calls it on line 4 with a name that it declares, `# ordy: loads(shop.cart)`. The program is asked `why app.py --to shop/plugins/a.py`, `reach app.py` and `dependents shop/cart.py`.
///
/// Expected behavior:
/// - the chain from `app.py` to `shop/plugins/a.py` is possible, at import, by one hop from `app.py` line 3 by `string`;
/// - the reach of `app.py` holds `shop/plugins/a.py`, possible, beside itself;
/// - the dependents of `shop/cart.py` are itself and `shop/run.py`, each certain.
#[test]
fn the_questions_follow_the_edges_by_a_string_and_by_a_declaration() {
    let (top, home) = fresh("questions-strings").unwrap();
    for (path, text) in LOADED {
        placed(&top, path, text).unwrap();
    }
    let run = "import importlib\n\n\nimportlib.import_module(NAME)  # ordy: loads(shop.cart)\n";
    placed(&top, "shop/run.py", run).unwrap();
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let (chain, _) = asked(&["why", "app.py", "--to", "shop/plugins/a.py"], &top, &home).unwrap();
    let (reach, _) = asked(&["reach", "app.py"], &top, &home).unwrap();
    let (dependents, _) = asked(&["dependents", "shop/cart.py"], &top, &home).unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let (chain, reach, dependents) = (chain.unwrap(), reach.unwrap(), dependents.unwrap());
    assert_eq!(
        field(&chain, "chain").as_deref(),
        Some(
            r#"{"certainty":"possible","weakest":"at import","start":"app.py","end":"shop/plugins/a.py","hops":[{"file":"app.py","line":3,"imports":"shop/plugins/a.py","edge":"possible","when":"at import","mechanism":"string"}]}"#
        )
    );
    let files = listed(&reach, "files", "path");
    assert!(
        files.contains(&"shop/plugins/a.py possible".to_owned()),
        "{files:?}"
    );
    assert_eq!(
        listed(&dependents, "files", "path"),
        ["shop/cart.py certain", "shop/run.py certain"]
    );
}
