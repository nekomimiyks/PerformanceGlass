# Performance Glass – PC Performance Monitor

[日本語](../../README.md) · **English** · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md)

A lightweight desktop performance monitor for Windows 10 and 11 (x64). One chart tracks CPU, memory, disk, Ethernet, Wi-Fi and GPU activity, with updates about once a second.

Choose a history range of 1 min, 10 min, 60 min, 6 h or 12 h. Read CPU speed, memory usage, disk reads and writes, network traffic, dedicated GPU memory and temperatures when available. The app follows Windows display scaling, theme and language. You can also select the interface language manually.

Use the right-click menu to keep the graph visible while showing the icon only in the system tray. This setting is saved across restarts.

Open About to rate the app in Microsoft Store, request a feature or report a bug on GitHub.

0.1.28 — The app name now describes its function in your language. The GitHub installer creates a desktop shortcut only on first install. Updates leave deleted shortcuts removed.

## Download

Run the latest `PerformanceGlass-v*-Windows-x64-Setup.exe`. Choose **Yes** at the end to start the app, or **No** to finish without launching. Settings from the ZIP edition carry over for the same Windows user. The GitHub installer is unsigned.

[GitHub Releases](https://github.com/nekomimiyks/PerformanceGlass/releases/latest) · [Microsoft Store](https://apps.microsoft.com/detail/9PJ34ZZHSD01)

The GitHub installer creates a desktop shortcut only on the first installation. In the GitHub edition, enable **Check for updates automatically** from the right-click menu to check on launch and every 24 hours while the app is running. The setting is off by default. Select **Update** in the notification to download, verify and start the installer. To update later, choose **Available update** from the right-click menu.

The app displays CPU temperature automatically when it can read values from a running local WMI provider with its current permissions. The GitHub build includes a sensor helper that is off by default. Administrator access and PawnIO installation are offered only when you explicitly enable the helper.

## Screenshots

Screenshots use sample data.

### Normal (Dark)

![Normal (Dark)](../images/en/normal.png)

### Normal (Light)

![Normal (Light)](../images/en/normal-light.png)

### Chart only (Dark)

![Chart only (Dark)](../images/en/graph-only.png)

### Chart only (Light)

![Chart only (Light)](../images/en/graph-only-light.png)

## Back up and restore settings

Right-click and choose **Back up settings** to save a `.pgbackup` file. Choose **Restore settings**, open the file and confirm to apply the saved display preferences. The backup excludes measurement history, Windows startup and administrator access choices.

## Controls

- Double-click the chart or press `F11` to toggle the frame without moving or resizing the chart.
- Drag an edge or corner to resize. Chart-only mode can shrink to 280 × 60 physical pixels.
- Hover over the chart to read values. Right-click or press `F10` for history ranges, language, taskbar graph and optional system tray mode. Tray mode is off by default.

Open About this app from the right-click menu to see the running version and links to the publisher’s apps on GitHub and Microsoft Store.

When the app starts, including at Windows sign-in, the graph opens at its saved position and size, even if it was minimized or hidden in the tray.

The Microsoft Store edition can now restart after an app update closes it while it is running.

[Privacy policy (Japanese)](../privacy.md) · [MIT license](../../LICENSE) · [Third-party notices](../../THIRD_PARTY_NOTICES.txt)
