What may depend on what: an adopter's declarations, drafted and judged on the graph, their breaches and verdicts, and what the base already owes.
A crate of the engine's `domain`. Of what its line names it holds the forbid and the acyclic rule, judged on one graph with their three verdicts, each breach with its identity and proof, a rule's sign, what the unit graph shows of it, what of a declaration matches nothing, and each breach as one finding; no bound, no declaration read from a file, no base. It depends on `graph` alone, and its tests on the reference model.

## Rules

- **A rule's judgment is the reference model's: its verdict, and each breach by its identity, proof and certainty, in every universe and at every point,** so that the engine says what `docs/spec/rules.md` says. Held by `tests/it/laws.rs`, through the `Implementation` of `tests/it/engine.rs`, on each rule whose selectors a text writes.
- **A rule set is judged with each set asked once for each text, universe and reading, one closure for the rules of one view, and the strict reading first: the lenient one only of the rules that it finds broken, and of none where the graph holds no possible edge,** so that many rules cost about what one does. Held by the laws for what it gives, and by the speed stated in its pull request for what it costs.
- **The unit graph is asked first only where a closure on files would take more than `UNIT_GRAPH_PAYS`, and it settles a rule only as kept,** so that it changes no judgment. Held by `the_unit_graph_asked_first_gives_the_judgment_of_the_closure_on_files` and by the law `the_unit_graph_proves_kept_alone`.
- **A breach's identity is text alone, a proof is read on the graph of the reading that found it, and each breach is one finding, in hold mode until a declaration can state another.** Held by the laws of identity and listing, and by `each_breach_is_one_finding_at_the_first_edge_of_its_chain`.

## Language

Owns:

- **judgment**: a rule's verdict and its breaches on one graph, `Judgment`.
- **finding**: one breach as one diagnostic, with its code, mode, verdict, fingerprint, span and chain, `Finding`; its **span**, where the author acts, `Span`.
- **unmatched**: what of a declaration names nothing on a head, `Unmatched`, gathered as `Declared`.
- **on units**: what the unit graph shows of a rule, `OnUnits`.

Reads from below: view, closure, selector, set, part, witness, hop, edge, certain, possible, point and follows, as [`graph`](../graph/AGENTS.md) defines them.

Reads from the specification: rule, form, forbid, acyclic, subject, member, grain, universe, breach, identity, proof, chain, cycle, reading, strict, lenient, verdict (kept, possibly broken, broken), sign (`Holds`) and unit graph, as [`docs/spec/rules.md`](../../../../../docs/spec/rules.md) defines them; mode and fingerprint, as `docs/spec/record.md` does.

Never says: selection, contract, measure; a parser's node; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p ordy-rules  # the laws, the findings and the unit graph's path
cargo test --doc -p ordy-rules  # the doc example
```

## Pointers

- [`docs/spec/rules.md`](../../../../../docs/spec/rules.md): forms, universes, identities, proofs, signs, verdicts and the unit graph
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model and its laws
