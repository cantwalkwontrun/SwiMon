# Reporting a security issue

Please [report a vulnerability privately](https://github.com/cantwalkwontrun/monitor-switcher-rust/security/advisories/new)
instead of posting details in a public issue or pull request.

Include the app version, Windows version, steps to reproduce and the impact
you observed. Use sample monitor names and profiles where possible. Remove
usernames, local paths, monitor serial numbers and device IDs from screenshots
or logs. Do not attach your settings folder or unedited diagnostic exports.

## Checking a download

Download the Windows executable and `SHA256SUMS.txt` from the
[same GitHub release](https://github.com/cantwalkwontrun/monitor-switcher-rust/releases/latest).
In PowerShell, open the download folder and run:

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\SwiMon.exe
```

For older releases, use `MonitorSwitcher.exe` instead. Compare the full hash
with the entry for that filename in `SHA256SUMS.txt`. If they differ, do not
run the file. Report the release version and both hashes privately.

The checksum verifies the file against the release, not the publisher's
identity. The executable is unsigned and Windows may show a SmartScreen
warning. Do not disable Windows security features to run it.
