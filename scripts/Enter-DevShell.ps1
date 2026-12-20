# Dot-source this file to prepare only the current PowerShell session.
$env:Path = "$HOME\.cargo\bin;$env:ProgramFiles\GitHub CLI;$env:LOCALAPPDATA\Programs\GitHub CLI;$env:Path"
$locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (!(Test-Path $locator)) { throw 'Install Visual Studio C++ Build Tools and a Windows SDK.' }
$standard = & $locator -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$standard) {
    $bundled = & $locator -products '*' -property installationPath |
        ForEach-Object { Join-Path $_ 'SDK\ScopeCppSDK\vc15' } |
        Where-Object { (Test-Path "$_\VC\bin\cl.exe") -and (Test-Path "$_\SDK\bin\rc.exe") } |
        Select-Object -First 1
    if (!$bundled) { throw 'Install Visual Studio C++ Build Tools and a Windows SDK.' }
    $env:Path = "$bundled\VC\bin;$bundled\SDK\bin;$env:Path"
    $env:LIB = "$bundled\VC\lib;$bundled\SDK\lib;$env:LIB"
    $env:INCLUDE = "$bundled\VC\include;$bundled\SDK\include\um;$bundled\SDK\include\ucrt;$bundled\SDK\include\shared;$env:INCLUDE"
}
