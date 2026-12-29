# PowerShell 7 and Node 24. Only exercise reviewed local builds.
param()
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content "$root/package.json" -Raw | ConvertFrom-Json).version
$zip = "$root/releases/$version/EnglishRoad-$version-windows-x64-portable.zip"
& "$PSScriptRoot/Test-Packages.ps1"
$stage = "$root/tmp/portable $([char]0x062A)$([char]0x0633)$([char]0x062A) $([guid]::NewGuid())"
$folder = "$stage/EnglishRoad"
$exe = "$folder/EnglishRoad.exe"
$db = "$folder/Data/practice.sqlite3"
Expand-Archive -LiteralPath $zip -DestinationPath $stage
function Get-InstalledSnapshot {
    foreach ($base in $env:LOCALAPPDATA,$env:APPDATA) {
        $profileDir = "$base/app.englishroad.desktop"
        if (Test-Path -LiteralPath $profileDir) {
            $profileDir
            Get-ChildItem -LiteralPath $profileDir -File -Recurse -Force | Sort-Object FullName | ForEach-Object {
                "$($_.FullName) $((Get-FileHash -LiteralPath $_.FullName).Hash)"
            }
        }
    }
}
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class PortableWindow {
    delegate bool Callback(IntPtr window, IntPtr extra);
    [DllImport("user32.dll")] static extern bool EnumWindows(Callback callback, IntPtr extra);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out int pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder title, int size);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr hwnd, uint msg, IntPtr size, StringBuilder text);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Callback callback, IntPtr extra);
    public static bool CheckGuidance(int id) {
        bool found = false;
        EnumWindows((window,extra) => {
            int pid;
            GetWindowThreadProcessId(window, out pid);
            if (pid != id) return true;
            var message = new StringBuilder(512);
            EnumChildWindows(window, (child,ignored) => {
                SendMessage(child, 13, new IntPtr(message.Capacity), message);
                return !message.ToString().Contains("writable local folder");
            }, IntPtr.Zero);
            if (message.ToString().Contains("writable local folder"))
                found = PostMessage(window, 0x10, IntPtr.Zero, IntPtr.Zero);
            return !found;
        }, IntPtr.Zero);
        return found;
    }
    public static bool Close(int id) {
        bool sent = false;
        EnumWindows((window,extra) => {
            int pid;
            GetWindowThreadProcessId(window, out pid);
            if (pid != id) return true;
            var title = new StringBuilder(128);
            GetWindowText(window, title, title.Capacity);
            if (title.ToString().StartsWith("EnglishRoad"))
                sent = PostMessage(window, 0x10, IntPtr.Zero, IntPtr.Zero);
            return !sent;
        }, IntPtr.Zero);
        return sent;
    }
}
'@
function Get-ReadyCount {
    @(Get-ChildItem "$folder/Data/logs/*.log" -ErrorAction SilentlyContinue | Select-String 'shell_ready').Count
}
function Invoke-PortableLaunch {
    $prior = Get-ReadyCount
    $app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
    try {
        for ($i=0; $i -lt 100; $i++) {
            Start-Sleep -Milliseconds 150
            $app.Refresh()
            if ($app.HasExited) {throw 'Portable startup failed'}
            if ((Get-ReadyCount) -gt $prior) {break}
        }
        Start-Sleep -Seconds 1
        if ((Get-ReadyCount) -le $prior) {throw 'Shell did not load'}
        if (![PortableWindow]::Close($app.Id) -or !$app.WaitForExit(10000) -or $app.ExitCode) {throw 'Portable did not close normally'}
    } finally { if (!$app.HasExited) {$app.Kill()} }
}
$before = @(Get-InstalledSnapshot) -join '|'
Invoke-PortableLaunch
if (!(Test-Path -LiteralPath $db)) {throw 'Missing portable database'}
@'
const db = new (require('node:sqlite').DatabaseSync)(process.argv[2]);
db.exec(`PRAGMA foreign_keys=ON;
BEGIN;
INSERT INTO audio_sources VALUES(1,'.','fixture.wav','Fixture',2000,'none','2026-01-01');
INSERT INTO audio_segments VALUES(1,1,0,0,1000,NULL,'2026-01-01'),(2,1,1,1000,2000,NULL,'2026-01-01');
UPDATE app_state SET last_tab='shadowing',last_source_id=1,last_segment_index=1 WHERE id=1;
COMMIT;`);
db.close();
'@ | node - $db
if ($LASTEXITCODE) {throw 'Fixture failed'}
Invoke-PortableLaunch
@'
const db = new (require('node:sqlite').DatabaseSync)(process.argv[2],{readOnly:true});
if (!db.prepare("SELECT 1 FROM app_state a JOIN episode_positions p ON p.source_id=a.last_source_id AND p.seq_index=a.last_segment_index WHERE a.last_tab='shadowing' AND p.source_id=1 AND p.seq_index=1").get()) throw Error('Progress lost');
db.close();
'@ | node - $db
if ($LASTEXITCODE) {throw 'Resume failed'}
if ($before -cne (@(Get-InstalledSnapshot) -join '|')) {throw 'Installed profile changed'}
'Portable progress retained across restart. Installed profile unchanged.'

# Restrict creation only in a new disposable directory. Restore its ACL even on failure.
$locked = "$stage/locked"
[void](New-Item -ItemType Directory -Path $locked)
Copy-Item -LiteralPath $exe -Destination $locked
$original = Get-Acl -LiteralPath $locked
$acl = Get-Acl -LiteralPath $locked
$acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
    [Security.Principal.WindowsIdentity]::GetCurrent().User,'CreateFiles,CreateDirectories','Deny'))
try {
    Set-Acl -LiteralPath $locked -AclObject $acl
    $app = Start-Process -FilePath "$locked/EnglishRoad.exe" -WindowStyle Hidden -PassThru
    try {
        for ($i=0; $i -lt 50; $i++) {
            Start-Sleep -Milliseconds 150
            if ([PortableWindow]::CheckGuidance($app.Id)) {break}
        }
        if ($i -eq 50 -or !$app.WaitForExit(5000) -or $app.ExitCode -ne 1 -or (Test-Path "$locked/Data")) {throw 'Expected guidance missing'}
        'Packaged Portable displayed writable folder guidance.'
    } finally { if (!$app.HasExited) {$app.Kill()} }
} finally { Set-Acl -LiteralPath $locked -AclObject $original }
if ($before -cne (@(Get-InstalledSnapshot) -join '|')) {throw 'Installed profile changed'}
