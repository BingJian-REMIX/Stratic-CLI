//! Stratic CLI 的库壳：只承载本地只读看板 `ui`。
//!
//! 同步引擎、配置、备份、状态都在 `stratic-core`（依赖名 `stratic`）。
//! 命令行入口在 `main.rs`。

pub mod ui;
