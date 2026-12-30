# Architecture

Status: proposed foundation; no runtime is implemented.

The independent ARP contract defines portable semantics. Rust implementation decisions must
not redefine those semantics or assume parity with PHP, Java or .NET.

## Responsibility boundaries

- Core: contract intake, dictionary semantics, metadata interpretation and operation semantics.
- Providers: native discovery, database-specific translation and persistence.
- Applications: composition, configuration and transport.
- Qualification: reproducible native evidence and shared contract conformance cases.

These are responsibility boundaries, not yet a fixed crate layout. The core must not require
Oracle libraries or a running database. Provider dependencies must be isolated from ordinary
core builds.

## Discovery

Oracle is the first planned qualification target. Preserve native type information and
distinguish discovery, representation, interpretation, execution and interoperability.
Observed physical metadata originates from the database, not from logical declarations.
Generated observations are regenerable artifacts; normative fixtures and qualification
evidence have separate purposes.

Do not infer unsupported semantics or silently discard constraints that affect integrity.
The exhaustive type inventory and cross-engine comparison precede redesign of the common
physical contract.

## Development toolchain

Rust 1.101.0 and the Debian 12 base image are pinned. The planned workspace uses
edition 2024. The development image adds rustfmt and Clippy from the pinned toolchain.
Cargo builds and dependency locking will be introduced with the workspace.

## Pending decisions

Cargo workspace boundaries, contract pins, Oracle driver, database image,
dependency locks and CI are to be qualified in subsequent changes.
