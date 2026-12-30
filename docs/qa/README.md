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
