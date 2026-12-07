# magpie 0.1.5560 到 rust-pie 的实现映射

本文是迁移时查找旧版实现的索引，不是旧版全部文件的罗列。源码锚点已通过本地文件和声明检查；**锚点核验完成不代表 Rust 功能已经实现**。

- 参考根目录：`../../magpie-0.1.5560/`（相对本文）。
- 状态列跟踪**完整子系统迁移**；基础 crate 初始化不会把子系统标为已开始或完成。
- 各 crate 的初始化范围和实际验证结果见[实施进度](progress.md)。
- 符号用于定位调用链，行号不写入文档，避免旧版快照更新后产生大量失效标注。

## 1. 程序入口与 CLI

**Rust 目标**：`rust-pie`、`rp-api`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 二进制入口、版本和 notices 注入 | [`main.go`](../../magpie-0.1.5560/main.go) | `main`、`version`、`thirdParty`；空导入 `plugins/all` |
| 全部命令和 app/tray/TUI 分发 | [`internal/cli/main.go`](../../magpie-0.1.5560/internal/cli/main.go) | `Main(v string)`、`usage` |
| 分领域命令实现 | [`internal/cli/`](../../magpie-0.1.5560/internal/cli/) | Provider、Group、Library、Plugin、Backup、Quota、Daemon 等命令文件 |
| 进程与应用启动辅助 | [`internal/proc/`](../../magpie-0.1.5560/internal/proc/)、[`internal/applog/run.go`](../../magpie-0.1.5560/internal/applog/run.go) | 进程检查、浏览器、listener、应用日志 |

**迁移注意**：CLI 直接导入 Gateway、Agent、Library、Plugin、TUI、Update 等内部包，是各子系统的第二个用户入口，不是隔离的展示层。每个核心能力完成后都要检查 CLI 调用方。

## 2. 配置、Provider、Catalog 与 Profile

**Rust 目标**：`rp-core`、`rp-config`、`rp-provider`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 全局设置 | [`internal/settings/settings.go`](../../magpie-0.1.5560/internal/settings/settings.go) | `Path`、`Load`、`LoadChecked`、`Defaults`、`SavedAddr`、`Save` |
| 配置和缓存目录 | [`internal/appdir/appdir.go`](../../magpie-0.1.5560/internal/appdir/appdir.go) | `Config`、`Cache`、`Logs`、`Resolve`、`Redirected` |
| Provider、协议和 providers.json | [`internal/provider/provider.go`](../../magpie-0.1.5560/internal/provider/provider.go) | `Protocol`、`Chat/Responses/Anthropic/Gemini`、`Provider`、`Path`、`Save` |
| 路由组持久化 | [`internal/provider/group.go`](../../magpie-0.1.5560/internal/provider/group.go) | `Group`、`SaveGroup` |
| 模型列表与可见性 | [`internal/provider/models.go`](../../magpie-0.1.5560/internal/provider/models.go)、[`internal/provider/visible.go`](../../magpie-0.1.5560/internal/provider/visible.go) | `ListsRead`、`ListedWindow`、`ListedFor` |
| 模型目录同步 | [`internal/catalog/catalog.go`](../../magpie-0.1.5560/internal/catalog/catalog.go) | `Sync`、`SyncIfMissing`、`Reset`、`Resets` |
| Profile 快照 | [`internal/profile/profile.go`](../../magpie-0.1.5560/internal/profile/profile.go) | `Profile`、`Snapshot`、`Save`、`Delete`、`Rename` |
| 订阅迁移状态 | [`internal/provider/migrate.go`](../../magpie-0.1.5560/internal/provider/migrate.go) | `Moved`、`PluginServes`、`BuiltinRetired`、`Adopt`、`MoveRetiring` |

**设计文档**：[`providers-accounts.md`](../../magpie-0.1.5560/docs/subsystems/providers-accounts.md)、[`provider-plugins.md`](../../magpie-0.1.5560/docs/subsystems/provider-plugins.md)。

## 3. Gateway HTTP、安全与请求生命周期

**Rust 目标**：`rp-gateway`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| Server、路由表和主请求流程 | [`internal/gateway/gateway.go`](../../magpie-0.1.5560/internal/gateway/gateway.go) | `Server`、`New`、`ListenAndServe`、`Handler`、`routes`、`handle`、`serve`、`attempt`、`forward`、`forwardOnce` |
| 中间件和守卫组合顺序 | [`internal/gateway/gateway.go`](../../magpie-0.1.5560/internal/gateway/gateway.go) 的 `Handler` | `socketEntry` → `dumpFirst` → `retryCapped` → `counted` → `headerLogged` → `holdCatalog` → `corsGuard` → `callerGuard` → 其余 key/session/agent 守卫 |
| 浏览器来源检查 | [`internal/gateway/cors.go`](../../magpie-0.1.5560/internal/gateway/cors.go) | `corsGuard`、`foreignPage` |
| 调用方与 LAN 守卫 | [`internal/gateway/lan.go`](../../magpie-0.1.5560/internal/gateway/lan.go) | `callerGuard`；本机、WSL、远端和 key 识别 |
| Key 的模型权限 | [`internal/gateway/key_models.go`](../../magpie-0.1.5560/internal/gateway/key_models.go) | `keyAllows` |
| IP 允许列表 | [`internal/gateway/allow.go`](../../magpie-0.1.5560/internal/gateway/allow.go) | `AllowIPs`、`AllowedFrom`、`allowList`、`peerAddr` |
| 监听与 TLS | [`internal/gateway/listen.go`](../../magpie-0.1.5560/internal/gateway/listen.go)、[`internal/gateway/tls.go`](../../magpie-0.1.5560/internal/gateway/tls.go)、[`internal/gateway/https.go`](../../magpie-0.1.5560/internal/gateway/https.go) | `Listen`、`ServeTLS`、`ServedCert` |
| 单端口与进程交接 | [`internal/gateway/oneport.go`](../../magpie-0.1.5560/internal/gateway/oneport.go)、[`internal/gateway/handover.go`](../../magpie-0.1.5560/internal/gateway/handover.go) | `Front`、`closesWhenHandedOff` |

**设计文档**：[`gateway-routing.md`](../../magpie-0.1.5560/docs/subsystems/gateway-routing.md)、[`gui-shell.md`](../../magpie-0.1.5560/docs/subsystems/gui-shell.md)。

**迁移注意**：中间件顺序集中在 `Handler` 的嵌套表达式，守卫实现则分散在多个文件。Rust 必须将组合顺序作为显式、可测试的模块，不能只分别移植守卫函数。

## 4. 四协议与流式转换

**Rust 目标**：`rp-protocol`，并由 `rp-gateway` 负责请求状态

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 协议/职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 统一 IR | [`internal/gateway/ir.go`](../../magpie-0.1.5560/internal/gateway/ir.go) | `Part`、`Request`、`Event`、`Usage` |
| Anthropic Messages | [`internal/gateway/anthropic.go`](../../magpie-0.1.5560/internal/gateway/anthropic.go)、[`internal/gateway/anthropic_shapes.go`](../../magpie-0.1.5560/internal/gateway/anthropic_shapes.go) | `parseAnthropic`、`readAnthropic`、`buildAnthropic`、`decodeAnthropic` |
| OpenAI Chat Completions | [`internal/gateway/chat.go`](../../magpie-0.1.5560/internal/gateway/chat.go) | `parseChat`、`readChat`、`buildChat`；同目录辅助文件处理 tool call 和文本形状 |
| OpenAI Responses | [`internal/gateway/responses.go`](../../magpie-0.1.5560/internal/gateway/responses.go)、[`internal/gateway/responses_ws.go`](../../magpie-0.1.5560/internal/gateway/responses_ws.go)、[`internal/gateway/responses_compact.go`](../../magpie-0.1.5560/internal/gateway/responses_compact.go) | `buildResponses`、`serveResponsesSocket`、`socketEntry`、compact |
| Gemini / Vertex | [`internal/gateway/gemini.go`](../../magpie-0.1.5560/internal/gateway/gemini.go)、[`internal/gateway/vertex.go`](../../magpie-0.1.5560/internal/gateway/vertex.go) | `parseGemini`、`buildGemini`、`buildVertex`；schema、media、signature 由同目录文件负责 |
| 流式解码与回放 | [`internal/gateway/gateway.go`](../../magpie-0.1.5560/internal/gateway/gateway.go) | `decoderFor`、`decoderOf`、`decoder`、`relayEvents`、`streamOf`、`streamFailure` |
| 跨协议流式续写 | [`internal/gateway/continuation.go`](../../magpie-0.1.5560/internal/gateway/continuation.go) | `streamTranslated` |
| Claude 订阅桥 | [`internal/gateway/claude_subscription.go`](../../magpie-0.1.5560/internal/gateway/claude_subscription.go) | `serveClaudeSubscription`、`serveSubscription`、`relay`、`subscriptionBridge`、`subscriptionRun` |

**设计文档**：[`gateway-routing.md`](../../magpie-0.1.5560/docs/subsystems/gateway-routing.md)、[`claude-subscription-bridge.md`](../../magpie-0.1.5560/docs/subsystems/claude-subscription-bridge.md)。

**迁移注意**：旧版 `gateway.go` 同时包含 HTTP、主流程、模型/额度 handler、流式解码和错误成形。Rust 可以拆分这些职责，但必须整体保留它们之间的状态语义，不能按文件独立替换。

## 5. 路由、策略、亲和、限额与重试

**Rust 目标**：`rp-routing`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 候选计划和 fallback | [`internal/gateway/fallback.go`](../../magpie-0.1.5560/internal/gateway/fallback.go) | `candidate`、`candidates`、`plan`、`planFallbackGroup`、`planGroup`、`planLevel` |
| 路由权重和状态 | [`internal/gateway/routing.go`](../../magpie-0.1.5560/internal/gateway/routing.go) | 候选排序、额度、rest、sink 等与 Gateway 的接线 |
| 路由追踪 | [`internal/gateway/trace.go`](../../magpie-0.1.5560/internal/gateway/trace.go)、[`internal/gateway/route_events.go`](../../magpie-0.1.5560/internal/gateway/route_events.go) | `GroupRef`、`planned`、`routeSnapshot`、`routeEvents` |
| 会话亲和 | [`internal/gateway/affinity.go`](../../magpie-0.1.5560/internal/gateway/affinity.go) | `Affinity`、`stick`、`noteSticks`、`flushSticks`、`FlushSticks` |
| 选取策略 | [`internal/routes/`](../../magpie-0.1.5560/internal/routes/) | `Round`、`MoveRound`、`Forget`；fastest、cheapest、drain、pace、free 等策略 |
| Key 身份和限额范围 | [`internal/access/access.go`](../../magpie-0.1.5560/internal/access/access.go) | `Managed`、`Named`、`Key`、`Identity`、`SpentScope`、`WithIdentity` |
| 花费与预算 | [`internal/budget/budget.go`](../../magpie-0.1.5560/internal/budget/budget.go) | `Append`、`Status`、`Of`、`AllOf`、`Spend`、`Binding` |
| Key 限流和重试上限 | [`internal/gateway/key_limit.go`](../../magpie-0.1.5560/internal/gateway/key_limit.go)、[`internal/gateway/retry_after_cap.go`](../../magpie-0.1.5560/internal/gateway/retry_after_cap.go) | `keyLimited`、`retryCapped` |

**设计文档**：[`gateway-routing.md`](../../magpie-0.1.5560/docs/subsystems/gateway-routing.md)。

## 6. Agent 接入、漂移与恢复

**Rust 目标**：`rp-agent`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| Agent 定义和查找 | [`internal/agent/agent.go`](../../magpie-0.1.5560/internal/agent/agent.go)、[`internal/agent/agents.go`](../../magpie-0.1.5560/internal/agent/agents.go) | `Agent`、`Find`、`FindIn`、`All`、`AllKnown` |
| 写入、漂移、连接与断开 | [`internal/agent/applied.go`](../../magpie-0.1.5560/internal/agent/applied.go) | `Apply`、`Drift`、`Connect`、`ConnectHow`、`Disconnected`、`Disconnect`、`DisconnectOffline` |
| 配置前值与恢复 | [`internal/agent/stash.go`](../../magpie-0.1.5560/internal/agent/stash.go) | stash 是 Disconnect 和预览恢复的状态来源 |
| 断开预览 | [`internal/agent/native.go`](../../magpie-0.1.5560/internal/agent/native.go)、[`internal/agent/preview.go`](../../magpie-0.1.5560/internal/agent/preview.go) | `DisconnectPlan.Preview`、`DisconnectPreview` |
| 模型目录同步 | [`internal/agent/sync.go`](../../magpie-0.1.5560/internal/agent/sync.go) | `SyncCatalog`、`SyncCatalogSoon`、`SyncCatalogSettled` |
| 保留格式的文件编辑 | [`internal/edit/`](../../magpie-0.1.5560/internal/edit/) | JSON、JSONC、TOML、YAML、ENV 等格式写入 |
| 环境与路径约定 | [`internal/agentenv/agentenv.go`](../../magpie-0.1.5560/internal/agentenv/agentenv.go) | `Vars`、`NotPaths`、`ClaudeProviders` |
| 插件定义的 Agent | [`internal/agentplug/agentplug.go`](../../magpie-0.1.5560/internal/agentplug/agentplug.go) | `Desc`、`Setting`、`Launch`、`FormatOf`、`Fill` |

**设计文档**：[`agent-wiring.md`](../../magpie-0.1.5560/docs/subsystems/agent-wiring.md)、[`tui-driving.md`](../../magpie-0.1.5560/docs/subsystems/tui-driving.md)。

## 7. Web、Desktop 与 TUI

**Rust 目标**：`rp-api`、`rp-desktop`、`rp-tui`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| Wails 桌面窗口 | [`internal/gui/app.go`](../../magpie-0.1.5560/internal/gui/app.go) | `gui.Run`；Wails v3 application |
| `magpie web` | [`internal/gui/web.go`](../../magpie-0.1.5560/internal/gui/web.go)、[`internal/gui/apppage.go`](../../magpie-0.1.5560/internal/gui/apppage.go) | `StartWeb`、`ServedGateway`、`NewWebKey`、`AppPage` |
| 页面 JSON API | [`internal/gui/api.go`](../../magpie-0.1.5560/internal/gui/api.go) | `/api/*` 主要入口；其他 GUI 文件按领域补充 |
| Web 资源 | [`internal/gui/assets/`](../../magpie-0.1.5560/internal/gui/assets/) | `index.html`、`app.js`、`app.css`、`i18n.js`、`kernel.js` 和插件页面 |
| TUI | [`internal/tui/tui.go`](../../magpie-0.1.5560/internal/tui/tui.go) | `tui.Run` |
| 伪终端驱动 | [`internal/tuidrive/term.go`](../../magpie-0.1.5560/internal/tuidrive/term.go)、[`internal/tuidrive/screen.go`](../../magpie-0.1.5560/internal/tuidrive/screen.go) | `New`、`NewGrid`；平台 PTY 在同包系统文件中 |
| TUI 工具桥 | [`internal/tuitools/bridge.go`](../../magpie-0.1.5560/internal/tuitools/bridge.go)、[`internal/tuitools/mcp.go`](../../magpie-0.1.5560/internal/tuitools/mcp.go) | `NewBridge`、`RunMCP` |

**设计文档**：[`gui-shell.md`](../../magpie-0.1.5560/docs/subsystems/gui-shell.md)、[`tui-driving.md`](../../magpie-0.1.5560/docs/subsystems/tui-driving.md)。

## 8. 内置插件、Bun 社区插件与中间件

**Rust 目标**：`rp-plugin`；Gateway 扩展点由 `rp-gateway` 和 `rp-routing` 提供

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 插件层 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 内置 manifest 与生命周期 | [`internal/pluginrt/pluginrt.go`](../../magpie-0.1.5560/internal/pluginrt/pluginrt.go) | `Manifest`、`Part`、`Ctx`、`Register`、`Runtime`、`Compatible` |
| 内置配置与 schema | [`internal/pluginrt/config.go`](../../magpie-0.1.5560/internal/pluginrt/config.go)、[`internal/pluginrt/schema.go`](../../magpie-0.1.5560/internal/pluginrt/schema.go) | 配置 `Load`、运行时状态和 schema 校验 |
| 内置插件实现 | [`plugins/all/all.go`](../../magpie-0.1.5560/plugins/all/all.go)、[`plugins/`](../../magpie-0.1.5560/plugins/) | Routing、Redact、Gateway、Groups、Library、Middleware、OTel、Rotation、Search 等 |
| Bun 社区插件宿主 | [`internal/plugin/host.go`](../../magpie-0.1.5560/internal/plugin/host.go)、[`internal/plugin/host.js`](../../magpie-0.1.5560/internal/plugin/host.js) | `Running`、`ServePages`；JS 宿主协议 |
| 插件安装与更新 | [`internal/plugin/store.go`](../../magpie-0.1.5560/internal/plugin/store.go)、[`internal/plugin/autoupdate.go`](../../magpie-0.1.5560/internal/plugin/autoupdate.go) | `Load`、`Add`、`Remove`、`InstallVersion` |
| 插件 Gateway 请求 | [`internal/plugin/gateway.go`](../../magpie-0.1.5560/internal/plugin/gateway.go) | `Gateway`、`GatewayContext`、`GatewayRun`、`GatewayBegin` |
| 中间件发现 | [`internal/plugin/middleware.go`](../../magpie-0.1.5560/internal/plugin/middleware.go) | `Middleware`、`ListStamp`、`OptionsExample` |
| 中间件契约与执行 | [`internal/gwmw/gwmw.go`](../../magpie-0.1.5560/internal/gwmw/gwmw.go)、[`internal/middleware/`](../../magpie-0.1.5560/internal/middleware/) | `Info`、`Caller`、`Agent`、`Run`、`Chain`、`Begin`、`Points` |

**设计文档**：[`plugin-runtime.md`](../../magpie-0.1.5560/docs/subsystems/plugin-runtime.md)、[`provider-plugins.md`](../../magpie-0.1.5560/docs/subsystems/provider-plugins.md)、[`gateway-middleware.md`](../../magpie-0.1.5560/docs/subsystems/gateway-middleware.md)。

**迁移注意**：旧版“插件系统”实际包含四层：内置运行时、内置功能包、Bun 社区宿主、Gateway 中间件。不能用单个 `Plugin` trait 模糊这四类生命周期和安全边界。

## 9. Usage、Sessions 与 Quotas

**Rust 目标**：`rp-storage`、`rp-api`；产生记录的调用方在 `rp-gateway`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 请求台账 | [`internal/usage/usage.go`](../../magpie-0.1.5560/internal/usage/usage.go) | `Record`、`Append`、`Load` |
| 请求磁盘缓存 | [`internal/usage/request_disk.go`](../../magpie-0.1.5560/internal/usage/request_disk.go)、[`internal/usage/log_index.go`](../../magpie-0.1.5560/internal/usage/log_index.go) | `rowSource`、`logSource` 的 embed 文件哈希参与缓存键 |
| 服务与会话汇总 | [`internal/usage/served.go`](../../magpie-0.1.5560/internal/usage/served.go)、[`internal/usage/gateway_sessions.go`](../../magpie-0.1.5560/internal/usage/gateway_sessions.go) | `ListedAs`、`ListedGateway` |
| Usage HTTP API | [`internal/gateway/usage_api.go`](../../magpie-0.1.5560/internal/gateway/usage_api.go)、[`internal/usageapi/usageapi.go`](../../magpie-0.1.5560/internal/usageapi/usageapi.go) | `usageSummary`、`usageRequests` |
| 会话聚合 | [`internal/sessions/sessions.go`](../../magpie-0.1.5560/internal/sessions/sessions.go)、[`internal/sessions/gateway.go`](../../magpie-0.1.5560/internal/sessions/gateway.go) | `Saved`、`List`、`SaveGatewayTurn`、`SaveGatewayTurnGeneration` |
| Quota API 与卡片 | [`internal/gateway/gateway.go`](../../magpie-0.1.5560/internal/gateway/gateway.go) | `quotas`、`quotaCards`；Provider 和 UsageAPI 共同提供数据 |

**设计文档**：[`gateway-sessions.md`](../../magpie-0.1.5560/docs/subsystems/gateway-sessions.md)、[`gui-shell.md`](../../magpie-0.1.5560/docs/subsystems/gui-shell.md)、[`providers-accounts.md`](../../magpie-0.1.5560/docs/subsystems/providers-accounts.md)。

**迁移注意**：旧版 Usage 缓存键绑定源文件 embed 列表。Rust 不必复制这个实现细节，但导入旧数据或双跑验证时必须显式处理缓存代际，不能把旧缓存当成稳定协议。

## 10. Library、MCP 与 Memory

**Rust 目标**：P7 阶段在 `rp-agent`、`rp-api`、`rp-storage` 下建立对应模块

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| Library 同步 | [`internal/library/sync.go`](../../magpie-0.1.5560/internal/library/sync.go)、[`internal/library/instructions.go`](../../magpie-0.1.5560/internal/library/instructions.go) | `Sync`、`SyncLinked` |
| Agent 文件、MCP 与 Skills | [`internal/library/agent_files.go`](../../magpie-0.1.5560/internal/library/agent_files.go)、[`internal/library/`](../../magpie-0.1.5560/internal/library/) | 按 Agent 格式写指令、MCP、Skills 和插件 |
| Skill Router | [`internal/library/skill_router.go`](../../magpie-0.1.5560/internal/library/skill_router.go) | `SkillRouterHow` |
| MCP Hub | [`internal/library/mcp_hub.go`](../../magpie-0.1.5560/internal/library/mcp_hub.go) | `HubLink`；账户、共享和项目在同包其他文件 |
| Gateway MCP 端点 | [`internal/gateway/mcp.go`](../../magpie-0.1.5560/internal/gateway/mcp.go)、[`internal/gateway/hub_mcp.go`](../../magpie-0.1.5560/internal/gateway/hub_mcp.go) | `mcpProxy`、`hubMCP`；Memory、Sessions、Settings、Search、Image 等端点各有文件 |
| MCP OAuth | [`internal/mcpauth/mcpauth.go`](../../magpie-0.1.5560/internal/mcpauth/mcpauth.go) | OAuth 授权与回调 |
| Memory | [`internal/memory/memory.go`](../../magpie-0.1.5560/internal/memory/memory.go)、[`internal/memory/digest.go`](../../magpie-0.1.5560/internal/memory/digest.go)、[`internal/memory/search.go`](../../magpie-0.1.5560/internal/memory/search.go) | `Digest`、`Search` |
| 记忆蒸馏与嵌入 | [`internal/memdistill/`](../../magpie-0.1.5560/internal/memdistill/)、[`internal/memembed/`](../../magpie-0.1.5560/internal/memembed/) | `Dreaming`、`Dreams`、`Dream` 等 |

**设计文档**：[`library.md`](../../magpie-0.1.5560/docs/subsystems/library.md)、[`mcp-router.md`](../../magpie-0.1.5560/docs/subsystems/mcp-router.md)、[`skill-router.md`](../../magpie-0.1.5560/docs/subsystems/skill-router.md)、[`memory.md`](../../magpie-0.1.5560/docs/subsystems/memory.md)。

## 11. 隐私 Masking 与 Redact

**Rust 目标**：P7 阶段建立独立隐私模块，并接入 `rp-gateway`、`rp-plugin`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 规则和替换核心 | [`internal/redact/redact.go`](../../magpie-0.1.5560/internal/redact/redact.go)、[`internal/redact/json.go`](../../magpie-0.1.5560/internal/redact/json.go) | `Mask`、`MaskJSON`、`SetKeyPath` |
| 日志和 Header 清理 | [`internal/redact/scrub.go`](../../magpie-0.1.5560/internal/redact/scrub.go) | `Scrub`、`ScrubHeader`、`ScrubJSON` |
| 设置与请求上下文 | [`internal/masking/masking.go`](../../magpie-0.1.5560/internal/masking/masking.go) | `Masker`、`Wanted`、`WithRoute`、`WithForced`、`WithUnread` |
| 规则集导入导出 | [`internal/masking/set.go`](../../magpie-0.1.5560/internal/masking/set.go) | `Set`、`Export`、`ParseSet`、`Apply`、`Import` |
| 脱敏记录 | [`internal/maskrec/maskrec.go`](../../magpie-0.1.5560/internal/maskrec/maskrec.go) | `Value`、`Record`、`Add`、`Hold`、`Clear` |
| 本地 PII 模型 | [`internal/pii/find.go`](../../magpie-0.1.5560/internal/pii/find.go)、[`native/privacy-filter/`](../../magpie-0.1.5560/native/privacy-filter/) | `Find`、`FindContext` |
| Gateway 接线 | [`internal/gateway/redact.go`](../../magpie-0.1.5560/internal/gateway/redact.go)、[`internal/gateway/masked.go`](../../magpie-0.1.5560/internal/gateway/masked.go) | masking 上下文、流式恢复与阻断行为 |

**设计文档**：隐私分散在 [`gateway-routing.md`](../../magpie-0.1.5560/docs/subsystems/gateway-routing.md) 和 [`plugin-runtime.md`](../../magpie-0.1.5560/docs/subsystems/plugin-runtime.md)，没有独立子系统页。

**迁移注意**：隐私链跨 `redact`、`masking`、`pii`、`maskrec`、Gateway 和 `gwmw.Masker`。不能用单个字符串替换函数替代整个链路；启用后无法处理时必须阻断，而不是发送原文。

## 12. Sync、Backup 与 Remote

**Rust 目标**：P7 阶段的同步模块、`rp-api`、`rp-gateway`

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 加密备份和恢复 | [`internal/backup/backup.go`](../../magpie-0.1.5560/internal/backup/backup.go)、[`internal/backup/auto.go`](../../magpie-0.1.5560/internal/backup/auto.go) | `Restore`、`RunAuto` |
| WebDAV/S3/GitHub 同步 | [`internal/davsync/davsync.go`](../../magpie-0.1.5560/internal/davsync/davsync.go)、[`internal/davsync/restore.go`](../../magpie-0.1.5560/internal/davsync/restore.go) | `Now`、`SyncNow`、`SyncPreviewed`、`Run`、`Restore` |
| S3 签名和 GitHub Token | [`internal/sigv4/sigv4.go`](../../magpie-0.1.5560/internal/sigv4/sigv4.go)、[`internal/ghtoken/ghtoken.go`](../../magpie-0.1.5560/internal/ghtoken/ghtoken.go) | 签名与令牌辅助 |
| 进程交接 | [`internal/handoff/handoff.go`](../../magpie-0.1.5560/internal/handoff/handoff.go)、[`internal/handoff/handoff_unix.go`](../../magpie-0.1.5560/internal/handoff/handoff_unix.go) | `Take` |
| Daemon | [`internal/daemon/daemon.go`](../../magpie-0.1.5560/internal/daemon/daemon.go) | `Install`、`Start`；launchd/systemd 在同包 |
| Remote magpie | [`internal/gateway/remote_magpie.go`](../../magpie-0.1.5560/internal/gateway/remote_magpie.go)、[`internal/gateway/remote_dict.go`](../../magpie-0.1.5560/internal/gateway/remote_dict.go) | `remoteHeld`、`withCaller`、`keptBodyRequests` |

**设计文档**：[`sync-backup.md`](../../magpie-0.1.5560/docs/subsystems/sync-backup.md)、[`gateway-routing.md`](../../magpie-0.1.5560/docs/subsystems/gateway-routing.md)。

## 13. 平台、WSL 与更新

**Rust 目标**：`rp-desktop`、`rp-core` 平台模块和 P8 发布组件

**状态**：旧版锚点已核验；完整子系统迁移未开始。

| 职责 | 旧版源码 | 已确认符号/说明 |
| --- | --- | --- |
| 更新查询与安装 | [`internal/update/update.go`](../../magpie-0.1.5560/internal/update/update.go)、[`internal/update/install.go`](../../magpie-0.1.5560/internal/update/install.go) | `Latest`、`Install`、`InstallBinary`、`InstallDir`、`Installable`、`InstalledApp` |
| 更新校验和镜像 | [`internal/update/attest.go`](../../magpie-0.1.5560/internal/update/attest.go)、[`internal/update/mirror.go`](../../magpie-0.1.5560/internal/update/mirror.go) | 构建证明、镜像和代理检查 |
| WSL 发现和网络 | [`internal/wslrun/wslrun.go`](../../magpie-0.1.5560/internal/wslrun/wslrun.go) | `Tool`、`Find`、`In`、`Up`、`HostAt`、`Via`、`HostLoopback` |
| 开机自启 | [`internal/autostart/`](../../magpie-0.1.5560/internal/autostart/) | macOS、Windows、Linux、Android 分平台实现 |
| 快捷方式和桌面目录 | [`internal/shortcut/`](../../magpie-0.1.5560/internal/shortcut/)、[`internal/desktopdir/`](../../magpie-0.1.5560/internal/desktopdir/) | 平台快捷方式和目录解析 |
| 其他平台能力 | [`internal/awake/`](../../magpie-0.1.5560/internal/awake/)、[`internal/conptypair/`](../../magpie-0.1.5560/internal/conptypair/)、[`internal/webview2env/`](../../magpie-0.1.5560/internal/webview2env/)、[`internal/fonts/`](../../magpie-0.1.5560/internal/fonts/) | 防睡眠、ConPTY、WebView2、字体等 |

**设计文档**：散落在 [`gui-shell.md`](../../magpie-0.1.5560/docs/subsystems/gui-shell.md) 和 [`agent-wiring.md`](../../magpie-0.1.5560/docs/subsystems/agent-wiring.md)，没有统一的平台/更新子系统页。

## 14. 不可按目录切断的共享边界

以下边界必须在 Rust 设计中显式处理：

1. **Gateway 主文件跨多个职责**：`gateway.go` 同时承担 Server、路由表、请求主流程、模型/额度 handler、流式解码和错误成形。
2. **守卫顺序是独立契约**：实现分散，但组合顺序集中于 `Handler`；迁移时必须整体核验。
3. **Claude 订阅桥跨协议、账户和用量**：`claude_subscription.go` 同时持有流式 relay、会话恢复、账户状态和用量记录。
4. **隐私跨五层以上**：规则、设置/上下文、本地模型、记录、Gateway 和插件接口必须保持一致。
5. **插件不是单一系统**：内置运行时、内置功能、Bun 宿主和 Gateway 中间件分别迁移。
6. **Usage 有持久化代际**：旧缓存键与源文件绑定；Rust 数据导入和双跑不能把它当普通临时缓存。
7. **CLI/GUI 是全部能力的入口**：核心函数完成后，必须继续迁移并验证每个用户入口。
8. **部分领域没有独立设计页**：隐私、Usage/Quotas、平台/WSL/更新需要同时阅读源码和多个子系统文档。
