#!/usr/bin/env bash
# Selection by change (HSP-569 AC#6): run only the consumers a change
# affects. A contract change runs the shared collection in core and
# embedded; a local change runs only its own package tests and never
# demands the full provider matrix. grpc executes the representative
# subset over a simulated Cedar-backed transport against
# RemoteAuthorizationPort (--features hvp over defaults; the real
# HVP/tonic transport stays NOT_RUN). web-oidc has no authn fixture
# yet, so selecting it reports NOT_RUN bloqueado (exit 2) instead of
# pretending to execute.
#
# Usage:
#   scripts/run-shared-contracts.sh --profile core|embedded|grpc|web-oidc
#   scripts/run-shared-contracts.sh --ctr CTR-09
# Env: HODEI_AUTHZ_ROOT (default: ../hodei-authz relative to this repo;
# in a worktree layout point it at the checkout/worktree to test).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
authz_root="${HODEI_AUTHZ_ROOT:-$root/../hodei-authz}"

mode=""
value=""
while [ $# -gt 0 ]; do
  case "$1" in
    --profile) mode="profile"; value="${2:?--profile needs a value}"; shift 2 ;;
    --ctr) mode="ctr"; value="${2:?--ctr needs a value}"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 64 ;;
  esac
done
[ -n "$mode" ] || { echo "usage: $0 --profile core|embedded|grpc|web-oidc | --ctr CTR-xx" >&2; exit 64; }

run_in_authz() {
  if [ -d "$authz_root/crates/hodei-authz" ]; then
    (cd "$authz_root" && "$@")
  else
    echo "NOT_RUN: hodei-authz checkout not found at $authz_root (set HODEI_AUTHZ_ROOT)" >&2
    exit 2
  fi
}

case "$mode" in
  profile)
    case "$value" in
      core)
        (cd "$root" && cargo test --test shared_contracts)
        run_in_authz cargo test -p hodei-authz --test contract_cases
        ;;
      embedded)
        run_in_authz cargo test -p hodei-authz --test contract_cases
        ;;
      grpc)
        # Representative subset + transport/* failures over the simulated
        # transport (local+hvp). Real HVP/tonic transport: NOT_RUN.
        run_in_authz cargo test -p hodei-authz --features hvp --test contract_cases
        ;;
      web-oidc)
        echo "NOT_RUN bloqueado: the web-oidc profile needs the hodei-authn provider fixture and one reference IdP."
        echo "Unlock: land the authn contract fixture; then execute CTR-03/CTR-13 cases."
        exit 2
        ;;
      *) echo "unknown profile: $value (core|embedded|grpc|web-oidc)" >&2; exit 64 ;;
    esac
    ;;
  ctr)
    python3 - "$root/contracts/shared/registry.json" "$value" <<'PY'
import json, sys
registry = json.load(open(sys.argv[1], encoding="utf-8"))
want = sys.argv[2].upper()
entry = next((c for c in registry["contracts"] if c["id"] == want), None)
if entry is None:
    print(f"unknown contract: {want}", file=sys.stderr)
    sys.exit(64)
print(f"{entry['id']} initialStatus={entry['initialStatus']}")
for case_id in entry["cases"]:
    print(f"  case: {case_id}")
for profile in entry["profiles"]:
    print(f"  profile {profile['profile']}: {profile['status']}")
for command in entry["evidence"].get("commands", []):
    print(f"  evidence command: {command}")
if entry.get("unlockCondition"):
    print(f"  unlock: {entry['unlockCondition']}")
PY
    ;;
esac
