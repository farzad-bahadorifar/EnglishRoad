[CmdletBinding()]
param([switch]$RequireSignature,[switch]$WriteChecksums)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content "$root/package.json" -Raw | ConvertFrom-Json).version
$dest = Join-Path $root "releases/$version"
$prefix = "EnglishRoad-$version-windows-x64"
$msi = Join-Path $dest "$prefix.msi"
$zip = Join-Path $dest "$prefix-portable.zip"
$stage = (New-Item -ItemType Directory -Path "$root/tmp/verify-$([guid]::NewGuid().ToString('N'))").FullName
$release = Join-Path $root 'src-tauri/target/release'
& "$PSScriptRoot/Test-Release.ps1" -RequireSignature:$RequireSignature
$manifest = "$dest/SHA256SUMS.txt"
$lines = foreach ($path in $msi,$zip) {
    '{0}  {1}' -f (Get-FileHash -LiteralPath $path).Hash,(Split-Path $path -Leaf)
}
if (!$WriteChecksums -and ((Get-Content -LiteralPath $manifest) -join '|') -cne ($lines -join '|')) {
    throw 'Package checksum mismatch. Preserve the originals for inspection.'
}

function Read-MsiColumn($Database, [string]$Query, [int]$Column) {
    $view = $Database.OpenView($Query)
    [void]$view.Execute()
    try { while ($row = $view.Fetch()) { $row.StringData($Column) } }
    finally { [void]$view.Close() }
}
function Assert-MatchingFile([string]$actual,[string]$source) {
    if ((Get-FileHash -LiteralPath $actual).Hash -ne (Get-FileHash -LiteralPath $source).Hash) {
        throw 'Package contents differ from the expected build.'
    }
}

# Only run this script on packages just built from the reviewed local sources.
$db = (New-Object -ComObject WindowsInstaller.Installer).OpenDatabase($msi,0)
$files = @(Read-MsiColumn $db 'SELECT * FROM File' 3 | ForEach-Object {($_ -split '\|')[-1]})
if (($files | Sort-Object) -join ',' -ne 'EnglishRoad.exe,LICENSE.txt') {throw 'Unexpected MSI file list'}
$tables = @(Read-MsiColumn $db 'SELECT * FROM _Tables' 1)
if ($tables -contains 'CustomAction' -and @(Read-MsiColumn $db 'SELECT * FROM CustomAction' 1).Count) {throw 'Unexpected MSI custom action'}
$properties = @{}
$view = $db.OpenView('SELECT * FROM Property')
[void]$view.Execute()
while ($row = $view.Fetch()) { $properties[$row.StringData(1)] = $row.StringData(2) }
[void]$view.Close()
if ($properties['ALLUSERS'] -or $properties['ProductName'] -ne "EnglishRoad $version" -or $properties['ProductVersion'] -ne '0.0.103') { throw 'MSI identity or scope mismatch' }
if ($properties.ProductCode -ne '{872A5C12-10F6-41EC-9958-4CC766806FBB}' -or
    $properties.UpgradeCode -ne '{23214F71-E670-4935-A9BF-0BCE03B23170}') {throw 'MSI product or upgrade identifier mismatch'}
if ([version]$properties['ProductVersion'] -ge [version]($version.Split('-')[0])) {throw 'MSI prerelease must precede stable'}
if ((Read-MsiColumn $db "SELECT * FROM Upgrade WHERE ActionProperty='WIX_UPGRADE_DETECTED'" 3) -ne $properties.ProductVersion -or
    (Read-MsiColumn $db "SELECT * FROM Upgrade WHERE ActionProperty='WIX_DOWNGRADE_DETECTED'" 2) -ne $properties.ProductVersion) {throw 'Wrong MSI upgrade bounds'}
if ((Read-MsiColumn $db 'SELECT * FROM Shortcut' 2) -ne 'ProgramMenuFolder' -or
    (Read-MsiColumn $db 'SELECT * FROM Shortcut' 5) -ne '[INSTALLDIR]EnglishRoad.exe') {throw 'Wrong Start shortcut'}
if (@(Read-MsiColumn $db 'SELECT * FROM LaunchCondition' 2) -notcontains 'Install Microsoft Edge WebView2 Evergreen Runtime (x64) first.' -or
    @(Read-MsiColumn $db 'SELECT * FROM AppSearch' 1 | Sort-Object) -join ',' -ne 'WEBVIEWMACHINE,WEBVIEWUSER') {throw 'Missing runtime checks'}
$archive=[IO.Compression.ZipFile]::OpenRead($zip)
try {
    $names=@($archive.Entries | ForEach-Object {$_.FullName.Replace('\','/')})
    if (($names | Sort-Object) -join ',' -ne 'EnglishRoad/EnglishRoad.exe,EnglishRoad/LICENSE.txt,EnglishRoad/README.txt') {throw 'Unexpected ZIP contents'}
} finally { $archive.Dispose() }
Expand-Archive -LiteralPath $zip -DestinationPath "$stage/zip"
$portable = Join-Path $stage 'zip/EnglishRoad/EnglishRoad.exe'
Assert-MatchingFile $portable "$release/EnglishRoad-Portable.exe"
Assert-MatchingFile "$stage/zip/EnglishRoad/LICENSE.txt" "$root/LICENSE"
Assert-MatchingFile "$stage/zip/EnglishRoad/README.txt" "$root/packaging/windows/Portable.txt"

# Administrative extraction only. No product registration or changes to the user profile.
$image = (New-Item -ItemType Directory -Path "$stage/image").FullName
$argsList = @('/a',('"{0}"' -f $msi),'/qn','/norestart',('TARGETDIR="{0}"' -f $image))
$process = Start-Process -FilePath "$env:SystemRoot/System32/msiexec.exe" -WindowStyle Hidden -ArgumentList $argsList -PassThru -Wait
if ($process.ExitCode -ne 0) {throw "MSI extraction failed ($($process.ExitCode))"}
$installed = @(Get-ChildItem -LiteralPath $image -Recurse -File -Filter EnglishRoad.exe)
if ($installed.Count -ne 1) {throw 'Expected one installed executable'}
Assert-MatchingFile $installed[0].FullName "$release/englishroad.exe"
if ((Get-FileHash $portable).Hash -eq (Get-FileHash $installed[0].FullName).Hash) {throw 'Portable and installed payloads must differ'}
Assert-MatchingFile (Join-Path $installed[0].DirectoryName 'LICENSE.txt') "$root/LICENSE"

foreach ($path in $msi,$installed[0].FullName,$portable) {
    $sig = Get-AuthenticodeSignature -LiteralPath $path
    Write-Output ("{0} Authenticode {1}" -f (Split-Path $path -Leaf),$sig.Status)
    if ($sig.Status -ne 'Valid' -and ($RequireSignature -or $sig.Status -ne 'NotSigned')) {throw 'Signature verification failed'}
    if ($RequireSignature -and !$sig.TimeStamperCertificate) { throw 'Missing signature timestamp' }
}
foreach ($binary in $installed[0].FullName,$portable) {
    if ((Get-Item -LiteralPath $binary).VersionInfo.ProductVersion -ne $version) {throw 'Wrong executable version'}
}
if ($WriteChecksums) { $lines | Set-Content -LiteralPath $manifest -Encoding ascii }
$lines
Write-Output "Extracted test copies in $stage"
