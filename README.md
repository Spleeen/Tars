# Tars

**Keep an eye on your PC from the Windows taskbar.** Tars puts CPU, memory, GPU, network and disk readings in the space beside your apps. Click a number to see what changed, then press <kbd>Esc</kbd> to get back to work.

**[Download Tars 3.4.0.1 for Windows x64](https://github.com/Spleeen/Tars/releases/download/v3.4.0.1/Tars.3.4.0.1.exe)** (unsigned preview) | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/tag/v3.4.0.1)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/strip-dark.png">
  <img src=".github/strip-light.png" alt="Tars on the taskbar with CPU at 49%, RAM at 75%, GPU temperature at 48 °C, network speeds and disk usage" width="695">
</picture>

## Is that upload still running?

You’ve started uploading a large file and switched back to your document. Glance at the up arrow to see how fast data is leaving your PC. Click it to see the last minute of traffic. Here the upload spiked, then slowed to 13.3 KB/s.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/network-dark.png">
  <img src=".github/network-light.png" alt="Network panel showing an upload spike in green and steadier download traffic in purple" width="425">
</picture>

Click **5 min**, **15 min** or **1 hr** to look further back. The two lines share a scale, so you can compare uploads and downloads at a glance.

## How warm is the graphics card?

Click **GPU** to check temperature, clock speed and video memory while a game or video editor is running. On this PC, the card is idle at 48 °C. Its reported slowdown threshold is 83 °C. Available readings depend on the card.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/graphics-dark.png">
  <img src=".github/graphics-light.png" alt="GPU panel showing 15% video memory in use and a temperature of 48 °C against an 83 °C slowdown threshold" width="395">
</picture>

## Choose what stays in view

Right-click a reading and choose **Settings** > **Indicators**. Tick the readings you want. Drag a row to move it. On the taskbar, hold <kbd>Shift</kbd> and drag to move the whole group.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/indicators-dark.png">
  <img src=".github/indicators-light.png" alt="Indicators settings with CPU, memory, GPU, network and disks selected" width="660">
</picture>

## Ignore brief CPU spikes

Want a heads-up only when CPU usage stays high? Check **CPU load** in **Alerts**, set the threshold to **90%** and choose **15 s**. Tars sends one notification per sustained event.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/alerts-dark.png">
  <img src=".github/alerts-light.png" alt="Alerts settings with a 90% threshold and a 15-second minimum duration, before selecting CPU load" width="660">
</picture>

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in by default. To switch from French, right-click a reading, choose **Réglages** and set **Langue** to **English**. Click **OK**.

Want to know whether to take an umbrella? Turn on **Weather** and open its panel once. When rain is likely, Tars shows the time beside the temperature. [How Tars uses your location](GUIDE.md#privacy-and-weather)

[Installation and settings](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
