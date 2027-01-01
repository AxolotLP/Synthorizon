# Builds the installer for Windows (x86_64). Needs Rust, Python and Inno Setup 6.
# Usage: ./build-windows.ps1
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
$T = 'x86_64-pc-windows-msvc'; $D = 'build/windows'; $A = "$D/app"
$Version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(.+)"').Groups[1].Value
if (Test-Path $A) { Remove-Item -Recurse $A }
New-Item -ItemType Directory -Force "$A/licenses" | Out-Null
# No separate runtime needed, and jumps to unexpected addresses are blocked
$env:RUSTFLAGS = '-C target-feature=+crt-static -C control-flow-guard'
cargo build --release --locked --target $T
$Target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
Copy-Item "$Target/$T/release/synthorizon.exe" $A
Copy-Item -Recurse LICENSE, THIRD_PARTY.md "$A/licenses"
python packaging/licenses.py $T "$A/licenses/crates"
$Inno = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
& $Inno /Qp "/DVersion=$Version" packaging\windows.iss
