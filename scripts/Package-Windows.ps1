[CmdletBinding()]
param(
    [string]$WiXArchive = "$PSScriptRoot/../tmp/package-tools/wix314-binaries.zip",
    [switch]$RequireSignedPayload
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$release = Join-Path $root 'src-tauri/target/release'
$exe = Join-Path $release 'englishroad.exe'
$portable = Join-Path $release 'EnglishRoad-Portable.exe'
$version = (Get-Content "$root/package.json" -Raw | ConvertFrom-Json).version
# MSI only compares three numeric fields. Give each new package a monotonic
# upgrade version and a new ProductCode. Preserve the UpgradeCode in the WXS.
if ($version -ne '0.1.0-alpha.3') {throw 'Allocate an MSI version and ProductCode for this release.'}
$msiVersion = '0.0.103'
$productCode = '872A5C12-10F6-41EC-9958-4CC766806FBB'
& "$PSScriptRoot/Test-Release.ps1" -RequireSignature:$RequireSignedPayload
if ((Get-FileHash $exe).Hash -eq (Get-FileHash $portable).Hash) {throw 'Portable and installed builds must differ.'}
foreach ($binary in $exe,$portable) {
    $file = Get-Item -LiteralPath $binary
    if ($file.VersionInfo.ProductVersion -ne $version) {throw 'Mismatched binary version'}
    $signature = (Get-AuthenticodeSignature -LiteralPath $binary).Status
    if ($signature -ne 'Valid' -and ($RequireSignedPayload -or $signature -ne 'NotSigned')) {throw 'Signature check failed'}
    $bytes = [IO.File]::ReadAllBytes($file.FullName)
    foreach ($encoding in [Text.Encoding]::UTF8,[Text.Encoding]::Unicode) {
        $text = $encoding.GetString($bytes)
        if ($text.Contains($HOME) -or $text.Contains($root)) {throw 'Local path in package payload'}
    }
}
$hash = '6AC824E1642D6F7277D0ED7EA09411A508F6116BA6FAE0AA5F2C7DAA2FF43D31'
if ((Get-FileHash -LiteralPath $WiXArchive).Hash -ne $hash) {throw 'Unexpected WiX toolset archive'}
$stage = (New-Item -ItemType Directory -Path "$root/tmp/package-$([guid]::NewGuid().ToString('N'))").FullName
$tools = Join-Path $stage 'wix'
Expand-Archive -LiteralPath $WiXArchive -DestinationPath $tools
$dest = Join-Path $root "releases/$version"
$null = New-Item -ItemType Directory -Force $dest
$prefix = "EnglishRoad-$version-windows-x64"
$msi = Join-Path $dest "$prefix.msi"
$zip = Join-Path $dest "$prefix-portable.zip"
if ((Test-Path $msi) -or (Test-Path $zip)) {throw 'Destination exists. Keep earlier artifacts separate.'}
$obj = Join-Path $stage 'setup.wixobj'
& "$tools/candle.exe" -nologo -arch x64 "-dProductCode=$productCode" "-dMsiVersion=$msiVersion" "-dDisplayVersion=$version" "-dIcon=$root/src-tauri/icons/icon.ico" "-dLicense=$root/LICENSE" "-dExe=$exe" -out $obj "$root/packaging/windows/EnglishRoad.wxs"
if ($LASTEXITCODE) {throw 'WiX compilation failed'}
# ICE91 flags per-user files. The launch condition explicitly rejects all-users scope.
& "$tools/light.exe" -nologo -sice:ICE91 -wx -out "$stage/setup.msi" $obj
if ($LASTEXITCODE) {throw 'WiX validation failed'}
$folder = (New-Item -ItemType Directory -Path "$stage/EnglishRoad").FullName
Copy-Item -LiteralPath $portable -Destination "$folder/EnglishRoad.exe"
Copy-Item -LiteralPath "$root/LICENSE" -Destination "$folder/LICENSE.txt"
Copy-Item -LiteralPath "$root/packaging/windows/Portable.txt" -Destination "$folder/README.txt"
[IO.Compression.ZipFile]::CreateFromDirectory($folder,"$stage/portable.zip",[IO.Compression.CompressionLevel]::Optimal,$true)
Copy-Item -LiteralPath "$stage/setup.msi" -Destination $msi
Copy-Item -LiteralPath "$stage/portable.zip" -Destination $zip
& "$PSScriptRoot/Test-Packages.ps1" -WriteChecksums
