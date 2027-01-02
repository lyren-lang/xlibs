#!/usr/bin/env bash
# check.sh FILE...: check the types of each file with all that it imports, several at a time,
# and show what was said about those that are wrong.
#
# lyr check without a file checks everything in one go, but refuses a program that is larger
# than the checker takes at once. With a file it checks such a program module by module.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "${1:-}" = --one ]; then
  out=$("$(cat vendor/lyren/.work/boot-path)" check "$2" 2>&1) || { echo "$out"; exit 1; }
  exit
fi
jobs=$(getconf _NPROCESSORS_ONLN)
printf '%s\n' "$@" | xargs -n 1 -P "$jobs" tools/check.sh --one
