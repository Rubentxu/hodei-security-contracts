#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
for name in contract-cases.json registry.json; do
  cmp "$root/contracts/shared/$name" "$root/crates/hodei-hrn/tests/fixtures/shared/$name" \
    || { echo "shared contract $name is out of sync; run scripts/sync-shared-contracts.sh" >&2; exit 1; }
done
echo "shared contracts are in sync"
