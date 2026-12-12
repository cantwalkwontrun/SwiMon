<div lang="en-GB">

# SwiMon 1.2.1

Monitor Switcher is now **SwiMon**. Switch monitor profiles on Windows 10
and Windows 11 (x64) using your existing profiles and preferences.

## Download and run

Download **SwiMon.exe**, save it in a permanent folder and open it.
No installer, .NET runtime, WebView2 or NirSoft monitor tool is required.
The icon, fallback fonts, application runtime and licence texts are embedded.
The app uses Segoe UI when available. Windows supplies the system libraries and
graphics driver.

**Upgrading?** If you used **Start with Windows**, turn it off in Monitor
Switcher first. Choose **Exit** from its tray menu, open **SwiMon.exe** and
re-enable startup if needed. Both versions use `%APPDATA%\WorkMonitorSwitcher`
for settings and profiles. Update any shortcuts that point to the old executable.

## What's new

- New widescreen pixel-art app icon and a dedicated tray icon that fills
  the available space at different Windows display scales.
- Flatter navigation tabs, refreshed backgrounds and clearer diagnostics.
- The hippo's riverbank now follows sunrise and sunset offline using your
  Windows time zone. Preview day or night in Settings, or enter a nearby
  town's coordinates for closer timings. Reeds sway in the breeze and
  falling pixels reveal the new scene. Watch for the hippo tipping his top hat.
- Stronger checks for duplicate monitor identities and missing display modes,
  and safer settings backups if a file is locked.
- Updated the JSON parser to `serde_json` 1.0.157.

Windows Display Settings remains authoritative for arrangement, orientation and
resolution. Profiles select enabled monitors and optionally a main display;
they do not restore a stale saved arrangement. Unsafe overlapping or disconnected
layouts are rejected rather than silently repositioning displays. If rollback
cannot be verified, further display changes are locked until Windows Display
Settings has been checked and the app restarted.

Older version 1 settings are read without being overwritten on launch. Saving
changes writes version 2 settings. Rolling back to a version 1-only app also
requires a compatible local settings backup.

## Important

This executable is **not Authenticode-signed**. Windows SmartScreen may show an
unknown publisher or unrecognised app warning. Use the official release download
and compare its SHA-256 with **SHA256SUMS.txt**. No security settings are changed
by the app or need to be disabled.

Extended desktops are supported; mirrored/duplicated displays are not. A profile
containing a physically disconnected monitor fails safely rather than disabling
the remaining displays. Switching and physical reconnection remain dependent on
Windows and the graphics driver. No automatic update downloader is included.

Automated tests do not change displays; physical switching, reconnection, display
wake and graphics-driver behaviour require hardware validation.

</div>
