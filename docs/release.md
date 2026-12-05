# Windows release packaging

Build from a clean checkout. Install Rust and [Inno Setup](https://jrsoftware.org/isdl.php), then run in PowerShell:

```powershell
./scripts/package-release.ps1 -InnoCompiler 'C:\Program Files (x86)\Inno Setup 7\ISCC.exe'
```

For the GNU build, install `stable-x86_64-pc-windows-gnu` and put a MinGW-w64 linker on `PATH`. Pass `-Toolchain stable-x86_64-pc-windows-gnu -Target x86_64-pc-windows-gnu -MinGwRuntimeNotice <path-to-runtime-notices>` in addition to the compiler path.

The script uses the Cargo package version for both packages, verifies the setup version resource, includes applicable notices and writes SHA-256 checksums. Upload `builds/JRMouse-Setup.exe`, the versioned portable ZIP and `builds/SHA256SUMS.txt` as release assets. `builds/` and compiled binaries are intentionally excluded from Git.
