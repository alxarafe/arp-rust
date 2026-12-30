# Quality and conformance

No runtime qualification has been completed. Future reports must identify the tested
revision, contract revision, toolchain, database version, scope, results and limitations.
Native discovery evidence is not proof of execution or cross-runtime conformance.

## Contract baseline

Use a separate clean checkout of arp-contract at the revision in `contract.ref`.
From the Rust repository, with Git and Python 3 available:

```bash
bash scripts/check-contract.sh /path/to/clean/arp-contract
```

This runs upstream checks, not Rust conformance tests. No network is needed after
the checkout has been obtained.

## Foundation checks

With Docker, Git, Bash and Python 3 available, build the development image once:

```bash
docker build -f Dockerfile.dev -t arp-rust-dev:1.101.0 .
```

From the repository root, run the common local and CI entry point:

```bash
bin/check /path/to/clean/arp-contract
```

The Rust container runs offline with a read-only source mount and temporary build output.
Contract and documentation checks run on the host. GitHub Actions prepares the image and
a separate pinned contract checkout before invoking the same entry point.
The hosted runner and host Python environment are not fully pinned.
The foundation has no Rust semantic test cases yet.
