The lints on the guides that are no hub: `GUIDE-004`, and what an agent always reads.
A folder of the stage `guides`: `../roster.rs` says which file is which guide, by its place alone.

## Rules

- **A skill is a folder of `.agents/skills/` whose index, `SKILL.md`, opens with its front matter, between two `---` lines:** `name`, the folder's name, and `description`, at most 500 characters with the words `Use when`, and no other key, so that a harness lists the skill and knows when to open it. The block is read by a parser of YAML, never by hand. Held by `GUIDE-004`, in `form.rs`.
- **A guide that is no hub keeps its size, and is Markdown alone:** an index 300 lines and 5,000 tokens, a reference and a pattern 500 and 8,000, a rule card 30 lines, a token being four characters; raw HTML, a comment too, is a finding, as in a hub, so that the lints read all that a reader sees. Every other Markdown file of a skill's folder is a reference, and its index links it, so that a reader of the skill learns of it. Held by `GUIDE-004`; that a linked reference exists is `GUIDE-001`'s.
- **What an agent always reads stays small:** the rule cards hold 1,000 tokens together and the skills' descriptions 3,000, beside the root hub's own allowance. Held by `GUIDE-002`, in `loaded.rs`.
- **A skill, a pattern and a rule card name only what is there,** as a hub does: each link, path in a code span, code name and lint id resolves, read from the guide's own folder, and so does what it names as holding a rule. An example of a place holds `<`, `*`, `#`, `…` or `...`, or stands in a code block, and claims nothing. Held by `GUIDE-001`. Not held: a Markdown file directly in `.agents/skills/`, which belongs to no skill; a file of a skill that is no Markdown; and anything under `.claude/` but the cards of `.claude/rules/`.
- **No skill and no command file takes a name that a harness keeps for itself:** `ship`, `ship-local`, `steward`, `anthropic-skills`, one that opens with `anthropic-skills:`, or, for a skill's folder, `synced`, in any case of letters, so that the harness loads every skill of the tree. `reserved.rs` says where a name is read. Held by `GUIDE-004`.
- **`.claude/skills` is a link to `.agents/skills`,** so that a harness that looks there lists the skills; a checkout where git makes no link holds a file in its place, which `REUSE.toml` licenses, and the harness lists none. Held by `../../../../tests/verify/guides/harness.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/guides::every/)'  # the recorded cases of every lint on a guide that is no hub
```
