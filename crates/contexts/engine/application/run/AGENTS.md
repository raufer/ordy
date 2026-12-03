A run: it builds the graph asked, applies the domain's decisions, and spells the answers in the published language.
A crate of the engine's `application`. It depends on `facts`, `formats`, `graph`, `ports` and `spelling` alone of the workspace, and in its tests on `parse-ruff` and `ports-suite`, and holds four questions, `profile`, `why`, `reach` and `dependents`, with the engine that builds the graph asked from the outside and the engine in memory that answers it in tests.

## Rules

- **A face asks through one function for each question, `profile`, `why`, `reach` and `dependents`, and is handed the published value or the refusal, with what a next action may name,** so that no face spells a word of the engine's own. Held by `src/spell/tests.rs` and `src/spell/tests/questions.rs`, for what is handed; by MAP-003, for what a face may depend on.
- **The engine's own words meet the published language in `src/spell/` alone,** so that one place changes when either does: an `Engine` answers a `Profile`, a `Chain` or `Members`, or says why it is `Unanswered` or `Unasked`, and the spelling makes the `formats` value or the refusal by its reason's constructor. Held by nothing yet.
- **A profile's external packages are marked by `Imports::new` alone, each where `graph` says that its import root is of the standard library,** so that no engine and no test states a mark that the name does not give, and the spelling copies it. Held by `src/profile/tests.rs` and `src/engine/tests/marked.rs`.
- **An answer in the engine's own words holds its own order: a cycle's files each once and by path, a profile's cycles the largest first and then by their files' paths, and each list of what was not read by path,** so that no answer depends on the order that it was made in. Held by `src/profile/tests.rs`.
- **A refusal names the folder as it was asked, cut by `echo` of `formats`, and never a path that an engine answers with; what the engine says beside it, a repository's top or why a folder could not be read, stands under a key of its own, cut the same way,** so that the line of a refusal stays bounded whichever face asked, and `folder` holds no path that the caller did not give. Held by `the_folder_of_a_refusal_is_carried_no_longer_than_its_first_128_characters` and `the_folder_of_a_refusal_is_the_one_that_was_asked_of_and_never_the_engine_s`, in `src/spell/tests.rs`.
- **A face meets `run`'s own types alone, and never one of `ports` or of the domain:** a profile holds the context's `Revision`, and is made by `Profile::working` or `Profile::fixed`, which name it not. Held by MAP-003, for what a face may depend on; nothing yet for a signature.
- **`Building` reads the outside through `Outside` alone, the working trees, the parser and the reader of projects' files that its host gives, on the number of threads that it gives, and links the codebase under the roots asked, or under those that its projects' files state or that the graph infers from its projects where none is given; a stated root is dropped where the codebase holds no file at the path judged for it, and a project whose file is invalid or of a form not read is passed over, each named in the profile and refusing nothing; a codebase with no roots, which only a root given or a project given twice makes, or one that links into no graph, is `Unbuilt`, a fault of its own,** so that the engine's tests run it over the in-memory forms of `ports`, the host chooses the adapters, and no input of this version is refused for what only the engine can get wrong. Held by `src/engine/tests.rs` and `src/engine/tests/refused.rs`, and by `src/build/tests/dropped.rs`, for the roots dropped of several projects, and `src/build/tests/judged.rs`, for a root dropped by a path that is not the root.
- **The build hands the reader of projects' files the paths of the files that stand and what stands beside each project's file, a link left out as a link, and names no build tool and no file of one,** so that what a tool's keys and files mean stays in the adapter that reads them. Held by `a_project_s_file_is_read_with_each_file_and_each_link_that_stands_beside_it`, in `src/build/tests.rs`, for what is handed; nothing yet for the names.
- **The build reads each file of the codebase ahead, its bytes and its facts, on the threads that `Outside` gives and never on more than there are files, and keeps what each gives by its path,** so that the codebase, and the refusal where a file's bytes cannot be read, are the ones that one thread reads: the refusal for the first such file in the order of the paths, a project's file among them; a thread that the system refuses leaves its files to the thread that asked. Held by `src/build/tests/threads.rs`, on trees that it draws, `spawned.rs` beside it, and by `the_program_prints_the_same_line_however_many_threads_its_variable_asks_for`, of the host, on a repository.
- **The build reads a tree through its links by `read_through` alone, takes the codebase's files as 1.13 of `docs/spec/graph.md` does, reads each file's bytes once by the path that lists it, and leaves out each link not read through, each nested tree and each such file whose path is no text,** so that what was not read is named and never counted as nothing. Held by `src/build/tests.rs` and `src/build/tests/through.rs`.
- **The parser that the host composes, `parse_ruff::Ruff`, is held to the suite's check that a parser reads by content alone from these tests, and its stack by its own unit test,** since `parse-ruff`'s own tests may not take `ports-suite` while it holds a bench (MAP-012). Held by `tests/it/parser.rs` and `the_parser_states_the_stack_that_it_parses_on`.
- **`InMemory` answers what a test gave it and composes nothing,** so that a face's tests state what the engine answers: a folder that it was given no answer for is not there. Held by `src/engine/tests.rs`.
- **A question is answered over the possible graph, each member certain where the certain graph reaches it too, and a set that names no file and no package of the graph is refused with the nearest files, never answered as empty;** a set to avoid and a set taken away are read at a negative place, so that a strict reading leaves out nothing that could load (3.9 of `docs/spec/selector.md`). Held by `src/question/tests.rs`, against the selector that `graph` reads.
- **A question's words are read after the repository that holds the folder is found, since a relative path is read from the home that it gives, and the set that names nothing is refused last,** as 4.7 of `docs/spec/questions.md` orders the refusals. Held by `src/engine/tests/questions.rs`.
- **The folders depend in one direction: `profile` and `question`, then `build`, then `engine`, then `spell`.** Held by nothing yet.

## Language

Owns:

- **run**: one question answered: the graph asked, what an engine answers of it, and its spelling.
- **asked**: the graph that a question is asked of, `Asked`: the one of the files under a folder, the current folder where none is named.
- **engine**: what answers a question in the engine's own words, `Engine`.
- **unanswered**: why the folder asked of gives no graph, `Unanswered`.
- **question**: what `why`, `reach` and `dependents` ask, in the engine's own words, `Question`: the set asked of, a second set, a point, a set to avoid, and the sets that narrow the answer, each named by `Part`.
- **unasked**: why a question has no answer, `Unasked`: its folder's `Unanswered`, a point or a selector that is none, or a set that names nothing.
- **witness**: the chain that `why` answers with, `Witness`, its hops each a `Hop`, and how surely, `Sure`.
- **members**: what `reach` and `dependents` answer, `Members`, each with how surely.
- **refused**: a question that is not answered, as a face is handed it, `Refused`: the refusal, and the folder that a next action may name.
- **found**: what a next action may name, and so no word of the caller's: the folder, `found` of `Refused`, a repository's top that the engine gave as the system gives it, every link resolved; and the file or package of the graph that each set of a question names where it names one, `Found`.
- **counted**: the members of one sort that an answer lists, `Counted`: how many, how many certain, and the first 100 by name.
- **posed**: a question as the program wrote it, `Posed`: its sets' canonical forms and its other parts, `Given`, which an action asking it again carries.
- **building**: the engine that builds the graph asked from the outside, `Building`.
- **outside**: what the engine reads through, the working trees, the parser and the reader of projects' files, `Outside`.
- **threads**: how many threads read a codebase's files at once, `Threads`: the machine's, or fewer where the setting that a host reads asks for fewer.
- **engine in memory**: the engine that answers what a test gave it, `InMemory`: a second implementation of `Engine`, and no in-memory form, which is a trait of `ports` held in memory.
- **spelling**: an answer in the engine's own words written in the published language.
- **build**: the reading of a tree of files into what its codebase says, `read`, the codebase as read, `AsRead`.

Reads from below: refusal, reason, the published profile, chain and set, from `formats`; selector, sign, witness and reached, from `graph`; distance, from `spelling`; tree, working tree, entry, parser, reader of projects' files, reading and beside, from `ports`; parse status and cap, from `facts`; linking, kind, root, project, roots found, statement counts, view and component, from `graph`.

Reads from the specification: profile, cycle, size, not admitted, cap, capped and of the standard library, each as [`docs/spec/profile.md`](../../../../../docs/spec/profile.md) defines it; file, kind, nested tree, left out, a path through a link, cut at the bound, invalid, passed over, dropped, judged and missing import, as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) does.

Reads from the context: revision and working tree, from [`../../AGENTS.md`](../../AGENTS.md).

Never says: a supplier's name; a word of a face, such as command line, option or rendering.

## Commands

```sh
cargo nextest run -p ordy-run  # the profile's order, the questions, the build, the engines, the spelling, and the parser held to its suite
cargo test --doc -p ordy-run  # the example in the documentation
```

## Pointers

- [`docs/spec/profile.md`](../../../../../docs/spec/profile.md), what `profile` answers
- [`docs/spec/questions.md`](../../../../../docs/spec/questions.md), what `why`, `reach` and `dependents` answer
- [`../../../../formats/AGENTS.md`](../../../../formats/AGENTS.md), the published language
- [`../../../../faces/cli/AGENTS.md`](../../../../faces/cli/AGENTS.md), the face that asks
