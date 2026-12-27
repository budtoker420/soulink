# Builds the game for release and packs it as a zip for Windows.
#
#   release/package.ps1            build, and write the zip under target/package
#   release/package.ps1 -Out <dir> write the zip (and the folder it is made
#                                  from) there instead
#
# The zip holds Soulink.exe, README.txt and CHANGELOG.md, in a folder
# named for the version in Cargo.toml. release/sign.ps1 comes next.
#
# What makes this build different from `cargo build --release`:
# - The paths of the machine it is built on are taken out of it. A Rust
#   program carries the full path of every source file that can report an
#   error, the user's folder among them; here each is rewritten to a short
#   made-up one, and no debug file is made, whose path the program would
#   carry too.
# - The C runtime is linked in, so the program runs on a Windows that has
#   never had the Visual C++ runtime installed.
# - It looks for updates (crates/game/src/update.rs). No other build does.
#
# It builds in a folder of its own under target/, so that these settings
# do not make the everyday build start over.
param([string]$Out)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3

$root = Split-Path -Parent $PSScriptRoot
$line = Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"' |
    Select-Object -First 1
if (-not $line) { throw 'no version in Cargo.toml' }
$version = $line.Matches[0].Groups[1].Value
$name = "Soulink-$version-windows-x64"
if (-not $Out) { $Out = Join-Path $root 'target\package' }
$stage = Join-Path $Out $name
# It is deleted below, and the game keeps its saves beside itself.
if (Test-Path (Join-Path $stage 'saves')) { throw "$stage has saves in it: move them out first" }
# What sign.ps1 made of an earlier build must not go out with this one.
Remove-Item (Join-Path $Out 'Soulink.exe'), (Join-Path $Out 'Soulink.exe.minisig') -ErrorAction SilentlyContinue

# Every folder a source file may be read from, and what it is called
# in the program. The longest are given last: the last that fits is used.
$remaps = [ordered]@{}
$remaps[$env:USERPROFILE] = 'home'
if ($env:RUSTUP_HOME) { $remaps[$env:RUSTUP_HOME] = 'rustup' }
if ($env:CARGO_HOME) { $remaps[$env:CARGO_HOME] = 'cargo' }
$remaps[$root] = 'soulink'
$flags = @()
foreach ($from in $remaps.Keys) {
    $flags += "--remap-path-prefix=$from=$($remaps[$from])"
    # The same folder as some tools write it.
    $flags += "--remap-path-prefix=$($from -replace '\\', '/')=$($remaps[$from])"
    $flags += "--remap-path-prefix=\\?\$from=$($remaps[$from])"
}
$flags += '-Ctarget-feature=+crt-static'
$flags += '-Cstrip=symbols'

$build = Join-Path $root 'target\release-build'
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
$env:CARGO_TARGET_DIR = $build
$env:SOULINK_RELEASE = '1'
try {
    cargo build -p game --release --locked --manifest-path (Join-Path $root 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw "the build failed ($LASTEXITCODE)" }
}
finally {
    Remove-Item Env:CARGO_ENCODED_RUSTFLAGS, Env:CARGO_TARGET_DIR, Env:SOULINK_RELEASE -ErrorAction SilentlyContinue
}

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item (Join-Path $build 'release\game.exe') (Join-Path $stage 'Soulink.exe')
Copy-Item (Join-Path $root 'release\README.txt') $stage
Copy-Item (Join-Path $root 'CHANGELOG.md') $stage

$zip = Join-Path $Out "$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal
$size = [math]::Round((Get-Item $zip).Length / 1MB, 1)
"wrote $name.zip ($size MB)"
