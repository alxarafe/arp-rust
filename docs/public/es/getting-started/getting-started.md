# Primeros pasos

## Finalidad y estado

ARP para Rust está en fase de fundación y se orienta a los metadatos empresariales
basados en contratos. Todavía no existe un motor ejecutable ni un paquete publicado.

## Requisitos e instalación

Se necesita Git y acceso a la red para obtener el código. Docker se utilizará para las
futuras compilaciones; la documentación actual no requiere instalar Rust ni una base de datos.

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

Todavía no hay una compilación Cargo ni una API de aplicación disponible. Consulta la
[propuesta de arquitectura (English)](../../../../ARCHITECTURE.md).
