// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's lines of what a profile holds through its tree's links: the files at paths through links, the names that several files bear, each link left out with why, the mark of a reading cut at the bound, a `pyproject.toml` that founds no project, and the projects counted past those named.

use formats::{Bounded, LeftLink, NotThrough, PassedOver, RootSource, UsedRoot, Why};

use super::made::{profile, project, top, unread};
use super::projects::rendered;

/// What stands through links is rendered with its counts, each link left out with why in the rendering's words, a reading cut at the bound on a line of its own, and a `pyproject.toml` at a path through a link as founding no project.
///
/// Scenario: the result of `ordy profile` for a graph of 5 source files and 2 test files is rendered with no next action: 3 of the files at paths through links; 2 module names that several files bear; four links left out, `gone` as leading to nothing, `late` as past the bound, `self` as a loop and `venv` as leading outside; the reading cut at the bound; and `vendor/pyproject.toml` passed over for standing at a path through a link, listed at `lib/pyproject.toml`, after the top that holds no file.
///
/// Expected behavior:
/// - the second line is `  5 source files, 2 test files, 3 at paths through links`;
/// - the imports' line ends with `2 module names that several files bear`;
/// - the file passed over is rendered with `at a path through a link: the tree lists the file at lib/pyproject.toml`, and its line by project says that it founds no project;
/// - the four links are rendered under `links left out:`, in their order, as `leads to nothing`, `past the bound`, `a loop` and `leads outside the tree`, and then the line that the reading is cut at the bound.
#[test]
fn what_stands_through_links_is_rendered_with_its_counts_and_each_link_left_out_with_why() {
    let left = |path: &str, why| LeftLink {
        path: path.to_owned(),
        why,
    };
    let link = Why::Link {
        listed_at: "lib/pyproject.toml".to_owned(),
    };
    let mut held = profile((5, 2), 0, &[], unread(&[], &[]));
    held.files.through_links = 3;
    held.imports.several.names = 2;
    held.unread.left_out.links = Bounded::of(vec![
        left("gone", NotThrough::Nothing),
        left("late", NotThrough::Bound),
        left("self", NotThrough::Loop),
        left("venv", NotThrough::Outside),
    ]);
    held.unread.cut_at_bound = true;
    held.roots.passed_over = Bounded::of(vec![PassedOver {
        file: "vendor/pyproject.toml".to_owned(),
        why: link.clone(),
    }]);
    held.roots.by_project = Bounded::of(vec![
        project(None, vec![top()], Vec::new(), None),
        project(
            Some("vendor/pyproject.toml"),
            Vec::new(),
            Vec::new(),
            Some(link),
        ),
    ]);

    let text = rendered(&held);

    assert_eq!(
        text.lines().nth(1),
        Some("  5 source files, 2 test files, 3 at paths through links")
    );
    assert!(
        text.contains(
            ", 0 statements writing 0 missing imports, 2 module names that several files bear\n"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "  passed over:
    vendor/pyproject.toml, at a path through a link: the tree lists the file at lib/pyproject.toml
  projects: 2
    (the top, no pyproject.toml): ., inferred
    vendor/pyproject.toml: founds no project; passed over, at a path through a link: the tree lists the file at lib/pyproject.toml
"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "  left out: 4 links, 0 nested trees, 0 environments, 0 files whose path is no text
  links left out:
    gone, leads to nothing
    late, past the bound
    self, a loop
    venv, leads outside the tree
  cut at the bound: the tree's links would have given more
  read from the files as they stand, by ordy 1.2.3
"
        ),
        "{text}"
    );
}

/// The path of a link left out, and the path at which the tree lists a file passed over, are each rendered as a path is, a character that would move the terminal escaped.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action, with one link left out, `ve\u{1b}[2Jnv`, as leading outside, and with `vendor/pyproject.toml` passed over as standing at a path through a link, listed at `li\u{1b}b/pyproject.toml`, among what was passed over and in the list by project: each of the two paths holds an escape character.
///
/// Expected behavior:
/// - the link's line is `    ve\u001b[2Jnv, leads outside the tree`, the escape character written as `\u001b`;
/// - the line of the file passed over, and its line by project, each end with `the tree lists the file at li\u001bb/pyproject.toml`;
/// - the text holds no escape character.
#[test]
fn a_link_s_path_and_a_listed_at_are_rendered_with_their_steering_characters_escaped() {
    let link = Why::Link {
        listed_at: "li\u{1b}b/pyproject.toml".to_owned(),
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.unread.left_out.links = Bounded::of(vec![LeftLink {
        path: "ve\u{1b}[2Jnv".to_owned(),
        why: NotThrough::Outside,
    }]);
    held.roots.passed_over = Bounded::of(vec![PassedOver {
        file: "vendor/pyproject.toml".to_owned(),
        why: link.clone(),
    }]);
    held.roots.by_project = Bounded::of(vec![
        project(None, vec![top()], Vec::new(), None),
        project(
            Some("vendor/pyproject.toml"),
            Vec::new(),
            Vec::new(),
            Some(link),
        ),
    ]);

    let text = rendered(&held);

    assert!(
        text.contains("  links left out:\n    ve\\u001b[2Jnv, leads outside the tree\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "    vendor/pyproject.toml, at a path through a link: the tree lists the file at li\\u001bb/pyproject.toml\n"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "    vendor/pyproject.toml: founds no project; passed over, at a path through a link: the tree lists the file at li\\u001bb/pyproject.toml\n"
        ),
        "{text}"
    );
    assert!(!text.contains('\u{1b}'), "{text:?}");
}

/// The line that counts the projects takes the list's total, past the 100 that the list names.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with a list by project of 101 projects, the top and `p000` to `p099`, each rooted at its own folder, inferred, of which the list names the first 100, and with those 101 roots, of which `roots.used` names the first 100.
///
/// Expected behavior:
/// - the line reads `  projects: 101`, the list's total, and not the 100 that it names;
/// - under it stand the first 10 projects, and then `… and 91 more`.
#[test]
fn the_projects_are_counted_by_the_list_s_total_past_the_hundredth() {
    let folders: Vec<String> = (0..100).map(|at| format!("p{at:03}")).collect();
    let root = |folder: &String| UsedRoot {
        folder: folder.clone(),
        source: RootSource::Inferred,
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(
        std::iter::once(top())
            .chain(folders.iter().map(root))
            .collect(),
    );
    held.roots.by_project = Bounded::of(
        std::iter::once(project(None, vec![top()], Vec::new(), None))
            .chain(folders.iter().map(|folder| {
                let file = format!("{folder}/pyproject.toml");
                project(Some(&file), vec![root(folder)], Vec::new(), None)
            }))
            .collect(),
    );

    let text = rendered(&held);

    assert!(text.contains("\n  projects: 101\n"), "{text}");
    assert!(
        text.contains("    p008/pyproject.toml: p008, inferred\n    … and 91 more\n"),
        "{text}"
    );
}
