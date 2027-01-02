# NexusLink @VERSION@

基于 [NectarLink](https://github.com/thtbee/nectarlink) 二次开发的全平台构建产物，版本号不变时发布会替换同版本 Release。

## 下哪个文件

文件名统一为 `NexusLink-@VERSION@-<平台>-<架构>.<扩展名>`，`SHA256SUMS.txt` 为全部文件的 SHA-256 校验清单。

**Windows（最常被问到的）**
- Intel / AMD 的 64 位 Windows 10/11：**`NexusLink-@VERSION@-windows-x64-setup.exe`**
- 骁龙 / ARM 的 Windows 设备：`NexusLink-@VERSION@-windows-arm64-setup.exe`
- 不确定选 x64；装不上再试 arm64。带 `-cli` 的是命令行工具，不是桌面应用

**Android**
- 64 位 ARM（现在的绝大多数手机）：`NexusLink-@VERSION@-android-armv8.apk`
- 32 位 ARM 老设备：`NexusLink-@VERSION@-android-armv7.apk`
- 不确定：`NexusLink-@VERSION@-android-universal.apk`（完整包，含两种架构，体积最大）
- 三个包使用同一固定签名（证书 SHA-256：`10:A3:02:BB:A1:5B:C8:7D:7F:7D:7A:3E:E9:FC:E1:E0:27:31:1B:27:29:65:B9:26:D4:DE:8D:3C:60:B1:AA:B2`），每次构建签名一致，可直接覆盖安装/升级，不会报"签名冲突"

**其余平台**
| 平台 | 文件 |
|---|---|
| macOS（通用） | `NexusLink-@VERSION@-macos-universal.dmg` |
| Linux x86_64 / aarch64 | `NexusLink-@VERSION@-linux-<arch>.deb`、`.rpm`、`.AppImage`、`.tar.gz` |
| 命令行版（可选） | `NexusLink-@VERSION@-<平台>-<架构>-cli.tar.gz`，Linux 另有 `...-cli.tar.xz` |

Linux 一键安装：`curl -fsSL https://github.com/u102l9/nexuslink/releases/latest/download/install.sh | sh`

## 这版包含

- 每设备内网 / 公网模式（可随时修改）、直连失败自动降级、内网恢复自动回切
- 中继省流量、传输压缩与自适应分块
- 「本机屏幕安全模式」开关（关掉后电脑可直接投屏/控制，默认开启）与超低延迟输入调优
- 全平台打包：Windows / macOS / Linux / Android 各架构 + CLI

完整介绍见[仓库首页](https://github.com/u102l9/nexuslink#readme)。
