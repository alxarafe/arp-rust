#!/usr/bin/env bash
set -euo pipefail

library_root="$(cd -- "$(dirname -- "$0")/.." && pwd)"
contract_root="${1:-${ARP_CONTRACT_PATH:-$library_root/../arp-contract}}"
expected_ref="$(cat "$library_root/contract.ref")"
contract_root="$(cd -- "$contract_root" && pwd -P)"
if [[ "$(git -C "$contract_root" rev-parse --show-toplevel)" != "$contract_root" ]]; then
    echo "Contract path must be the repository root" >&2
    exit 2
fi
actual_ref="$(git -C "$contract_root" rev-parse HEAD)"
index_flags="$(git -C "$contract_root" ls-files -v)"
if grep -qE '^[a-zS] ' <<< "$index_flags"; then
    echo "Contract index contains hidden or sparse entries" >&2
    exit 2
fi

if [[ ! "$expected_ref" =~ ^[0-9a-f]{40}$ || "$actual_ref" != "$expected_ref" ]]; then
    echo "Contract SHA mismatch: expected $expected_ref, found $actual_ref" >&2
    exit 2
fi
if [[ -n "$(git -C "$contract_root" status --porcelain --untracked-files=all --ignored)" ]]; then
    echo "Contract checkout must be clean, including ignored files" >&2
    exit 2
fi

echo "Contract revision: $actual_ref"
image="${ARP_RUST_IMAGE:-arp-rust-dev:1.101.0}"
docker run --rm --pull=never --network none --user "$(id -u):$(id -g)" \
    -e HOME=/tmp -e PYTHONDONTWRITEBYTECODE=1 \
    -v "$library_root:/workspace:ro" -v "$contract_root:/contract:ro" \
    -w /contract "$image" sh -ec '
    cmp /workspace/contract.ref /opt/arp-validation/contract.ref
    cmp /workspace/scripts/contract-python-constraints.txt /opt/arp-validation/contract-python-constraints.txt
    cmp tools/requirements.txt /opt/arp-validation/requirements.txt
    python=/opt/arp-validation/venv/bin/python
    "$python" --version
    "$python" -m pip check
    "$python" -m pip freeze
    "$python" tools/check_contract.py
    "$python" -m unittest discover -s tests -v
'
cd -- "$contract_root"
if [[ "$(git rev-parse HEAD)" != "$expected_ref" ||
    -n "$(git status --porcelain --untracked-files=all --ignored)" ]]; then
    echo "Contract checkout changed during validation" >&2
    exit 2
fi
