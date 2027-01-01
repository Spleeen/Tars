# Tars

**See what’s slowing down your PC without leaving the window you’re working in.** Tars shows CPU, memory, graphics, network and disk readings in the free space on your Windows taskbar. Click a reading to see its history.

**[Download Tars 3.5.0.0 for Windows x64](https://github.com/Spleeen/Tars/releases/download/v3.5.0.0/Tars.3.5.0.0.exe)** (unsigned preview) | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/tag/v3.5.0.0)

**New in 3.5** — Set a separate alert for each problem, remove tiles from a panel and see the next likely rain beside the temperature.

Five tabs into planning a weekend in Yosemite, your PC’s fans start spinning. Click **CPU**. The graph shows whether the spike lasted. Here, the CPU has been at 100% for nearly a minute.

![The CPU history panel opens above the live reading while a Yosemite itinerary remains open in Sublime Text and Chrome](.github/desktop-cpu.png)

## Find the app that’s using your resources

Open **CPU** or **Memory** to check the busiest apps. Tars groups processes by name, so you get one row for Chrome even with several tabs open. In **Settings** > **Memory**, choose whether to show the top three, five or eight apps.

Press <kbd>Esc</kbd> to close the panel. The numbers stay in view while you finish your packing list.

![Two Chrome windows and a trip checklist in Sublime Text with the Tars indicators along the bottom](.github/desktop.png)

<sub>These earlier views from version 3.4 combine captures of Tars, Chrome and Sublime Text from an isolated Windows desktop. The readings reflect the whole PC, including other work running in the background. The Windows taskbar itself is omitted.</sub>

## Is that upload still running?

You’ve started uploading a large file and switched back to your document. Glance at the up arrow to see how fast data is leaving your PC. Click it to see the last minute of traffic. Here the upload spiked, then slowed to 13.3 KB/s.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/network-dark.png">
  <img src=".github/network-light.png" alt="Network panel showing an upload spike in green and steadier download traffic in purple" width="425">
</picture>

Click **5 min**, **15 min** or **1 hr** to look further back. The two lines share a scale, so you can compare uploads and downloads at a glance.

## Get an alert only when a spike lasts

Open **Settings** > **Alerts**. Pick **CPU**, set **90%** and **15 s**, then click **Add**. Add a second rule for **Disk space used** at **85%** for **1 min**. Click **OK**. A short CPU spike won’t trigger either alert. Each rule has its own timer.

Use the gear in any panel to jump to its settings. To remove a tile, choose the pencil and click the cross. The curved arrow brings removed tiles back.

## How warm is the graphics card?

Click **GPU** to check temperature, clock speed and video memory while a game or video editor is running. On this PC, the card is idle at 48 °C. Its reported slowdown threshold is 83 °C. Available readings depend on the card.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/graphics-dark.png">
  <img src=".github/graphics-light.png" alt="GPU panel showing 15% video memory in use and a temperature of 48 °C against an 83 °C slowdown threshold" width="395">
</picture>

## Choose what stays in view

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/strip-dark.png">
  <img src=".github/strip-light.png" alt="Tars on the taskbar with CPU at 49%, RAM at 75%, GPU temperature at 48 °C, network speeds and disk usage" width="695">
</picture>

Right-click a reading and choose **Settings** > **Indicators**. Tick the readings you want. Drag a row to move it. On the taskbar, hold <kbd>Shift</kbd> and drag to move the whole group.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/indicators-dark.png">
  <img src=".github/indicators-light.png" alt="Indicators settings with CPU, memory, GPU, network and disks selected" width="660">
</picture>

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in by default. To switch from French, right-click a reading, choose **Réglages** and set **Langue** to **English**. Click **OK**.

Tars matches the Windows taskbar by default. You can also choose **Light** or **Dark** under **Settings** > **General** > **Appearance**.

Want to know whether to take an umbrella? Turn on **Weather** and open its panel once. When rain is likely, Tars shows the time beside the temperature. Add up to five cities in **Weather & sky** and use the panel arrow to switch between them. The forecast includes gusts, the UV index and sunset. [How Tars uses your location](GUIDE.md#privacy-and-weather)

[Installation and settings](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
