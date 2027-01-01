<p align="center"><b>简体中文</b> | <a href="README.en.md">English</a></p>

# NexusLink

**把你的 Android 手机和电脑，连成一台设备。**

当前版本 **0.0.1**，应用包名 `com.nexus.link`，仓库：https://github.com/u102l9/nexuslink

> 本项目基于 [NectarLink](https://github.com/thtbee/nectarlink) 二改，原项目地址：https://github.com/thtbee/nectarlink。客户端与系统显示统一为 NexusLink。

本地优先、端到端加密，无需账号、不经过云端。通知、消息、通话、剪贴板、文件、照片、屏幕镜像与手机应用窗口，全部在一个应用里。

- 完整介绍见[仓库首页（中文）](../README.md)
- 英文介绍见 [English](README.en.md)
- 中文使用说明：[指南](guide/README.zh-CN.md)
- 中文技术说明：[链路模式与压缩](technical/link-mode.zh-CN.md)

## 下载

产物见 [Releases](https://github.com/u102l9/nexuslink/releases/latest)，命名统一为 `NexusLink-0.0.1-<平台>-<架构>.<扩展名>`。

- **Windows**：绝大多数电脑下 `NexusLink-0.0.1-windows-x64-setup.exe`，ARM 设备才用 `...-windows-arm64-setup.exe`
- **Android**：64 位手机用 `...-android-armv8.apk`，32 位老设备用 `...-android-armv7.apk`，不确定用 `...-android-universal.apk` 完整包
- 其余平台与架构对照见[仓库首页的下载说明](../README.md#下载哪个文件)

Linux 一键安装：

```bash
curl -fsSL https://github.com/u102l9/nexuslink/releases/latest/download/install.sh | sh
```
