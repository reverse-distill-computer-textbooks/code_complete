#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/code-complete.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
python3 quotes.py >"$tmp/python.txt"
rustc --edition=2021 -D warnings quotes.rs -o "$tmp/quotes"
"$tmp/quotes" >"$tmp/rust.txt"
diff -u "$tmp/python.txt" "$tmp/rust.txt"
cat "$tmp/python.txt"
