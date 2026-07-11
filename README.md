# minimal-lsp

A minimal Language Server Protocol (LSP) server for infrastructure-as-code file analysis, written in Rust. Ships with a Python mock client for development and testing.

## Features

- LSP server over **stdio** or **TCP**
- Handles `textDocument/didOpen`, `didChange`, and `didClose` notifications
- Pushes a dummy diagnostic on every document change (extensible for real analysis)
- Full document sync (syncs entire file content on each change)

## Quick Start

```bash
# Build the server
task build

# Run in network mode (default: 127.0.0.1:9090)
task run
```

## CLI Options

| Flag | Description |
|---|---|
| `--stdio` | Run over stdio (for editor integration) |
| `--host <LSP_HOST>` | TCP host (default: `127.0.0.1`) |
| `--port <LSP_PORT>` | TCP port (default: `9090`) |

## Usage

### stdio mode (editor integration)

```bash
RUST_LOG=info cargo run -- --stdio
```

### TCP mode (development)

```bash
# Terminal 1 — start the server
RUST_LOG=info cargo run

# Terminal 2 — send test packets
cd mock_lsp_client && uv run python main.py
```

Or using Task:

```bash
task run

# In another terminal
task mock-client:default
```

## Project Structure

```
├── src/
│   ├── main.rs          # LSP server entry point and main loop
│   └── cmd/
│       └── cli.rs       # CLI argument definitions (clap)
├── mock_lsp_client/     # Python mock LSP client for testing
│   └── main.py          # Sends JSON-RPC packets over TCP
├── Taskfile.yaml        # Build/run tasks
└── Cargo.toml
```

## Dependencies

- **Rust** (edition 2024) — `clap`, `crossbeam-channel`, `env_logger`, `log`, `lsp-server`, `lsp-types`, `serde_json`
- **Python 3.15+** (mock client only) — stdlib only, no extra dependencies

## License

MIT
