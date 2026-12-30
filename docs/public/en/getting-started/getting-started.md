# Getting started

## Purpose and status

ARP for Rust is a foundation-stage project for contract-driven enterprise metadata.
There is no executable runtime or published package yet.

## Prerequisites and installation

Git and network access are required to obtain the source. Docker will be used for future
builds; no host Rust installation or database is required for the current documentation.

```bash
git clone https://github.com/alxarafe/arp-rust.git
cd arp-rust
```

## Quick start and basic usage

Inspect the current checkout:

```bash
git status -sb
git log -1 --oneline
git diff --check
```

There is no Cargo build or application API to invoke yet. See the
[architecture proposal](../../../../ARCHITECTURE.md) for the planned boundaries.
