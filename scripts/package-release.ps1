param(
    [Parameter(Mandatory)][string] $InnoCompiler,
    [string] $Toolchain = 'stable-x86_64-pc-windows-msvc',
    [ValidateSet('x86_64-pc-windows-msvc', 'x86_64-pc-windows-gnu')]
    [string] $Target = 'x86_64-pc-windows-msvc',
    [string] $MinGwRuntimeNotice
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/..").Path
$iss = (Resolve-Path -LiteralPath $InnoCompiler).Path
$workspace = Join-Path $root 'mouse-rust'
$out = Join-Path $root 'builds'
$portable = Join-Path $out 'portable'
$notices = Join-Path $portable 'third-party'
if ($Target.EndsWith('-gnu')) {
    if (!$MinGwRuntimeNotice) { throw 'Provide -MinGwRuntimeNotice for a GNU release.' }
    $MinGwRuntimeNotice = (Resolve-Path -LiteralPath $MinGwRuntimeNotice).Path
}
if (Test-Path -LiteralPath $portable) {
    throw "Move the previous staging directory before packaging again: $portable"
}

Push-Location $workspace
try {
    $metadata = cargo "+$Toolchain" metadata --locked --format-version 1 --filter-platform $Target
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $packages = ($metadata | ConvertFrom-Json).packages
    $version = ($packages | Where-Object name -eq 'jrmouse-app').version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Unexpected application version' }
    $oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
    $prefixes = @("$root=/workspace/JR-Mouse")
    if ($env:USERPROFILE) { $prefixes += "$($env:USERPROFILE)=/build-user" }
    if ($env:CARGO_HOME) { $prefixes += "$($env:CARGO_HOME)=/cargo" }
    $remap = foreach ($prefix in $prefixes) {
        "--remap-path-prefix=$prefix"
        if ($prefix.Contains('\')) { "--remap-path-prefix=$($prefix.Replace('\', '/'))" }
    }
    try {
        $env:CARGO_ENCODED_RUSTFLAGS = $remap -join [char]0x1f
        cargo "+$Toolchain" build --locked --release --target $Target
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    } finally {
        $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    }
    $tree = cargo "+$Toolchain" tree --locked --target $Target -p jrmouse-app -e normal --prefix none --format '{p}'
    if ($LASTEXITCODE -ne 0) { throw 'cargo tree failed' }
    $runtime = [Collections.Generic.HashSet[string]]::new()
    foreach ($line in $tree) {
        if ($line -match '^(\S+) v(\S+)' -and $line -notmatch '\(proc-macro\)') {
            [void]$runtime.Add("$($Matches[1])@$($Matches[2])")
        }
    }
    $sysroot = rustc "+$Toolchain" --print sysroot
    if ($LASTEXITCODE -ne 0) { throw 'rustc sysroot lookup failed' }
    $exe = Join-Path (($metadata | ConvertFrom-Json).target_directory) "$Target/release/jrmouse.exe"
} finally {
    Pop-Location
}

New-Item -ItemType Directory $notices -Force | Out-Null
Copy-Item -LiteralPath $exe -Destination $portable
Copy-Item -LiteralPath $exe -Destination (Join-Path $out 'jrmouse.exe')
foreach ($file in 'LICENSE', 'LICENSE-MIT', 'LICENSE-APACHE', 'THIRD-PARTY.md', 'README.md', 'README.es.md') {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $portable
}

$inventory = @("Package`tVersion`tLicense expression`tUpstream")
foreach ($package in $packages | Sort-Object name, version) {
    if (!$package.source -or !$runtime.Contains("$($package.name)@$($package.version)")) { continue }
    $inventory += "$($package.name)`t$($package.version)`t$($package.license)`t$($package.repository)"
    $directory = Split-Path $package.manifest_path
    $files = @(Get-ChildItem -LiteralPath $directory -File | Where-Object Name -Match '^(licen[cs]e|copying|notice|copyright)([._-]|$)')
    if ($package.license_file) {
        $files += Get-Item -LiteralPath (Join-Path $directory $package.license_file)
    }
    if ($package.name -in @('ecolor','eframe','egui','egui-winit','egui_glow','emath','epaint','epaint_default_fonts') -and $package.version -eq '0.29.1') {
        $files += Get-ChildItem "$root/licenses/egui-0.29.1" -File
    }
    if ($package.name -eq 'clipboard-win' -and $package.version -eq '5.5.0') {
        $files += Get-Item "$root/licenses/clipboard-win-5.5.0/LICENSE"
    }
    if ($package.name -eq 'winapi-x86_64-pc-windows-gnu' -and $package.version -eq '0.4.0') {
        $winapi = $packages | Where-Object { $_.name -eq 'winapi' -and $_.version -eq '0.3.9' }
        $files += Get-ChildItem (Split-Path $winapi.manifest_path) -File -Filter 'LICENSE-*'
    }
    if ($package.name -eq 'epaint_default_fonts') {
        $files += Get-ChildItem -LiteralPath $directory -Recurse -File -Filter '*.txt'
    }
    if (!$files.Count) { throw "License text not found for $($package.name) $($package.version)" }
    $destination = Join-Path $notices "$($package.name)-$($package.version)"
    New-Item -ItemType Directory $destination | Out-Null
    $files | Sort-Object FullName -Unique | Copy-Item -Destination $destination
}
$inventory | Set-Content -LiteralPath (Join-Path $notices 'packages.tsv') -Encoding utf8
Copy-Item -LiteralPath (Join-Path $sysroot 'share/doc/rust/licenses') -Destination (Join-Path $notices 'rust-toolchain') -Recurse
if ($Target.EndsWith('-gnu')) {
    Copy-Item -LiteralPath $MinGwRuntimeNotice -Destination (Join-Path $notices 'MinGW-w64-runtime.txt')
}

& $iss "/DAppVersion=$version" "/Qp" (Join-Path $root 'installer/JRMouse.iss')
if ($LASTEXITCODE -ne 0) { throw 'Inno Setup failed' }
$installer = Join-Path $out 'JRMouse-Setup.exe'
if ((Get-Item -LiteralPath $installer).VersionInfo.FileVersion -ne "$version.0") {
    throw 'Installer PE version differs from Cargo package version'
}
$zip = Join-Path $out "JRMouse-v$version-windows-x64-portable.zip"
Compress-Archive -Path "$portable/*" -DestinationPath $zip -Force
$checksums = foreach ($path in $installer, $zip) {
    $hash = Get-FileHash -LiteralPath $path -Algorithm SHA256
    "$($hash.Hash.ToLowerInvariant())  $(Split-Path $path -Leaf)"
}
$checksums | Set-Content -LiteralPath (Join-Path $out 'SHA256SUMS.txt') -Encoding ascii
