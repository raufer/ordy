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
# The program is never built or started through cargo here. It is the one at
# `<cache>/importa/xtask/<key>/xtask`, where `<cache>` is `$XDG_CACHE_HOME` or
# `~/.cache` and `<key>` is the two hashes git keeps for `tools/xtask` and
# `Cargo.lock` at `HEAD`: one build serves every checkout of the machine at
# those sources. When it is missing, its build starts in the background, and
# meanwhile a stop says that `verify` did not run, and a guard refuses.
#
# The text of the input is only matched and handed on: no part of it is run.

event=${1:-}

# The time limit of a stop, in seconds. The harness's own limit for the hook
# is above it, in `.claude/settings.json`.
limit=100

# Standard input, whole, read by the shell itself: no program starts.
payload=
if [ "$event" != build ]; then
  while IFS= read -r line || [ -n "$line" ]; do
    payload="$payload$line
"
  done
fi

# Whether the input holds a word that a refused command must hold: the same
# test as `judged` of `tools/xtask/src/hook/shell.rs`, whose tests read these
# lines.
judged() {
  case $payload in
  *push* | *commit* | *no-verify* | *[Hh][Oo][Oo][Kk][Ss][Pp][Aa][Tt][Hh]*) return 0 ;;
  esac
  case $payload in
  *cargo*) case $payload in *test*) return 0 ;; esac ;;
  esac
  case $payload in
  *xtask*) case $payload in *--all*) return 0 ;; esac ;;
  esac
  return 1
}

# What needs no program: a command that holds no judged word, a write in a
# session that counts as attended (the modes of `ATTENDED` in
# `tools/xtask/src/hook/claude.rs`, whose tests read these lines), and a stop
# that already went on once.
case $event in
shell) judged || exit 0 ;;
edit)
  case $payload in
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

# The checkout that the session works in, and the key of its tool. Outside a
# checkout that holds the tool at `HEAD`, no hook of this repository speaks.
found=$(git rev-parse --show-toplevel HEAD:tools/xtask HEAD:Cargo.lock 2>/dev/null) || exit 0
# Three lines from git, cut at line feeds alone and with no pattern expanded:
# the root, which may hold blanks, and two hashes.
old_ifs=$IFS
IFS='
'
set -f
# shellcheck disable=SC2086
set -- $found
set +f
IFS=$old_ifs
[ $# -eq 3 ] || exit 0
top=$1
key=$2-$3
cache=${XDG_CACHE_HOME:-${HOME:-}/.cache}/importa/xtask
program=$cache/$key/xtask

# Tells the agent at a stop what the tool is not there to say, in the form
# that `tools/xtask/src/hook/claude.rs` gives a `verify` that did not run:
# context for the stop, which holds nobody. The text is the shim's own, and
# holds no quote and no backslash.
told() {
  printf '{"hookSpecificOutput":{"additionalContext":"%s","hookEventName":"Stop"}}\n' "$1"
  exit 0
}

# Builds the program for `$key` from the committed sources, into the cache.
build() {
  if [ -n "$(git -C "$top" status --porcelain -- tools/xtask Cargo.lock 2>&1)" ]; then
    echo "hook.sh: \`tools/xtask\` or \`Cargo.lock\` differs from the commit, so the program that the commit names is not built from this tree. Commit or stash the difference, then run \`sh .claude/hooks/hook.sh build\`."
    return 1
  fi
  mkdir -p "$cache/$key" &&
    cd "$top" &&
    cargo build --quiet --locked --package xtask --target-dir "$cache/target" &&
    cp "$cache/target/debug/xtask" "$program.$$" &&
    mv "$program.$$" "$program"
}

# Starts the build and does not wait for it. Its output goes to a file, so
# that the harness does not wait on it either.
build_behind() {
  mkdir -p "$cache" 2>/dev/null || return 0
  (build </dev/null >"$cache/build.log" 2>&1 &)
}

if [ "$event" = build ]; then
  [ -x "$program" ] && { echo "The program is built: $program"; exit 0; }
  build && echo "Built $program"
  exit $?
fi

if [ ! -x "$program" ]; then
  build_behind
  missing="the repository's tool is not built for this checkout (\`$program\` is missing). Its build was started in the background and writes to \`$cache/build.log\`; \`sh .claude/hooks/hook.sh build\` builds it and waits."
  case $event in
  start)
    echo "The hooks of this repository cannot judge yet: $missing Until it is there, a stop says that \`verify\` did not run, and the commands that the guard judges are refused."
    exit 0
    ;;
  stop)
    told "\`verify\` did not run at this stop: the repository's tool is not built for this checkout. Its build was started in the background; \`sh .claude/hooks/hook.sh build\` builds it and waits. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds."
    ;;
  *)
    echo "The guard could not start, so it refuses this call and does not pass it unjudged: $missing Make the call again once the program is there." >&2
    exit 2
    ;;
  esac
fi

cd "$top" || exit 0

if [ "$event" = stop ]; then
  # The tool runs behind the shim, which ends it at the limit; the lock it
  # holds ends with it.
  printf '%s' "$payload" | "$program" hook stop --host claude &
  tool=$!
  (
    sleep "$limit"
    kill "$tool"
  ) >/dev/null 2>&1 &
  watch=$!
  trap 'kill "$tool" "$watch" 2>/dev/null; exit 143' HUP INT TERM
  wait "$tool"
  status=$?
  trap - HUP INT TERM
  kill "$watch" 2>/dev/null
  if [ "$status" -gt 128 ]; then
    told "\`verify\` did not run to its end at this stop: it was ended after $limit s. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds."
  fi
  exit "$status"
fi

printf '%s' "$payload" | "$program" hook "$event" --host claude
status=$?
[ "$status" -eq 0 ] && exit 0
[ "$event" = start ] && exit 0
echo "The guard ended with exit $status and gave no answer, so it refuses this call and does not pass it unjudged. Run \`sh .claude/hooks/hook.sh build\` and make the call again; if it is refused again, report the line above." >&2
exit 2
