The structure that the workflow keeps so that the answer of `ci-ok` can be relied on, judged on the workflow's parsed document: a reader of lines misses a quoted key and a step switched off with `if: false`.

## Rules

- **The workflow's structure is judged on its parsed document, never on its lines,** so that a quoted key or a step that is switched off is seen; `../shape.rs` states what it keeps. Held by the tests beside `../../../tests/verify/ci/shape.rs`.
- **The committed workflow is held whole, by equality with `../../../tests/verify/ci/table.rs` and `../../../tests/verify/ci/scripts.rs`, and is the one file of its folder,** so that no edit that keeps a required form weakens a script: a line changed in the workflow is a line changed there. A change that edits both is held by its reader alone, since a pull request runs its own workflow and tests. Held by `../../../tests/verify/ci/workflow.rs`.
