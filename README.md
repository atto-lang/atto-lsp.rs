# Launch the existing Atto language server

Provide a standalone executable for editors expecting an atto-lsp command. Forward standard input and output to the canonical server in atto-cli, preserving the child exit code.

## Input

Run `atto-lsp` with `atto` on PATH or pass `--atto PATH`. Add `--print-command` to preview the exact argument list.

## Run

```sh
cargo run --locked -- --print-command
```

Expected stdout:

```text
atto lsp --stdio
```

Run the tests with `cargo test --locked`.

## Current scope

This repo provides a launcher for the existing language server. The protocol and language features are owned by atto-cli.
