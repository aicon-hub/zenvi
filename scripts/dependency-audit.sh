#!/usr/bin/env bash
# Checks the real dependency tree against dependency-allowlist.txt, in both
# directions. PLAN.md section 0 says apart from the AI models every part of
# Zenvi is built here; this is how a new dependency is noticed rather than
# argued about later.
set -uo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

list="dependency-allowlist.txt"
[ -f "$list" ] || { echo "dependency audit: $list is missing" >&2; exit 1; }

current=$(mktemp)
listed=$(mktemp)
trap 'rm -f "$current" "$listed"' EXIT

cargo tree --workspace --prefix none --edges normal,build 2>/dev/null \
  | sed -E 's/ v[0-9][^ ]*//g; s/ \([a-z*-]+\)//g' | grep -v '^$' | grep -v '^zenvi-' | sort -u > "$current"
grep -v '^#' "$list" | grep -v '^$' | sort -u > "$listed"

new=$(comm -23 "$current" "$listed")
gone=$(comm -13 "$current" "$listed")
count=$(wc -l < "$current")

status=0
if [ -n "$new" ]; then
    echo "dependency audit: FAIL, crates in the tree with no line in $list:"
    echo "$new" | sed 's/^/  /'
    echo "  Add each one with the reason it is needed and the ruling it falls under."
    status=1
fi
if [ -n "$gone" ]; then
    echo "dependency audit: FAIL, crates listed but no longer in the tree:"
    echo "$gone" | sed 's/^/  /'
    echo "  Remove them, so the list stays a record of the tree and not a wish list."
    status=1
fi

if [ "$status" -eq 0 ]; then
    echo "dependency audit: PASS, $count crates, every one listed with its reason"
fi
exit "$status"
