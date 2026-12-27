# Windows 原生聊天原型

此原型用于 PLAN.md 的 P0 测量准备，独立于正式 Tauri 客户端。界面使用 Win32 控件，服务使用 Rust 固定流。输入框支持系统输入法，模型下拉框目前提供一个模拟模型。

## 运行

安装 Rust 和 Visual Studio C++ Build Tools（含 Windows SDK），在仓库根目录执行。

```powershell
cargo test --manifest-path prototypes/native-chat/Cargo.toml
cargo run --release --manifest-path prototypes/native-chat/Cargo.toml
```

默认仅在内存中保留会话。需要验证重启恢复时，显式指定一个独立的原型目录。

```powershell
cargo run --release --manifest-path prototypes/native-chat/Cargo.toml -- --history-dir "$env:TEMP/rustudio-native-prototype"
```

该目录只存储原型快照。正式客户端仍应使用 Rustudio 的 SQLite、密钥和附件存储策略。快照无法导入正式数据库。

## 当前范围

- 固定流来自 `tests/fixtures/chat-replay.txt`，支持取消及断流事件的单元测试。
- 可新建和切换会话，显示代码文本，按块追加输出。
- 使用 `--seed-messages 1000` 可加载固定的千条纯文本和代码消息。图片负载尚未接入。
- 原型在生成期间锁定会话切换。长对话目前使用原生编辑控件，尚未实现消息虚拟化。
- 尚未接入正式服务层、数据库或 Tauri IPC。Leptos/WASM 对照原型、重启与中文输入的桌面实测、千条消息场景及 P0 性能验收仍待完成。

本机缺少 MSVC 链接器时可用 `cargo check --tests --manifest-path prototypes/native-chat/Cargo.toml` 检查类型，测试执行和窗口运行仍需链接器。
