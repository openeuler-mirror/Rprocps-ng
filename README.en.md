[中文](README.md) | English

# Rprocps-ng

Rprocps-ng is a modernized Rust implementation of the native `procps-ng` toolset. This project introduces Rust's memory safety features and provides future-oriented AI-Ready structured data output capabilities, all while maintaining 100% identical command-line interfaces, output formats, and core behaviors with the upstream tools.

## ✨ Core Features

- **100% Native Compatibility**: Command-line arguments, output formats, exit codes, and error messages are completely identical to the native `procps-ng`, serving as a seamless drop-in replacement.
- **Memory Safety & High Performance**: Thanks to Rust's safety features, it fundamentally eliminates security vulnerabilities common in C versions, such as out-of-bounds memory access and invalid pointer dereferencing.
- **Ultra Lightweight**: Adopting a minimalist architecture with no bloated dependencies. The total size of all 18 tools combined in Release mode is only about 8.0 MB.
- **AI-Ready Data Output**: Core tools provide native structured data output (JSON/YAML) capabilities, offering high-precision, low-entropy standard data sources for AI large models and automated DevOps systems.

## 📦 Included Tools

This project provides the following 18 system management and monitoring tools:

- **System Monitoring**: `free`, `uptime`, `vmstat`, `slabtop`, `w`, `tload`
- **Process Viewing**: `ps`, `top`, `pmap`, `pwdx`
- **Process Management**: `kill`, `skill`, `snice`, `pgrep`, `pkill`, `pidof`
- **System Configuration**: `sysctl`, `watch`

## 🤖 AI-Ready Data Standardization

Traditional system monitoring tools are designed for human reading (including alignment, unit conversion, etc.), making them difficult for programs to parse directly. Rprocps-ng provides a structured output mode designed specifically for machines, greatly reducing data uncertainty.

**Quick Try:**

```bash
# Get the system process list in JSON format
ps -aux --json

# Export system resource status in YAML format
top -b -n 1 --yaml

# Query Schema data definitions
ps --schema-version
```

## 🛠️ Installation & Usage

### Requirements

- Linux Operating System (depends on the `/proc` filesystem)
- Rust Stable (`rustc` 1.70+ build environment)

### Build & Install

```bash
git clone https://gitee.com/openeuler/Rprocps-ng.git
cd Rprocps-ng

# Fast build using the built-in script (Release mode)
./build.sh
```

The compiled binaries will be generated in the `target/release/` directory.

### Running Examples

The usage is exactly the same as the system's built-in tools:

```bash
# View system memory
target/release/free -h

# Capture a process snapshot
target/release/ps aux

# Start interactive top
target/release/top
```

## 📜 License

This project is licensed under the `GPL-2.0-or-later` license, consistent with the native `procps-ng`.

## 🙏 Acknowledgements

Thanks to the native [procps-ng](https://gitlab.com/procps-ng/procps) project, its maintainers, and all contributors. The inspiration and interface design of this project originate entirely from their outstanding work.
