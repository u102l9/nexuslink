<p align="center"><b>简体中文</b> | <a href="docs/README.en.md">English</a></p>

<div align="center">

<img src="assets/brand/icon.svg" alt="" width="96" height="96">

# NexusLink

**把你的 Android 手机和电脑，连成一台设备。**

通知、消息、通话、剪贴板、文件、照片、屏幕镜像，以及把手机应用放进窗口。支持 Windows 10 (2004+)、Windows 11、Linux、macOS（预览版）与 Android 8.0+。本地优先，端到端加密，无需账号，不经过云端。

[![Latest release](https://img.shields.io/github/v/release/u102l9/nexuslink?label=download)](https://github.com/u102l9/nexuslink/releases/latest)
[![打包](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml/badge.svg)](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml)
[![Apps: GPL-3.0-or-later](https://img.shields.io/badge/apps-GPL--3.0--or--later-blue)](LICENSES/LICENSING.md)
[![Core: MPL-2.0](https://img.shields.io/badge/core-MPL--2.0-blue)](LICENSES/LICENSING.md)

</div>

<p align="center">
  <img src="docs/screenshots/desktop-glass-home.png" alt="桌面端首页" width="880">
</p>

## 关于 NexusLink

> **二次开发说明**：本项目是基于 [NectarLink](https://github.com/thtbee/nectarlink)（原项目地址：https://github.com/thtbee/nectarlink）的二改版本，改名为 NexusLink。原项目的功能与许可归原作者所有；本仓库只做本地化定制、内网/公网模式、传输压缩与全平台打包。客户端界面与系统显示均使用 NexusLink 名称，仓库介绍中保留原项目名仅用于说明来源。

**当前版本 0.0.1 · 应用包名 `com.nexus.link` · 仓库 https://github.com/u102l9/nexuslink**

NexusLink 把通知、短信、剪贴板、文件、照片和投屏合成一个应用：一台设备只装一个，就能和身边的电脑互通。所有连接默认走局域网，端到端加密，不需要账号，也不依赖云服务。

在这个版本里增加了：

- **每设备的内网 / 公网模式**：记住每台设备走内网还是公网，随时可改；直连不上自动降级到中继，内网恢复后自动回切，带最短驻留与切换冷却防抖。
- **省流量**：中继上默认挂起大传输，回到内网后由发送队列与 `.part` 偏移续传。
- **电脑控制手机可用到底**：设置 → 连接 →「本机屏幕安全模式」关闭后，已配对电脑无需手机端逐次确认、也无需 USB 调试授权即可投屏与点按应用自身界面；默认开启，保持原有的本机确认保护。
- **超低延迟**：指针/手写笔/按键走 QUIC datagram，重放间隔压到 1 ms，输入速率上限提高到 1000/s，缩小 datagram 排队与拥塞队列，减少 Wi-Fi 抖动后的追赶时间。
- **压缩与传输调优**：双方协商 `core.compress` 后才压缩服务流帧，小帧与已编码格式自动跳过；分块按 RTT、带宽和丢包自适应。BLAKE3 摘要与断点续传仍按明文计算。

技术细节见 [链路模式与压缩说明（中文）](docs/technical/link-mode.zh-CN.md)，使用说明见[中文指南](docs/guide/README.zh-CN.md)。

## 下载哪个文件

每个 Release 里的文件都按 `NexusLink-0.0.1-<平台>-<架构>.<扩展名>` 命名，`SHA256SUMS.txt` 用来校验。

**Windows 用户看这里**
- 绝大多数电脑（Intel / AMD 处理器、64 位 Windows 10/11）：下 **`NexusLink-0.0.1-windows-x64-setup.exe`**
- 骁龙 / ARM 架构的 Windows 设备：下 `NexusLink-0.0.1-windows-arm64-setup.exe`
- 不确定就选 x64；装不上再试 arm64。文件名带 `-cli` 的是命令行工具，普通用户不需要

**Android 用户看这里**
- 现在的绝大多数手机（64 位 ARM）：`NexusLink-0.0.1-android-armv8.apk`
- 32 位 ARM 老设备：`NexusLink-0.0.1-android-armv7.apk`
- 不确定选哪个：`NexusLink-0.0.1-android-universal.apk`（完整包，两种架构都带，体积最大）

**其他平台**
| 平台 | 文件 |
|---|---|
| macOS（Intel 与 Apple Silicon 通用） | `NexusLink-0.0.1-macos-universal.dmg` |
| Linux x86_64 | `NexusLink-0.0.1-linux-x86_64.deb` / `.rpm` / `.AppImage` / `.tar.gz` |
| Linux aarch64 | 同上，把 `x86_64` 换成 `aarch64` |
| 命令行版（CLI，可选） | `NexusLink-0.0.1-<平台>-<架构>-cli.tar.gz`，Linux 另有 `...-cli.tar.xz` |

Linux 一条命令安装（自动挑包并校验 SHA-256）：

```bash
curl -fsSL https://github.com/u102l9/nexuslink/releases/latest/download/install.sh | sh
```

下载入口：[Releases](https://github.com/u102l9/nexuslink/releases/latest)，或 [打包工作流](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml) 的 Artifacts。

## 构建

```bash
git clone https://github.com/u102l9/nexuslink.git
cd nexuslink
cargo test -p nexuslink-protocol --lib
cargo build --release -p nexuslink-cli
```

全平台产物由 `.github/workflows/fork-build.yml` 一次运行内构建：准备 → 打包（Windows / macOS / Linux / Android / CLI）→ 发布。发布只在手动运行时勾选 `publish` 后执行，同版本号会替换旧 Release。
