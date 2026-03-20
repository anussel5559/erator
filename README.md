# erator

A tiny CLI that adds "erator" to strings and keeps a history.

## Usage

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

## Build and Run Locally

Requires [Rust](https://rustup.rs/).

```bash
# Clone and build
git clone <repo-url>
cd erator
cargo build --release

# Run directly
./target/release/erator add oper

# Or install to your PATH
cargo install --path .
erator add oper
```

## History Location

History is stored at:
- macOS: `~/Library/Application Support/erator_history.txt`
- Linux: `~/.local/share/erator_history.txt`
- Windows: `C:\Users\<User>\AppData\Local\erator_history.txt`
