#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# The one shim of every hook that `.claude/settings.json` names:
# `hook.sh stop|shell|edit|start`, with the harness's input on standard
# input, and `hook.sh build` by hand. Every decision is the tool's,
# `cargo xtask hook <event> --host claude` (`tools/xtask/src/hook/`). The shim
# holds only what the tool cannot do for itself: answer a call that no
# decision could refuse without starting a program, find the built program,
# start its build, and speak when it is not there.
#
# The program is never built or started through cargo while a hook answers.
# It is the one at `<cache>/importa/xtask/<key>/xtask`, where `<cache>` is
# `$XDG_CACHE_HOME` or `~/.cache` and `<key>` is the two hashes git keeps for
# `tools/xtask` and `Cargo.lock` at `HEAD`: one build serves every checkout of
# the machine at those sources. It is built from an export of that commit,
# never from the working tree, so that no change in the tree stands in the
# way of its build.
#
# No state leaves an agent unable to mend it. A line is refused here only when
# the guard would judge it: its words hold all that one refusal needs, as
# `judged` below says. So staging, a stash, a read of any file, `cargo build`,
# `cargo fmt --all`, `cargo xtask verify --fast`, a line that ends in
# `| tail -n 20`, `sh .claude/hooks/hook.sh build` and a commit start no
# program and pass, with the program there or not. A commit whose message
# holds `push` is judged: with the program missing it passes with its message
# in a file, `git commit -F <file>`, and the refusal says so.
#
# The text of the input is only matched and handed on: no part of it is run.

event=${1:-}

# The time limit of a stop, in seconds. The harness's own limit for the hook
# is above it, in `.claude/settings.json`.
limit=100

# The blanks that the shell starts with: a space, a tab and a line feed.
blanks=$IFS
feed='
'

# Standard input, whole, read by the shell itself: no program starts.
payload=
if [ "$event" != build ]; then
  while IFS= read -r line || [ -n "$line" ]; do
    payload="$payload$line$feed"
  done
fi

# Takes the input plain, into `$plain`: each escape of JSON for a blank
# becomes a blank, a backslash before a line feed joins the two lines, and
# every other backslash and every quote is taken off. Nothing is run: the
# text is only cut and joined again.
plain() {
  plain=$payload
  case $plain in
  *\\*)
    IFS=\\
    set -f
    # shellcheck disable=SC2086
    set -- $plain
    set +f
    IFS=$blanks
    plain=${1-}
    [ $# -gt 0 ] && shift
    escape=yes
    after=no
    for field; do
      if [ "$escape" = yes ]; then
        case $field in
        '')
          escape=no
          after=yes
          ;;
        n*)
          if [ "$after" = yes ]; then plain="$plain${field#?}"; else plain="$plain ${field#?}"; fi
          after=no
          ;;
        [trbf]*)
          plain="$plain ${field#?}"
          after=no
          ;;
        u????*)
          plain="$plain ${field#?????}"
          after=no
          ;;
        *)
          plain="$plain$field"
          after=no
          ;;
        esac
      else
        plain="$plain$field"
        escape=yes
        [ -n "$field" ] && after=no
      fi
    done
    ;;
  esac
  case $plain in
  *[\'\"]*)
    IFS=\'\"
    set -f
    # shellcheck disable=SC2086
    set -- $plain
    set +f
    IFS=
    plain="$*"
    IFS=$blanks
    ;;
  esac
}

# Whether the input is judged: the same test as `judged` of
# `tools/xtask/src/hook/shell/plain.rs`. The plain text is cut into words at
# blanks and at `;|&(){}` and at a backtick, `<`, `>`, `,`, `:` and `$`. A
# program is named by a word alone or as the last part of a path, in any case
# of letters. The input is judged when its words hold all that one refusal
# needs: `git` and `push`; `git` and a word that opens with `--no-v`; `git`,
# `commit` and one dash and then letters with an `n` among them; `cargo` and
# one of `test`, `t` and `nextest`; `cargo` or `xtask`, with `verify` and
# `--all`; or when the text names `hookspath` in any case of letters.
judged() {
  case $payload in
  *[Hh][Oo][Oo][Kk][Ss][Pp][Aa][Tt][Hh]*) return 0 ;;
  esac
  plain
  IFS="$blanks;|&(){}\`<>,:\$"
  set -f
  # shellcheck disable=SC2086
  set -- $plain
  set +f
  IFS=$blanks
  git=no
  cargo=no
  xtask=no
  push=no
  skip=no
  commit=no
  short=no
  tests=no
  verify=no
  all=no
  for word; do
    case $word in
    [Gg][Ii][Tt] | */[Gg][Ii][Tt]) git=yes ;;
    [Cc][Aa][Rr][Gg][Oo] | */[Cc][Aa][Rr][Gg][Oo]) cargo=yes ;;
    [Xx][Tt][Aa][Ss][Kk] | */[Xx][Tt][Aa][Ss][Kk]) xtask=yes ;;
    push) push=yes ;;
    commit) commit=yes ;;
    test | t | nextest) tests=yes ;;
    verify) verify=yes ;;
    --all) all=yes ;;
    --no-v*) skip=yes ;;
    -n* | -[!-]*n*) short=yes ;;
    esac
  done
  [ "$git$push" = yesyes ] && return 0
  [ "$git$skip" = yesyes ] && return 0
  [ "$git$commit$short" = yesyesyes ] && return 0
  [ "$cargo$tests" = yesyes ] && return 0
  [ "$verify$all" = yesyes ] && [ "$cargo$xtask" != nono ] && return 0
  return 1
}

# Tells the agent at a stop what the tool is not there to say, in the form
# that `tools/xtask/src/hook/claude.rs` gives a `verify` that did not run:
# the agent is told, the turn goes on once, and the next stop ends it. The
# text is the shim's own, and holds no quote and no backslash.
told() {
  printf '{"hookSpecificOutput":{"additionalContext":"%s","hookEventName":"Stop"}}\n' "$1"
  exit 0
}

# What needs no program: a command that is not judged, a write in a session
# that counts as attended (the modes of `ATTENDED` in
# `tools/xtask/src/hook/claude.rs`, read from the input's own keys and never
# from the call's), and a stop that already went on once.
case $event in
shell) judged || exit 0 ;;
edit)
  head=${payload%%'"tool_input"'*}
  case $head in
  *'"permission_mode":"default"'* | *'"permission_mode": "default"'*) exit 0 ;;
  *'"permission_mode":"plan"'* | *'"permission_mode": "plan"'*) exit 0 ;;
  *'"permission_mode":"acceptEdits"'* | *'"permission_mode": "acceptEdits"'*) exit 0 ;;
  *'"permission_mode":"auto"'* | *'"permission_mode": "auto"'*) exit 0 ;;
  esac
  ;;
stop)
  case $payload in
  *'"stop_hook_active":true'* | *'"stop_hook_active": true'*) exit 0 ;;
  esac
  ;;
start | build) ;;
*)
  echo "hook.sh: \`$event\` names no event. Run \`hook.sh stop|shell|edit|start\` with the harness's input on standard input, or \`hook.sh build\`." >&2
  exit 2
  ;;
esac

# The checkout that the session works in, and the key of its tool: git is
# asked in the current folder, and where that is no checkout of this
# repository, in the folder the session started in.
asked='rev-parse --show-toplevel HEAD:tools/xtask HEAD:Cargo.lock HEAD:.claude/hooks/hook.sh'
# shellcheck disable=SC2086
found=$(git $asked 2>/dev/null) || found=$(git -C "${CLAUDE_PROJECT_DIR:-.}" $asked 2>/dev/null) || found=
IFS=$feed
set -f
# shellcheck disable=SC2086
set -- $found
set +f
IFS=$blanks
if [ $# -ne 4 ]; then
  nowhere="git gave no answer in the current folder or in the folder the session started in, so this repository's checkout was not found"
  case $event in
  stop) told "\`verify\` did not run at this stop: $nowhere. Run \`cargo xtask verify --fast\` in the checkout before you finish, and mend what it finds." ;;
  start) echo "The hooks of this repository cannot judge here: $nowhere." ;;
  build) echo "hook.sh: $nowhere. Run it in the checkout, with git on \`PATH\`." >&2 && exit 1 ;;
  *) echo "The guard refuses this call and does not pass it unjudged: $nowhere. Make the call in the checkout, with git on \`PATH\`." >&2 && exit 2 ;;
  esac
  exit 0
fi
top=$1
key=$2-$3
cache=${XDG_CACHE_HOME:-${HOME:+$HOME/.cache}}
dir=$cache/importa/xtask
program=$dir/$key/xtask
log=$dir/$key.log

# Builds the program for `$key` into the cache, from an export of the commit.
build() {
  rm -rf "${dir:?}/${key:?}.src" "${dir:?}/${key:?}.failed" &&
    mkdir -p "$dir/$key.src" "$dir/$key" &&
    git -C "$top" archive --format=tar HEAD | (cd "$dir/$key.src" && tar -xf -) &&
    (cd "$dir/$key.src" && cargo build --quiet --locked --package xtask --target-dir "$dir/target") &&
    cp "$dir/target/debug/xtask" "$program.$$" &&
    mv "$program.$$" "$program"
  built=$?
  rm -rf "${dir:?}/${key:?}.src"
  [ "$built" -eq 0 ] || : >"$dir/$key.failed"
  return "$built"
}

# Says in `$state` what became of the program's build, and in `$brief` the
# same without a path or a line of the log; starts the build behind the shim
# when nothing stands in its way, with its output in a file so that the
# harness does not wait on it.
behind() {
  mend="\`sh .claude/hooks/hook.sh build\` builds it and waits"
  if [ -z "$cache" ]; then
    brief="Its build could not be started: neither \`XDG_CACHE_HOME\` nor \`HOME\` is set, so there is no folder to build it in."
    state=$brief
  elif ! command -v cargo >/dev/null 2>&1; then
    brief="Its build could not be started: \`cargo\` is not on \`PATH\`."
    state=$brief
  elif ! mkdir -p "$dir" 2>/dev/null || ! [ -w "$dir" ]; then
    brief="Its build could not be started: the cache folder cannot be written."
    state="Its build could not be started: the folder \`$dir\` cannot be written."
  elif [ -e "$dir/$key.failed" ]; then
    last=
    [ -r "$log" ] && while IFS= read -r line; do [ -n "$line" ] && last=$line; done <"$log"
    brief="Its build failed."
    state="Its build failed, and its log, \`$log\`, ends with this line: $last Once what the log names is mended, $mend."
  elif mkdir "$dir/$key.lock" 2>/dev/null; then
    (
      build </dev/null >"$log" 2>&1
      rmdir "${dir:?}/${key:?}.lock"
    ) &
    brief="Its build was started behind this call."
    state="Its build was started behind this call, and writes to \`$log\`; $mend."
  elif [ -n "$(find "$dir/$key.lock" -maxdepth 0 -mmin +30 2>/dev/null)" ]; then
    rmdir "${dir:?}/${key:?}.lock" 2>/dev/null
    brief="Its build stopped half way."
    state="Its build stopped half way; $mend."
  else
    brief="Its build is running."
    state="Its build is running, and writes to \`$log\`; $mend."
  fi
}

if [ "$event" = build ]; then
  [ -x "$program" ] && echo "The program is built: $program" && exit 0
  if [ -z "$cache" ]; then
    echo "hook.sh: neither \`XDG_CACHE_HOME\` nor \`HOME\` is set, so there is no folder to build the program in." >&2
    exit 1
  fi
  build && echo "Built $program"
  exit $?
fi

if [ ! -x "$program" ]; then
  behind
  missing="the repository's tool is not built for this checkout."
  judges="A line is judged when it holds \`git\` with \`push\`, with a word that opens with \`--no-v\`, or with \`commit\` and a short option that has an \`n\`; \`cargo\` with \`test\`, \`t\` or \`nextest\`; \`cargo\` or \`xtask\` with \`verify\` and \`--all\`; or \`hooksPath\`; the description of a call is read with its command. Every other line goes ahead meanwhile, \`cargo xtask verify --fast\` and \`--tests\` among them, and so does a commit whose message is given in a file, as in \`git commit -F <file>\`."
  case $event in
  start)
    echo "The hooks of this repository cannot judge yet: $missing $state Until it is there, a stop says that \`verify\` did not run, and a line that the guard judges is refused. $judges"
    exit 0
    ;;
  stop)
    told "\`verify\` did not run at this stop: $missing $brief Run \`cargo xtask verify --fast\` before you finish, and mend what it finds."
    ;;
  shell)
    echo "The guard could not start, so it refuses this line and does not pass it unjudged: $missing $state $judges" >&2
    exit 2
    ;;
  *)
    echo "The guard could not start, so it refuses this write and does not pass it unjudged: $missing $state A write in a session that a person attends goes ahead meanwhile." >&2
    exit 2
    ;;
  esac
fi

cd "$top" || exit 0

if [ "$event" = stop ]; then
  # The tool runs behind the shim, which ends it at the limit with a signal
  # that nothing else sends it; the lock it holds ends with it.
  printf '%s' "$payload" | "$program" hook stop --host claude &
  tool=$!
  (
    trap 'kill "$nap" 2>/dev/null; exit 0' TERM
    sleep "$limit" &
    nap=$!
    wait "$nap" && kill -s ALRM "$tool"
  ) >/dev/null 2>&1 &
  watch=$!
  trap 'kill "$tool" "$watch" 2>/dev/null; exit 143' HUP INT TERM
  wait "$tool"
  status=$?
  trap - HUP INT TERM
  kill "$watch" 2>/dev/null
  case $status in
  0) exit 0 ;;
  142) told "\`verify\` did not run to its end at this stop: it was ended after $limit s. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds." ;;
  *) told "\`verify\` did not run to its end at this stop: the program ended with status $status. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds." ;;
  esac
fi

printf '%s' "$payload" | "$program" hook "$event" --host claude
status=$?
[ "$status" -eq 0 ] && exit 0
[ "$event" = start ] && exit 0
echo "The guard ended with status $status and gave no answer, so it refuses this call and does not pass it unjudged. Run \`sh .claude/hooks/hook.sh build\` and make the call again; if it is refused again, report the line above." >&2
exit 2
