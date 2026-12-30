#!/usr/bin/env bash
set -euo pipefail

library_root="$(cd -- "$(dirname -- "$0")/.." && pwd)"
contract_root="${1:-${ARP_CONTRACT_PATH:-$library_root/../arp-contract}}"
expected_ref="$(cat "$library_root/contract.ref")"
actual_ref="$(git -C "$contract_root" rev-parse HEAD)"

if [[ ! "$expected_ref" =~ ^[0-9a-f]{40}$ || "$actual_ref" != "$expected_ref" ]]; then
    echo "Contract SHA mismatch: expected $expected_ref, found $actual_ref" >&2
    exit 2
fi
if [[ -n "$(git -C "$contract_root" status --porcelain --untracked-files=all --ignored)" ]]; then
    echo "Contract checkout must be clean, including ignored files" >&2
    exit 2
fi

echo "Contract revision: $actual_ref"
cd -- "$contract_root"
export PYTHONDONTWRITEBYTECODE=1
python3 tools/check_contract.py
python3 -m unittest discover -s tests -v
