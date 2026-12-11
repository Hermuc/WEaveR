# 手机同步（内置 ADB）

## 目标

- 只同步 **视频壁纸 mp4** 到 Android 手机；scene/web 壁纸无法在手机端还原，不同步。
- 传输只走 **USB + ADB**（不实现 MTP、多通道或 Android agent）。
- 触发方式：同步页「立即同步」、Steam 新下载自动排队、WEFT 启动时自动同步。

## 架构

- `services/sync/config.rs`：`settings.json` 的 `sync` 配置；读取旧 `general/filter/target/transport` 嵌套结构并迁移为扁平结构。
- `services/sync/model.rs`：扫描 `steamapps/workshop/content/431960/<id>/project.json`，只接受存在且扩展名为 mp4 的 `file`。
- `services/sync/state.rs`：`sync-state.json`，记录已复制文件的 id、远程名、大小与时间；旧状态文件可直接读取。
- `services/sync/adb.rs`：adb 发现、`adb devices -l` 解析、远程目录/大小、`push -p` 进度、`.part` 成功后再 `mv`。
- `services/sync/engine.rs`：工作线程；轮询设备与工坊，按体积升序排队，单文件传输，支持暂停与暂停传输。
- `services/sync/status.rs` / `event.rs`：`sync_status` 快照与 `sync://event` 事件。
- `services/sync/mod.rs`：生命周期、配置持久化、事件转发。

## 设置入口

- 同步页「同步设置」：体积过滤（min/max MB）与「WEFT 启动时自动同步」。
- 设置对话框不再提供「同步」标签。
- 手机目录默认 `/sdcard/.WEFT`；adb 默认从 PATH 或应用数据目录 `tools/adb.exe` 查找。

## 数据兼容

- 首次启动若新数据目录不存在，会把旧 `%LOCALAPPDATA%\WEave` 迁移到 `%LOCALAPPDATA%\WEFT`；失败则保留旧目录并记录日志。
- 浏览器存储的旧键（主题/语言/快捷键/dotnet 标记）在启动时迁移到新键。
- 已保存账号用旧 PBKDF2 salt 解密后，立刻用新 salt 重新加密。
- 旧 `sync-state.json` 可读取；手机上已存在的同名同大小文件仍会跳过。旧目标目录（如 `/sdcard/.WE`）不会被删除或改名。

## 验证

- 无手机时同步页显示未检测到设备，不崩溃。
- `cargo check` / `cargo test` / `npm run typecheck` / `npm test` / `npm run build`。
- 有手机时：开启 USB 调试，`adb devices` 可见后点「立即同步」。
