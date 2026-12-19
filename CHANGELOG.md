# Changelog

## v0.7.0 — 2026-12-19

- **从 Stratic-Rust-Core 拆分**：本仓只保留 CLI（`src/main.rs`）、看板（`src/ui.rs`）与端到端测试；核心引擎以 `stratic-core = { git = "...", tag = "v0.7.0" }` 依赖。
- `Strategy` / `ConflictPolicy` 的取值解析改走 core 的 `FromStr`，clap 不再进入核心库依赖。
- 行为与 0.6.0 一致：`start` / `status` / `ui` / `backup` 四个子命令、全部参数与输出格式未变。
- 测试 64 个（23 看板单测 + 41 端到端）；核心库 59 个单测在 Stratic-Rust-Core。

## v0.6.0 — 2026-11-21

- 改名 `Aether` → `Stratic`，旧名 `AETHER_*` / `~/.aether` 兼容读取并告警一次。
- 多仓配置增强：`defaults`、每仓 `branch` / `remote` / `commit_message`、正则过滤、配置热重载。

## v0.5.0 — 2026-11-15

- 多仓库配置、看板与 `status` 系列；更早见 `Stratic-Rust-Core` 历史。
