# Tars

**[Download Tars 3.10.0.0 for Windows](https://github.com/Spleeen/Tars/releases/download/v3.10.0.0/Tars.3.10.0.0.exe)** | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/tag/v3.10.0.0)

When your PC slows down, click **CPU** on the Windows taskbar. See how long the spike lasted and how much time went to apps and Windows.

![CPU usage above the live Windows taskbar](.github/live-cpu.png)

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in by default. To switch from French, right-click a reading, choose **Réglages** and set **Langue** to **English**. Click **OK**.

Click any reading to open its panel. For usage charts, choose a time range from one minute to an hour. Press <kbd>Esc</kbd> to close it.

Tars was tested on Windows 11 Pro Insider Preview (24H2, build 26200.5622). The minimum supported Windows version hasn’t been established.

## From left to right on the taskbar

### GPU

Check graphics load, video memory and the temperature at which the card starts to slow down.

![GPU panel above its taskbar indicator](.github/live-gpu.png)

### Memory

Compare private process memory, other usage and available RAM. Related processes can be grouped by application.

![Memory panel above its taskbar indicator](.github/live-memory.png)

### Network

Compare upload and download on the same scale. The panel also shows gateway latency and transfer totals.

![Network panel above its taskbar indicator](.github/live-network.png)

### Disk

Check free space, drive activity and read and write speeds. The volume name is obscured here for privacy.

![Disk panel above its taskbar indicator](.github/live-disk.png)

### Sensors

**Temp.** shows a sensor reading. On this PC it is the temperature of the same graphics card shown in **GPU**.

![Sensors panel above its taskbar indicator](.github/live-sensors.png)

### Power

Compare measured CPU and GPU power draw. Readings depend on the hardware and drivers.

![Power panel above its taskbar indicator](.github/live-power.png)

### Weather

Check the next likely rain or snow, wind gusts and hourly temperatures. The UV forecast has its own tile.

![Weather panel above its taskbar indicator](.github/live-weather.png)

### Combined

Pick what goes into a single taskbar indicator. Select the four squares, then click a row to open the corresponding panel.

![Combined panel above its taskbar indicator](.github/live-combined.png)

### Astronomy

Track the moon phase and civil twilight. The solar and UV curves move past the current time at the center.

![Astronomy panel above its taskbar indicator](.github/live-astronomy.png)

## Set up an alert

Drag a preset into the list or select **+** and choose a threshold and duration. Drag a rule to the line where you want it, or drop it in the removal area. Select **Save**, then **Test** to try a Windows notification.

A CPU, memory or GPU alert can identify the busiest app at that moment. Tars supports up to 12 separate rules.

![Saved memory and CPU alerts, preset rules and the drop area for removing a rule](.github/live-rules.png)

## Choose what you see

Drag indicators to reorder them. Hold <kbd>Shift</kbd> and drag to move the group. In a panel, use the pencil to remove tiles and the curved arrow to restore them. The gear opens the corresponding settings.

<details>
<summary>Arrange the indicators</summary>

![Arrange the indicators](.github/live-indicators.png)

</details>

<details>
<summary>Remove an alert with a drag</summary>

![Remove an alert with a drag](.github/live-drag-alert.png)

</details>

<details>
<summary>Find your position or add a favorite city</summary>

Select **My location** to use Windows location, or type a city and select **+**. Drag favorites to reorder them. Coordinates are hidden in this screenshot. [Privacy and weather](GUIDE.md#privacy-and-weather)

![Find your position or add a favorite city](.github/live-locations.png)

</details>

<details>
<summary>Choose CPU details</summary>

![Choose CPU details](.github/live-cpu-options.png)

</details>

<details>
<summary>Choose GPU readings</summary>

![Choose GPU readings](.github/live-gpu-options.png)

</details>

<details>
<summary>Group applications in Memory</summary>

![Group applications in Memory](.github/live-memory-options.png)

</details>

<details>
<summary>Choose an adapter and chart style</summary>

![Choose an adapter and chart style](.github/live-network-options.png)

</details>

<details>
<summary>Select drives and activity charts</summary>

Drive labels are obscured for privacy.

![Select drives and activity charts](.github/live-disk-options.png)

</details>

<details>
<summary>Choose temperature and clock sensors</summary>

![Choose temperature and clock sensors](.github/live-sensor-options.png)

</details>

<details>
<summary>Build a combined panel</summary>

![Build a combined panel](.github/live-combined-options.png)

</details>

<details>
<summary>Select the appearance and update interval</summary>

![Select the appearance and update interval](.github/live-general.png)

</details>

<details>
<summary>About Tars for Windows</summary>

![About Tars for Windows](.github/live-about.png)

</details>

[Installation and settings](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
