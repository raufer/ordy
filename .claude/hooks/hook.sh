#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# The one shim of every hook that `.claude/settings.json` names:
# `hook.sh stop|shell|edit|start`, with the harness's input on standard
# input, `hook.sh build` by hand, and `hook.sh behind`, which the shim starts
# behind a call to build the program. Every decision is the tool's,
# `cargo xtask hook <event> --host claude` (`tools/xtask/src/hook/`). The shim
# holds only what the tool cannot do for itself: answer a call that no
# decision could refuse without starting a program, find the built program,
# start its build, and speak when it is not there.
#
# The program is never built or started through cargo while a hook answers.
# It is the one at `<cache>/ordy/xtask/<key>/xtask`, where `<cache>` is
# `$XDG_CACHE_HOME` or `~/.cache` and `<key>` is the two hashes git keeps for
# `tools/xtask` and `Cargo.lock` at `HEAD`: one build serves every checkout of
# the machine at those sources. Where no cache folder is set, or the one set
# cannot be written, it is built under the checkout's own build folder,
# `target/xtask/hook`, as the stop's lock is kept there. It is built from an
# export of that commit, never from the working tree, so that no change in
# the tree stands in the way of its build.
#
# No state leaves an agent unable to mend it. A line is refused here only when
# the guard would judge it: its words hold all that one refusal needs, as
# `judged` below says. So staging, a stash, a read of any file, `cargo build`,
# `cargo fmt --all`, `cargo xtask verify --fast`, a line that ends in
# `| tail -n 20`, `sh .claude/hooks/hook.sh build` and a commit start no
# program and pass, with the program there or not. With the program missing
# only a judged line is refused, and its refusal says which lines are judged
# and which go ahead. A commit whose message holds `push`, or `gh` with
# `merge`, `review` or `api`, is judged: with the program missing it passes
# with its message in a file, `git commit -F <file>`, and the refusal says
# so. Of a shell call
# the command alone is tested, as `called` below finds it: its description
# decides nothing. A call in which the script finds no one command, or whose
# command holds an escape that it does not read, is handed to the program
# untested, which decides.
#
# `hook.sh stop` takes two more words, which the harness's table does not
# give: the stop's time limit and its grace, in seconds. A test gives them,
# so that it need not wait a hundred seconds. They are words that the script
# is started with, and never words of its input: nothing that a call or a
# stop says moves them.
#
# The text of the input is only matched and handed on: no part of it is run.

event=${1:-}

# The time limit of a stop, in seconds by the clock or by the naps of the
# watch below, whichever says more, and how many seconds after it a program
# that has not ended is ended for good: 100 and 5, unless the script is
# started with others. The harness's own limit for the hook, in
# `.claude/settings.json`, is fifteen seconds above their sum, and is the
# only one where the watch below cannot tell that the program is still the
# script's own, or cannot read the clock: where `ps` or `date` is missing or
# gives no answer.
limit=${2:-100}
grace=${3:-5}

# The longest input, in characters, that the first test reads. Under some
# shells the test's cost grows with the square of the input, and the harness
# gives a guard ten seconds, so a longer input is handed to the program
# without the test: with the program there it is judged by it, and with the
# program missing it is refused, with this as its reason.
most=8192

# The blanks that the shell starts with: a space, a tab and a line feed.
blanks=$IFS
feed='
'
# shellcheck disable=SC2089
quote='"'
tick="'"
open='{'
shut='}'

# Standard input, whole, read by the shell itself: no program starts.
payload=
if [ "$event" != build ] && [ "$event" != behind ]; then
  while IFS= read -r line || [ -n "$line" ]; do
    payload="$payload$line$feed"
  done
fi

# Finds the command of a shell call, into `$text`, and returns 0: the one
# string that the input gives as the value of the one key `command` that
# stands directly inside `tool_input`, with its escapes taken off.
#
# The input is read in two steps, each of them one cut by the shell itself
# and one walk over the pieces, with no function called in the walk, so that
# the cost grows with the input and no faster. First it is cut at every
# backslash, and each escape of JSON is taken off as the shell would read
# what it stands for: an escape for a blank becomes a blank, and an escaped
# quote a single quote. An escaped backslash becomes a backslash and `-`, a
# mark that `plain` takes off the command, with the line feed after it when
# one follows, which joins two lines; and an escape of a character by its
# number, `\u`, stands for a character that the script does not work out,
# and stays as `\u`. No other backslash is left. Then the input is cut at every
# quote that is left, so that its strings come in turn, each with what
# stands between it and the next. A string is a key when a colon follows it.
# `$depth` says how deep each stands: in what stands between two strings,
# each `{` and `[` opens a level and each `}` and `]` closes one, and
# `$inside` says when `tool_input` has closed.
#
# In every other shape it returns 1, and the program is then started and
# decides: an escape that JSON does not have; an input that does not open
# with one `{` or does not end where that closes; no `tool_input` at the top
# that is an object, or more than one; no `command` in it, more than one, or
# one whose value is no string; a key written with a backslash; between two
# strings, a character that JSON does not put there, a colon or a comma
# where it puts none, more than 64 characters with a bracket among them, or
# a level closed that was not opened; and anything but blanks after the
# input's end. So does a command that holds `\u`, with `$unread` set to say
# so. This is no check that the input is JSON: an input that the harness did
# not write may pass here and be refused by the program, never the other way
# round. Blanks may hide a comma or a colon that stands out of place, and a
# key other than `command` may lack its value. Nothing is run: the text is
# only cut and joined again.
called() {
  flat=$payload
  case $payload in
  *\\*)
    # shellcheck disable=SC2141
    IFS=\\
    set -f
    # shellcheck disable=SC2086
    set -- $payload
    set +f
    IFS=$blanks
    flat=${1-}
    [ $# -gt 0 ] && shift
    escape=yes
    after=no
    for field; do
      if [ "$escape" = no ]; then
        flat=$flat$field
        escape=yes
        [ -n "$field" ] && after=no
        continue
      fi
      # shellcheck disable=SC2089
      case $field in
      '')
        flat="$flat\\-"
        escape=no
        after=yes
        continue
        ;;
      n*) if [ "$after" = yes ]; then flat=$flat${field#?}; else flat="$flat ${field#?}"; fi ;;
      [trbf]*) flat="$flat ${field#?}" ;;
      \"*) flat="$flat'${field#?}" ;;
      u????*) flat="$flat\\u${field#?????}" ;;
      /*) flat=$flat$field ;;
      *) return 1 ;;
      esac
      after=no
    done
    ;;
  esac
  IFS=$quote
  set -f
  # shellcheck disable=SC2086,SC2090
  set -- $flat
  set +f
  IFS=$blanks
  case ${1-} in
  *[!$open$blanks]* | *"$open"*"$open"*) return 1 ;;
  *"$open"*) ;;
  *) return 1 ;;
  esac
  shift
  depth=1
  tools=0
  keys=0
  inside=no
  value=no
  string=
  after=string
  for field; do
    if [ "$after" = string ]; then
      string=$field
      after=between
      continue
    fi
    after=string
    # What stands between two strings: a character that is no blank; a
    # colon only as its first; no comma after a colon, a comma or an opening
    # bracket, and none before a closing one; of letters, those of `true`,
    # `false` and `null`, and a number's `e` and `E`.
    case $field in
    *[!]:,{}[${blanks}0-9aeflnrstuE.+-]* | *[!$blanks]*:* | *[,:[$open],* | *,[]$shut]*) return 1 ;;
    *[!$blanks]*) ;;
    *) return 1 ;;
    esac
    [ "$depth" -gt 0 ] || return 1
    if [ "$value" = next ]; then
      command=$string
      value=found
    fi
    case $field in
    *:*)
      case $string in
      *\\*) return 1 ;;
      esac
      if [ "$depth" -eq 1 ] && [ "$string" = tool_input ]; then
        tools=$((tools + 1))
        case $field in
        *[!:$open$blanks]* | *"$open"*"$open"*) return 1 ;;
        *"$open"*) inside=yes ;;
        *) return 1 ;;
        esac
      elif [ "$depth" -eq 2 ] && [ "$inside" = yes ] && [ "$string" = command ]; then
        keys=$((keys + 1))
        case $field in
        *[!:$blanks]*) return 1 ;;
        esac
        value=next
      fi
      ;;
    esac
    case $field in
    *[][{}]*)
      [ "${#field}" -le 64 ] || return 1
      while [ -n "$field" ]; do
        tail=${field#?}
        case ${field%"$tail"} in
        "$open" | '[')
          [ "$depth" -gt 0 ] || return 1
          depth=$((depth + 1))
          ;;
        '}' | ']')
          depth=$((depth - 1))
          if [ "$inside" = yes ] && [ "$depth" -lt 2 ]; then inside=closed; fi
          ;;
        [!$blanks]) [ "$depth" -gt 0 ] || return 1 ;;
        esac
        field=$tail
      done
      ;;
    esac
  done
  [ "$after" = string ] && [ "$depth" -eq 0 ] && [ "$tools$keys$value" = 11found ] || return 1
  case $command in
  *\\u*)
    unread=escape
    return 1
    ;;
  esac
  text=$command
  return 0
}

# Takes `$text`, a command as `called` leaves it, plain, into `$plain`: the
# mark of each escaped backslash is taken off, then every quote, and with a
# quote the `$` before it, which opens `$'…'` and `$"…"`. Nothing is run: the
# text is only cut and joined again.
plain() {
  plain=$text
  case $plain in
  *\\*)
    # shellcheck disable=SC2141
    IFS=\\
    set -f
    # shellcheck disable=SC2086
    set -- $plain
    set +f
    IFS=$blanks
    plain=${1-}
    [ $# -gt 0 ] && shift
    for field; do plain=$plain${field#-}; done
    ;;
  esac
  case $plain in
  *\'*)
    IFS=\'
    set -f
    # shellcheck disable=SC2086
    set -- $plain
    set +f
    IFS=$blanks
    plain=
    for field; do plain="$plain${field%\$}"; done
    ;;
  esac
}

# Whether `$text` is judged: the same test as `judged` of
# `tools/xtask/src/hook/shell/plain.rs`, every part of it made on the plain
# text. The text is cut into words at blanks and at `;|&(){}` and at a
# backtick, `<`, `>`, `,`, `:` and `$`. A program is named by a word alone or
# as the last part of a path, in any case of letters; `git-push` names git
# and its command, and `cargo-nextest` names cargo. The input is judged when
# its words hold all that one refusal needs: `git` and `push` or `send-pack`;
# `git` and a word that opens with `--no-v`; `git`, `commit` or `am`, and one
# dash and then letters with an `n` among them; `git` and a word that holds
# `alias.`, `include.` or `includeif.`; `cargo` and one of `test`, `t`,
# `nextest` and `llvm-cov`; `cargo` or `xtask`, with `verify` and `--all`;
# `gh` and one of `merge`, `review` and `api`; or when a word holds
# `hookspath` in any case of letters, `GIT_CONFIG_GLOBAL` or
# `GIT_CONFIG_SYSTEM`.
judged() {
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
  config=no
  gh=no
  hand=no
  for word; do
    base=${word##*/}
    case $base in
    [Gg][Ii][Tt]) git=yes ;;
    [Gg][Ii][Tt]-*)
      git=yes
      case ${base#????} in
      [Pp][Uu][Ss][Hh] | [Ss][Ee][Nn][Dd]-[Pp][Aa][Cc][Kk]) push=yes ;;
      [Cc][Oo][Mm][Mm][Ii][Tt] | [Aa][Mm]) commit=yes ;;
      esac
      ;;
    [Cc][Aa][Rr][Gg][Oo] | [Cc][Aa][Rr][Gg][Oo]-[Nn][Ee][Xx][Tt][Ee][Ss][Tt]) cargo=yes ;;
    [Xx][Tt][Aa][Ss][Kk]) xtask=yes ;;
    [Gg][Hh]) gh=yes ;;
    esac
    case $word in
    push | send-pack) push=yes ;;
    commit | am) commit=yes ;;
    test | t | nextest | llvm-cov) tests=yes ;;
    verify) verify=yes ;;
    --all) all=yes ;;
    merge | review | api) hand=yes ;;
    --no-v*) skip=yes ;;
    -n* | -[!-]*n*) short=yes ;;
    esac
    case $word in
    *[Hh][Oo][Oo][Kk][Ss][Pp][Aa][Tt][Hh]* | *GIT_CONFIG_GLOBAL* | *GIT_CONFIG_SYSTEM*) return 0 ;;
    *[Aa][Ll][Ii][Aa][Ss].* | *[Ii][Nn][Cc][Ll][Uu][Dd][Ee].* | *[Ii][Nn][Cc][Ll][Uu][Dd][Ee][Ii][Ff].*) config=yes ;;
    esac
  done
  [ "$git$push" = yesyes ] && return 0
  [ "$git$skip" = yesyes ] && return 0
  [ "$git$commit$short" = yesyesyes ] && return 0
  [ "$git$config" = yesyes ] && return 0
  [ "$cargo$tests" = yesyes ] && return 0
  [ "$verify$all" = yesyes ] && [ "$cargo$xtask" != nono ] && return 0
  [ "$gh$hand" = yesyes ] && return 0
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
shell)
  # Whether the input is longer than `$most`, told by a pattern of that
  # many characters, the line feed that ends it here and one more, so that
  # a long input is not counted whole. `$unread` says why a call is handed
  # to the program untested: it is long, its command holds an escape that
  # the script does not read, or the script finds no one command in it.
  some='????????'
  for twice in 1 2 3 4 5 6 7 8 9 10; do some=$some$some; done
  unread=
  case $payload in
  $some??*) unread=long ;;
  esac
  if [ -z "$unread" ]; then
    if called; then
      judged || exit 0
    else
      unread=${unread:-shape}
    fi
  fi
  ;;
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
  case $limit$grace in
  *[!0-9]*)
    echo "hook.sh: \`stop\` takes its limit and its grace as two whole numbers of seconds." >&2
    exit 2
    ;;
  esac
  case $payload in
  *'"stop_hook_active":true'* | *'"stop_hook_active": true'*) exit 0 ;;
  esac
  ;;
start | build | behind) ;;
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
  behind) ;;
  *) echo "The guard refuses this call and does not pass it unjudged: $nowhere. Make the call in the checkout, with git on \`PATH\`." >&2 && exit 2 ;;
  esac
  exit 0
fi
top=$1
key=$2-$3

# Where the program is built and kept: the cache folder, or, where none is
# set or the one set cannot be written, the checkout's own build folder;
# `$why` then says which of the two it was.
cache=${XDG_CACHE_HOME:-${HOME:+$HOME/.cache}}
dir=$cache/ordy/xtask
own=$top/target/xtask/hook
why=
if [ -z "$cache" ]; then
  why="neither \`XDG_CACHE_HOME\` nor \`HOME\` is set"
elif [ -x "$dir/$key/xtask" ]; then
  :
elif ! mkdir -p "$dir" 2>/dev/null || ! [ -w "$dir" ]; then
  why="the cache folder \`$dir\` cannot be written"
fi
[ -n "$why" ] && dir=$own
program=$dir/$key/xtask
log=$dir/$key.log
lock=$dir/$key.lock

# Builds the program for `$key` into `$dir`, from an export of the commit, as
# the build numbered `$1`: its export is a folder of its own, so that no other
# build of these sources takes it away, and the program is moved into place
# whole. The folder that cargo builds in is shared, since cargo lets one
# build into it at a time. An export that a build left whose process is gone
# is removed first. No mark of a failed build is left beside a program.
build() {
  for left in "$dir/$key".*.src; do
    number=${left%.src}
    number=${number##*.}
    case $number in
    '' | *[!0-9]*) continue ;;
    esac
    kill -0 "$number" 2>/dev/null || rm -rf "${left:?}"
  done
  src=$dir/$key.$1.src
  rm -rf "${src:?}" "${dir:?}/${key:?}.failed" &&
    mkdir -p "$src" "$dir/$key" &&
    git -C "$top" archive --format=tar HEAD | (cd "$src" && tar -xf -) &&
    (cd "$src" && cargo build --quiet --locked --package xtask --target-dir "$dir/target") &&
    cp "$dir/target/debug/xtask" "$program.$1" &&
    mv "$program.$1" "$program"
  built=$?
  rm -rf "${src:?}" "${program:?}.${1:?}"
  [ "$built" -eq 0 ] || : >"$dir/$key.failed"
  [ -x "$program" ] && rm -f "${dir:?}/${key:?}.failed"
  return "$built"
}

# The lock of these sources' build is a folder that holds one folder, named
# by the number of the process that owns it. Says of a lock that stands, in
# `$owner`, what it holds, and in `$stale` whether it may change hands: its
# owner is gone, or it is more than 30 minutes old, whoever owns it. A build
# that still runs then is not disturbed, since each builds from a folder of
# its own. A lock that holds nothing may change hands once it is more than
# ten seconds old, whoever made it: its maker puts its own folder in it a
# few commands after it makes it. A lock that holds another name is judged
# by its age alone. A lock of this script's former form, which holds a file
# `owner`, is judged so and then never removed, and only a checkout that ran
# that form at these same sources can have left one.
judge() {
  owner=
  for entry in "$lock"/*; do
    [ -e "$entry" ] && owner=${entry##*/}
    break
  done
  stale=no
  case $owner in
  '') [ -z "$(find "$lock" -maxdepth 0 ! -newermt '10 seconds ago' 2>/dev/null)" ] || stale=yes ;;
  *[!0-9]*) ;;
  *) kill -0 "$owner" 2>/dev/null || stale=yes ;;
  esac
  [ "$stale" = yes ] || [ -z "$(find "$lock" -maxdepth 0 -mmin +30 2>/dev/null)" ] || stale=yes
}

# Takes the lock for the process numbered `$1`, and returns 0, or returns 1
# while another holds it. A lock that is free is made, and its owner's folder
# in it; a lock whose owner's folder cannot be made is removed again. A lock
# that may change hands does so by one rename, of its owner's folder to the
# taker's, which one taker alone can win. One that holds nothing, as another
# script's does, is claimed first, by a folder `claim` that one taker alone
# can make, and left alone where an owner has come meanwhile. A lock that
# holds the taker's own number is the taker's: the build that had that
# number is gone. Where that number's folder stands beside the owner's, it
# is removed before the rename, whole, since nothing but this script writes
# in a lock, so that the rename names a folder that is not there and does
# not move the owner's into it.
locked() {
  if mkdir "$lock" 2>/dev/null; then
    mkdir "$lock/$1" 2>/dev/null && return 0
    rmdir "$lock" 2>/dev/null
    return 1
  fi
  judge
  [ "$owner" = "$1" ] && return 0
  [ "$stale" = yes ] || return 1
  if [ -z "$owner" ]; then
    mkdir "$lock/claim" 2>/dev/null || return 1
    judge
    if [ "$owner" != claim ]; then
      rmdir "$lock/claim" 2>/dev/null
      return 1
    fi
  fi
  [ -e "$lock/$1" ] && rm -rf "${lock:?}/${1:?}"
  mv "$lock/$owner" "$lock/$1" 2>/dev/null
}

# Lets go of the lock where the process numbered `$1` owns it: its folder
# goes first, which fails where another took the lock over, and the lock
# after it, which fails where another's claim stands in it: the lock is
# then that taker's, and left to it.
unlock() {
  rmdir "$lock/$1" 2>/dev/null && rmdir "$lock" 2>/dev/null
  return 0
}

# Writes `$1` in `$quoted` as one word of a shell: between single quotes,
# with each single quote in it closed, escaped and opened again.
quoted() {
  rest=$1
  quoted=
  while :; do
    case $rest in
    *"$tick"*)
      quoted="$quoted${rest%%"$tick"*}$tick\\$tick$tick"
      rest=${rest#*"$tick"}
      ;;
    *) break ;;
    esac
  done
  quoted="$tick$quoted$rest$tick"
}

# What every message says of a lock that is held: where it is, and the one
# command that removes it, its path written as one word of a shell.
quoted "$lock"
held="under the lock \`$lock\`"
remove="\`rm -r $quoted\` removes the lock of a build that no longer runs"

# Returns 0 where the log can be written: it is opened for appending, by a
# command whose failed redirection does not end the shell, and nothing is
# written to it. Where it cannot, returns 1, and says in `$state` that the
# build could not be started, with the log's path as one word of a shell
# and why, and in `$brief` the same without the path.
writes() {
  { true; } 2>/dev/null >>"$log" && return 0
  unwritable="cannot be written"
  [ -d "$log" ] && unwritable="is a folder"
  quoted "$log"
  brief="Its build could not be started: its log $unwritable."
  state="Its build could not be started: its log, \`$quoted\`, $unwritable."
  return 1
}

# Says in `$state` what became of the program's build, and in `$brief` the
# same without a path or a line of the log; starts the build behind the shim
# when nothing stands in its way, with its output in a file so that the
# harness does not wait on it.
behind() {
  mend="\`sh .claude/hooks/hook.sh build\` builds it and waits"
  place=
  [ -n "$why" ] && place=" under the checkout's own build folder, since $why,"
  if ! command -v cargo >/dev/null 2>&1; then
    brief="Its build could not be started: \`cargo\` is not on \`PATH\`."
    state=$brief
  elif ! mkdir -p "$dir" 2>/dev/null || ! [ -w "$dir" ]; then
    brief="Its build could not be started: no folder to build it in can be written."
    state="Its build could not be started: $why, and the checkout's own build folder, \`$dir\`, cannot be written either."
  elif [ -e "$dir/$key.failed" ]; then
    last=
    [ -r "$log" ] && while IFS= read -r line; do [ -n "$line" ] && last=$line; done <"$log"
    brief="Its build failed."
    state="Its build failed, and its log, \`$log\`, ends with this line: $last Once what the log names is mended, $mend."
  else
    # The build is this script, started again with the word `behind`: a
    # process of its own, which takes the lock by its own number and says in
    # one word that it builds.
    took=$(/bin/sh "$0" behind </dev/null 2>/dev/null &)
    if [ "$took" = yes ]; then
      brief="Its build was started behind this call."
      state="Its build was started behind this call,$place and writes to \`$log\`; $mend."
    elif writes; then
      brief="Its build is running."
      state="Its build is running $held, and writes to \`$log\`; $mend, and $remove."
    fi
  fi
}

# The build that a call started behind itself. It takes the lock by its own
# number, and never by a number read from the lock. Where another build has
# left the program by the time it has the lock, or its log cannot be
# written, it lets go and builds nothing. It says in one word that it
# builds, and then takes every stream for its own: one that it shared with
# the hook would keep the harness waiting on the hook's answer until the
# build ends.
if [ "$event" = behind ]; then
  locked "$$" || exit 0
  if [ -x "$program" ] || ! writes; then
    unlock "$$"
    exit 0
  fi
  echo yes
  exec </dev/null >"$log" 2>&1
  build "$$"
  unlock "$$"
  exit 0
fi

# A build by hand takes the lock that a build behind a call takes, so that
# one build of these sources runs at a time: it waits for a build that is
# running, and builds only what that one did not leave. It says that the
# program was built only when its own cargo ended well and the program
# stands in place, and exits 1 otherwise, as it does, with what a call says,
# where the log cannot be written. Its output goes to the log, which a call
# that finds the lock held names, and is shown from there.
if [ "$event" = build ]; then
  [ -x "$program" ] && echo "The program is built: $program" && exit 0
  [ -n "$why" ] && echo "hook.sh: $why, so the program is built under the checkout's own build folder."
  if ! mkdir -p "$dir" 2>/dev/null || ! [ -w "$dir" ]; then
    echo "hook.sh: the folder to build the program in, \`$dir\`, cannot be written." >&2
    exit 1
  fi
  waits=no
  until locked "$$"; do
    [ "$waits" = no ] && echo "A build of these sources is running $held, and writes to \`$log\`; this one waits for it to end, and $remove."
    waits=yes
    sleep 1
  done
  trap 'unlock "$$"; exit 143' HUP INT TERM
  if [ -x "$program" ]; then
    unlock "$$"
    echo "The program is built: $program"
    exit 0
  fi
  if ! writes; then
    unlock "$$"
    echo "$state" >&2
    exit 1
  fi
  build "$$" >"$log" 2>&1
  built=$?
  unlock "$$"
  while IFS= read -r line || [ -n "$line" ]; do printf '%s\n' "$line"; done <"$log"
  [ "$built" -eq 0 ] && [ -x "$program" ] && echo "Built $program" && exit 0
  exit 1
fi

# A program that another build left while this call looked for it is there
# by now, and answers the call.
[ -x "$program" ] || behind
if [ ! -x "$program" ]; then
  missing="the repository's tool is not built for this checkout."
  judges="A line is judged when it holds \`git\` with \`push\` or \`send-pack\`, with a word that opens with \`--no-v\`, with \`commit\` or \`am\` and a short option that has an \`n\`, or with \`alias.\` or \`include.\`; \`cargo\` with \`test\`, \`t\`, \`nextest\` or \`llvm-cov\`; \`cargo\` or \`xtask\` with \`verify\` and \`--all\`; \`gh\` with \`merge\`, \`review\` or \`api\`; or \`hooksPath\`, \`GIT_CONFIG_GLOBAL\` or \`GIT_CONFIG_SYSTEM\`; and a call that the script does not read is handed to the program, so it is refused too: one of more than $most characters, one whose command holds \`\\u\`, and one in which it finds no one command. Every other line goes ahead meanwhile, \`cargo xtask verify --fast\` and \`--tests\` among them, and so does a commit whose message is given in a file, as in \`git commit -F <file>\`."
  case ${unread:-} in
  long) judges="This call holds more than $most characters, and one that long is handed to the program unread, so it is refused while the program is missing. Give its long part in a file, or make the call in parts." ;;
  escape) judges="This call's command holds \`\\u\`, an escape that the script does not read, so the call is handed to the program unread, and it is refused while the program is missing. Write the character itself, or put the command in a file and run that." ;;
  shape) judges="The script finds no one command in this call's input, so the call is handed to the program unread, and it is refused while the program is missing." ;;
  esac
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
  # The tool runs behind the shim, and a watch beside it. The stop's end
  # rests on no signal. Before each step of one second the watch looks
  # whether the process of the tool's number is still the tool, which is
  # when its parent is this shim: a number may be given to another process
  # once the tool has ended. Where it is not, or `ps` gives no answer, the
  # watch ends and sends nothing. The time that has passed is the larger of
  # what the clock says since the watch's first look and the number of naps
  # taken, so that a clock that goes back is bounded by the naps, and a nap
  # that runs long, as on a machine that is busy, by the clock: once `$limit`
  # seconds have passed, the watch sends the tool a signal that nothing else
  # sends it, and once `$grace` more have, to a tool that still lives, the
  # one signal that no program holds back; the lock that the tool holds ends
  # with it. A clock that jumps ahead is believed, and the tool is told at
  # once. The watch exits with what it did: 0 nothing, 1 the first signal, 2
  # the second; at each signal it writes in `$account` how many naps it had
  # taken, and at the second how many since the first, so that the stop says
  # how long the tool ran by the naps, and not by a clock that may have
  # jumped. A watch whose nap fails, or whose clock gives no number, cannot
  # tell the time, and ends.
  #
  # The shim waits for the tool and then for the watch, so that nothing it
  # started outlives the stop, and tells the watch nothing: a stop returns
  # within one step of its tool's end. A watch that is told needs a signal
  # that it answers while it waits, and one shell that runs this script may
  # end at such a signal with its nap left behind. Where `$account` gives no
  # number, the stop says the limit and the grace. The stop removes
  # `$account` however it ends: once it has read it, and when it is ended by
  # a signal.
  account=$dir/$key.$$.stop
  printf '%s' "$payload" | "$program" hook stop --host claude &
  tool=$!
  (
    did=0
    naps=0
    start=
    while :; do
      # shellcheck disable=SC2046
      set -- $(ps -o ppid= -p "$tool")
      [ "${1:-}" = "$$" ] || exit "$did"
      now=$(date +%s)
      start=${start:-$now}
      case ${start:-none}${now:-none} in
      *[!0-9]*) exit "$did" ;;
      esac
      passed=$((now - start))
      [ "$passed" -ge "$naps" ] || passed=$naps
      if [ "$did" -eq 0 ] && [ "$passed" -ge "$limit" ]; then
        kill -s ALRM "$tool"
        did=1
        sent=$naps
        printf '%s\n' "$sent" >"$account"
      elif [ "$did" -eq 1 ] && [ "$passed" -ge "$((limit + grace))" ]; then
        kill -s KILL "$tool"
        printf '%s %s\n' "$sent" "$((naps - sent))" >"$account"
        exit 2
      fi
      sleep 1 || exit "$did"
      naps=$((naps + 1))
    done
  ) >/dev/null 2>&1 &
  watch=$!
  trap 'kill "$tool" "$watch" 2>/dev/null; rm -f "$account"; exit 143' HUP INT TERM
  wait "$tool"
  status=$?
  trap - HUP INT TERM
  wait "$watch" 2>/dev/null
  did=$?
  if [ "$did" -ne 0 ]; then
    sent=
    later=
    { read -r sent later; } 2>/dev/null <"$account"
    rm -f "$account"
    case $sent in '' | *[!0-9]*) sent=$limit ;; esac
    case $later in '' | *[!0-9]*) later=$grace ;; esac
  fi
  [ "$status" -eq 0 ] && exit 0
  case $did in
  1) told "\`verify\` did not run to its end at this stop: it was ended after $sent s. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds." ;;
  2) told "\`verify\` did not run to its end at this stop: it did not end when it was told to after $sent s, and was ended $later s later. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds." ;;
  *) told "\`verify\` did not run to its end at this stop: the program ended with status $status. Run \`cargo xtask verify --fast\` before you finish, and mend what it finds." ;;
  esac
fi

printf '%s' "$payload" | "$program" hook "$event" --host claude
status=$?
[ "$status" -eq 0 ] && exit 0
[ "$event" = start ] && exit 0
echo "The guard ended with status $status and gave no answer, so it refuses this call and does not pass it unjudged. Run \`sh .claude/hooks/hook.sh build\` and make the call again; if it is refused again, report the line above." >&2
exit 2
