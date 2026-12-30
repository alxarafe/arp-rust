# Primeros pasos

## Finalidad y estado

ARP para Rust está en fase de fundación y se orienta a los metadatos empresariales
basados en contratos. Todavía no existe un motor ejecutable ni un paquete publicado.

## Requisitos e instalación

Se necesita Git y acceso a la red para obtener el código. Docker es necesario para el entorno de desarrollo; no se requiere instalar Rust ni Python en el anfitrión ni una base de datos.

```bash
git clone https://github.com/alxarafe/arp-rust.git
cd arp-rust
```

## Inicio rápido y uso básico

Comprueba el estado del repositorio:

```bash
git status -sb
git log -1 --oneline
git diff --check
```

Construye y comprueba el entorno de desarrollo fijado (la primera construcción requiere acceso a la red):

```bash
docker build -f Dockerfile.dev -t arp-rust-dev:1.101.0 .
docker run --rm arp-rust-dev:1.101.0 rustc --version
docker run --rm arp-rust-dev:1.101.0 cargo fmt --version
docker run --rm arp-rust-dev:1.101.0 cargo clippy --version
```

Compila y comprueba el workspace inicial del núcleo (sin dependencias externas):

```bash
docker run --rm --network none --user "$(id -u):$(id -g)" \
    -e HOME=/tmp -e CARGO_HOME=/tmp/cargo \
    -v "$PWD:/workspace" -w /workspace \
    arp-rust-dev:1.101.0 cargo test --workspace --locked --offline
```

Todavía no se ha implementado una API de aplicación. Consulta la
[propuesta de arquitectura (English)](../../../../ARCHITECTURE.md).
