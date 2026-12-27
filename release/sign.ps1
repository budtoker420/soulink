# Signs a release for the game's updater. Run it after package.ps1.
#
#   release/sign.ps1               sign what package.ps1 left in target/package
#   release/sign.ps1 -Out <dir>    sign what it was told to leave there
#
# It writes the two files that go on the GitHub release beside the zip:
#
#   Soulink.exe            the program, as it is in the zip
#   Soulink.exe.minisig    its signature, which names the version too
#
# The game takes an update only if this signature is good for the public key
# built into it (release/soulink.pub). The secret half is in the .soulink
# folder of the user's own folder and never in the repository, and its
# password is asked for here. If either is lost, players have to fetch the
# next version by hand. If both are stolen, the thief can make updates.
#
# The game looks at the release GitHub calls the latest, so do not mark a
# release as a pre-release, or nobody is told of it.
#
# Needs rsign: cargo install rsign2
param([string]$Out)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3

$root = Split-Path -Parent $PSScriptRoot
$line = Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"' |
    Select-Object -First 1
if (-not $line) { throw 'no version in Cargo.toml' }
$version = $line.Matches[0].Groups[1].Value
if (-not $Out) { $Out = Join-Path $root 'target\package' }

$exe = Join-Path $Out 'Soulink.exe'
$sig = "$exe.minisig"
Copy-Item (Join-Path $Out "Soulink-$version-windows-x64\Soulink.exe") $exe
if (Test-Path $sig) { Remove-Item $sig }
rsign sign -s (Join-Path $HOME '.soulink\release.key') -x $sig -c 'Soulink' -t "Soulink $version" $exe
if ($LASTEXITCODE -ne 0) { throw 'it was not signed' }
rsign verify -p (Join-Path $PSScriptRoot 'soulink.pub') -x $sig $exe
if ($LASTEXITCODE -ne 0) { throw 'the signature is not good for release/soulink.pub' }
"signed Soulink.exe as $version"
