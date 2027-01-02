# 链路模式、压缩与分块（中文）

本页是 NexusLink 链路能力的中文技术说明，英文版见
[Link mode, compression and chunk sizing](link-mode.md)。


## 每设备模式

`LinkMode` 存在 `peers.link_mode`（SQLite schema v19，默认 `auto`）：

| 模式 | 直连（内网 / USB） | 中继 | 自动回切 |
|---|---|---|---|
| `auto`（默认） | 优先 | 直连拨号连续失败 3 次后 | 是，驻留 60 秒后 |
| `lan_preferred` | 优先 | 同上 | 是，驻留 15 秒后 |
| `lan_only` | 仅直连 | 从不 | 立即离开中继会话 |
| `relay_only` | 从不 | 始终 | 否 |

中继期间每 30 秒（`lan_preferred` 为 10 秒）做一次不带业务数据的直连探测，
仅在 mDNS 最近 90 秒见过对端时才做；探测成功后还要等 120 秒切换冷却，
避免 Wi-Fi 反复上下线导致两端不断重新握手、重发全量状态。

模式是本端决策；`hello` / `hello.update` 的可选字段只用于通告偏好，
旧版本忽略未知字段并按 `auto` 处理。`Node::set_link_mode` 写库、刷新缓存、
广播 `hello.update` 并唤醒该设备的重连监督器。

## 中继上的大流

`link::bulk_allowed` 在中继会话上挂起 `files`、`photos`、`storage`、`backup`、
`mirror` 等大流，除非允许 `remote_files` 或用户明确选择 `relay_only`。
回到内网后由发送队列和 `.part` 偏移续传；安全模型中
`ConnectionPath::Relay` 下禁止无 `remote_files` 的 `storage` 的规则不变。

## 压缩

`core.compress` 是双方都要声明的能力；只有协商成功，服务流才设置
`StreamHeader.comp = "deflate"`，旧端保持原有 `frame.rs` 帧格式。

```
flag 0: [0][原始字节]
flag 1: [1][原始长度 u32 小端][RFC 1951 DEFLATE]
```

- 小于 4 KiB 不压；按魔数与扩展名跳过 JPEG/PNG/WebP/HEIC、H.264/HEVC、
  Opus/MP3/AAC、MP4/MKV、ZIP/APK、字体、PDF。
- 压缩后反而增大超过 2% 则发原文；`原始长度` 把解压上限锁在 1 MiB，
  声明不符或流损坏按 `CodecError` 处理而非 panic。
- BLAKE3 摘要、`.part` 偏移与发送队列全部按明文计算，压缩对续传不可见。

## 分块与吞吐

`plan_chunks(rtt, bytes_per_sec, loss, local)` 按带宽时延积的四分之一算
64 KiB–1 MiB 分块，丢包时对半缩小，中继上上限更低，在途 8/4 个分块。
远低于 `noq-proto` 1.3 的 1024 chunk 限制（工作区锁 `~1.3` 的原因），
因此压缩不能把块切得过碎。控制帧仍为 1 MiB 上限，8 MiB 视频包不压缩。

## 代码位置

| 关注点 | 文件 |
|---|---|
| 模式、路径类别、纯决策 | `core/nexuslink-protocol/src/link.rs` |
| 压缩名称、分块计划 | `core/nexuslink-protocol/src/compression.rs` |
| 帧编解码 | `core/nexuslink-core/src/compression.rs` |
| 运行时状态、每设备计数 | `core/nexuslink-core/src/link_policy.rs` |
| 迁移与存储 | `core/nexuslink-core/src/store/{schema,rows,peers}.rs` |
| 能力登记 | `docs/protocol/capabilities.json`、`capabilities.rs` |
| 打包 | `.github/workflows/fork-build.yml` |
