# Windows packaging

## Build and verification

Run on Windows x64 with the prerequisites in README and the locked dependencies already available. Use a clean workspace. The WiX 3.14.1 compiler archive comes from [the WiX release](https://github.com/wixtoolset/wix3/releases/tag/wix3141rtm). Store the reviewed wix314-binaries.zip under tmp/package-tools. Confirm its SHA-256 against the [Tauri bundler source](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/msi/mod.rs), inspect archive contents and scan locally before use. WiX and its targets are build tools only. Review tool support before public release.

Run in PowerShell 7 from the project root.

~~~powershell
. ./scripts/Enter-DevShell.ps1
npm test -- --watch=false
npm run build
./scripts/Build-Desktop.ps1
./scripts/Package-Windows.ps1
~~~

Build-Desktop remaps personal source paths and builds portable first, then restores the installed build as the default output. Package-Windows refuses to overwrite a previous artifact. It puts a clean ZIP, MSI and SHA256SUMS.txt under releases/<version>. Test-Packages checks payload names, extracts an administrative image without registering an installation, verifies exact bytes, checks Authenticode and regenerates the checksum manifest. Only run it on a trusted local build. Compare checksums over a separate trusted channel before transfer.

## Version and identity

The EXE and package names use 0.1.0-alpha.2. The internal MSI upgrade number is 0.0.102. Windows Installer compares three numeric fields. Reserve higher pre-release values below 0.1.0 for this line. Change ProductCode and the expected version in the packaging checks per new version, keep UpgradeCode constant and test both directions. [Windows Installer ProductVersion](https://learn.microsoft.com/en-us/windows/win32/msi/productversion)

## Signing sequence

1. Use the approved publisher identity and protected signing service or hardware certificate. Never include a key, certificate password or token in source or logs. Keep private personal builds separate from organizational credentials.
2. Sign and timestamp **both** Release executables before packaging. Use SHA-256 for file and timestamp digests. Run Package-Windows.ps1 -RequireSignedPayload.
3. Sign and timestamp the resulting MSI. Run Test-Packages.ps1 -RequireSignature to reject unsigned payloads or missing timestamps and refresh checksums. Inspect the publisher against the intended identity separately. Verify trust on a clean Windows machine. [Microsoft SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool)
4. Publish only after acceptance. Hash verification cannot identify a publisher. Do not install a self-signed root to suppress warnings.

## Acceptance checklist

- [ ] On a clean standard-user account test per-user install, Start launch and offline playback. Check the missing WebView2 message separately.
- [ ] Upgrade a populated disposable profile, uninstall, confirm data retention and test restore from a closed-app backup.
- [x] Test Portable in a writable folder with spaces and non-ASCII characters, close and reopen and verify its data stays separate.
- [ ] Verify keyboard, microphone, comparison and real Anki media import on the target device.
- [ ] Verify publisher, timestamp, release notes, artifact integrity and license inventory before broader distribution.

[[Windows release readiness]]
