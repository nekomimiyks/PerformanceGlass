# Performance Glass – 电脑性能监视器

[日本語](../../README.md) · [English](README.en.md) · **简体中文** · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md)

适用于 Windows 10 和 11（x64）的轻量级桌面性能监视器。CPU、内存、磁盘、以太网、Wi-Fi 和 GPU 活动集中在一张图表中，约每秒更新一次。

可选择 1 分钟、10 分钟、60 分钟、6 小时或 12 小时的历史范围。支持查看 CPU 频率、内存用量、磁盘读写速度、网络流量、专用 GPU 显存及可获取的温度。应用会跟随 Windows 的缩放、主题和显示语言，也可手动切换语言。

右键菜单新增选项，可保持图表可见，仅在系统托盘显示图标。重启后保留设置。

在“关于此应用”中，可以前往 Microsoft Store 评价应用，或在 GitHub 上建议新功能和报告问题。

0.1.28 — 应用名称现在包含本地化功能说明。GitHub 版仅在首次安装时创建桌面快捷方式，更新时不会恢复已删除的快捷方式。

## 下载

运行最新版 `PerformanceGlass-v*-Windows-x64-Setup.exe`。安装完成后，选择“是”启动应用，选择“否”直接退出。在同一个 Windows 用户下，原 ZIP 版的设置会保留。GitHub 安装程序未签名。

[GitHub Releases](https://github.com/nekomimiyks/PerformanceGlass/releases/latest) · [Microsoft Store](https://apps.microsoft.com/detail/9PJ34ZZHSD01)

GitHub 版仅在首次安装时创建桌面快捷方式。在 GitHub 版中，可通过右键菜单启用默认关闭的自动更新检查。发现新版本后，选择 **更新** 即可下载、验证并启动安装程序。

应用可使用当前权限读取正在运行的本机兼容 WMI 提供程序时，会显示 CPU 温度。 GitHub 版的 CPU 温度辅助功能默认关闭。只有手动启用该功能时，应用才会询问是否安装 PawnIO 或申请管理员权限。

## 屏幕截图

截图使用示例数据。

### 常规显示 (深色)

![常规显示 (深色)](../images/zh-Hans/normal.png)

### 常规显示 (浅色)

![常规显示 (浅色)](../images/zh-Hans/normal-light.png)

### 仅显示图表 (深色)

![仅显示图表 (深色)](../images/zh-Hans/graph-only.png)

### 仅显示图表 (浅色)

![仅显示图表 (浅色)](../images/zh-Hans/graph-only-light.png)

## 备份与恢复设置

右键单击并选择 **备份设置** 保存 `.pgbackup` 文件。选择 **恢复设置**，打开该文件并确认，即可应用保存的显示设置。备份不含监测历史、Windows 自启动设置及管理员权限选择。

## 操作

- 双击图表或按 `F11` 切换窗口边框，图表的大小和位置保持不变。
- 拖动窗口边缘或角落调整尺寸。仅显示图表时最小可缩至 280 × 60 物理像素。
- 将鼠标悬停在图表上可查看数值。右键单击或按 `F10` 可设置历史范围、语言、任务栏图表和系统托盘常驻。托盘常驻默认关闭。

从右键菜单打开“关于此应用”，可查看当前运行的版本，以及发布者在 GitHub 和 Microsoft Store 上的应用链接。

启动应用时（包括登录 Windows 时自动启动），始终按保存的位置和大小显示图表。

Microsoft Store 版在运行期间因应用更新而关闭时，现在可以在更新完成后自动重新启动。

[隐私政策（日文）](../privacy.md) · [MIT 许可证](../../LICENSE) · [第三方声明](../../THIRD_PARTY_NOTICES.txt)
