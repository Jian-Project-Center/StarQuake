# StarQuake 3.0 · 完全推翻重写方案（唯一主线）

> **状态：M0 骨架已落地 · 主线推进中**  
> **决策日：2026-12-18**（本文为 3.0 唯一真相源）  
> **废止**：一切「2.x egui 继续发版 + `beta-3.0.0/` 旁路 Tauri」双线方案  
> **版本含义**：`3.0.0` = 壳与 UI 栈换代 + 业务层按协议重写，不是 2.x 热修号段

相关入口：

| 文档 | 用途 |
|------|------|
| **本文** | 3.0 架构 / IPC / 里程碑 / 纪律 / 迁移 |
| [`数据源.md`](数据源.md) | 上游协议与字段（重写必须对齐，可随实现修订） |
| [`音效路由.md`](音效路由.md) | catalog 路由键（3.0 沿用语义，实现换栈） |
| [`自动更新.md`](自动更新.md) | 2.x 通道；3.0 须**新通道**（见 §9） |
| [`项目结构规划.md`](项目结构规划.md) | 2.x 冻结现状对照 |
| [`../beta-3.0.0/README.md`](../beta-3.0.0/README.md) | 旧旁路目录停用声明 |

---

## 0. 一句话与边界

**停掉 egui 2.x 的功能演进；用 Tauri 2 + Vue 3 + 新建 `sq-*` crate，按新产品推翻重写。**

| 要 | 不要 |
|----|------|
| 一条主线、一个可运行入口 `apps/desktop` | 根目录 egui 与旁路 Tauri 双线维护 |
| 业务真相只在 Rust；UI 只画视图模型 | 前端直连上游 / 持有 `at_`·`rt_` |
| 对照旧适配器与 fixtures **重写** | 把 `starquake-ui` / `map` / `app` 神文件搬家或「翻译」 |
| 配置目录仍 `%APPDATA%\StarQuake\`，做字段迁移 | 另开 `StarQuake3` 强迫用户重登（除非令牌失效） |
| 3.0 **独立**更新 manifest / 包名 | 2.x updater 静默升到 3.0 |
| 单文件纪律，防再变屎山 | 像素级复刻每一个 egui 边角 |

**2.x 处置**：功能冻结；Release 与介绍页可继续提供下载；仅紧急安全热修。新需求一律进 3.0。

---

## 1. 硬性决策表（已拍板）

| 项 | 决定 | 备注 |
|----|------|------|
| 产品线 | 只保留 **3.0 Tauri** | 2.x 冻结 |
| 双版本 | **停用** | `beta-3.0.0/` 禁止再写产品代码 |
| 应用壳 | **Tauri 2** + WebView2 | Windows 优先；Linux/macOS 后置 |
| 不做 | Electron / Slint 并行 / 纯前端重写网络 | — |
| 前端 | **Vue 3 + TypeScript + Vite** | 定死；不上 React |
| 状态 | **Pinia** | 只持视图；合并真相在 Rust |
| i18n | **vue-i18n**（zh-CN / zh-TW / ja / en） | 禁止再做 1100 行 Rust 文案大表当唯一真相 |
| 地图平面 | **MapLibre GL** | M2 必达 |
| 地图球体 | M3 前锁一：默认 **MapLibre Globe**，备选 Cesium | 不得两套并行长期维护 |
| 异步 | `tokio`（在 `src-tauri` / `sq-net`） | — |
| 序列化 | `serde` + 版本化 IPC `schema_version` | — |
| 日志 | `tracing` → `%APPDATA%\StarQuake\log.txt` | 脱敏规则沿用 2.x 意图 |
| 许可 | 代码 Apache-2.0；素材见 ATTRIBUTION | 地牛倒计时音仍不进仓 |

---

## 2. 目标架构

```text
┌────────────────────────────────────────────────────────────┐
│  apps/desktop/ui          Vue 3 + MapLibre                 │
│  布局 · 设置 · 侧栏 · HUD · 地图视口 · i18n                  │
└─────────────────────────────┬──────────────────────────────┘
                              │  invoke（命令）
                              │  listen（节流事件）
┌─────────────────────────────▼──────────────────────────────┐
│  apps/desktop/src-tauri     Tauri 壳                        │
│  commands/ · events/ · window · update · 装配 runtime       │
└─────────────────────────────┬──────────────────────────────┘
                              │ path 依赖（禁止抄神文件）
┌─────────────────────────────▼──────────────────────────────┐
│  crates/sq-*                                                │
│  util · domain · config · net · audio · travel · hypo       │
└────────────────────────────────────────────────────────────┘
```

### 2.1 仓库目标树

```text
StarQuake/
├── apps/
│   └── desktop/
│       ├── src-tauri/           # Tauri 入口与编排（薄）
│       │   ├── src/
│       │   │   ├── main.rs
│       │   │   ├── lib.rs
│       │   │   ├── commands/    # invoke 处理器
│       │   │   ├── events/      # emit 封装与节流
│       │   │   ├── runtime.rs   # 拉起 net / audio / 快照泵
│       │   │   └── update.rs    # 3.0 更新通道
│       │   ├── Cargo.toml
│       │   └── tauri.conf.json
│       ├── ui/                  # Vue 3
│       │   ├── src/
│       │   │   ├── app/         # 壳、路由级布局
│       │   │   ├── map/         # MapLibre 视口与图层
│       │   │   ├── sidebar/
│       │   │   ├── hud/         # 信息头、图例、倒计时、时钟
│       │   │   ├── settings/
│       │   │   ├── stores/      # Pinia
│       │   │   ├── i18n/
│       │   │   └── ipc/         # 类型化 invoke/listen 封装
│       │   ├── package.json
│       │   └── vite.config.ts
│       └── README.md            # 本地开发：cargo / pnpm 命令
├── crates/
│   ├── sq-util/
│   ├── sq-domain/               # 模型、合并、健康、倒计时语义、IPC DTO
│   ├── sq-config/               # default.toml、用户覆盖、2.x→3.0 迁移
│   ├── sq-net/                  # 连接器 + 一源一适配器 + fixtures
│   ├── sq-audio/
│   ├── sq-travel/
│   └── sq-hypo/
├── media/ · icon/ · geodata/ · config/
├── docs/                        # 本文 + 数据源/音效/更新
├── tools/                       # 打包、manifest 发布（3.0 新脚本）
├── update/                      # 2.x manifest（冻结）；3.0 见 §9
├── archive/
│   └── egui-2.x/                # M1 后迁入旧 crates/starquake-*
└── Cargo.toml                   # workspace members = apps/desktop/src-tauri + crates/*
```

开工初期：旧 `crates/starquake-*` 可暂留根目录**只读对照**；**新代码零 `path` 依赖** `starquake-ui` / `starquake-map` / `starquake-app`。M1 出口后整体迁 `archive/egui-2.x/`。

### 2.2 Crate 职责

| Crate | 职责 | 禁止 |
|-------|------|------|
| `sq-util` | 地理距离、时间、脱敏、公共小工具 | 依赖 UI / net |
| `sq-domain` | `EewReport` / `EqRecord` / `TsunamiInfo` / 列表窗口 / 健康三态 / 机构标签 / 倒计时计算入口 / **IPC DTO** | 网络 IO、播音频 |
| `sq-config` | 默认 TOML、用户 settings、环境变量覆盖、**2.x 迁移** | 把密钥写进仓库样例 |
| `sq-net` | Jian / Wolfx / P2P / Pancakes / 测站 / 气象 / 台风 / CENC 烈度等；鉴权换票；健康窗口 | egui、前端类型 |
| `sq-audio` | `catalog.json` 路由、rodio 播放、SAPI / Edge TTS | UI 线程同步阻塞长任务 |
| `sq-travel` | JMA2001 / ak135 插值 | 伪造表外「精确」结果不打日志 |
| `sq-hypo` | 烈度估算等 | 上游无字段却硬塞业务值 |
| `src-tauri` | 装配 runtime、commands、节流 emit、窗口与更新 | 在 `main.rs` 堆业务规则 |

**旧 → 新（只读对照，不 path 进生产）：**

| 旧 | 新 |
|----|----|
| `starquake-core` | `sq-domain`（按测例对齐重写） |
| `starquake-net` | `sq-net` |
| `starquake-config` | `sq-config` |
| `starquake-audio` / `travel` / `hypo` / `util` | 对应 `sq-*` |
| `starquake-ui` / `map` / `app` | **丢弃**；Vue + MapLibre 重做 |

### 2.3 前端模块职责

| 目录 | 职责 |
|------|------|
| `app/` | 主窗布局、侧栏开合、设置路由、托盘相关 UI |
| `map/` | MapLibre 初始化、图层、镜头飞跃、本机/震中/波圈/测站绘制 |
| `sidebar/` | 速报 / 预警 / 测站 / 气象列表；点选 → 调 Rust/地图 |
| `hud/` | 信息头（仅活动预警）、图例、时钟、S 倒计时 |
| `settings/` | 按页拆文件（数据源 / 地图 / 音频 / 性能 / 高级 / 通知 / 关于） |
| `stores/` | Pinia：snapshot、health、config 镜像、ui 开关 |
| `ipc/` | 与 Rust 共享的 TS 类型（可由 JSON Schema / 手写与 `sq-domain` 对齐） |

---

## 3. 产品信息架构（能力清单）

保留 2.x **已验证的产品语义**，换实现。像素与控件不必 1:1。

### 3.1 主界面

| 区域 | 语义 | 里程碑 |
|------|------|--------|
| 地图主视口 | 平面底图；震中；P/S 波圈；测站点；本机 | M2 |
| 球体 | 平面/球切换 | M3 |
| 信息头 | **仅活动预警**；三行布局（对齐 eewcn 习惯） | M2 |
| 侧栏 | 速报 / 预警 / 测站 / 气象·灾害；可关；可脱离窗 | M1 列表 → M2 交互齐 |
| HUD | 图例左下、时钟右下、倒计时叠时钟上 | M2 |
| 海啸顶条 | Jian `jma-tsunami` 优先 | M3 |
| 台风 / 雷达 / 填色 | 分阶段 | M3 主路径；精修后置 |
| 设置 | 内嵌页，热保存；源开关触发重连 | M3 主项；M4 补齐 |
| 系统 | 托盘、桌面通知、启动前更新 | M4 |

### 3.2 数据与行为（必须对齐文档）

| 能力 | 对齐 |
|------|------|
| 主聚合 Jian `/all` + 子开关 | [`数据源.md`](数据源.md) |
| Wolfx / P2P / Pancakes 辅助 | 同上 |
| 测站 JMA / S-Net / KMA（独立连接，不进 `/all`） | 同上；`time`≠`timestamp` 语义 |
| 健康三态文案 | **正常 / 波动 / 异常** |
| 列表合并 / CENC 自动 vs 正式 | 沿用 2.x domain 意图，在 `sq-domain` 重写并测 |
| 音效 / TTS / 倒计时 | [`音效路由.md`](音效路由.md) |
| 走时 | 近 JMA2001、远 ak135 |
| 机构标签 | `cea`→`[CN]`，`cenc`→`[CENC]`，`cea-pr`→`[xx地震局]` 等 |
| 禁止捏造 | 上游无字段则省略；不写假深度/假震级 |

### 3.3 设置页信息架构（前端拆分）

| 页 | 内容概要 |
|----|----------|
| 数据源 | 主源 Jian、辅助源、测站、气象互斥、台风、令牌登录 |
| 地图与显示 | 投影、跟焦、叠层开关、本机位置、图例 |
| 音频 | catalog 路由开关、TTS、试听 |
| 性能 | 帧率/降载相关（WebView 侧可降图层，不强行抄 egui 全套） |
| 高级 | 日志级别、实验项 |
| 通知中心 | Jian 官方通知列表 |
| 关于 | 版本、许可、致谢（可对齐滚动字幕版式，后置美化） |

---

## 4. 数据流

```text
sq-config（源开关 / 令牌）
    → sq-net 连接器（WSS/HTTP）
        → 适配器归一化（缺字段则省略）
            → sq-domain（upsert / 窗口 / 去重 / 健康）
                → runtime 快照泵（节流）
                    → emit → Pinia → Vue / MapLibre
                → sq-audio（事件键 / 倒计时 / TTS）
```

- **前端不维护第二份合并逻辑。**  
- 点选侧栏：前端 `invoke`「选中 id」或本地只读 snapshot 已有条目驱动镜头；若需写配置（本机坐标）走 Rust。

---

## 5. IPC 契约

### 5.1 原则

| 方向 | 形态 | 规则 |
|------|------|------|
| 前端 → Rust | `invoke` | 改配置、重连、选点、试听、换票、窗口控制 |
| Rust → 前端 | `emit` | 只推整理后的视图模型；测站合并后 ≤ **5 Hz**（可配置，默认 5） |
| 版本 | 每个 payload 含 `schema_version: u32` | 不兼容时前端提示升级，禁止静默错解析 |
| 密钥 | 仅 Rust + 用户目录 | 前端内存不持久化 `at_`/`rt_` |

### 5.2 命令（初版清单，可增不可乱改语义）

| 命令 | 作用 |
|------|------|
| `app.ping` | 健康探活 |
| `config.get` | 返回可给前端的配置视图（脱敏） |
| `config.patch` | 部分更新；校验后落盘；必要时触发重连 |
| `sources.reconnect` | 按当前配置重连 |
| `auth.jian_login` | `lk_`→`rt_` 流程（细节不进前端） |
| `map.set_home` / `local.set_position` | 本机/默认视口 |
| `audio.preview` | 试听 cue |
| `audio.tts_preview` | TTS 试听 |
| `update.check` / `update.apply` | 3.0 通道 |
| `cache.clear_tiles` | 清瓦片缓存（若前端本地缓存则前后端约定职责） |

### 5.3 事件（初版清单）

| 事件 | 内容 | 节流 |
|------|------|------|
| `snapshot.eew` | 活动预警列表 / 选中头 | 有变更即推；合并连发 |
| `snapshot.list` | 速报列表窗口 | 有变更 |
| `snapshot.stations` | 测站快照（数组或脏区） | ≤5 Hz |
| `snapshot.overlay` | 波圈参数、震中、海啸区、台风摘要等 | 按域变更 |
| `health` | 各源 正常/波动/异常 | 状态变化时 |
| `countdown` | 本机 S ETA / 是否显示 | ~1 Hz 或变更 |
| `notice` | 官方通知 | 拉取周期对齐 2.x（约 15s） |
| `audio.state` | 可选：前端仅展示「正在播」 | — |
| `log.line` | 可选调试 | 默认关 |

DTO 定义落在 `sq-domain`（Rust）+ `ui/src/ipc/types.ts`（或生成）。**禁止**前后端靠自由 `serde_json::Value` 长期对射。

---

## 6. 地图策略

| 阶段 | 内容 |
|------|------|
| M2 | MapLibre 平面；XYZ/矢量底图策略在设置中可切；震中、P/S 圈、测站点、本机、跟焦/飞跃 |
| M3 | 球体（锁 MapLibre Globe **或** Cesium 之一）；行政填色 / 雷达 / 台风主路径 |
| 后置 | 复杂风圈精修、暴雨叠层、宽窗 ±360° 等体验打磨 |

**计算边界：**

- 走时与波圈半径：**Rust `sq-travel`** 算好再下发（圆心、半径 km、或简化多边形参数）。  
- 投影绘制：**前端 MapLibre**。  
- **禁止**移植 `vector_basemap.rs` egui mesh 路径。

镜头语义保留：预警跟焦、速报抛物线/飞跃、测站居中（实现可用 MapLibre camera，手感可调）。

---

## 7. 网络与适配器（`sq-net`）

### 7.1 结构建议

```text
sq-net/
  src/
    lib.rs
    client/          # WSS/HTTP 通用
    auth/            # Jian lk_/rt_/at_
    health.rs
    adapter/
      jian/
      wolfx/
      p2p/
      pancakes/
      stations/
      weather/
      typhoon/
      …
    fixtures/        # 从旧 crates 搬 JSON
```

### 7.2 纪律

1. **一源（或一族）一模块** + fixtures。  
2. 字段缺失 → **省略**（`no-fabricated-data`）。  
3. Jian 信封 `type` = 机构/路径 id；帧种类靠字段区分。  
4. 测站：`time` = 采样，`timestamp` = 推送信封；稳态刷新不得用墙钟盖 `time`。  
5. 连接超限 / 退避：对齐 [`数据源.md`](数据源.md) 意图，避免狂重连。  
6. 旧 `starquake-net` 的 `#[test]` / fixtures **优先搬来当契约**，再删旧树。

### 7.3 M1 最小源集

- Jian `/all`：预警 + 速报列表命令 + 健康  
- （可选同里程碑）Wolfx 只读对照测例，不挡 M1 出口  

测站、气象、台风进 M2/M3。

---

## 8. 配置与迁移（`sq-config`）

| 项 | 约定 |
|----|------|
| 目录 | `%APPDATA%\StarQuake\`（与 2.x 同树） |
| 默认 | 仓库 `config/default.toml` |
| 用户覆盖 | 现有 settings / toml 结构做 **版本字段** `config_version` |
| 迁移 | 启动时：读 2.x → 映射 3.0 字段 → 写回；不明键丢弃并 `tracing` |
| 令牌 | 迁移 `rt_`；失败则设置页重新登录 |
| 脱敏 | `config.get` 给前端的视图不含完整密钥（可遮罩） |

迁移表在实现时维护于 `sq-config/src/migrate.rs`，本文不展开逐字段（以能开机连上 Jian 为 P0）。

---

## 9. 打包、更新与发版

| 项 | 3.0 约定 |
|----|----------|
| 包形态 | Windows：NSIS 安装包 + 便携 zip；Linux 后置 |
| 更新清单 | **新文件/新 URL**（例如 `update/manifest-v3.json` 或独立 channel `tauri-beta`） |
| 与 2.x | **互不指向**；2.x `update/manifest.json` 冻结在 2.x 最后版 |
| 校验 | SHA256 + 长度；镜像顺序可沿用 Gitee → GitHub → 自建 |
| WebView2 | 安装器检测；缺失则引导安装 |
| 应用互斥 | 安装包 / 便携互不回退（沿用 [`自动更新.md`](自动更新.md) 意图） |
| 对外版本 | `Beta 3.0.0` 起；channel 标明 tauri / 3.x |

发版检查清单（M4/M5）：

1. `apps/desktop` 可装可启  
2. Jian 有令牌可连；健康三态可见  
3. 更新自检不误伤 2.x 用户  
4. 日志路径可写；无密钥进 log  

---

## 10. 里程碑（唯一路线）

工期不锁死；**出口标准锁死**。未达出口不得宣称该里程碑完成。

### M0 · 骨架

| 做 | 出口 |
|----|------|
| `apps/desktop` Tauri 2 + Vue 3 + Vite | 窗口打开 |
| `app.ping` + 读脱敏配置 | invoke 往返 OK |
| `tracing` 落盘 | 日志可见 |
| workspace 纳入 `sq-util` / `sq-config` 空壳 | `cargo build` 通过 |

### M1 · 数据主路径

| 做 | 出口 |
|----|------|
| `sq-domain` + `sq-net` Jian `/all` | 不断流 |
| 适配器 fixtures 单测 | CI 或本地 `cargo test -p sq-net` 绿 |
| 侧栏预警/速报 + `health` 事件 | 与 2.x 同鉴权策略可连 |

**此后**：旧 `starquake-*` 可迁 `archive/egui-2.x/`。

### M2 · 可日常视监

| 做 | 出口 |
|----|------|
| MapLibre 平面 + 震中/波圈/测站/本机 | 主路径视监 |
| 信息头 + 倒计时 + 跟焦 | 可对照 2.x 手感（允许差异） |
| 测站节流 emit | UI 不卡死 |

### M3 · 功能面接近 2.x 主路径

| 做 | 出口 |
|----|------|
| 设置主项（源/地图/音频基础） | 热保存 + 重连 |
| 球体（已锁方案） | 可切换 |
| 海啸顶条、气象、台风主路径 | 主路径可用 |

### M4 · 发行准备

| 做 | 出口 |
|----|------|
| 音效 catalog + TTS | 关键路径可听 |
| 通知中心 | 与 2.x 同源 API |
| 安装包 + 3.0 更新通道 | 内部 Beta 包 |

### M5 · 对外

| 做 | 出口 |
|----|------|
| 标 **Beta 3.0.0** | 介绍页/README 主推 3.0 |
| 2.x 标明冻结 | 下载区仍保留一档 |

---

## 11. 工程纪律（防再变屎山）

1. **单文件软上限 500 行，硬警告 800 行**（Rust / Vue / TS 均适用）；超限先拆。  
2. **禁止** `src-tauri/src/main.rs` 堆业务；规则进 `sq-domain`，IO 进 `sq-net`。  
3. 设置页 **按文件拆 Tab**，禁止再现 3000 行单组件。  
4. IPC 变更改 `schema_version` 或显式兼容层。  
5. Pinia 不实现列表去重/正式覆盖自动等业务规则。  
6. 健康文案对外仅：**正常 / 波动 / 异常**。  
7. 新功能只进 3.0；2.x 树不接需求。  
8. 适配器与 domain **必须有测**；UI 可用少量组件测，地图以手工验收清单为准。  
9. 提交前：相关 `cargo test` + 前端 `typecheck`（开工后写入 `apps/desktop/README`）。  
10. 临时脚本只放 `deploy/` 或本机，**不**进长期业务树（对齐仓库整洁习惯）。

---

## 12. 测试与验收

| 层 | 要求 |
|----|------|
| `sq-net` / `sq-domain` / `sq-config` migrate | 单测 + fixtures（从 2.x 搬） |
| `sq-travel` / `sq-hypo` | 数值回归测 |
| `sq-audio` | catalog 路由键解析测；实机听测清单 M4 |
| IPC | 契约烟测（ping、config.get、假 snapshot） |
| 手工 | 每里程碑出口表；连真机 Jian 令牌环境 |

**M2 手工清单（摘要）：** 开软件 → 登录/已有 rt_ → 见列表与健康 → 点预警跟焦 → 波圈随时间变 → 测站点更新 → 本机倒计时（有坐标时）。

---

## 13. 风险与缓解

| 风险 | 缓解 |
|------|------|
| 重写期无客户端 | 2.x 冻结包继续下载；不删历史 Release |
| 适配器行为漂移 | fixtures 契约先绿再接真源 |
| 测站打满 IPC / UI | 合并快照 + ≤5 Hz；大数组避免每点一事件 |
| WebView2 缺失 | 安装器检测 + 引导 |
| 地图工期爆炸 | M2 只锁平面主路径；球与叠层严格按 M3 |
| 又搞双线 | CI 只构建 `apps/desktop`；`beta-3.0.0` 停用；2.x 不接功能 |
| 更新误伤 | 独立 manifest；2.x 包永不指向 3.0 资源 |
| 配置迁移丢令牌 | 迁移测例 + 失败走设置页重登，不静默清空无日志 |

---

## 14. 开工检查单（M0 第一天）

- [x] 确认本机：Rust、Node/pnpm、WebView2、Tauri CLI  
- [x] 创建 `apps/desktop`（Tauri + Vue 模板），纳入 workspace  
- [x] 加 `sq-util` / `sq-config` 空 crate  
- [x] 实现 `app.ping` + 日志路径  
- [x] 更新根 README「主线 = 本文」；确认 `beta-3.0.0` 仍为停用  
- [ ] （可选）分支名 `v3-main` / `tauri-3.0`，与冻结 `main` 上 2.x 策略由维护者选定并写进 README  

> **M0 进度（2026-12-19）**：骨架已进仓；本地以 `apps/desktop/README.md` 启动验收窗口 / invoke / 日志。  

---

## 15. 决策记录

| 日期 | 决策 |
|------|------|
| 2026-12-10 | （旧）2.x 继续 + 旁路 Beta 3.0.0 —— **已废止** |
| 2026-12-18 | **完全推翻重写**；唯一主线 Tauri 2 + Vue 3 |
| 2026-12-18 | 工程落点 `apps/desktop/`；`beta-3.0.0/` 停用 |
| 2026-12-18 | 配置目录仍 `%APPDATA%\StarQuake\`；更新通道与 2.x 隔离 |
| 2026-12-18 | 业务 crate 前缀 `sq-*`；旧 `starquake-ui/map/app` 不迁入生产 |
| 2026-12-18 | 本文升格为可执行计划（架构 / IPC / 里程碑 / 纪律 / 迁移） |
| 待 M3 前锁 | 球体：MapLibre Globe（默认倾向）vs Cesium |
| 待维护者锁 | 2.x 冻结后 git 默认分支是否切到 3.0 开发支 |

---

## 16. 相关文档

- [`项目结构规划.md`](项目结构规划.md) — 2.x 冻结对照  
- [`数据源.md`](数据源.md) — 上游与字段  
- [`音效路由.md`](音效路由.md) — 播报语义  
- [`自动更新.md`](自动更新.md) — 2.x；3.0 见本文 §9  
- [`../beta-3.0.0/README.md`](../beta-3.0.0/README.md) — 旁路停用  

---

*与本文冲突的「双线 / 旁路 Beta / 复用 egui 神文件」表述一律作废。3.0 只按本文推进。*
