# Tars

**Keep an eye on your PC from the Windows taskbar.** Tars shows CPU usage, memory, GPU temperature, network speeds and disk space beside your app icons. Click a reading to see its history and more detail.

**[Download Tars 3.5.0.0 for Windows](https://github.com/Spleeen/Tars/releases/download/v3.5.0.0/Tars.3.5.0.0.exe)** | [Release notes and checksum](https://github.com/Spleeen/Tars/releases/tag/v3.5.0.0)

![Tars showing CPU, RAM, GPU, network and disk readings beside the notification area on a Windows 11 desktop](.github/windows-desktop.png)

[View the full desktop](.github/windows-desktop.png) to read the live indicators at the bottom right.

Tested on Windows 11 Pro Insider Preview (24H2, build 26200.5622). The minimum supported Windows version hasn’t been established.

## Find out what’s slowing down your PC

Click **CPU** or **Memory** to see which apps use the most resources. Tars groups processes by name. Switch between the last minute, 5 minutes, 15 minutes or an hour to see how long a spike lasted. Press <kbd>Esc</kbd> to close the panel.

Open **Network** to compare upload and download speeds on the same chart. **GPU** shows temperature, clock speed and video memory when your hardware reports them. **Used** shows the highest percentage of space used across your selected drives.

## Get alerts for sustained changes

In **Settings** > **Alerts**, choose **New alert**, pick a reading and set a threshold and duration. Select **Add**, then **Save**. You can set up to 12 rules. Each one sends a single notification and resets when the condition clears.

## Choose what stays in view

Right-click a reading and open **Settings** > **Indicators** to choose what appears on the taskbar. Drag an indicator to reorder it. Hold <kbd>Shift</kbd> and drag to move the whole group.

In a panel, drag tiles to rearrange them. Select the pencil to remove a tile or the curved arrow to restore hidden tiles. The gear opens settings for that panel.

Turn on **Weather** and open its panel to see when rain is likely. You can use Windows location or add up to five favorite cities. [How Tars uses your location](GUIDE.md#privacy-and-weather)

## Get started

Run the downloaded file. Tars installs for your Windows account and starts at sign-in by default. To switch from French, right-click a reading, choose **Réglages** and set **Langue** to **English**. Click **OK**.

Tars matches the Windows taskbar by default. You can also choose **Light** or **Dark** under **Settings** > **General** > **Appearance**.

[Installation and settings](GUIDE.md) | [Build and test](GUIDE.md#build-and-test) | [Changes](CHANGELOG.md)

## License

Tars source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Tars may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD-PARTY-NOTICES.txt) and [weather data credits](GUIDE.md#privacy-and-weather).
