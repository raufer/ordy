A run: it builds the graph asked, applies the domain's decisions, and spells the answers in the published language.
A crate of the engine's `application`. It depends on `formats` alone of the workspace, and holds one question, `profile`, with the engine in memory that answers it in tests; it reads no tree of files.

## Rules

- **A face asks through one function for each question, `profile`, and is handed the published value or the refusal,** so that no face spells a word of the engine's own. Held by `src/spell/tests.rs`, for what is handed; by MAP-003, for what a face may depend on.
- **The engine's own words meet the published language in `src/spell/` alone,** so that one place changes when either does: an `Engine` answers a `Profile` or says why it is `Unanswered`, and the spelling makes the `formats` value or the refusal by its reason's constructor. Held by nothing yet.
- **An answer in the engine's own words holds its own order: a cycle's files each once and by path, a profile's cycles the largest first and then by their files' paths, and each list of what was not read by path,** so that no answer depends on the order that it was made in. Held by `src/profile/tests.rs`.
- **A text that the caller gave enters a refusal through `echo` of `formats`,** so that the line of a refusal stays bounded whichever face asked. Held by `the_folder_of_a_refusal_is_carried_no_longer_than_its_first_128_characters`, in `src/spell/tests.rs`.
- **`InMemory` answers what a test gave it and composes nothing,** so that a face's tests state what the engine answers: a folder that it was given no answer for is not there. Held by `src/engine/tests.rs`.
- **The folders depend in one direction: `profile`, then `engine`, then `spell`.** Held by nothing yet.

## Language

Owns:

- **run**: one question answered: the graph asked, what an engine answers of it, and its spelling.
- **asked**: the graph that a question is asked of, `Asked`: the one of the files under a folder, the current folder where none is named.
- **engine**: what answers a question in the engine's own words, `Engine`.
- **unanswered**: why a question has no answer, `Unanswered`.
- **spelling**: an answer in the engine's own words written in the published language.

Reads from below: refusal, reason and the published profile, from `formats`.

Reads from the specification: profile, cycle, size and cap, each as [`docs/spec/profile.md`](../../../../../docs/spec/profile.md) defines it; file and kind, as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) does.

Never says: a supplier's name; a word of a face, such as command line, option or rendering.

## Commands

```sh
cargo nextest run -p ordy-run  # the profile's order, the engine in memory and the spelling
cargo test --doc -p ordy-run  # the example in the documentation
```

## Pointers

- [`docs/spec/profile.md`](../../../../../docs/spec/profile.md), what `profile` answers
- [`../../../../formats/AGENTS.md`](../../../../formats/AGENTS.md), the published language
- [`../../../../faces/cli/AGENTS.md`](../../../../faces/cli/AGENTS.md), the face that asks
