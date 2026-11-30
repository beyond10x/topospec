#!/bin/sh
# Usage: sh ci/spec-diff.sh <from> <to> [<acknowledgements>]
#
# Compares the ESS specification <to> with <from> (`ess verify diff --fail-on breaking-or-unknown`,
# run in <to> so that its `requires:` pin decides the ess release) and exits with its status: 0
# when no breaking or unknown change is unacknowledged, 4 when one is, 1 on a refused input.
# `task spec-diff` runs it through ci/spec-diff-baseline.sh, which chooses <from>.
#
# <acknowledgements> (`task spec-diff` passes spec/acknowledgements.yaml) is read only when the
# comparison fails at 4; a file that is absent counts as none. It is the
# `ess-diff-acknowledgements/1` JSON document with YAML comment lines, in one layout (design § 22
# R20 (3)); every other layout is refused here, exit 1, naming the line:
#
#   # Any comment lines and blank lines outside the acknowledged list.
#   {
#     "format": "ess-diff-acknowledgements/1",
#     "before": "<spec digest>",
#     "after": "<spec digest>",
#     "acknowledged": [
#       # The reason the change was reviewed and accepted, on the line directly above its id.
#       "<id>",
#       # The reason for the next id.
#       "<id>"
#     ]
#   }
#
# The members are one `"key": "value"` line each, with no escape in a string; the key line of the
# list ends with `[`; inside the list every line is a comment, blank, one quoted id with at most a
# comma, or the closing `]` on its own line. An id without a reason line directly above it is
# refused. The comment lines are then removed and the rest is given to ess, which refuses digests
# of another pair of revisions.
set -eu

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
  echo "usage: sh ci/spec-diff.sh <from> <to> [<acknowledgements>]" >&2
  exit 1
fi
from=$(cd -- "$1" && pwd)
to=$(cd -- "$2" && pwd)
acks=
if [ "$#" -eq 3 ] && [ -e "$3" ]; then
  acks=$(cd -- "$(dirname -- "$3")" && pwd)/$(basename -- "$3")
fi
cd -- "$to"

status=0
ess verify diff --from "$from" --to . --fail-on breaking-or-unknown || status=$?
if [ "$status" -ne 4 ]; then
  if [ "$status" -eq 0 ] && [ -n "$acks" ]; then
    echo "spec-diff: nothing to acknowledge, so $acks is not read; remove it when its change has landed"
  fi
  exit "$status"
fi
if [ -z "$acks" ]; then
  echo "spec-diff: acknowledge each reviewed change above in spec/acknowledgements.yaml, with its reason (ci/spec-diff.sh)"
  exit 4
fi

refused=0
refuse() {
  echo "spec-diff: $acks line $n: $1"
  refused=1
}

# Sets $t to $1 without its leading and trailing white space.
trim() {
  t=${1#"${1%%[![:space:]]*}"}
  t=${t%"${t##*[![:space:]]}"}
}

# A JSON string on one line, with no quote or backslash inside it.
plain_string() {
  case $1 in
    \"*\") ;;
    *) return 1 ;;
  esac
  inner=${1#\"}
  inner=${inner%\"}
  case $inner in
    *[\"\\]*) return 1 ;;
  esac
}

n=0
state=start
seen=" "
previous=
while IFS= read -r line || [ -n "$line" ]; do
  n=$((n + 1))
  trim "$previous"
  above=$t
  previous=$line
  trim "$line"
  s=$t
  case $s in
    '' | \#*) continue ;;
  esac
  case $state in
    start)
      if [ "$s" = "{" ]; then
        state=members
      else
        refuse "the document opens with { on a line of its own"
      fi
      ;;
    members)
      if [ "$s" = "}" ]; then
        state=end
        continue
      fi
      case $s in
        \"*\":*) ;;
        *)
          refuse "each member is one \"key\": \"value\" line"
          continue
          ;;
      esac
      trim "${s%%:*}"
      key=$t
      trim "${s#*:}"
      value=$t
      case $seen in
        *" $key "*)
          refuse "a second $key member"
          continue
          ;;
      esac
      case $key in
        \"format\" | \"before\" | \"after\")
          seen="$seen$key "
          if ! plain_string "${value%,}"; then
            refuse "$key has one string value, with no escape, on its own line"
          fi
          ;;
        \"acknowledged\")
          seen="$seen$key "
          case $value in
            \[) state=list ;;
            \[*\"*)
              refuse "an id on the line of the \"acknowledged\" key stands without a reason: end the line with [ and write each id on a line of its own, below a # line with its reason"
              ;;
            *)
              refuse "the line of the \"acknowledged\" key ends with [, and the closing ] stands on a line of its own"
              ;;
          esac
          ;;
        *)
          refuse "an unknown member $key: the members are \"format\", \"before\", \"after\" and \"acknowledged\", their keys written without escapes"
          ;;
      esac
      ;;
    list)
      case $s in
        \] | \],)
          state=members
          ;;
        \"*)
          quoted=${s#\"}
          quoted=\"${quoted%%\"*}\"
          case $above in
            \#*[![:space:]\#]*) ;;
            *)
              refuse "acknowledges $quoted without a reason: write it on a # line directly above the id"
              ;;
          esac
          if ! plain_string "${s%,}"; then
            refuse "one id per line, a quoted id with at most a comma after it, and the closing ] on a line of its own"
          fi
          ;;
        *)
          refuse "inside the \"acknowledged\" list each line is a # reason, one quoted id, or the closing ]"
          ;;
      esac
      ;;
    end)
      refuse "nothing follows the closing } of the document"
      ;;
  esac
done < "$acks"
case $state in
  start) refuse "the file holds no document" ;;
  members | list) refuse "the document ends without its closing } on a line of its own" ;;
esac
case $seen in
  *" \"acknowledged\" "*) ;;
  *) refuse "the document has no \"acknowledged\" list" ;;
esac
if [ "$refused" -ne 0 ]; then
  exit 1
fi

echo "spec-diff: with the acknowledgements of $acks"
sed '/^[[:space:]]*#/d' "$acks" |
  ess verify diff --from "$from" --to . --fail-on breaking-or-unknown --acknowledgements /dev/stdin
