# ARP para Rust

[![Foundation checks (main)](https://github.com/alxarafe/arp-rust/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/alxarafe/arp-rust/actions/workflows/check.yml)
![Rust toolchain](https://img.shields.io/badge/Rust-1.101.0-orange)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

[English](README.md)

ARP para Rust es una futura implementación independiente de Alxarafe Resource Platform,
una plataforma basada en contratos para metadatos y operaciones empresariales. Su objetivo
es separar la semántica de negocio del almacenamiento y la presentación.

El repositorio está en fase de fundación. Todavía no dispone de motor ejecutable, proveedor
de base de datos ni paquete publicado. Oracle es el primer motor cualificado experimentalmente
para descubrimiento nativo, sin convertirse en una dependencia del núcleo. El indicador de CI corresponde a las
comprobaciones de fundación de `main`, no a la cualificación Oracle.
Consulta las [evidencias de cualificación (English)](docs/qa/oracle-native-discovery.md).

## Primeros pasos

Consulta la [guía de inicio](docs/public/es/getting-started/getting-started.md) para conocer
los requisitos, obtener el código y realizar las comprobaciones disponibles.

## Documentación

- [Documentación pública](docs/public/README.md)
- [Arquitectura (English)](ARCHITECTURE.md)
- [Documentación técnica (English)](docs/README.md)
- [Contribuciones (English)](CONTRIBUTING.md)
- [Registro de cambios (English)](CHANGELOG.md)

La autoridad normativa es [arp-contract](https://github.com/alxarafe/arp-contract).

Licencia: [Apache 2.0](LICENSE).
