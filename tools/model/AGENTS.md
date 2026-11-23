The reference model: the plainest reading of the specification, which every fast path is tested against.
A tool, outside the rows: it depends on nothing of the workspace, and a crate or a tool depends on it in its tests alone.

## Rules

- **The pages come first:** [`graph.md`](../../docs/spec/graph.md), [`selector.md`](../../docs/spec/selector.md) and [`rules.md`](../../docs/spec/rules.md) state what the model reads, and each page's last section names the test of each statement, so that the model never answers what no page states.
- **A law is a property of an `Implementation`, and holds its lists against the model's, never its own,** so that a fault in its answers is seen: the model's own lists are held to the pages read by brute force, which faults the model is made to carry turn red, in `src/laws/tests/caught.rs` and `apart.rs`. Each law fails on an implementation wrong for it, in `src/laws/tests/wrong.rs` and `planted.rs`.
- **Only a law that held on enough cases that could have failed passes,** so that an empty or reversed range of seeds, a run that met no premise or fewer than one in `SHARE` met cases able to fail, a case able to fail that met none, or a crash never reads as a pass. Held by `src/laws/tests/harness.rs`.
- **Every answer is a set or a sorted list,** so that no answer depends on the order in which anything was given. Held by `no_answer_depends_on_order`.
- **Each law is one property, named for what it says,** so that a statement and its property are found from either: `verdicts_are_three_valued`, rules section 5; `a_rule_holds_where_its_sign_says`, rules 4.5; `selectors_are_an_algebra`, selector sections 2 and 3; `the_unit_graph_proves_kept_alone`, rules section 6; `no_answer_depends_on_order`, rules 8.1, graph 3.5 to 3.7; `a_head_is_compared_with_its_base_by_identity`, rules section 7; `lists_every_breach_as_the_model_does`, rules 3.2, 5.6 and section 7; `names_each_breach_in_its_canonical_form`, rules 2.1; `a_later_point_never_follows_fewer_edges`, graph 2.10, selector 3.8 and 3.16, rules 4.8; `what_a_file_names_it_reaches`, graph 2.14, selector 3.15, rules 1.15; `a_rule_that_says_nothing_never_judges_a_test`, rules 1.12 and 6.5.

## Commands

```sh
cargo nextest run -p model  # the model's tests, and every law on it and on its wrong implementations
```
