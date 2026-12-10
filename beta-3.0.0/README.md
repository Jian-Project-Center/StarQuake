# StarQuake Beta 3.0.0（Tauri 线）

本目录是 **3.0.0 换底层** 的专用工作区，与仓库根目录的 **2.x（egui）** 隔离，避免混改、混发。

| | 2.x（现行） | 3.0.0（本目录） |
|--|-------------|----------------|
| 位置 | 仓库根 `crates/`、`config/`、`docs/` 等 | **仅** `beta-3.0.0/` |
| UI | `eframe` + `egui` | Tauri + WebView 前端（规划中） |
| 分支 | `main` 为主 | 开发分支：`beta-3.0.0-dev` |
| 状态 | 继续维护发版 | 规划 / 未开工产品壳 |

## 目录约定

```text
beta-3.0.0/
├── README.md           # 本说明（可提交）
├── docs/               # 3.x 专用文档
│   └── 换底层方案.md   # 可行性与方案（默认不进公开仓库，见根 .gitignore）
├── src-tauri/          # 预留：Tauri Rust 侧（开工后创建）
└── ui/                 # 预留：前端工程（开工后创建）
```

**禁止**

- 把 3.x 前端 / Tauri 工程散落到仓库根或 `crates/starquake-ui`
- 在 2.x 的 `starquake-app` 里夹带 Tauri 入口
- 用本目录覆盖 2.x 的安装包名、更新通道或默认 `%APPDATA%\StarQuake\`

**允许复用（只读依赖，不搬目录）**

- 根目录 `crates/starquake-{core,net,config,audio,travel,hypo,util,…}` 等业务 crate  
- 根目录 `media/` / `geodata/` / `config/default.toml`（路径以 3.x 工程配置为准）

## 文档

- 方案底稿：[docs/换底层方案.md](docs/换底层方案.md)（本地）
- 2.x 架构对照：根目录 [docs/项目结构规划.md](../docs/项目结构规划.md)
