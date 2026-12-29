[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$priorFlags = $env:CARGO_ENCODED_RUSTFLAGS
$flags = @("--remap-path-prefix=$HOME=profile","--remap-path-prefix=$root=workspace",'-C','link-arg=/PDBALTPATH:%_PDB%')
if ($priorFlags) { $flags = @($priorFlags) + $flags }
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
Push-Location (Join-Path $root 'src-tauri')
try {
    foreach ($features in 'custom-protocol,portable','custom-protocol') {
        cargo build --release --locked --offline --features $features -j 4
        if ($LASTEXITCODE) {throw 'Release build failed.'}
        $exe = Get-Item 'target/release/englishroad.exe'
        $bytes = [IO.File]::ReadAllBytes($exe.FullName)
        $ascii = [Text.Encoding]::UTF8.GetString($bytes)
        if ($ascii.Contains($HOME) -or $ascii.Contains($root)) {throw 'Local build path in executable.'}
        if ($features.Contains('portable')) {
            Copy-Item -LiteralPath $exe.FullName -Destination 'target/release/EnglishRoad-Portable.exe' -Force
        }
    }
} finally {
    Pop-Location
    $env:CARGO_ENCODED_RUSTFLAGS = $priorFlags
}
