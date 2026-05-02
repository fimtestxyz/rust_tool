# 󱄔  devkit-rs

**devkit-rs** is a high-performance, extensible Rust toolkit designed for developers who need powerful system inspection, media processing, and an interactive dashboard in a single CLI.

---

## 🚀 Features

- **System Inspection (`sys`)**: Real-time process monitoring, port-to-PID mapping, and process termination.
- **Media Processing (`media`)**: Parallel image conversion (WebP, PNG, JPEG) and metadata extraction.
- **Interactive TUI (`dashboard`)**: A visually striking, Cyberpunk-themed dashboard built with `ratatui`.
- **Plugin Architecture**: Extensible design allowing you to add custom commands via dynamic libraries.
- **Performance**: Native Rust speed with a startup time of < 10ms and low memory footprint.

---

## 📦 Installation

### Prerequisites
- [Rust](https://rustup.rs/) (latest stable)
- A terminal with [Nerd Fonts](https://www.nerdfonts.com/) (required for icons)

### Build from Source
```bash
git clone https://github.com/devkit-rs/devkit-rs.git
cd devkit-rs/devkit-rs
cargo build --release
```

The binary will be available at `target/release/devkit-rs`.

### Install via Script (macOS)
We provide scripts to easily install and uninstall `devkit-rs` on macOS.

To build and install globally:
```bash
./scripts/install.sh
```

To uninstall:
```bash
./scripts/uninstall.sh
```
---

## 🛠 Usage

`devkit-rs` provides three primary ways to interact with your system.

### 1. CLI Mode (Direct Commands)
Perfect for automation, scripting, or quick checks.

#### System Monitoring
```bash
# List top 10 processes by CPU usage
devkit sys proc --limit 10

# Map a port to its process
devkit sys port 8080

# Kill a process by PID
devkit sys kill 1234
```

#### Media Conversion
```bash
# Batch convert images to WebP with parallel processing
devkit media convert-image --input ./images --output ./dist --img-format webp
```

### 2. TUI Mode (Interactive Dashboard)
Launch a full-screen interactive dashboard with real-time system metrics.

```bash
devkit dashboard
```
*   **Controls**: Use `[Q]` to quit and `[R]` to refresh.
*   **Visuals**: Includes Gauges for CPU/RAM and a color-coded process table.

### 3. Plugin Mode (Extensibility)
Extend the toolkit with your own custom commands.

```bash
# List and run external plugins
devkit plugin <plugin-name> [args...]
```
Plugins are loaded dynamically from the `./plugins` directory. See `crates/hello-plugin` for a sample implementation.

### 4. Python SDK (`devkit-py`)
Programmatically interact with `devkit-rs` using an async Python API.

#### Installation
```bash
cd devkit-py
pip install .
```

#### Async Usage
```python
import asyncio
from devkit import AsyncDevKit

async def main():
    sdk = AsyncDevKit()
    
    # Get top processes as Pydantic models
    processes = await sdk.sys_proc(sort="cpu", limit=5)
    for proc in processes:
        print(f"{proc.name}: {proc.cpu_usage}%")

    # Map ports
    ports = await sdk.sys_port(port=8080)
    for p in ports:
        print(f"Port 8080 is used by {p.process_name} (PID: {p.pid})")

asyncio.run(main())
```

---

## 📋 Output Formats
All CLI commands support multiple output formats for easy piping into other tools:
- `--format pretty` (Default: Human-readable tables)
- `--format json` (Machine-readable for `jq`)
- `--format csv` (For spreadsheet integration)

Example:
```bash
devkit sys proc --json | jq '.[0].name'
```

---

## 🛠 Development

### Running Tests
```bash
cargo test
```

### Formatting
```bash
cargo fmt
```

---

## 📜 License
This project is licensed under the MIT License.
