# 中文使用说明

本页是 **NexusLink Next** 的中文使用总览。默认介绍见仓库首页的
[简体中文 README](../../README.md)；英文介绍见 [English](../../docs/README.en.md)，
英文版中的链接一律指向英文文档。

## 当前版本

**0.0.1**。桌面端、命令行与安卓端由同一个打包工作流构建，产物在
[Releases](https://github.com/u102l9/nexuslink/releases/latest) 与
[打包工作流](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml) 中。

## 安装

| 平台 | 产物 |
|---|---|
| Windows x64 / ARM64 | 安装程序 `.exe` |
| macOS（通用） | 磁盘镜像 `.dmg` |
| Linux x86_64 / ARM64 | `.deb`、`.rpm`、AppImage、`.tar.gz`、CLI 压缩包 |
| Android | `.apk`（Android 8.0+） |

Linux 上可用一条命令安装（会自动选择 deb/rpm/压缩包并校验 SHA-256）：

```bash
curl -fsSL https://github.com/u102l9/nexuslink/releases/latest/download/install.sh | sh
```

Android 若被 Play Protect 拦截，安装时暂时关闭「扫描应用」，装完再打开。

## 内网 / 公网模式

每台已配对设备单独记住连接方式，随时可改：`auto`（默认）、`lan_preferred`、
`lan_only`、`relay_only`。直连连续失败后自动降级到中继；内网恢复并探测成功后，
满足最短驻留与切换冷却再自动回切，避免来回抖动反复重发状态。

中继上默认挂起大文件传输以省流量，回到内网后由发送队列与 `.part` 偏移续传。
模式与最后一条可用路径存在 SQLite（schema v19），重启后仍在。
技术细节见[链路模式与压缩说明（中文）](../technical/link-mode.zh-CN.md)。

## 压缩与传输

双方协商 `core.compress` 后才压缩服务流帧；小帧与已编码格式（JPEG、H.264、
Opus、ZIP 等）跳过；分块按 RTT、带宽和丢包自适应，且不超过 `noq-proto` 1.3 的
在途 chunk 上限。BLAKE3 摘要与断点续传按**明文**计算，压缩对续传不可见。

## 常见问题

- **连不上**：先用 `lan_only` 确认是否只在局域网；再切回 `auto` 让它自动降级。
- **流量用得多**：在 Connection Doctor 里分别看内网与中继字节数，必要时用 `lan_only`。
- **大文件不动**：多半是正走中继，回到内网后会自动续传。

## 开发与构建

```bash
git clone https://github.com/u102l9/nexuslink.git
cd nexuslink
cargo test -p nexuslink-protocol --lib
cargo build --release -p nexuslink-cli
```

