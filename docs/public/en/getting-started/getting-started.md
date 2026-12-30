# Getting started

## Purpose and status

ARP for Rust is a foundation-stage project for contract-driven enterprise metadata.
There is no executable runtime or published package yet.

## Prerequisites and installation

Git and network access are required to obtain the source. Docker is required for the development toolchain; no host Rust or Python installation or database is required.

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

Build and inspect the pinned development toolchain (the first build needs network access):

```bash
docker build -f Dockerfile.dev -t arp-rust-dev:1.101.0 .
docker run --rm arp-rust-dev:1.101.0 rustc --version
docker run --rm arp-rust-dev:1.101.0 cargo fmt --version
docker run --rm arp-rust-dev:1.101.0 cargo clippy --version
```

Build and test the initial core workspace (no external dependencies):

```bash
docker run --rm --network none --user "$(id -u):$(id -g)" \
    -e HOME=/tmp -e CARGO_HOME=/tmp/cargo \
    -v "$PWD:/workspace" -w /workspace \
    arp-rust-dev:1.101.0 cargo test --workspace --locked --offline
```

No application API is implemented yet. See the
[architecture proposal](../../../../ARCHITECTURE.md).
