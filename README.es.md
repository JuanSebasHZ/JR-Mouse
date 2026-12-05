# JR Mouse

[English](README.md) · [Licencias de código abierto](LICENSE)

**JR Mouse** es una herramienta de configuración independiente y no oficial para el **JR CTMGJR-017 RGB gaming mouse** en Windows. Está desarrollada en Rust con interfaz nativa egui y no requiere la aplicación de configuración del fabricante.

![JR Mouse con el mapa de botones en español y tema oscuro](docs/screenshots/buttons-Es-Dark.png)

## Funcionalidades

- Configura las asignaciones de botones, cuatro niveles de DPI y el intervalo de disparo rápido.
- Ajusta los modos de iluminación disponibles y el brillo con una vista previa local. El cambio de iluminación física no está confirmado.
- Guarda y cambia entre cuatro perfiles. También puedes importar tu propio `config.ini` de la aplicación del fabricante.
- Usa la interfaz en español o inglés, con tema claro, oscuro o del sistema.
- Inicia en silencio en la bandeja de Windows, abre el editor con doble clic o cambia de perfil desde la bandeja con el editor cerrado. Al cerrar el editor se liberan sus recursos gráficos.

Las macros y la configuración de la tasa de sondeo no son compatibles.

## Requisitos y dispositivos compatibles

Los binarios distribuidos están compilados para **Windows 10 u 11 de 64 bits (x86-64)**. El instalador funciona para el usuario actual sin permisos de administrador.

| Dispositivo probado | Identificador USB |
| --- | --- |
| JR CTMGJR-017 RGB gaming mouse | VID `30FA`, PID `1701` |

No se han validado otros modelos ni revisiones de hardware. JR Mouse no está afiliado al fabricante ni cuenta con su respaldo.

## Instalación

1. Descarga `JRMouse-Setup.exe` (instalador) o `JRMouse-v0.1.0-windows-x64-portable.zip` (portable) desde **Releases**. Compara el archivo con `SHA256SUMS.txt` mediante `Get-FileHash <archivo> -Algorithm SHA256` en PowerShell.
2. Ejecuta el instalador o extrae el ZIP portable y ejecuta `jrmouse.exe`.
3. Conecta el ratón, selecciona un perfil y pulsa **Aplicar cambios**. El inicio automático y el cierre a la bandeja se configuran en **Ajustes → Inicio y bandeja**.

Los ajustes se guardan en `%APPDATA%\JRMouse\settings.json`. El inicio automático opcional se registra para el usuario actual.

## Compilación desde código fuente

Instala [Rust mediante rustup](https://rustup.rs/) y las herramientas C++ de MSVC y el SDK de Windows desde [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/). Desde la raíz del repositorio:

```powershell
cd mouse-rust
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
```

El ejecutable queda en `mouse-rust/target/release/jrmouse.exe`. Consulta la [guía de empaquetado](docs/release.md) para generar el instalador y el ZIP portable.

## Licencia

El código propio se ofrece bajo [MIT](LICENSE-MIT) o [Apache 2.0](LICENSE-APACHE), a tu elección. Los componentes de terceros conservan sus propias licencias; consulta los [avisos de terceros](THIRD-PARTY.md).
