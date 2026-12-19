# StarQuake Desktop（3.0）

Tauri 2 + Vue 3 主入口。计划见 [`docs/tauri-rewrite.md`](../../docs/tauri-rewrite.md)。

## 本机要求

- Rust（stable）
- Node.js + **pnpm**
- Windows：WebView2 Runtime

## 开发

在 **`apps/desktop`**（与 `src-tauri` 同级）执行，便于 Tauri CLI 识别工程：

```bash
cd apps/desktop
pnpm install
pnpm --dir ui install
pnpm dev:app
```

仅前端（无壳）：

```bash
pnpm --dir ui dev
```

仅 Rust 编译：

```bash
# 仓库根
cargo build -p starquake-desktop
cargo test -p sq-util -p sq-config
```

## M0 验收

1. 窗口打开，标题 StarQuake  
2. 界面显示 `app.ping` / `config.get` 返回 JSON  
3. `%APPDATA%\StarQuake\log.txt` 有 tracing 行  

## 布局

| 路径 | 职责 |
|------|------|
| `package.json` | Tauri CLI 入口脚本（薄） |
| `src-tauri/` | 壳：commands / logging / 更新 |
| `ui/` | Vue 3 + Pinia + ipc |
| `crates/sq-*` | 业务库（禁止 path 依赖旧 `starquake-ui` / `map` / `app`） |

IPC 命令名（Rust）：`app_ping`、`config_get`（对应文档 `app.ping` / `config.get`）。
