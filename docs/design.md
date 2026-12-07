# rust-pie 重写设计

- 基线：`magpie-0.1.5560` 本地源码快照
- 当前阶段：P0，设计与兼容测试准备
- 最终实现目标：对齐基线版本的完整用户能力
- 详细源码索引：[旧版实现映射](implementation-map.md)

## 1. 核心决策

rust-pie 采用 **Rust 核心、复用 Web UI、保留 Bun 插件生态、按纵向链路迁移**。最终目标不是只实现 OpenAI 兼容代理，也不是把 Go 文件逐行翻译成 Rust。

迁移遵守以下原则：

1. 对外行为优先于旧版内部结构：HTTP、SSE、CLI、配置、状态迁移和失败语义是兼容对象。
2. 每个阶段交付一条可运行、可验证的链路，不留下只返回成功的空接口。
3. 同协议请求尽量直通；只有跨协议转换才建立内部中间表示。
4. 默认使用独立配置目录和开发端口，不与运行中的 magpie 共同写状态。
5. Web 页面和社区插件协议尽量复用，避免同时重写所有层面。
6. 文档描述设计，旧版源码和可复现行为用于解决兼容歧义。

## 2. 基线与旧版标注方式

旧版程序从 [`main.go`](../../magpie-0.1.5560/main.go) 进入 `cli.Main`，构建方式见 [`Makefile`](../../magpie-0.1.5560/Makefile)。子系统职责以 [`docs/subsystems/README.md`](../../magpie-0.1.5560/docs/subsystems/README.md) 为索引。

本文及实现映射中的旧版标注分为三类：

- **源码入口**：主要运行时文件或包，不代表该功能只存在于这些文件。
- **关键符号**：用于追踪状态或调用链；未从源码或设计文档确认的符号不列入。
- **子系统文档**：解释职责、约束和失败行为，不能替代源码与测试。

参考目录没有 Git 元数据，因此所有链接都固定到上述本地快照，不标注不存在的 commit。

## 3. 范围

### 最终覆盖

- OpenAI Chat Completions、OpenAI Responses、Anthropic Messages、Gemini 协议。
- Provider、API Key、订阅账户、模型目录和额度。
- 路由组、路由策略、会话亲和、并发/限额和故障转移。
- Agent 检测、配置接入、模型选择、漂移、断开和恢复。
- CLI、TUI、Web、桌面窗口与托盘。
- 内置插件、Bun Provider 插件、Gateway 中间件。
- Usage、Sessions、Library、Memory、MCP、隐私、同步、远程访问及工具能力。
- macOS、Windows、Linux、WSL、Docker、更新与备份恢复。

### 迁移过程明确不做

- 不让 Rust 与 Go 默认同时写同一套配置。
- 不用一个“统一 JSON 模型”重写所有同协议请求。
- 不为追求纯 Rust 而破坏现有 npm/Bun 插件兼容性。
- 不把页面能打开或路由能注册当作功能完成。
- 不在未声明的情况下缩小最终范围。

## 4. 目标架构

```mermaid
flowchart LR
    A["Coding Agents"] --> G["rp-gateway"]
    C["CLI / TUI / Web / Desktop"] --> S["rp-api 应用服务"]

    G --> P["rp-protocol<br/>解析、直通、流式转换"]
    P --> M["中间件与隐私处理"]
    M --> R["rp-routing<br/>路由、亲和、限额、重试"]
    R --> U["rp-provider<br/>Provider / Account / Model"]

    M <--> B["Bun / JavaScript 插件宿主"]
    S --> G
    S --> D["rp-agent<br/>配置接入与恢复"]
    S --> Q["Usage / Sessions / Quotas"]
    S --> T["Settings / Profiles / Sync"]
    D --> F["原子文件写入与 stash"]
    Q --> X["rp-storage"]
    T --> X
```

**旧版实现边界**：Gateway 主要在 [`internal/gateway/`](../../magpie-0.1.5560/internal/gateway/)，Provider 与账户在 [`internal/provider/`](../../magpie-0.1.5560/internal/provider/)，应用 API 和桌面壳在 [`internal/gui/`](../../magpie-0.1.5560/internal/gui/)，Agent 配置在 [`internal/agent/`](../../magpie-0.1.5560/internal/agent/)。这些包存在交叉调用，不能按目录独立替换；运行时依赖见[实现映射](implementation-map.md)。

## 5. Cargo Workspace

初期控制 crate 数量，不将旧版 115 个内部包机械映射成 115 个 Rust crate。

| Crate | 职责 | 旧版主要对应 |
| --- | --- | --- |
| `rust-pie` | 二进制入口和依赖组装 | [`main.go`](../../magpie-0.1.5560/main.go) |
| `rp-core` | 公共模型、错误、时间、ID、路径 | `internal/appdir`、`internal/dayzone` 等基础包 |
| `rp-config` | settings、providers、profiles、原子写入和迁移 | [`internal/settings/`](../../magpie-0.1.5560/internal/settings/)、[`internal/provider/provider.go`](../../magpie-0.1.5560/internal/provider/provider.go)、[`internal/profile/`](../../magpie-0.1.5560/internal/profile/) |
| `rp-protocol` | 四种协议、内部 IR、流式转换 | [`internal/gateway/ir.go`](../../magpie-0.1.5560/internal/gateway/ir.go)、Gateway 协议文件 |
| `rp-gateway` | HTTP 入口、安全守卫、请求生命周期 | [`internal/gateway/gateway.go`](../../magpie-0.1.5560/internal/gateway/gateway.go)、[`internal/gateway/lan.go`](../../magpie-0.1.5560/internal/gateway/lan.go) |
| `rp-routing` | 路由组、策略、亲和、队列、重试和熔断 | [`internal/gateway/routing.go`](../../magpie-0.1.5560/internal/gateway/routing.go)、[`internal/routes/`](../../magpie-0.1.5560/internal/routes/)、[`internal/access/`](../../magpie-0.1.5560/internal/access/) |
| `rp-provider` | Provider、Key、账户、目录、额度 | [`internal/provider/`](../../magpie-0.1.5560/internal/provider/)、[`internal/catalog/`](../../magpie-0.1.5560/internal/catalog/) |
| `rp-agent` | Agent 检测、接入、漂移、恢复 | [`internal/agent/`](../../magpie-0.1.5560/internal/agent/)、[`internal/edit/`](../../magpie-0.1.5560/internal/edit/) |
| `rp-storage` | Usage、Sessions、历史记录与索引 | [`internal/usage/`](../../magpie-0.1.5560/internal/usage/)、[`internal/sessions/`](../../magpie-0.1.5560/internal/sessions/) |
| `rp-plugin` | 内置插件生命周期、社区插件 IPC | [`internal/pluginrt/`](../../magpie-0.1.5560/internal/pluginrt/)、[`internal/plugin/`](../../magpie-0.1.5560/internal/plugin/)、[`plugins/`](../../magpie-0.1.5560/plugins/) |
| `rp-api` | Web UI 与 CLI 共用应用服务/API | [`internal/gui/api.go`](../../magpie-0.1.5560/internal/gui/api.go)、[`internal/cli/`](../../magpie-0.1.5560/internal/cli/) |
| `rp-desktop` | Tauri 窗口、托盘、单实例和系统交互 | [`internal/gui/`](../../magpie-0.1.5560/internal/gui/)、[`internal/autostart/`](../../magpie-0.1.5560/internal/autostart/) |
| `rp-tui` | Ratatui 终端界面 | [`internal/tui/`](../../magpie-0.1.5560/internal/tui/) |
| `rp-compat` | 共享 fixtures、Fake Vendor、Go/Rust 差分测试 | 旧版各包测试与 [`internal/testenv/`](../../magpie-0.1.5560/internal/testenv/) |

crate 的边界可以随实现演进调整，但外部协议和持久化格式不能随内部重构变化。

## 6. 技术决策

| 领域 | 决策 | 约束 |
| --- | --- | --- |
| 异步运行时 | Tokio | 请求取消必须传播到上游、队列和插件调用 |
| HTTP | Axum/Hyper；常规上游使用 Reqwest | 特殊传输行为可直接使用 Hyper，不强制所有请求经过高层封装 |
| JSON | Serde / `serde_json` | 保留未知字段和协议差异，不能因内部 struct 丢字段 |
| 流与缓冲区 | `Bytes` 和流式 frame | 同协议透传不聚合完整响应；背压和断开必须有效 |
| CLI | Clap | 子命令、帮助、退出码与旧版逐项对齐 |
| 日志 | `tracing` | 密钥、账户凭据和隐私值不得进入普通日志 |
| Desktop | Tauri 2，复用旧版 Web 资源 | 旧资源及第三方许可随复制保留 |
| TUI | Ratatui + Crossterm | 与 CLI/API 共用应用服务，不能维护第二套路由逻辑 |
| Provider 插件 | Bun sidecar | 保持 OpenCode 插件的登录、模型、请求和 usage 行为 |
| Gateway 中间件 | 验证 QuickJS/`rquickjs`，不达标则使用 Bun | 必须通过超时、异常、状态和 SSE 事件的兼容测试 |
| 数据库 | 仅对需要索引的新数据使用 `rusqlite` | 不为了技术统一而重写已有兼容文件格式 |

## 7. 请求链路

1. **接收与调用方识别**：解析 Agent 路径、Token、User-Agent、会话 Header 和 Gateway Key。
2. **安全检查**：在任何 Provider 或账户读取前执行 Host、Origin、LAN、TLS 和访问权限判断。
3. **中间件请求阶段**：按顺序执行异步 hook 和 `onRequest`，保留拒绝与异常语义。
4. **模型解析**：识别直接模型、自动组、用户组、别名和 stand-in。
5. **候选计划**：展开 Provider、Key、账户、组成员和 fallback，应用权限、额度、休息状态与容量。
6. **候选尝试**：执行账户/Provider hook、协议转换、签名和上游请求。
7. **响应提交**：同协议直通或跨协议流式转换；提交后不得按“尚未成功”重新向客户端发送另一份响应。
8. **结束记录**：写 usage、路由轨迹、亲和与额度信息；客户端取消要传播到整个尝试。

**旧版调用链锚点**：[`gateway.go`](../../magpie-0.1.5560/internal/gateway/gateway.go) 中的 `serve`、`attempt`，[`middleware.go`](../../magpie-0.1.5560/internal/gateway/middleware.go) 中的 `serveAgent`，以及 [`routing.go`](../../magpie-0.1.5560/internal/gateway/routing.go)。具体重试和状态约束见旧版 [`gateway-routing.md`](../../magpie-0.1.5560/docs/subsystems/gateway-routing.md)。

## 8. 协议转换策略

- 同协议：保留原 JSON 和流式帧，只有安全、路由和必要 Header 处理。
- 跨协议：内部 IR 表达文本、图片、工具、工具结果、reasoning、usage、完成原因和错误。
- 转换器必须处理跨 chunk 的 JSON、工具参数和 SSE 字段，不假设一个网络读操作等于一个事件。
- 空响应、截断响应、`[DONE]`、非 JSON data、事件顺序和未知事件都必须有 fixture。
- 路由重试条件与协议转换分离；是否已提交客户端响应是显式状态。

**旧版锚点**：[`internal/gateway/ir.go`](../../magpie-0.1.5560/internal/gateway/ir.go)、[`upstream.go`](../../magpie-0.1.5560/internal/gateway/upstream.go) 和 Gateway 下各协议实现。旧版大量供应商修正位于 Provider 与 Gateway 之间，不能全部塞进通用 IR。

## 9. 配置、状态与密钥

### 开发隔离

- rust-pie 默认配置目录独立于 magpie。
- `RUST_PIE_CONFIG_DIR` 和 `RUST_PIE_CACHE_DIR` 可分别覆盖配置与缓存目录；显式空值会被拒绝，不能回退为当前目录。
- `rust-pie paths --json` 输出实际解析的两个目录，供启动脚本和兼容测试使用。
- 开发 Gateway 使用 `127.0.0.1:3426`，不抢占旧版默认的 `3425`。
- 显式导入命令才能读取旧版配置；先备份，再复制和迁移。
- 所有自动测试使用沙箱 HOME，不访问真实钥匙串或上游网络。

### 写入不变量

- 配置通过同目录临时文件、flush 和原子替换写入。
- 读取或解析失败表示“未知”，不能解释为空配置或已退出登录。
- Agent 接入前保存 stash；只修改自身负责字段；断开时保留用户之后的手改。
- 多进程共享文件需要锁和代际检查，不能最后写入者静默获胜。
- 权限、模型范围、额度和用量记录的读取失败采用安全默认值。

**旧版锚点**：[`internal/edit/`](../../magpie-0.1.5560/internal/edit/)、[`internal/agent/stash.go`](../../magpie-0.1.5560/internal/agent/stash.go)、[`internal/agent/applied.go`](../../magpie-0.1.5560/internal/agent/applied.go)、[`internal/provider/provider.go`](../../magpie-0.1.5560/internal/provider/provider.go)。完整约束见旧版 [`agent-wiring.md`](../../magpie-0.1.5560/docs/subsystems/agent-wiring.md) 与 [`providers-accounts.md`](../../magpie-0.1.5560/docs/subsystems/providers-accounts.md)。

## 10. 插件模型

### 内置插件

使用 Rust trait、显式静态注册和依赖顺序协调生命周期。注册项包含：

- ID、API 版本、依赖和提供的服务。
- 默认配置与配置 schema。
- 启用、停用、失败和资源释放。
- Web slot、路由策略、observer、middleware、tool 和 budget 扩展点。

插件失败不能破坏其他插件；释放顺序、重复 ID 和 API 不兼容行为需要契约测试。

### 社区插件

- Provider、账户和 Agent 插件继续由 Bun 执行。
- Rust 通过版本化 IPC 传递显式允许的数据，并处理超时、取消和宿主退出。
- Gateway 中间件需要每请求状态和逐事件超时；异常时按旧版规则 fail open。
- 隐私 masking 等阻断型能力不能因插件异常而发送原始秘密。

**旧版锚点**：[`plugin-runtime.md`](../../magpie-0.1.5560/docs/subsystems/plugin-runtime.md)、[`provider-plugins.md`](../../magpie-0.1.5560/docs/subsystems/provider-plugins.md)、[`gateway-middleware.md`](../../magpie-0.1.5560/docs/subsystems/gateway-middleware.md)，以及 [`internal/plugin/host.js`](../../magpie-0.1.5560/internal/plugin/host.js)。

## 11. 分阶段实施

| 阶段 | 实现内容 | 完成证据 |
| --- | --- | --- |
| P0 | 基线、能力清单、Workspace、CI、Fake Vendor、差分运行器 | 同一 fixture 可驱动 Go/Rust，并比较上游请求、客户端响应与 SSE |
| P1 | 配置、Provider、Profile、原子存储和安全默认值 | 配置往返、损坏文件、失败写入和迁移测试通过 |
| P2 | API-key Provider、模型列表、同协议中继、CLI 基础链路 | Claude Code/Codex 在沙箱中经 Fake Vendor 完成文本和工具调用 |
| P3 | 跨协议转换、路由组、策略、亲和、容量和故障转移 | 协议组合、重试边界、取消和并发差分测试通过 |
| P4 | Agent 接入、stash、漂移、断开和模型同步 | 真实 Agent 配置在沙箱中接入并恢复，用户手改不丢失 |
| P5 | Web、Desktop、TUI | 三种入口操作同一应用服务，真实页面和 PTY 验收通过 |
| P6 | 订阅、OAuth、系统钥匙串、Bun 和中间件 | 登录、刷新、模型、请求、额度和插件生命周期验收通过 |
| P7 | Usage、Sessions、Library、Memory、MCP、隐私、同步、远程和工具 | 每项能力完成端到端验收，而非仅注册 API |
| P8 | 更新、安装、Docker、WSL、三平台发布与兼容导入 | 三平台实机验证，能力清单没有未声明缺口 |

每个阶段可以交付子集，但只有 P8 的全量能力清单完成后，才能声明“对齐 magpie 0.1.5560”。

## 12. 验证策略

### 差分测试

1. 将相同输入分别发送给 Go 和 Rust Gateway。
2. 两边连接行为一致的 Fake Vendor。
3. 比较上游请求、状态码、允许公开的 Header、JSON 和 SSE 序列。
4. 时间、随机 ID 等只按明确规则处理，不能用宽泛归一化掩盖字段或顺序差异。
5. 旧版测试 fixture 复制时保留对应许可；真实报告 fixture 使用原始字节而非人工改写的相似样例。

### 优先安全与边界用例

- 损坏 JSON、空响应、截断 SSE、跨 chunk 工具参数。
- 流式响应开始后的上游失败和客户端取消。
- 多账户并发、容量检查与计数处于同一状态步骤。
- DNS rebinding、缺失 Origin、`Origin: null`、非 HTTP Origin、`*.localhost`。
- Gateway Key 的模型范围包含关系，以及 Advisor/子 Agent 第二模型权限。
- 隐私处理不可用时阻断请求，不发送原文。
- 配置半写入、不可读文件、符号链接、跨平台路径和原子恢复。

### 常规质量门槛

实现阶段至少执行：

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

再执行变更范围内的差分测试和真实入口验收。性能以同机 Go 基线比较，使用固定规模请求和 SSE 微基准，不预设 Rust 自然更快。

## 13. 主要风险

| 风险 | 控制措施 |
| --- | --- |
| 协议与供应商边缘行为过多 | 先建立差分 fixture；供应商修正保留在 Provider/adapter 边界 |
| Agent 配置或凭据损坏 | 沙箱测试、stash、原子写入、只修改自身字段、显式导入 |
| JS 引擎语义差异 | Provider 保留 Bun；QuickJS 通过全部中间件契约后才进入热路径 |
| 跨模块替换产生半新半旧状态 | 以运行时链路划分阶段，共享契约先固定，再迁移调用方 |
| macOS/Windows/Linux/WSL 差异 | 每个系统能力在对应实机或等价环境验证，不以交叉编译代替 |
| 基线继续变化 | 当前只对齐固定快照；后续同步单独登记，不在迁移中无边界追新 |

## 14. 完成定义

一项能力只有同时满足以下条件才能标为“已完成”：

- 用户入口可用，不只是核心函数或路由存在。
- 旧版映射中的相关配置、状态迁移和失败行为已覆盖。
- 对应差分/单元/集成测试通过。
- 涉及的 CLI、Web、Desktop 或 TUI 调用方均已验收。
- 进度页记录了实际运行的检查；未运行项明确列出。
