# Tars for Windows

Version 3.4.0.1 - 01/01/2027 - Nicolas Richard

## Install or update

Download [Tars.3.4.0.1.exe](https://github.com/Spleeen/Tars/releases/download/v3.4.0.1/Tars.3.4.0.1.exe). Check its SHA-256 against the [release notes](https://github.com/Spleeen/Tars/releases/tag/v3.4.0.1). This preview is unsigned. Keep the original file name and launch the file from Downloads. The installer and the application use the same executable. A renamed file can be installed from PowerShell with the `--install` argument.

Tars installs for the current Windows user in `%LOCALAPPDATA%\Programs\Tars`. It adds a Start menu shortcut and starts at sign-in by default on a fresh install. An update keeps the existing startup choice. Finish editing settings before updating.

Tars starts in French. Right-click a reading, choose **Réglages** and set **Langue** to **English**. **OK** saves and closes. **Save** applies your changes and keeps the current page open. **Cancel** or Escape drops edits made since the last save.

## Use the taskbar

- Click a reading to open its panel. Click a time interval to change the chart window. Press Escape to close the panel or Ctrl + comma to open Settings.
- Drag one indicator over another to rearrange them. Shift-drag moves the whole group. When the taskbar is full, use the notification area to reach Tars.
- Drag anywhere on a tile to move it. Scroll while dragging in a long panel. Escape cancels. Keyboard users can select the source and destination with Tab and Enter.
- Use Show or Hide in the footer to change which readings appear. Keep at least one visible. The combined view follows the indicator order.
- Network starts with overlaid charts. Disk and network charts each have their own mirrored, overlaid and separate modes. Existing choices survive updates.
- Only the CPU percentage is green in the taskbar CPU indicator. Its label and sparkline use the taskbar text color. In the detail panel, utilization above 33% turns amber and reaches red at 70%. Thermal thresholds are separate. Charts fill from left to right and then scroll. Adaptive sampling slows down when idle.

## What the readings mean

The strip uses free space on the primary horizontal taskbar, above or below the desktop. It yields to full-screen apps. Different shell replacements may expose different geometry and visibility events.

CPU temperature requires an accessible sensor. Tars reads Core Temp shared memory when available. It does not install a driver or estimate missing values. NVIDIA readings may use a short-lived helper from the same executable. Available readings vary by hardware.

App rankings group processes by name. GPU load uses the busiest engine for each process. Network rankings use established IPv4 TCP connections on the selected adapter, excluding loopback. If Windows does not expose per-connection throughput, Tars shows connection counts. The interface totals still come from the adapter. Ping measures the local gateway.

**Used** shows the highest fill level among selected drives. **I/O** shows the highest activity when enabled. Mapped drives are optional. The capacity check runs in the background when the Disks panel opens, at most once a minute for network drives.

## Privacy and weather

Charts stay in memory. Preferences are stored in the current user's registry. When enabled, public IP lookup contacts ipify on opening Network. Turn off Public IP to skip the request.

Opening Weather or Astronomy with location enabled can contact ipwho.is to estimate the city from your public IP. Set fixed coordinates to skip that lookup. Open-Meteo receives coordinates rounded to one decimal place. Disable weather and solar times to skip these requests. No API key is needed.

Open Weather to load the forecast. **Next rain on the taskbar** is on by default and can be turned off in Settings. The short label uses the first future hourly forecast with at least 50% precipitation probability and a nonzero rain or shower amount. The time is local to the forecast location. The visible rain indicator refreshes the forecast every 30 minutes while the location remains in memory. It never renews IP geolocation in the background. Reopen the panel after the location expires, after locking Windows or when changing networks. This is a forecast, not an official alert. The solar curve and moon phase are approximate.

Forecast data from [Open-Meteo](https://open-meteo.com/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Tars summarizes hourly and daily forecasts and calculates the rain label.

## Build and test

On x64 Windows, use PowerShell 7, MSYS2 UCRT64, Rust with the GNU toolchain, Cargo, GCC and windres. Put the UCRT64 bin directory on PATH or set `MSYS2_UCRT64` to it. Run from the repository root.

```powershell
.\Sources\build\compiler.ps1
.\Sources\tests\verifier.ps1
```

The build script runs the Rust tests and checks the executable, then writes `Build\Tars 3.4.0.1.exe`. Use `-HorsLigne` with a populated Cargo cache. The multiresolution icon is included. Only `-Icone` requires rsvg-convert. See [third-party notices](THIRD-PARTY-NOTICES.txt).

To exercise 20 hide and reveal cycles with the Windows compositor, run this test in an interactive session from `Sources`. It uses a transparent test window and leaves taskbar settings alone.

```powershell
$env:TARS_TEST_COMPOSITOR = '1'
try { cargo test --locked stationary_window_follows_dwm_cloaking -- --nocapture }
finally { Remove-Item Env:TARS_TEST_COMPOSITOR }
```

The isolated tests exercise both languages, light and dark themes, scaling, saving, dragging and sample data. To check a running installation, use the following commands.

```powershell
.\Sources\tests\verifier.ps1 -Installe
$app = "$env:LOCALAPPDATA\Programs\Tars\Tars.exe"
& $app --status | Out-String
& $app --track-test | Out-String
```

The 16-second trace reports only geometry and visibility changes. Toggle taskbar auto-hide, move to the activation edge and back, and restore your original preference. Check that the strip hides with the shell, returns to the same edge and never blocks the pointer. Repeat with a maximized window and after leaving full screen. The separate `--stack-test` uses test windows to exercise occlusion and focus. It cannot certify flicker-free behavior in every shell.

For bug reports, include the app version, Windows version, scaling, affected panel and steps to reproduce. Remove private addresses, locations, drive names and identifying app data from screenshots.

## Roll back or remove

If the previous executable is available, run the downloaded installer from its own directory to swap the two versions.

```powershell
.\Tars.3.4.0.1.exe --rollback
```

To uninstall, use Windows Settings > Apps > Installed apps > Tars. Preferences remain in your profile.
