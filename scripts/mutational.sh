#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Mutation differential test: writes COUNT broken copies of the .tf files under the
# given directories (oracle/mutate, seeded, so a run can be repeated) and runs
# scripts/differential.sh over them. Most mutants are invalid; the point is that this
# crate and HashiCorp's parser must agree on which, and on what the rest contain.
#
#   scripts/mutational.sh SEED COUNT DIR [DIR...]
#
# Set MUTANTS_DIR to keep the mutants in that directory, to look at a failure.
#
# Needs cargo, go and jq.
set -euo pipefail
cd "$(dirname "$0")/.."
seed=$1
count=$2
shift 2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

(cd oracle && go build -o "$work/mutate" ./mutate)
: > "$work/files"
for dir in "$@"; do
  find "$dir" -name '*.tf' -type f -print0 >> "$work/files"
done
xargs -0 "$work/mutate" -seed "$seed" -count "$count" -out "${MUTANTS_DIR:-$work/mutants}" < "$work/files"
scripts/differential.sh "${MUTANTS_DIR:-$work/mutants}"
