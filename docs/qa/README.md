# Quality and conformance

No runtime qualification has been completed. Future reports must identify the tested
revision, contract revision, toolchain, database version, scope, results and limitations.
Native discovery evidence is not proof of execution or cross-runtime conformance.

## Contract baseline

Use a separate clean checkout of arp-contract at the revision in `contract.ref`.
Build the development image as described below, then run from the Rust repository:

```bash
bash scripts/check-contract.sh /path/to/clean/arp-contract
```

This runs upstream checks, not Rust conformance tests. The image obtains the direct
requirements from the pinned contract revision and installs them with the transitive
constraints in `scripts/contract-python-constraints.txt`. Validation rejects an image
whose contract pin or requirements differ from the current inputs.

## Foundation checks

With Docker, Git and Bash available, build the development image (network required):

```bash
docker build -f Dockerfile.dev -t arp-rust-dev:1.101.0 .
```

From the repository root, run the common local and CI entry point:

```bash
bin/check /path/to/clean/arp-contract
```

Rust, documentation and contract checks run in offline containers with read-only source
mounts and temporary build output. Git checks remain on the host. No host Python is
required. Rebuild the image when the contract pin or Python constraints change.
GitHub Actions prepares the image and a separate pinned contract checkout before invoking
the same entry point. Debian package versions and Python package hashes are not pinned;
the hosted runner is not hermetic. The foundation has no Rust semantic test cases yet.
