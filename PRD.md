# `devkit-rs` — Product Requirements Document (PRD)
**Version:** 1.0  
**Date:** May 02, 2026  
**Author:** Rust Systems Engineer / Python Full-Stack Developer  
**Status:** Draft → Ready for Phase 1 Execution  

---

## 📖 Executive Summary
`devkit-rs` is a high-performance, extensible Rust CLI toolkit designed for system engineers, full-stack developers, and data practitioners. It begins as a fast process/port inspector and evolves into a modular ecosystem covering file processing, media conversion, and developer workflow automation. Built for macOS/Linux, optimized for instant startup (<10ms), JSON-first output, and seamless Python/vibe-coding integration.

---

## 🎯 Goals & Objectives
| Goal | Metric | Target |
|------|--------|--------|
| Instant system inspection | CLI startup time | `< 10ms` |
| Structured output | JSON/CSV compliance | `100% schema versioned` |
| Extensibility | Plugin load time | `< 50ms` |
| Python integration | Subprocess throughput | `> 10k ops/sec` |
| Cross-platform reliability | CI pass rate | `macOS/Linux primary, Windows secondary` |

---

## 👥 Target Personas
| Persona | Primary Use Cases | Pain Points Solved |
|---------|------------------|-------------------|
| **System/DevOps Engineer** | Port debugging, process monitoring, resource limits, kill/restart workflows | Slow `lsof`/`netstat`, fragmented bash scripts |
| **Full-Stack Developer** | Dev server port conflicts, asset compression, format conversion, local env inspection | Heavy Node/Python toolchains, inconsistent CLI UX |
| **Data/Python Engineer** | JSON streaming, batch processing, pipeline integration, metadata extraction | Python GIL bottlenecks, verbose pandas preprocessing |

---

## 🧱 Core Principles
1. **JSON/CSV First** → All commands output machine-readable data by default; human-readable is a flag (`--pretty`)
2. **Explicit Over Implicit** → No hidden state, clear subcommands, deterministic exit codes
3. **Extensible Core** → Plugin trait system, feature-flagged modules, zero bloat when unused
4. **macOS-First, Cross-Platform** → Leverage macOS APIs safely, fallback to standard POSIX/Linux paths
5. **Vibe-Coding Friendly** → Stable schemas, `--dry-run`, `--watch`, and Gemini CLI prompt templates baked in

---

## 🏗️ Architecture Overview
```
devkit-rs/
├── crates/
│   ├── core/          # clap routing, args, error handling, serde schemas
│   ├── sys/           # process, port, top, kill, metrics
│   ├── media/         # image, audio, video processing & conversion
│   ├── convert/       # docs, archives, formats (PDF, JSON, YAML, CSV, ZIP, etc.)
│   ├── plugin/        # trait registry, manifest loader, sandboxing
│   └── tui/           # ratatui dashboard, interactive filters, real-time polling
├── Cargo.toml         # workspace root, feature flags
└── scripts/           # Python SDK, CI/CD, release automation
```

**Key Dependencies:**
- `clap` v4 (derive), `sysinfo`, `procfs`/`libproc`, `crossterm`
- `tokio`, `serde` + `serde_json` + `csv`, `indicatif`
- Media: `ffmpeg-next`, `image`, `symphonia`, `hound`
- Plugin: `libloading`, `trait PluginCommand`, `manifest = toml`

---

## 🗺️ Multi-Phase Roadmap

### 🔹 Phase 1: Foundation & System Inspection (Weeks 1–2)
**Scope:** Core CLI, process/port mapping, JSON output, macOS/Linux parity
**Commands:**
```bash
devkit sys proc --sort cpu --limit 10 --json
devkit sys port 3000
devkit sys top --watch --interval 500ms
devkit sys kill <pid> --force
```
**Deliverables:**
- `clap` subcommand routing + `--format json|csv|pretty`
- `sysinfo` wrapper with kernel task filtering
- Cross-platform port→PID mapping (`libproc` on macOS, `/proc/net/*` + `procfs` on Linux)
- `--watch` streaming via `tokio::time::interval`
- Python-ready JSON schema v1.0

**Gemini CLI Prompts:**
- `"Implement a clap CLI with sys subcommands: proc, port, top, kill. Output JSON with serde. Use sysinfo for process metrics."`
- `"Write a port-to-PID mapper. macOS: libproc proc_pidinfo. Linux: parse /proc/net/tcp + map inodes to PIDs via /proc/[pid]/fd. Return Vec<PortMapping>."`

---

### 🔹 Phase 2: File & Media Processing (Weeks 3–5)
**Scope:** Batch conversion, metadata extraction, audio/video/image pipelines
**Commands:**
```bash
devkit convert image --input . --output compressed/ --format webp --quality 80
devkit convert audio --input podcast.wav --output podcast.mp3 --bitrate 192k
devkit convert video --input raw.mp4 --output optimized.mp4 --codec h265 --crf 28
devkit extract meta --input video.mp4 --json
```
**Deliverables:**
- `ffmpeg-next` integration with safe Rust wrappers
- Parallel batch processing via `tokio::task::spawn`
- Progress bars (`indicatif`), resume capability, checksum validation
- Metadata extraction schema (codec, duration, bitrate, EXIF, etc.)
- Fallback to system binaries (`ffmpeg`, `magick`) via `--use-system`

**Gemini CLI Prompts:**
- `"Build a tokio-based batch image converter using the image crate. Support webp/jpeg/png. Add --quality flag and parallel worker pool."`
- `"Wrap ffmpeg-next for audio/video conversion. Accept input/output paths, codec, bitrate. Return Result<ConversionReport> with duration, size, status."`

---

### 🔹 Phase 3: Extensible Plugin Architecture (Weeks 6–8)
**Scope:** Trait-based plugin system, manifest discovery, developer SDK
**Commands:**
```bash
devkit plugin install ./my-tool.wasm
devkit plugin list --json
devkit plugin run docker-clean --arg force --json
devkit plugin dev new --lang rust --name port-scanner
```
**Deliverables:**
- `pub trait Plugin { fn name(&self) -> &str; fn exec(&self, args: &PluginArgs) -> Result<Output>; }`
- Plugin registry with manifest (`plugin.toml`) validation
- Dynamic loading via `libloading` or static compilation with `--features plugins`
- Resource limits: timeout, memory cap, network sandboxing
- Python SDK for plugin invocation (`devkit-py`)

**Gemini CLI Prompts:**
- `"Implement a Plugin trait system with dynamic loading via libloading. Validate plugin.toml, enforce 5s timeout, return JSON output."`
- `"Create a plugin manifest schema in TOML. Include name, version, author, permissions, entrypoint, and required features."`

---

### 🔹 Phase 4: TUI, Analytics & Ecosystem (Weeks 9–12)
**Scope:** Interactive dashboard, Python SDK, CI/CD integration, pre-commit hooks
**Commands:**
```bash
devkit dashboard
devkit analytics cpu --last 1h --export csv
devkit pre-commit install
```
**Deliverables:**
- `ratatui` TUI: system metrics, live port map, process tree, plugin runner
- `devkit-py` async wrapper with typed JSON schemas, `pip install devkit-py`
- GitHub Actions: `setup-devkit`, auto-release binaries, cross-compile matrix
- `--dry-run`, `--profile`, `--log-level trace` for debugging & CI
- Memory/CPU benchmarks via `criterion`, published to GitHub Releases

**Gemini CLI Prompts:**
- `"Build a ratatui TUI with three panels: system metrics, live process list, port map. Poll every 500ms via tokio. Use crossterm for terminal control."`
- `"Generate a Python async SDK that wraps devkit-rs CLI. Use asyncio.subprocess, stream JSON lines, expose typed dataclasses for each subcommand."`

---

## 🔌 Extensibility Design
### Plugin Contract
```rust
pub trait PluginCommand {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn execute(&self, args: &PluginArgs) -> Result<PluginOutput, PluginError>;
}
```
### Manifest (`plugin.toml`)
```toml
[plugin]
name = "port-scanner"
version = "0.1.0"
author = "dev"
entrypoint = "port_scanner.so"
permissions = ["network", "proc"]
timeout_ms = 5000
```
### Discovery & Loading
- Scan `~/.devkit/plugins/` + `$PATH`
- Validate schema, check permissions, enforce timeouts
- Fallback to compiled-in feature flags for zero-dependency deployments

---

## 🐍 Python & Vibe-Coding Integration
| Feature | Implementation |
|---------|----------------|
| JSON Streaming | `--watch` outputs newline-delimited JSON (`\n`-separated) |
| Async Wrapper | `asyncio.create_subprocess_exec` + `aiohttp`-style JSON line parser |
| Type Safety | Pydantic models auto-generated from Rust `serde` schemas |
| Pipeline Ready | `devkit sys port --json \| python -c "import sys, json; [print(p['pid']) for p in json.load(sys.stdin)]"` |
| Vibe-Coding Prompts | Deterministic output, `--dry-run`, explicit error codes, schema versioning |

---

## 📊 Success Metrics & KPIs
| Metric | Target | Measurement |
|--------|--------|-------------|
| CLI Startup | `< 10ms` | `hyperfine 'devkit --version'` |
| Memory Footprint | `< 15MB` | `ps -o rss` during idle |
| Plugin Load | `< 50ms` | `time devkit plugin run <name>` |
| JSON Schema Compliance | `100%` | `cargo test --features schema-validate` |
| Python Throughput | `> 10k ops/sec` | `aiohttp` subprocess bench |

---

## ⚠️ Risks & Mitigations
| Risk | Impact | Mitigation |
|------|--------|------------|
| macOS security restricts `/proc`-like access | High | Use `libproc` + `sysctl`, explicit `sudo` warnings, fallback to `lsof` |
| Media crates bloat binary | Medium | Feature flags, `--use-system` fallback, strip/debug symbols in release |
| Plugin ecosystem fragmentation | Medium | Strict schema, versioned API, curated registry, sandboxed execution |
| Cross-platform inconsistencies | High | CI matrix testing (`macos-latest`, `ubuntu-latest`, `windows-latest`), platform-specific abstractions |

---

## 📦 Release Strategy
| Version | Scope | Target Date |
|---------|-------|-------------|
| `v0.1.0` | Phase 1: System inspection + JSON output | Week 2 |
| `v0.2.0` | Phase 2: Media/file conversion | Week 5 |
| `v0.3.0` | Phase 3: Plugin system + manifest | Week 8 |
| `v0.4.0` | Phase 4: TUI, Python SDK, CI/CD | Week 12 |
| `v1.0.0` | Stable API, hardened sandbox, docs | Week 16 |

**Distribution:**
- GitHub Releases: prebuilt `universal-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`
- Homebrew tap: `brew install devkit/devkit/devkit`
- Cargo: `cargo install devkit`
- PyPI: `pip install devkit-py`

---

## 📎 Appendix
### JSON Schema v1.0 Example
```json
{
  "schema_version": "1.0.0",
  "command": "sys.port",
  "timestamp": "2026-05-02T14:30:00Z",
  "results": [
    {
      "port": 3000,
      "protocol": "tcp",
      "pid": 8421,
      "process": "node",
      "state": "LISTEN",
      "cpu_percent": 2.1,
      "memory_mb": 148
    }
  ]
}
```

### Recommended Gemini CLI Workflow
1. Generate scaffold → `cargo new devkit --lib`
2. Prompt per phase → iterate → `cargo test`
3. Commit small, feature-flag heavy modules
4. Use `--dry-run` + `--json` for Python pipeline validation
5. Publish schema → lock version → build TUI/plugins

---

✅ **Next Action:** Run `cargo new devkit --lib && cd devkit`, initialize `Cargo.toml` workspace, and begin Phase 1 CLI routing. Reply with `"Generate Phase 1 boilerplate"` and I'll output ready-to-compile Rust + Gemini prompts.
