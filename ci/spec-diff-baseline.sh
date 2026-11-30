#!/bin/sh
# Usage: sh ci/spec-diff-baseline.sh   (run inside the repository; `task spec-diff` runs it)
#
# Chooses the baseline of the spec diff (design § 22 R20 (2)), writes its spec/ into
# target/spec-baseline/ and runs ci/spec-diff.sh against spec/ with spec/acknowledgements.yaml.
#
# The baseline is the newest release tag reachable from HEAD: a tag <major>.<minor>.<patch> of
# digits only, newest by version; every other tag is ignored. Before the first release it is the
# merge base of HEAD with the target branch: origin/$GITHUB_BASE_REF on a pull request, else
# $SPEC_DIFF_TARGET, else origin/main. No merge base exits 1. A baseline without spec/ passes with
# a message: there is nothing to compare.
set -eu

ci=$(cd -- "$(dirname -- "$0")" && pwd)
cd -- "$(git rev-parse --show-toplevel)"

release=$(git tag --merged HEAD --sort=-version:refname | grep -E '^[0-9]+\.[0-9]+\.[0-9]+$' | sed -n 1p || true)
if [ -n "$release" ]; then
  base=$release
  echo "spec-diff: baseline: the newest release tag $base"
else
  if [ -n "${GITHUB_BASE_REF:-}" ]; then
    target="origin/$GITHUB_BASE_REF"
  elif [ -n "${SPEC_DIFF_TARGET:-}" ]; then
    target=$SPEC_DIFF_TARGET
  else
    target=origin/main
  fi
  if ! base=$(git merge-base HEAD "$target" 2>/dev/null); then
    echo "spec-diff: no merge base of HEAD with $target; fetch it, or name the target branch in SPEC_DIFF_TARGET"
    exit 1
  fi
  echo "spec-diff: no release tag; baseline: $base, the merge base of HEAD with $target"
fi

rm -rf target/spec-baseline
if ! git cat-file -e "$base:spec" 2>/dev/null; then
  echo "spec-diff: the baseline $base has no spec/; nothing to compare"
  exit 0
fi
mkdir -p target/spec-baseline
git archive --format=tar "$base:spec" | tar -x -C target/spec-baseline
exec sh "$ci/spec-diff.sh" target/spec-baseline spec spec/acknowledgements.yaml
