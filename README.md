# Proxie Studio – Back-End Internship Task

100% safe Rust wrapper around a minimal C++ library using `bindgen` + `cc`.

## Works on Windows · macOS · Linux – zero configuration

### How to run (Windows PowerShell)

```powershell
# 1. Install tools (once)
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --passive"

# 2. Restart terminal, then:
cd path\to\proxie-ffi-task
cargo test --all