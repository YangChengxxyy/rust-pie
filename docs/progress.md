# 实施进度

## 当前状态

- **阶段**：P0，基线固定、Workspace 与兼容测试准备。
- **实现状态**：根二进制和 11 个基础 crate 已初始化并通过本地检查；完整 Gateway、Provider、Agent 等子系统迁移尚未开始。
- **文档状态**：设计文档、docs 索引和 13 个领域的旧版实现映射已建立。
- **参考基线**：本地 `magpie-0.1.5560` 源码快照；参考目录没有 Git 元数据。
- **仓库状态**：Git 分支为 `main`，跟踪 `origin/main`。
- **CI 状态**：工作流已建立；远端运行结果以 GitHub Actions 的实际记录为准。

## 当前初始化范围

| 模块 | 已实现的有限能力 |
| --- | --- |
| `rust-pie` | Clap CLI；`paths --json`；环境目录覆盖；真实子进程测试 |
| `rp-core` | 独立应用目录、目录创建、原子替换、权限保留、临时文件清理 |
| `rp-config` | 通用 JSON 读取与原子写入；IO/解析/编码/写入错误分离 |
| `rp-protocol` | 四种 Wire Protocol 和三类静态 Gateway 路径识别 |
| `rp-compat` | 增量 SSE 解码器，供后续 Go/Rust 差分测试使用 |
| `rp-provider` | 保留原值且 Debug 脱敏的 API Key 包装 |
| `rp-routing` | 14 种内置路由策略的稳定名称、解析和 Serde |
| `rp-gateway` | 默认 `127.0.0.1:3426` 的监听配置；不启动服务 |
| `rp-agent` | 接线状态和漂移类型；不修改 Agent 配置 |
| `rp-storage` | Usage 字段、Serde 和溢出时原子失败的 checked 累加 |
| `rp-plugin` | Off/Pending/Active/Failed/Disposed 生命周期状态转移 |
| `rp-api` | 不声称 Gateway 已启动的 Workspace Health Response |

`rp-desktop` 和 `rp-tui` 没有创建空壳；它们在实际 P5 工作中加入 Workspace。

## 已完成

- [x] 确认 rust-pie 初始目录为空。
- [x] 确认本机 Rust/Cargo 版本为 `1.96.0`。
- [x] 阅读 magpie 的程序入口、构建文件和主要子系统设计索引。
- [x] 梳理 Gateway、Provider、Agent、GUI、插件、同步等模块边界。
- [x] 确定“Rust 核心、复用 Web UI、保留 Bun 插件生态、差分测试优先”的迁移方向。
- [x] 初始化 Git 仓库并配置 GitHub 远端。
- [x] 完成带旧版源码标注的设计文档和实现映射。
- [x] 初始化 Cargo Workspace、根 CLI 和共享依赖/lints。
- [x] 实现 `rp-core` 路径与原子文件基础功能。
- [x] 初始化上表中的其他基础 crate，均带实际行为测试。
- [x] 建立 Ubuntu 格式/Clippy 检查和三平台测试工作流。
- [x] 完成 Workspace 本地格式、Clippy、单元/集成和文档测试。

## 阶段清单

| 阶段 | 目标 | 状态 |
| --- | --- | --- |
| P0 | 固定基线，建立能力清单和 Go/Rust 差分测试骨架 | 进行中 |
| P1 | 配置、Provider、Profile、原子写入等基础领域 | 未开始 |
| P2 | API-key Provider 与首条完整 Gateway 请求链路 | 未开始 |
| P3 | 四协议转换、路由、亲和、限额和故障转移 | 未开始 |
| P4 | Agent 检测、接入、漂移和恢复 | 未开始 |
| P5 | Web、Desktop 和 TUI | 未开始 |
| P6 | 订阅账户、OAuth、Bun 与中间件插件 | 未开始 |
| P7 | Usage、Sessions、Library、Memory、MCP、隐私和同步等完整能力 | 未开始 |
| P8 | 三平台发布、更新、WSL、兼容导入和全量对齐 | 未开始 |

## 下一步

按顺序推进 P0：

1. 建立机器可读的能力清单，明确每项行为对应的旧版测试和 Rust 验收。
2. 基于 `rp-compat` 的 SSE 解码器建立 Fake Vendor 和 Go/Rust 差分测试运行器，再开始协议实现。

## 验证记录

| 日期 | 项目 | 实际结果 |
| --- | --- | --- |
| 2026-12-07 | `rustc --version`、`cargo --version` | 两者均为 `1.96.0` |
| 2026-12-07 | `git init -b main` | rust-pie Git 仓库创建成功 |
| 2026-12-07 | 参考版本 Git 标识检查 | 参考目录不是 Git 工作树，无 commit/tag 可记录 |
| 2026-12-07 | Markdown 本地链接与行尾检查 | 4 个文档、219 个本地链接；无断链、无行尾空格 |
| 2026-12-07 | `cargo fmt --all` | 全部 Rust 源码已格式化 |
| 2026-12-07 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 通过，无告警 |
| 2026-12-07 | `cargo test --workspace --all-features` | 123 个单元/集成测试和 16 个文档测试通过，0 失败 |
| 2026-12-07 | GitHub Actions | 配置已建立；不将配置检查记作远端运行通过 |

## 进度日志

| 日期 | 记录 |
| --- | --- |
| 2026-12-07 | 建立 docs 目录、设计文档、旧版实现映射和进度跟踪；初始化 Git。 |
| 2026-12-07 | 初始化 Cargo Workspace、根 CLI、11 个基础 crate 和三平台 CI；核心原子写入与全 Workspace 本地检查通过。 |
