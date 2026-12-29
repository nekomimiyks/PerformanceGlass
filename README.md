# Performance Glass – PCパフォーマンスモニター

**日本語** · [English](docs/readme/README.en.md) · [简体中文](docs/readme/README.zh-Hans.md) · [繁體中文](docs/readme/README.zh-Hant.md) · [한국어](docs/readme/README.ko.md) · [Deutsch](docs/readme/README.de.md) · [Français](docs/readme/README.fr.md) · [Español](docs/readme/README.es.md) · [Português](docs/readme/README.pt.md) · [Italiano](docs/readme/README.it.md) · [Русский](docs/readme/README.ru.md) · [Bahasa Indonesia](docs/readme/README.id.md)

Windows 10 / 11（x64）向けの軽量な常駐パフォーマンスモニターです。

- CPU・メモリ・ディスク・Ethernet・Wi-Fi・GPUを1つのグラフに重ねて約1秒ごとに更新
- 表示期間は1分・10分・60分・6時間・12時間
- CPU速度、メモリ使用量、ディスク読み書き、通信の送受信、GPU専用メモリ、CPU・GPU温度を表示
- Windowsのライト／ダーク設定とDPIに対応。表示言語は12言語から自動選択または手動で切り替え

取得できない項目は非表示です。CPU温度は、起動済みのLibre Hardware MonitorやOpen Hardware Monitorが公開している値を、現在の権限で読める場合に自動表示します。GitHub版の「CPU温度の補助機能」は既定でオフです。この項目を手動で有効にしたときだけ、必要に応じて管理者権限や同梱のPawnIOインストーラーの起動を確認します。[PawnIO](https://pawnio.eu/)

右クリックメニューから、グラフを表示したままタスクバーのアイコンを隠し、トレイにだけ表示できるようになりました。設定は再起動後も保持されます。

「アプリについて」から、Microsoft Storeでの評価と、GitHubでの機能リクエスト・不具合報告ができるようになりました。

0.1.28 — アプリ名に各言語の機能説明を追加しました。GitHub版は初回インストール時にデスクトップショートカットを作成します。更新時には削除したショートカットを復元しません。

## ダウンロード

最新版の `PerformanceGlass-v*-Windows-x64-Setup.exe` を起動してインストールします。完了時に「はい」を選ぶと起動し、「いいえ」を選ぶと終了します。旧ZIP版の表示設定は同じWindowsユーザーで引き継がれます。GitHub版のインストーラーは未署名です。 [GitHub Releases](https://github.com/nekomimiyks/PerformanceGlass/releases/latest)

インストーラーで同じ場所に更新すると、起動中のアプリは設定を保存して自動終了します。通知領域に格納中も同様です。

GitHub版は初回インストール時だけデスクトップにショートカットを作成します。GitHub版の右クリックメニューで「アップデートを自動確認」を有効にすると、起動時と起動中は24時間ごとに最新版を確認します。既定はオフです。新版の通知で「更新」を選ぶと、公式インストーラーを取得・検証して起動します。後から更新する場合は、右クリックメニューの「利用可能なアップデート」を選びます。

Microsoft Storeからも入手できます。[Microsoft Store版](https://apps.microsoft.com/detail/9PJ34ZZHSD01)

## スクリーンショット

掲載画像はデモデータで撮影しています。

### 通常表示・ダーク

![通常表示・ダーク](docs/images/normal.png)

### 通常表示・ライト

![通常表示・ライト](docs/images/normal-light.png)

### グラフ専用・ダーク

![グラフ専用・ダーク](docs/images/graph-only.png)

### グラフ専用・ライト

![グラフ専用・ライト](docs/images/graph-only-light.png)

## 設定のバックアップと復元

右クリック → **設定をバックアップ** で `.pgbackup` ファイルを保存します。右クリック → **設定を復元** でそのファイルを開き、確認画面で「はい」を選ぶと現在の表示設定に反映されます。計測履歴、Windowsの自動起動、管理者権限の許可はバックアップに含まれません。

## 操作

Microsoft Store版は、実行中にアプリの更新で閉じられた場合、更新後にWindowsから再起動できるようになりました。

Windowsへのログオン時や手動起動時は、前回最小化していた場合やトレイに格納していた場合も、保存した位置とサイズでグラフを表示します。Store更新直後の自動再起動では、更新前の表示状態も復元します。

右クリックメニューの「アプリについて」で、起動中のバージョンとGitHub・Microsoft Storeの公開アプリへのリンクを確認できます。

| 操作 | 動作 |
| --- | --- |
| グラフをダブルクリック／F11 | グラフの大きさと位置を保ったまま枠を切替 |
| 辺・角をドラッグ | サイズを変更。グラフ専用表示は最小280×60物理px |
| グラフ専用表示の内側をドラッグ | ウィンドウを移動 |
| グラフにマウスを置く | その時刻の数値を表示 |
| 右クリック／F10 | 期間・表示項目・言語・最前面・自動起動・終了 |
| 右クリック → タスクバーのグラフ | ミニグラフに表示する値を選択。既定はCPU使用率 |
| 右クリック → タスクトレイに常駐 | 有効にすると、×や最小化で通知領域に格納。既定はオフ |

常駐をオフにすると、×で終了し、最小化ではタスクバーに残ります。常駐中は通知領域のアイコンにもミニグラフを表示します。履歴はメモリに最大約12時間分を保持し、終了すると消えます。

## ソースからビルドする場合

以下の開発ツールは、ソースからEXEを作る場合にだけ必要です。通常は上記のインストーラーを利用してください。

PowerShellとRustに加え、GNU版はMinGW（`windres.exe`を含む）、MSVC版はC++ Build ToolsとWindows SDKを用意してください。

```powershell
.\build.ps1
.\build.ps1 -Target x86_64-pc-windows-msvc
```

インストーラーを作る場合は、Inno SetupとCPU温度用の同梱ファイルが必要です。EXE、`LICENSE`、`THIRD_PARTY_NOTICES.txt` を `package` に置き、次のコマンドを実行します。

```powershell
.\packaging\cpu-sensor\build.ps1 -OutputDirectory package\cpu-sensor -CacheDirectory dist\cpu-sensor-cache
.\packaging\build-installer.ps1 -PackageDirectory package
```

[プライバシー](docs/privacy.md) · [MITライセンス](LICENSE) · [第三者表記](THIRD_PARTY_NOTICES.txt)
