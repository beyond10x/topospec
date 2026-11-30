#!/bin/sh
# Reads changed paths on stdin, one per line. Exits 0 when at least one path was given and every
# path matches a pattern of prose-paths.txt (beside this script, shell `case` glob syntax, one
# per line) and no line `!<pattern>` of it: a pull request changing only such paths skips the
# build and the tests. A line `!<pattern>` names files a test reads, which are never prose. A `*`
# of a `case` pattern matches `/` too, so `!fixtures/*` holds every path under fixtures/, at any
# depth.
# Exits 1 otherwise, 2 when the pattern list is missing or holds no pattern.
set -eu

list="$(dirname -- "$0")/prose-paths.txt"
if [ ! -r "$list" ]; then
  echo "prose-only: cannot read $list" >&2
  exit 2
fi

patterns=0
while IFS= read -r line || [ -n "$line" ]; do
  case $line in
    '' | '!'*) ;;
    *) patterns=$((patterns + 1)) ;;
  esac
done < "$list"
if [ "$patterns" -eq 0 ]; then
  echo "prose-only: no pattern in $list" >&2
  exit 2
fi

count=0
while IFS= read -r path || [ -n "$path" ]; do
  if [ -z "$path" ]; then continue; fi
  count=$((count + 1))
  matched=no
  read_by_tests=no
  while IFS= read -r line || [ -n "$line" ]; do
    case $line in
      '') ;;
      '!'*)
        pattern=${line#!}
        case $path in
          $pattern) read_by_tests=yes ;;
        esac
        ;;
      *)
        case $path in
          $line) matched=yes ;;
        esac
        ;;
    esac
  done < "$list"
  if [ "$read_by_tests" = yes ]; then
    echo "prose-only: $path is read by the tests"
    exit 1
  fi
  if [ "$matched" = no ]; then
    echo "prose-only: $path is not a planning or prose path"
    exit 1
  fi
done

if [ "$count" -eq 0 ]; then
  echo "prose-only: no changed path"
  exit 1
fi
echo "prose-only: all $count changed paths are planning or prose paths"
