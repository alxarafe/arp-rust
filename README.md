# ARP for Rust

[![Foundation checks (main)](https://github.com/alxarafe/arp-rust/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/alxarafe/arp-rust/actions/workflows/check.yml)
![Rust toolchain](https://img.shields.io/badge/Rust-1.101.0-orange)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

[Español](README_es.md)

ARP for Rust is a planned independent implementation of the Alxarafe Resource Platform,
a contract-driven approach to enterprise resource metadata and operations. It aims to separate
business semantics from storage and presentation.

This repository is in its foundation stage. No runtime, database provider, published crate
or compatibility with other ARP implementations is claimed yet. Oracle is the first experimentally qualified
native discovery target, not a dependency of the core. The CI badge reports foundation
checks on `main`, not Oracle qualification. See the [qualification evidence](docs/qa/oracle-native-discovery.md).

## Getting started

See the [getting-started guide](docs/public/en/getting-started/getting-started.md) for the
current prerequisites, checkout and available verification steps.

## Documentation

- [Architecture](ARCHITECTURE.md)
- [Public documentation](docs/public/README.md)
- [Engineering documentation](docs/README.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

The normative authority is [arp-contract](https://github.com/alxarafe/arp-contract).

License: [Apache 2.0](LICENSE).
