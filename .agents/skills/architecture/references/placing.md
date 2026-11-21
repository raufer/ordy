# Placing

Where a behaviour goes, and what a crate, a context or a row shows before it exists. Open this when a change brings a concept that has no place yet.

## Name the change first

**Before you choose a folder, list the concepts of the change, each with its owner and its word,** so that a concept is placed by what it knows, and never by what kind of code it is.

1. Write each concept as a noun: a refusal, a leaf, a rendering, a pin.
2. Find the hub whose `## Language` lists it under Owns. That hub's part is where it is decided.
3. Use that hub's word, spelled as the hub spells it. A word that the hub lists under Never says or Synonyms to avoid is not used there.
4. A concept that no hub owns gains its word in its owner's `## Language` in the same change. A word of the product enters its page of `docs/spec/` first, as [`docs/AGENTS.md`](../../../../docs/AGENTS.md) says: [`writing-the-specification`](../../writing-the-specification/SKILL.md) is how.

Exemplar: [`crates/formats/AGENTS.md`](../../../../crates/formats/AGENTS.md) owns refusal, reason and code; [`crates/faces/AGENTS.md`](../../../../crates/faces/AGENTS.md) owns command, line and rendering, and reads output and refusal from below. So the text of a refusal is decided in `formats`, and the reading of the line that provokes it in the face.

Held by the fifth check of [`REVIEW.md`](../../../../REVIEW.md), a name with no home, for a public name. Nothing holds the rest.

## Stop at the first yes

**Go down these questions in order, and place the concept at the first yes,** so that two people place one concept alike.

1. Is it a program that somebody runs? `hosts`.
2. Is it what a caller meets: the reading of a caller's words, or a rendering? `faces`.
3. Does it speak a context's language? That context, `engine` or `session`. What both speak of is the engine's, since the session reads the engine. Then its layer, below.
4. Is it closed formal machinery that knows no word of importa? `mechanisms`.
5. Is it a published spelling, which a reader outside the repository relies on? `formats`.
6. Is it plumbing with no policy, which two crates use? `utils`.

Inside a context, the layer is the first yes of these:

1. Does it implement a trait of `ports`, as the driven side does: an adapter for a supplier's crate or a foreign language, or what reaches a file, the clock, a thread or the environment? `infrastructure`.
2. Is it a trait that `application` calls and `infrastructure` implements, the in-memory form of one, or what every adapter of one must do? `ports`.
3. Does it decide, in the context's own words alone, and need none of those? `domain`.
4. Does it apply the domain's decisions, talk to ports or spell an answer, or translate a foreign document while it reaches nothing outside the process? `application`.

Each question starts from the `says` line of its row or its layer in [`crates/map.toml`](../../../../crates/map.toml); where a layer's question says more, it is where the map's own crates stand. The repository's own tool is none of these: it stands outside the rows, in `tools/`, and [`tools/AGENTS.md`](../../../../tools/AGENTS.md) states its rules.

Exemplar: the six codes and the registry of reasons are a published spelling, so they are in [`crates/formats/src/output/`](../../../../crates/formats/src/output/code.rs); how a line's words name a leaf is what a caller meets, so it is in [`crates/faces/cli/src/line/`](../../../../crates/faces/cli/src/line/read.rs); the writing of the line to a stream is the program's, so it is in [`crates/hosts/importa/src/main.rs`](../../../../crates/hosts/importa/src/main.rs).

Held by nothing yet. Once a crate exists, the stage `map` holds what it depends on: [`the-map.md`](the-map.md).

## The test to enter

**A row, a context and a crate each exist for a reason that a `mod` cannot give,** so that the tree grows only where a boundary needs holding. What does not pass is a `mod` of a crate that exists.

| It is | It needs |
|---|---|
| a row | a direction of dependency that no row has |
| a context | a word that means one thing in it, and another in a context that exists |
| a crate | a boundary that a `mod` cannot hold, such as a layer's purity or one supplier's confinement; or a second program |
| a crate of `utils` | besides: two crates that use it, and no policy |

State the reason in the pull request, under Scope, so that it is read with the change.

Exemplar: `formats` is a crate, and a row of its own, because nothing that prints the published language may shape it. Its row's list in the map is empty, which MAP-005 holds.

Held by nothing yet. [`crates/AGENTS.md`](../../../../crates/AGENTS.md) carries the rule in one line; this is its long form.

## When no place fits

**When no place fits, the map is wrong, and the map changes: never a list of exceptions.**

Stop that part of the work, and report it: which concept, which questions it failed, and the direction of dependency that it needs. A change to the map is a change of its own, with its reason in the pull request. A crate's own section of the map is for a crate held more strictly than its place, or for an exception that the map's comments state; it is never a way to pass.

Held by nothing yet.
