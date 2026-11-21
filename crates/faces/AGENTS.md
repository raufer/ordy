What a caller meets: a face adapts, and never decides.
The row `faces`. A face depends on `formats` alone of the workspace, and never on a host.

## Rules

- **A face returns the output, and never prints it,** so that every answer is tested as a value and one place writes (OUT-001). Held by `print_stdout`, `print_stderr` and `disallowed_methods`.
- **A face reads nothing of the process:** the line and each variable arrive as values from the host, so that a test gives its own.
- **Every refusal is made by its reason's constructor in `formats`,** so that its message and its fix are the registry's text. A reason that a leaf needs and the registry lacks is added to `formats` first, never made here.
- **A line that the reader refuses carries no `args`; every other output carries them as the leaf read them,** so that a reader sees what was asked.
- **A next action is a command that the program takes, made from the tree and never from the caller's text:** it begins `importa `, holds no placeholder and sets no variable, and run back it is answered with a result. Held by the census.
- **A text that the caller gave is carried no longer than `ECHO`, 128 characters, cut with `…`,** so that no line is long at the caller's choice; a refusal's line holds at most 4,096 bytes. Held by the census.
- **`<path> --help` returns what `describe <path>` returns, and the bare program what `describe` returns,** so that help and description never differ.
- **`--version` returns the version that the host gives, and runs no leaf,** so that a face states no version of its own.
- **A person asks for the rendering with `--human`, or `IMPORTA_OUTPUT=human`; the option wins, and a value not understood is refused `invalid_setting`.** The rendering is made from the output alone and is no promise.

## Map

<!-- begin generated map -->
- [`cli/`](cli/AGENTS.md): the command tree: its leaves, the reading of a line, and the rendering for a person. It returns the output, and never prints.
<!-- end generated map -->

## Language

### cli

Owns:

- **command**: a leaf as the program holds it: what it declares, how its words become arguments, how it runs, and a line that provokes each refusal it lists.
- **tree**: every command, in order, in the one list that the census reads.
- **line**: the words after the program's name.
- **option**: a word of the line that begins with `-` and is longer than that one character; every other word is positional.
- **form**: what a reader is given: the one line, or the rendering.
- **rendering**: the output laid out for a person, made from the output alone.
- **census**: the test that holds every leaf to what its description declares.
- **golden**: the committed text of one answer, in one form.

Reads from below: output, refusal, reason, code, exit class, next action, description and leaf, from `formats`.

Translates at: `cli/src/line/`, where a caller's words become a call; `cli/src/human/`, where an output becomes a rendering.

Never says: a word of the engine's own as a thing it decides; snapshot, for a golden.

## Commands

```sh
cargo nextest run -p importa-cli  # the unit tests, the census and the goldens
```

## Pointers

- [`docs/spec/output.md`](../../docs/spec/output.md), what a face returns
- [`../formats/AGENTS.md`](../formats/AGENTS.md), the published language
