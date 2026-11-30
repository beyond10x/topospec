#!/bin/sh
# Usage: sh ci/spec-diff.sh <from> <to> [<acknowledgements>]
#
# Compares the ESS specification <to> with <from> (`ess verify diff --fail-on breaking-or-unknown`,
# run in <to> so that its `requires:` pin decides the ess release) and exits with its status: 0
# when no breaking or unknown change is unacknowledged, 4 when one is, 1 on a refused input.
#
# <acknowledgements> (`task spec-diff` passes spec/acknowledgements.yaml) is read only when the
# comparison fails at 4; a file that is absent counts as none. It is the
# `ess-diff-acknowledgements/1` JSON document with YAML comment lines: each acknowledged id is
# preceded by a line starting with `#` that gives the reason it was reviewed and accepted. The
# comment lines are removed and the rest is given to ess, which refuses digests of another pair of
# revisions (design § 22 R20). An acknowledged id without a reason line is refused here, exit 1.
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

previous=
unreasoned=0
while IFS= read -r line || [ -n "$line" ]; do
  stripped=$(printf "%s\n" "$line" | sed "s/^[[:space:]]*//; s/[[:space:]]*\$//; s/,\$//")
  if [ -z "$stripped" ]; then continue; fi
  case $stripped in
    \"*\":*) ;;
    \"*\")
      case $previous in
        \#*[![:space:]\#]*) ;;
        *)
          echo "spec-diff: $acks acknowledges $stripped without a reason: write it on a # line above the id"
          unreasoned=1
          ;;
      esac
      ;;
  esac
  previous=$stripped
done < "$acks"
if [ "$unreasoned" -ne 0 ]; then
  exit 1
fi

echo "spec-diff: with the acknowledgements of $acks"
sed '/^[[:space:]]*#/d' "$acks" |
  ess verify diff --from "$from" --to . --fail-on breaking-or-unknown --acknowledgements /dev/stdin
