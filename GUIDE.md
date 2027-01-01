# Tars for Windows

Version 3.10.0.0 - 01/01/2027 - Nicolas Richard

## Install or update

Download [Tars.3.10.0.0.exe](https://github.com/Spleeen/Tars/releases/download/v3.10.0.0/Tars.3.10.0.0.exe). Check its SHA-256 against the [release notes](https://github.com/Spleeen/Tars/releases/tag/v3.10.0.0). This preview is unsigned. Keep the original file name and launch the file from Downloads. The installer and the application use the same executable. A renamed file can be installed from PowerShell with the `--install` argument.

Tars installs for the current Windows user in `%LOCALAPPDATA%\Programs\Tars`. It adds a Start menu shortcut and starts at sign-in by default on a fresh install. An update keeps the existing startup choice. Finish editing settings before updating.

Tars starts in French. Right-click a reading, choose **Réglages** and set **Langue** to **English**. **OK** saves and closes. **Save** applies your changes and keeps the current page open. **Cancel** or Escape drops edits made since the last save.

## Use the taskbar

- Click a reading to open its panel. Click a time interval to change the chart window. Press Escape to close the panel or Ctrl + comma to open Settings.
- Drag one indicator over another to rearrange them. Shift-drag moves the whole group. When the taskbar is full, use the notification area to reach Tars.
- Drag anywhere on a tile to move it. Scroll while dragging in a long panel. Escape cancels. Keyboard users can select the source and destination with Tab and Enter.
- Use Show or Hide in the footer to change which readings appear. Keep at least one visible. The combined view follows the indicator order.
- Network starts with overlaid charts. Disk and network charts each have their own mirrored, overlaid and separate modes. Existing choices survive updates.
- Load and capacity readings stay green through 33%, turn amber from 34% through 80%, and turn red above 80%. Colors follow the displayed percentage. The label and chart follow the taskbar text color. Choose Monochrome for neutral readings. Thermal thresholds are separate. Charts fill from left to right and then scroll. Adaptive sampling slows down when idle.

## What the readings mean

The strip uses free space on the primary horizontal taskbar, above or below the desktop. It yields to full-screen apps. Different shell replacements may expose different geometry and visibility events.

**Temp.** opens Sensors. On a PC with only a GPU temperature reading, **GPU** shows load and **Temp.** shows the temperature of the same graphics card. CPU temperature requires an accessible sensor. Tars checks Windows thermal zones explicitly labeled for the CPU and reads Core Temp shared memory when available. Generic ACPI temperatures are ignored. It does not install a driver or estimate missing values. NVIDIA readings may use a short-lived helper from the same executable. Available readings vary by hardware.

App rankings group processes by name. GPU load uses the busiest engine for each process. Network rankings use established IPv4 TCP connections on the selected adapter, excluding loopback. If Windows does not expose per-connection throughput, Tars shows connection counts. The interface totals still come from the adapter. Ping measures the local gateway.

**Used** shows the highest fill level among selected drives. **I/O** shows the highest activity when enabled. Mapped drives are optional. The capacity check runs in the background when the Disks panel opens, at most once a minute for network drives.

## Customize a panel

Select the gear to go to that panel’s settings. Select the pencil to edit tiles, then the cross on a tile to remove it. The last visible tile stays in place. The curved arrow restores removed tiles in that panel. The minus or plus button removes or adds the indicator on the taskbar.

In **Alerts**, select **+**, pick a metric, set its threshold and duration, and select **Add**. The new rule appears at the top. You can also drag a preset into the empty area or directly onto a saved rule to insert it there. Drag a rule to the insertion line, or focus it and press Ctrl + Up or Down. Drop it in the removal area at the bottom to remove it. Select Cancel to discard unsaved changes. To start with a preset, select CPU (90% for one minute), memory (85% for a minute), disk space (90% for two minutes) or GPU (95% for 45 seconds). You can change those values before adding the rule. Presets do not send notifications until you add and save them. Repeat for up to 12 rules. Select an existing rule to **Update** or **Delete** it. Click **Save** or **OK** to apply the list. Rules can share a metric, and each fires once until its condition clears. Disk alerts identify the fullest enabled drive and its free space. For CPU, memory and GPU alerts, Tars looks up the leading app while the threshold is exceeded. The app name and reading may appear in Windows notification history. These are local samples, not proof of what caused an issue. The flame requires a temperature reading near a reported thermal limit or at the GPU target.

Select **Test** to send a Windows notification. **Sent** means Windows accepted it. If you see **Blocked** or a banner is missing, choose **Windows notifications** to review app permissions and Do not disturb. Tars leaves other apps’ permissions alone.

**Match the taskbar** follows the system transparency preference. If the taskbar reports a uniform opacity, Tars limits the effect to keep text readable. Tars reads a single short row of taskbar pixels when opening a panel to match the shell color, discards them immediately and falls back to theme colors if unavailable. Custom shell blur and material effects may differ. The other themes keep panels opaque.

**Memory** uses private working sets when Windows supplies grouped process counters. The remaining used memory includes shared and system memory. If the breakdown is unavailable, the panel shows used and available memory.

## Privacy and weather

Charts stay in memory. Preferences are stored in the current user's registry. When enabled, public IP lookup contacts ipify on opening Network. Turn off Public IP to skip the request.

Tars waits until you open Weather, Astronomy or the Weather & sky settings with automatic location enabled before requesting your position from Windows. You may see a Windows permission prompt then. If location is off, use the link in the panel to review your Windows settings, then reopen the panel. On a PC without a location fix, choose a city or enter coordinates. When a position is available, the coordinate fields show the rounded values. Enable fixed coordinates to edit them. Select **My location** to return to the Windows location. Type one city and select **+** or press Enter. Store up to five favorites. Click a city to select it, drag a row to reorder the list or select the cross to remove a city. Click **Save** or **OK** to apply your changes. Select the arrow at the bottom of either panel to cycle through them and your default location. Open-Meteo receives the selected city name for a search and coordinates rounded to one decimal place for the forecast. If several cities share the same name, the first match is used. Check the country code or use fixed coordinates instead. Tars stores your manually entered favorites and coordinates in your Windows profile. The automatic location stays in memory. Turning off weather and solar times stops further requests.

Open Weather to load the forecast. **Rain and snow on the taskbar** is on by default and can be turned off in Settings. The short label uses the first future hourly forecast with at least 50% precipitation probability and rain, showers or snow. The time is local to the forecast location. The visible rain indicator refreshes the forecast every 30 minutes while the location remains in memory. It never asks for a fresh location in the background. The UV reading is current, while UV max is the daily peak. At forecast gusts of 60 km/h or more, the taskbar adds a triangle and shows gust speed in place of average wind. The UV scale uses neutral for zero, green for 1–2, yellow for 3–5, orange for 6–7, red for 8–10 and magenta for 11 or higher. Reopen the panel after the location expires, after locking Windows or when changing networks. This is a forecast, not an official alert. The separate Sun and UV index tiles span twelve hours on either side of the current time. Drag each tile independently. Sunrise and sunset appear above the horizon, with dawn and dusk below it. Dots mark the visible dawn, sunrise, sunset and dusk events. Civil twilight is estimated from the local date and latitude using [NOAA solar equations](https://gml.noaa.gov/grad/solcalc/solareqns.PDF) and the Open-Meteo sunrise and sunset times. The curve shows timing rather than angular elevation. At extreme latitudes some events may be absent. The lower graph uses hourly UV forecasts, including the previous day when the window crosses midnight. Rain and snow forecasts use whole hours. The moon phase is approximate.

Forecast data from [Open-Meteo](https://open-meteo.com/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Tars summarizes hourly and daily forecasts and calculates the precipitation label.

## Build and test

On x64 Windows, use MSYS2 UCRT64 with Rust, Cargo, GCC and windres installed. To compile the app without installing it, run this from the repository root in UCRT64.

```sh
cargo build --release --locked --manifest-path Sources/Cargo.toml
```

The default output is `Sources/target/release/Tars.exe`. To test the app and create the installer, open PowerShell 7 at the repository root. Put the UCRT64 bin directory on PATH or set `MSYS2_UCRT64` to it.

```powershell
.\Sources\build\compiler.ps1
.\Sources\tests\verifier.ps1
```

The build script runs the Rust tests and checks the executable, then writes `Build\Tars 3.10.0.0.exe`. Use `-HorsLigne` with a populated Cargo cache. The multiresolution icon is included. Only `-Icone` requires rsvg-convert. See [third-party notices](THIRD-PARTY-NOTICES.txt).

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
.\Tars.3.10.0.0.exe --rollback
```

To uninstall, use Windows Settings > Apps > Installed apps > Tars. Preferences remain in your profile.
