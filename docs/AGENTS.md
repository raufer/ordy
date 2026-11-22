The one copy of the public prose: the specification and the project's policies.
A member outside the workspace. It holds Markdown alone, and no code depends on it but the tests that hold a page to the code.

## Rules

- **The page comes before the code:** a page of `spec/` states an area in public words, and the code and the tests of that area follow it, so that a reader of the repository needs nothing outside it.
- **Every statement of a page of `spec/` is one that the code and a test hold,** and the page's last section names the test, so that a page never promises what nothing checks. A statement leaves the page in the change that stops holding it. The versioning page is a page too: its statements are what its section "What holds this page" answers for, and that section says which a test holds.
- **A page cites only what is in this repository,** so that every citation resolves.
- **A word of the product enters a page first,** and the hub and the code that use it follow in the same change, so that a word has one definition.
- **An example line in a page is a golden,** so that an example cannot go stale. Held by `crates/faces/cli/tests/it/goldens.rs`.
- **A page says what is promised and what is not,** so that a reader knows what a release may change.

## Map

- `spec/`: the specification, a page for each area. [`spec/output.md`](spec/output.md) states the one line that every command prints; [`spec/graph.md`](spec/graph.md) a graph's files, edges, reach and units; [`spec/selector.md`](spec/selector.md) the sets and each operator's law; [`spec/rules.md`](spec/rules.md) the three forms, their breaches, signs and verdicts; [`spec/record.md`](spec/record.md) a run's record, its rules and its findings.
- [`versioning.md`](versioning.md): the versioning page: what a version promises, and how each change is recorded.

## Language

Owns:

- **specification**: the pages of `spec/`, which state what the product does in public words.
- **page**: one file of `docs/` that states what is public: a file of the specification, on one area, or the versioning page.
- **statement**: one numbered sentence of a page of `spec/`, or one row of its tables, which the code and a test hold.
- **surface**: a part of what the versioning page covers that a committed file states, with its tier, as its table of surfaces lists it.
- **waiting file**: a file of `changes/` that records a change of a surface until a release gathers it.
- **release entry**: the file of `releases/` into which a release gathers its waiting files, from which `CHANGELOG.md` is written.

Reads from below: the words of the area that a page states, each defined in that page.

Never says: a name, a path or a title that is not in this repository.

## Commands

```sh
cargo nextest run -p importa-cli -E 'test(the_two_example_lines_of_the_page_are_the_goldens_of_their_cases)'  # the page's examples against the goldens
```

## Pointers

- [`spec/output.md`](spec/output.md), the output
- [`spec/record.md`](spec/record.md), the record
- [`../crates/formats/AGENTS.md`](../crates/formats/AGENTS.md), the crate that holds them
