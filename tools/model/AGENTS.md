The reference model: the plainest reading of the specification, which every fast path is tested against.
A tool, outside the rows: it depends on nothing, and a crate depends on it in its tests alone.

## Rules

- **The pages come first:** [`graph.md`](../../docs/spec/graph.md), [`selector.md`](../../docs/spec/selector.md) and [`rules.md`](../../docs/spec/rules.md) state what the model reads, and each page's last section names the test of each statement, so that the model never answers what no page states.
- **A law is a property of an `Implementation`,** so that the model and every faster implementation are held by one text: a crate's tests implement the trait and run each law through `check`. Each law is seen to fail on an implementation wrong for it on purpose, in `src/laws/tests/wrong.rs`.
- **Only a law that held on a case that met its premise passes,** so that a range of seeds empty or reversed, a run that judged nothing, or a crash never reads as a pass: `Outcome` exits `0`, `1` or `2`, as the tool's contract does. Held by `src/laws/tests/harness.rs`.
- **Every answer is a set or a sorted list,** so that no answer depends on the order in which anything was given. Held by `no_answer_depends_on_order`.
- **Each law is one property, named for what it says, and holds statements of the pages,** so that a statement and its property are found from either: `verdicts_are_three_valued`, section 5 of the rules page; `a_rule_holds_where_its_sign_says`, its 4.5; `selectors_are_an_algebra`, sections 2 and 3 of the selector page; `the_unit_graph_proves_kept_alone`, section 6 of the rules page; `no_answer_depends_on_order`, its 8.1 and 3.5 to 3.7 of the graph page; `a_head_is_compared_with_its_base_by_identity`, section 7 of the rules page. Each runs on the model, and on the implementation wrong for it, in `src/laws/tests/laws.rs`.

## Commands

```sh
cargo nextest run -p model  # the model's tests, and every law on it and on its wrong implementations
```
