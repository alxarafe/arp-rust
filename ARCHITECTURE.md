# Architecture

Status: proposed foundation; no runtime is implemented.

The independent ARP contract defines portable semantics. Rust implementation decisions must
not redefine those semantics or assume parity with PHP, Java or .NET.

## Responsibility boundaries

- Core: contract intake, dictionary semantics, metadata interpretation and operation semantics.
- Providers: native discovery, database-specific translation and persistence.
- Applications: composition, configuration and transport.
- Qualification: reproducible native evidence and shared contract conformance cases.

The initial virtual Cargo workspace contains only `crates/arp-core`.
The provider and application crate layout remains open. The core must not require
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
The workspace uses resolver 3, edition 2024 and an initial minimum Rust version of 1.101.
The unpublished core has no external dependencies and forbids unsafe code through workspace lints.
Cargo.lock is versioned; builds use locked dependency resolution.

## Contract qualification

`contract.ref` pins the dictionary contract baseline shared by Java and .NET.
The external checkout must match the pin and contain no local changes or extra files.
`scripts/check-contract.sh` runs the original normative checks using host Git and an isolated Python environment in Docker.
Direct requirements come from the pinned contract; transitive versions are constrained locally.
It does not establish Rust runtime conformance. No contract files are copied into the workspace.
LIST/GET and write pins will be introduced only when their capabilities are addressed.

## Continuous integration

`bin/check` coordinates offline Docker workspace, documentation and contract checks.
Git integrity checks remain on the host. GitHub Actions prepares the same inputs and invokes this entry point.
The hosted runner is not a hermetic environment.

## Pending decisions

Further crate boundaries, additional contract pins, Oracle driver and database image are to be qualified in subsequent changes.
