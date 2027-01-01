# Tars

**[Download Tars 3.9.0.0 for Windows](https://github.com/Spleeen/Tars/releases/download/v3.9.0.0/Tars.3.9.0.0.exe)** | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/tag/v3.9.0.0)

Your PC slows down during a download. Click **I/O** on the Windows taskbar to see whether the drive is busy, how much space is left and how fast data is moving.

![Disk activity, transfer rates and free space above the live Windows taskbar](.github/live-disk.png)

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in by default. To switch from French, right-click a reading, choose **Réglages** and set **Langue** to **English**. Click **OK**.

Click any reading to open its panel. Choose a time range from one minute to an hour. Press <kbd>Esc</kbd> to close it.

Tars was tested on Windows 11 Pro Insider Preview (24H2, build 26200.5622). The minimum supported Windows version hasn’t been established.

## See what changed

Choose **Combined** in **Settings** > **Indicators** to keep several readings behind one taskbar button. Click a row to open its panel.

![CPU, memory, GPU, network and disk readings in one panel](.github/live-combined.png)

<details>
<summary>Check processor load and available memory</summary>

Compare time spent in applications and Windows with **CPU**. Open **Memory** to compare private process memory, other usage and available RAM in one bar. You can also show the busiest apps, with related processes grouped by name.

![Processor load and time spent in applications and Windows](.github/live-cpu.png)
![Private process memory, other usage and available RAM](.github/live-memory.png)

</details>

<details>
<summary>Compare upload and download speeds</summary>

**Network** overlays both directions on one chart by default. Check the gateway ping and the totals for the current interface below it.

![Upload and download activity, gateway latency and totals](.github/live-network.png)

</details>

<details>
<summary>Check video memory, temperatures and power draw</summary>

**GPU** shows how much video memory is in use and how close the card is to its slowdown temperature.

![Graphics memory, clocks, fan and temperature](.github/live-gpu.png)

Use **Sensors** for clocks and temperatures, then **Power** for CPU and GPU wattage. Readings depend on the hardware and drivers.

![Available temperature, clock and fan sensors](.github/live-sensors.png)
![Measured CPU and GPU power draw](.github/live-power.png)

</details>

## Get an alert when a problem lasts

Open **Settings** > **Alerts**. Drag a preset into the list, or select **+**, choose a threshold and duration, then click **Add**. New rules appear at the top. Drag to reorder them and click **Save**. Choose **Test** to send a Windows notification.

You can keep up to 12 independent rules. Each rule sends a single notification and resets when the condition clears. A load alert can name the app using the most CPU, memory or GPU at that moment.

![A saved CPU rule with three draggable presets and the plus button](.github/live-rules.png)

## Check for rain, snow or strong gusts

![Hourly weather, rainfall, solar events and the UV forecast](.github/live-weather.png)

Enable **Weather** and open its panel. Tars can use Windows location, fixed coordinates or up to five favorite cities. The taskbar shows the next likely rain or snow beside the temperature. A triangle marks gusts from 60 km/h. [How Tars uses your location](GUIDE.md#privacy-and-weather)

<details>
<summary>Look up sunset and the phase of the moon</summary>

Open **Astronomy** to track the moon phase and civil twilight. The solar path and UV forecast move together, with the current time at the center.

![The moon phase and a rolling 24-hour view of sunlight and UV](.github/live-astronomy.png)

</details>

## Choose what stays in view

Drag an indicator to reorder it. Hold <kbd>Shift</kbd> and drag to move the whole group. Inside a panel, drag tiles to rearrange them. Use the pencil to remove a tile or the curved arrow to restore hidden tiles. The gear opens settings for that panel.

Tars follows the Windows taskbar theme by default. You can also select **Light** or **Dark** under **Settings** > **General** > **Appearance**.

[Installation and settings](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

<details>
<summary>About Tars for Windows</summary>

![The four-part Tars icon, version, technology and design credits](.github/live-about.png)

</details>

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
