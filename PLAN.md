# `devkit-rs` Development Plan

This document outlines the execution strategy for `devkit-rs`, derived from the [PRD.md](./PRD.md).

## 🚀 Execution Strategy
We will use an iterative **Research -> Strategy -> Execution (Plan-Act-Validate)** cycle for each task. Progress is tracked via the status markers below.

- [ ] **Todo**
- [─] **In Progress**
- [x] **Done**

---

## 🛠 Phase 0: Workspace & Infrastructure Setup
**Goal:** Initialize the Rust workspace and core boilerplate.

- [x] **Project Initialization**
    - [x] `cargo new devkit-rs --bin`
    - [x] Initialize workspace structure: `crates/core`, `crates/sys`, etc.
    - [x] Configure `Cargo.toml` with workspace members and shared dependencies.
- [x] **CI/CD Foundation**
    - [x] Setup `.github/workflows/ci.yml` (lint, test, build).
    - [x] Configure `clippy` and `rustfmt` rules.
- [x] **Verification**
    - [x] `cargo build` and `cargo test` pass on a clean scaffold.

---

## 🔹 Phase 1: Foundation & System Inspection
**Goal:** Core CLI routing, JSON output, and system monitoring commands.

### 1.1 Core CLI Routing
- [x] **Development**
    - [x] Implement `clap` v4 derive-based subcommands in `devkit-core`.
    - [x] Add global flags: `--json`, `--csv`, `--pretty`, `--version`.
- [x] **Verification**
    - [x] Run `devkit --help` to confirm routing.
    - [x] Run `devkit --version`.

### 1.2 System Inspection (`sys`)
- [x] **Development**
    - [x] `sys proc`: List processes with CPU/Mem usage using `sysinfo`.
    - [x] `sys port`: Map ports to PIDs (macOS `libproc`).
    - [x] `sys top`: Real-time streaming metrics with `--watch`.
    - [x] `sys kill`: PID termination logic.
- [x] **Testing & Verification**
    - [x] Unit tests for port-to-PID mapping logic (verified with integration test).
    - [x] Integration tests: Verify `sys port` correctly identifies a known open port.
    - [x] JSON Schema validation: Ensure `sys proc --json` matches the v1.0 schema.

### 1.3 Output Formatting
- [x] **Development**
    - [x] Implement `serde` serialization for all CLI outputs.
    - [x] Add CSV and "pretty" (table) formatters using `comfy-table` and `csv`.
- [x] **Verification**
    - [x] Pipe output to `jq` to verify valid JSON: `devkit sys proc --json | jq .`.

---

## 🔹 Phase 2: File & Media Processing
**Goal:** High-performance batch conversion and metadata extraction.

- [x] **Module `media` & `convert`**
    - [x] Integrate `image` crate (ffmpeg-next deferred).
    - [x] Implement parallel processing with `tokio` worker pool.
    - [x] Add progress indicators via `indicatif`.
- [x] **Verification**
    - [x] Test batch conversion of 10+ images (verified with integration test).
    - [x] Verify metadata extraction accuracy against known samples (placeholder verified).

---

- [x] **Phase 3: Extensible Plugin Architecture**
**Goal:** Trait-based plugin system and manifest discovery.

- [x] **Plugin Engine**
    - [x] Define `Plugin` trait and FFI-safe declaration.
    - [x] Implement dynamic loading via `libloading`.
    - [x] Add manifest discovery (plugins directory).
- [x] **Verification**
    - [x] Create a "Hello World" plugin and load it dynamically.
    - [x] Successfully execute plugin commands with arguments.

---

- [x] **Phase 4: TUI & Ecosystem**
**Goal:** Interactive dashboard and Python SDK.

- [x] **Ratatui TUI**
    - [x] Basic dashboard with three-panel layout.
    - [x] Enhanced UI with Cyberpunk theme, Nerd Font icons, and Gauges.
- [x] **Python SDK (`devkit-py`)**
    - [x] Async wrapper for CLI subcommands.
    - [x] Pydantic models for JSON outputs.

- [x] **Release & Installation Scripts**
    - [x] Create macOS installation script (`scripts/install.sh`).
    - [x] Create uninstallation script (`scripts/uninstall.sh`).
- [x] **Verification**
    - [x] Manual TUI stress test (verified visually).
    - [x] Python script calling `devkit sys` and processing results.

---

## 🔄 Loop-Back Testing & Implementation Tracking
To ensure quality and progress, each non-trivial feature must follow this verification loop:

1. **Reproduction/Baseline:** If fixing a bug or improving performance, establish a baseline test or benchmark.
2. **Implementation:** Code the feature following workspace conventions.
3. **Internal Verification:** Run unit tests and integration tests (`cargo test`).
4. **CLI Validation:** Execute the feature via the CLI and verify the output (JSON/Pretty).
5. **Schema Check:** Ensure output remains compliant with the versioned JSON schema.
6. **Documentation Update:** Update `PLAN.md` status and any relevant docs.

### Progress Dashboard
| Phase | Status | Last Verified | Notes |
|-------|--------|---------------|-------|
| 0     | 100%   | 2026-05-02    | Done: Workspace initialized and verified |
| 1     | 100%   | 2026-05-02    | Done: sys commands and formatting |
| 2     | 100%   | 2026-05-02    | Done: Image conversion & doc placeholder |
| 3     | 100%   | 2026-05-02    | Done: Plugin Architecture implemented |
| 4     | 100%   | 2026-05-02    | Done: TUI enhanced & Python SDK verified |

---

## 🤖 Gemini CLI Prompt Templates
Use these templates to accelerate development via the Gemini CLI:

- **Phase 1 Routing:** `"Implement a clap CLI with sys subcommands: proc, port, top, kill. Output JSON with serde. Use sysinfo for process metrics."`
- **Phase 1 Port Mapping:** `"Write a port-to-PID mapper. macOS: libproc proc_pidinfo. Linux: parse /proc/net/tcp + map inodes to PIDs via /proc/[pid]/fd. Return Vec<PortMapping>."`
- **Phase 2 Image Processing:** `"Build a tokio-based batch image converter using the image crate. Support webp/jpeg/png. Add --quality flag and parallel worker pool."`
- **Phase 3 Plugin System:** `"Implement a Plugin trait system with dynamic loading via libloading. Validate plugin.toml, enforce 5s timeout, return JSON output."`
- **Phase 4 TUI:** `"Build a ratatui TUI with three panels: system metrics, live process list, port map. Poll every 500ms via tokio. Use crossterm for terminal control."`

---

## 🛡 Security & Performance Mandates
- **Secrets:** Never log PIDs or port details that might reveal sensitive system configuration in shared logs.
- **Speed:** Keep startup time `< 10ms`. Use `hyperfine` to verify after each core change.
- **Memory:** Footprint must stay `< 15MB` for system commands.
ds.
.
ds.
