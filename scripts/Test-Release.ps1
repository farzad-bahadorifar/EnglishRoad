[CmdletBinding()]
param([switch]$RequireSignature)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Get-Item -LiteralPath (Join-Path $root 'src-tauri/target/release/englishroad.exe')
$config = Get-Content -LiteralPath (Join-Path $root 'src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json
$package = Get-Content -LiteralPath (Join-Path $root 'package.json') -Raw | ConvertFrom-Json
$manifest = Get-Content -LiteralPath (Join-Path $root 'src-tauri/Cargo.toml') -Raw
$cargoVersion = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
$version = $config.version
$npmLock = Get-Content "$root/package-lock.json" -Raw | ConvertFrom-Json -AsHashtable
$cargoLock = Get-Content "$root/src-tauri/Cargo.lock" -Raw
$locked = [regex]::Match($cargoLock, '(?m)^name = "englishroad"\r?\nversion = "([^"]+)"').Groups[1].Value
if ($npmLock.version -cne $version -or $npmLock.packages[''].version -cne $version -or $locked -cne $version) {
    throw 'Lockfile version mismatch.'
}
if (!$version -or $version -cne $package.version -or $cargoVersion -cne $version -or
    $exe.VersionInfo.ProductVersion -cne $version) {
    throw 'Version mismatch across Cargo, npm, Tauri or the Windows executable.'
}
$signature = Get-AuthenticodeSignature -LiteralPath $exe.FullName
[PSCustomObject]@{
    Product = $config.productName
    Version = $version
    SizeBytes = $exe.Length
    SHA256 = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash
    Authenticode = $signature.Status.ToString()
} | Format-List
if ($signature.Status -eq 'NotSigned' -and !$RequireSignature) {
    Write-Warning 'Unsigned internal build. Public release verification is incomplete.'
} elseif ($signature.Status -ne 'Valid') {
    throw 'Windows signature verification failed.'
}
