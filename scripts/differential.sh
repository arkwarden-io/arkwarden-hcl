#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Differential test: parses every .tf file under the given directories with this
# crate and with HashiCorp's own parser (oracle/), and fails on any difference in
# which files are valid or in what they contain: block types, labels, attribute
# names and expressions, and the line, column, offset (UTF-16) and byte of the
# start and end of every one of them. The oracle works out columns and offsets
# itself, so a position bug in this crate shows here.
#
# A file under tests/fixtures/valid must be accepted by HashiCorp's parser and
# a file under tests/fixtures/invalid must be rejected by it, so a fixture cannot
# silently stop testing what it is there for.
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
xargs -0 "$root/target/release/examples/dump" < "$work/files" | jq -S -c . > "$work/dump.jsonl"

# Known limits of the parser underneath (see the README): it rejects an object that
# repeats a key and anything nested more than 64 levels or with more than 128 chained
# binary operators, which Terraform's parser accepts. A file outside tests/fixtures
# that only this crate rejects, for one of those reasons, is set aside and counted.
jq -c -n --slurpfile hashicorp "$work/hashicorp.jsonl" '
  foreach inputs as $ours (-1; . + 1; [., $ours]) | . as [$i, $ours] | $hashicorp[$i] as $theirs |
  ($ours.error and ($theirs.error | not) and ($ours.file | test("(^|/)tests/fixtures/") | not) and
   ($ours.reason | test("redefined object key|nesting depth|chained binary operators"))) as $known |
  {skipped: $known, record: (if $known then $theirs else $ours | del(.reason) end)}' \
  "$work/dump.jsonl" > "$work/compared.jsonl"
jq -c .record "$work/compared.jsonl" > "$work/arkwarden.jsonl"
skipped=$(jq -s '[.[] | select(.skipped)] | length' "$work/compared.jsonl")

status=0
if ! diff "$work/hashicorp.jsonl" "$work/arkwarden.jsonl" > "$work/diff"; then
  echo "parsers disagree on $(grep -c '^<' "$work/diff") of $count files:" >&2
  grep '^<' "$work/diff" | sed 's/^< //' | jq -r .file | head -20 >&2
  # Show what differs in the first few: `<` is HashiCorp's parser, `>` is this crate.
  for n in $(awk 'NR == FNR { a[FNR] = $0; next } a[FNR] != $0 { print FNR }' "$work/hashicorp.jsonl" "$work/arkwarden.jsonl" | head -3); do
    sed -n "${n}p" "$work/hashicorp.jsonl" | jq -r .file >&2
    diff <(sed -n "${n}p" "$work/hashicorp.jsonl" | jq .) <(sed -n "${n}p" "$work/arkwarden.jsonl" | jq .) | head -20 >&2 || true
  done
  status=1
fi

jq -r 'select((.file | test("(^|/)tests/fixtures/valid/")) and .error) | .file' "$work/hashicorp.jsonl" > "$work/bad-valid"
if [ -s "$work/bad-valid" ]; then
  echo "fixtures under valid/ that HashiCorp's parser rejects:" >&2
  cat "$work/bad-valid" >&2
  status=1
fi
jq -r 'select((.file | test("(^|/)tests/fixtures/invalid/")) and (.error | not)) | .file' "$work/hashicorp.jsonl" > "$work/bad-invalid"
if [ -s "$work/bad-invalid" ]; then
  echo "fixtures under invalid/ that HashiCorp's parser accepts:" >&2
  cat "$work/bad-invalid" >&2
  status=1
fi

[ "$status" -eq 0 ] || exit 1
invalid=$(grep -c '"error":true' "$work/hashicorp.jsonl" || true)
echo "parsers agree on all $count files ($invalid invalid in both, $skipped set aside for known limits)"
