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

## CLI contract

Intended command: `atto lsp`; the v1 inventory records a built-in launcher route. This separate `atto-lsp` executable forwards to the existing server. The documented `--atto PATH` and `--print-command` are wrapper options, not new LSP protocol features. Keep protocol stdout clean, preserve stdio and distinguish direct wrapper testing from actual server qualification.

### Specification and qualification

Candidate v1 sources: [commands](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [manifest/distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md), [Rust repository layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). These are contract requirements, not release evidence. The component owns its parser; generic dispatch preserves native arguments and structured stdout. Managed installation requires a reviewed exact-version catalog, verified artifacts and qualified direct/launcher operation tests; layout/help alone is not qualification. Record unsupported and not-executed cases explicitly.
