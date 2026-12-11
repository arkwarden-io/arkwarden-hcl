#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Differential test: parses every .tf file under the given directories with this
# crate and with HashiCorp's own parser (oracle/), and fails on any difference in
# block types, labels, attribute names or the byte range of any of them. Both
# parsers must also agree on which files are invalid.
#
#   scripts/differential.sh DIR [DIR...]
#
# Needs cargo, go and jq.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

(cd oracle && go build -o "$work/oracle" .)
cargo build --quiet --locked --release --example dump

: > "$work/files"
for dir in "$@"; do
  find "$dir" -name '*.tf' -type f -print0 >> "$work/files"
done
count=$(tr -cd '\0' < "$work/files" | wc -c)
if [ "$count" -eq 0 ]; then
  echo "no .tf files found" >&2
  exit 1
fi

xargs -0 "$work/oracle" < "$work/files" | jq -S -c . > "$work/hashicorp.jsonl"
xargs -0 "$root/target/release/examples/dump" < "$work/files" | jq -S -c . > "$work/arkwarden.jsonl"

if ! diff "$work/hashicorp.jsonl" "$work/arkwarden.jsonl" > "$work/diff"; then
  echo "parsers disagree on $(grep -c '^<' "$work/diff") of $count files:" >&2
  grep '^<' "$work/diff" | sed 's/^< //' | jq -r .file | head -20 >&2
  exit 1
fi
invalid=$(grep -c '"error":true' "$work/hashicorp.jsonl" || true)
echo "parsers agree on all $count files ($invalid invalid in both)"
