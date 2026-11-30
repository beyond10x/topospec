#!/bin/sh
# Reads changed paths on stdin, one per line. Exits 0 when at least one path was given and every
# path matches a pattern of prose-paths.txt (beside this script, shell `case` glob syntax, one
# per line): a pull request changing only such paths skips the build and the tests. Exits 1
# otherwise, 2 when the pattern list is missing or empty.
set -eu

list="$(dirname -- "$0")/prose-paths.txt"
if [ ! -r "$list" ]; then
  echo "prose-only: cannot read $list" >&2
  exit 2
fi

set --
while IFS= read -r pattern || [ -n "$pattern" ]; do
  if [ -n "$pattern" ]; then set -- "$@" "$pattern"; fi
done < "$list"
if [ "$#" -eq 0 ]; then
  echo "prose-only: no pattern in $list" >&2
  exit 2
fi

count=0
while IFS= read -r path || [ -n "$path" ]; do
  if [ -z "$path" ]; then continue; fi
  count=$((count + 1))
  matched=no
  for pattern do
    case $path in
      $pattern) matched=yes; break ;;
    esac
  done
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
