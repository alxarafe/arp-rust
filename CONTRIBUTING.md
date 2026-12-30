# Contributing

Read [AGENTS.md](AGENTS.md) and [.editorconfig](.editorconfig) before changing files.
Use focused branches and review the complete diff with `git diff --check`.

English is canonical. Maintain Spanish introductory documentation and mirrored public guide
paths. Describe implemented behavior separately from proposals and preserve historical evidence.

Use the independent ARP contract for semantic conformance. Prefer reproducible Docker
validation and locked dependencies when the toolchain is introduced. Keep integration
resources isolated and report the exact verification scope and limitations.

Run `bin/check` as described in [quality and conformance](docs/qa/README.md).
The foundation currently has no Rust semantic tests. Do not claim runtime conformance or
publish packages as part of documentation changes.
