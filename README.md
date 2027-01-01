# Tars

**See what’s keeping your PC busy right from the taskbar.** Tars shows live CPU, memory and network activity alongside your Windows apps. When the fans spin up, click the CPU reading to see which apps are doing the most work.

**[Download Tars for Windows x64](https://github.com/Spleeen/Tars/releases/latest/download/Tars.3.4.0.1.exe)** | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/latest)

Version 3.4.0.1 - 01/01/2027 - Unsigned preview by Nicolas Richard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/taskbar-dark.png">
  <img src=".github/taskbar-light.png" alt="Tars taskbar indicators showing CPU, RAM, GPU temperature, network speeds, disk usage and rain at 14:00" width="695">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/cpu-dark.png">
  <img src=".github/cpu-light.png" alt="The CPU panel shows a brief spike to 100%, current load and five apps ranked by CPU use" width="421">
</picture>

*English views from Tars with simulated readings. The 14 Chrome processes share one row.*

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in. To switch from French, right-click a reading and select **Réglages** > **Langue** > **English** > **OK**.

- Click any reading for details. Press Escape to return to work.
- Drag an indicator or a panel tile to change its position. Shift-drag to move the whole group.
- Choose which readings to keep. If space runs out, open Tars from the notification area.

## Check the weather before you head out

Enable Weather and open the panel to see the next likely rain, hourly temperatures and sunset. The next likely rain appears beside the temperature on the taskbar. You can turn it off in Settings.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/weather-dark.png">
  <img src=".github/weather-light.png" alt="Example forecast for Paris with rain at 14:00, five daily temperature ranges and a sunset curve" width="375">
</picture>

*Simulated forecast. See [weather and privacy](GUIDE.md#privacy-and-weather) for location settings and data providers.*

[Installation, settings and rollback](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
