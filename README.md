# JR Mouse

[Español](README.es.md) · [Open-source licenses](LICENSE)

**JR Mouse** is an independent, unofficial Windows configuration utility for the **JR CTMGJR-017 RGB gaming mouse**. It is built in Rust with a native egui interface and does not require the manufacturer's configuration application.

![JR Mouse Home in English with the light theme](docs/screenshots/home-wide.png)

## Features

- Edit button assignments, four DPI stages and the rapid-fire interval.
- Configure available lighting modes and brightness with a local preview. Physical lighting changes have not been confirmed.
- Save and switch between four profiles. Optionally import your own `config.ini` from the manufacturer's application.
- Use the interface in English or Spanish, with light, dark and system themes.
- Start silently in the Windows notification area, open the editor with a double-click, or switch profiles from the tray while the editor is closed. Closing the editor frees its graphics resources.

Macros and polling-rate configuration are not supported.

## Requirements and compatible devices

The provided binaries target **64-bit Windows 10 or 11 (x86-64)**. The installer runs for the current user without administrator rights.

| Tested device | USB identifier |
| --- | --- |
| JR CTMGJR-017 RGB gaming mouse | VID `30FA`, PID `1701` |

Other models and hardware revisions have not been validated. JR Mouse is not affiliated with or endorsed by the manufacturer.

## Installation

1. Download `JRMouse-Setup.exe` (installer) or `JRMouse-v0.1.0-windows-x64-portable.zip` (portable) from **Releases**. Compare the file with `SHA256SUMS.txt` using `Get-FileHash <file> -Algorithm SHA256` in PowerShell.
2. Run the installer or extract the portable ZIP and run `jrmouse.exe`.
3. Connect the mouse, select a profile and use **Apply changes**. Automatic sign-in launch and close-to-tray behavior are in **Settings → Startup and tray**.

Settings are stored in `%APPDATA%\JRMouse\settings.json`. The optional sign-in entry is per user.

## Build from source

Install [Rust via rustup](https://rustup.rs/) and the MSVC C++ toolchain and Windows SDK from [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/). Then run from the repository root:

```powershell
cd mouse-rust
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
```

The executable is `mouse-rust/target/release/jrmouse.exe`. See [release packaging](docs/release.md) to make the installer and portable ZIP.

## License

The project's original code is available under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. Bundled third-party components retain their own licenses; see [third-party notices](THIRD-PARTY.md).
