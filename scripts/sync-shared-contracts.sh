#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$root/crates/hodei-hrn/tests/fixtures/shared"
cp "$root/contracts/shared/contract-cases.json" "$root/crates/hodei-hrn/tests/fixtures/shared/contract-cases.json"
cp "$root/contracts/shared/registry.json" "$root/crates/hodei-hrn/tests/fixtures/shared/registry.json"
echo "synced shared contracts into crates/hodei-hrn/tests/fixtures/shared/"
echo "note: hodei-authz keeps a manual copy at crates/hodei-authz/tests/fixtures/contract-cases.json (same schemaVersion/kind/source); sync it in the same change."
