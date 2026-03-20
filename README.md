# erator

A tiny CLI that adds "erator" to strings and keeps a history.

## Usage

### CLI

```bash
# Add "erator" to a string
erator add moder
# -> modererator

erator add gen
# -> generator

# View history
erator history
# moder -> modererator
# gen -> generator

# Clear history
erator clear
```

### TUI

Run the interactive terminal UI:

```bash
erator-tui
```

Controls:
- Type to enter text
- **Enter** - submit (adds "erator")
- **Ctrl+D** - clear history
- **Esc** / **Ctrl+C** - quit

Both CLI and TUI share the same history.

## Build and Run Locally

Requires [Rust](https://rustup.rs/).

```bash
# Clone and build
git clone <repo-url>
cd erator
cargo build --release

# Run CLI
./target/release/erator add oper

# Run TUI
./target/release/erator-tui

# Or install both to your PATH
cargo install --path .
```

## History Location

History is stored at:
- macOS: `~/Library/Application Support/erator_history.txt`
- Linux: `~/.local/share/erator_history.txt`
- Windows: `C:\Users\<User>\AppData\Local\erator_history.txt`
