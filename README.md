# Tars

**[Download Tars 3.6.1.0 for Windows](https://github.com/Spleeen/Tars/releases/download/v3.6.1.0/Tars.3.6.1.0.exe)** | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/tag/v3.6.1.0)

Your PC slows down during a download. Click **I/O** on the Windows taskbar to see whether the drive is busy, how much space is left and how fast data is moving.

![The Disk panel above the Windows taskbar shows used space, a minute of disk activity and read and write speeds](.github/live-disk.png)

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in by default. To switch from French, right-click a reading, choose **Réglages** and set **Langue** to **English**. Click **OK**.

Click any reading to open its panel. Choose a time range from one minute to an hour. Press <kbd>Esc</kbd> to close it.

Tars was tested on Windows 11 Pro Insider Preview (24H2, build 26200.5622). The minimum supported Windows version hasn’t been established.

## See what changed

Choose **Combined** in **Settings** > **Indicators** to keep several readings behind one taskbar button. Click a row to open its panel.

![The Combined panel puts CPU, memory, GPU, network and disk activity in one list](.github/live-combined.png)

<details>
<summary>Check processor load and available memory</summary>

Compare time spent in applications and Windows with **CPU**. Open **Memory** to see how much RAM is available. You can also show the busiest apps, with related processes grouped by name.

![The CPU panel splits processor load into user and system time](.github/live-cpu.png)

![Memory usage, available RAM and the past minute of activity](.github/live-memory.png)

</details>

<details>
<summary>Compare upload and download speeds</summary>

**Network** overlays both directions on one chart by default. Check the gateway ping and the totals for the current interface below it.

![Upload and download rates over the past minute, with gateway latency and traffic totals](.github/live-network.png)

</details>

<details>
<summary>Check video memory, temperatures and power draw</summary>

**GPU** shows how much video memory is in use and how close the card is to its slowdown temperature.

![GPU activity, VRAM, clock speed, fan and temperature](.github/live-gpu.png)

Use **Sensors** for clocks and temperatures, then **Power** for CPU and GPU wattage. Readings depend on the hardware and drivers.

![Sensor readings and GPU temperature history](.github/live-sensors.png)

![CPU and GPU power draw on a desktop computer](.github/live-power.png)

</details>

## Get an alert when a problem lasts

Open **Settings** > **Alerts**. Pick a preset or choose **Add an alert**, set a threshold and duration, then click **Add**. Each rule appears under **My alerts**. Click **Save** to apply your list.

You can keep up to 12 independent rules. Each one sends a single notification and resets when the condition clears.

![One saved disk space alert and three optional presets in Tars Settings](.github/live-alerts.png)

## Check the next rain before heading out

Enable **Weather** and open its panel. Tars can use Windows location, fixed coordinates or up to five favorite cities. The taskbar shows the next likely rain beside the temperature. [How Tars uses your location](GUIDE.md#privacy-and-weather)

![Forecast with the next rain, wind gusts, UV index, daily lows and highs, and sunrise](.github/live-weather.png)

<details>
<summary>Look up sunset and the phase of the moon</summary>

In **Astronomy**, follow the two markers on the solar path to see when the sun rises and sets. The panel also shows the moon phase and the length of the night.

![Moon illumination, the solar path and the length of the night](.github/live-astronomy.png)

</details>

## Choose what stays in view

Drag an indicator to reorder it. Hold <kbd>Shift</kbd> and drag to move the whole group. Inside a panel, drag tiles to rearrange them. Use the pencil to remove a tile or the curved arrow to restore hidden tiles. The gear opens settings for that panel.

Tars follows the Windows taskbar theme by default. You can also select **Light** or **Dark** under **Settings** > **General** > **Appearance**.

[Installation and settings](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
