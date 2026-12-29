# DreamMaker (DMRun) for Zed

Official [Zed](https://zed.dev) language extension for **DreamMaker (`.dm`, `.dme`, `.dmf`, `.dms`)** powered by DMRun's native Rust language server (`dmrun-lsp`) and `tree-sitter-dm`.

## Features

- Syntax highlighting & outline symbols via `tree-sitter-dm`
- Full DreamMaker language intelligence via `dmrun-lsp`:
  - Live diagnostics & DMI `icon_state` validation
  - Automatic SS13 / TGStation `-D CBT` detection
  - Go to Definition, Type Definition, Implementations & Find All References
  - Signature Help, Workspace Rename, CodeLens, Document Links & Semantic Tokens
  - Inline DMI hover previews & DMRun Rust engine source peek
- Zero-config binary resolution: uses `dmrun-lsp` on `PATH` or auto-downloads the prebuilt binary from `sernseek/dmrun` GitHub Releases (Linux / macOS / Windows, x64 & arm64).

## Custom Configuration (`settings.json`)

```json
{
  "lsp": {
    "dmrun-lsp": {
      "binary": {
        "path": "/path/to/dmrun-lsp"
      },
      "initialization_options": {
        "defines": ["CBT"],
        "reparseMode": "onSave",
        "validateIconStates": true
      }
    }
  }
}
```

## Installing Locally in Zed

1. Open Zed and run **Extensions: Install Dev Extension**.
2. Select the `tools/zed-dmrun` directory.

## Publishing to Zed Extension Registry (`zed-industries/extensions`)

1. Publish this directory to a dedicated public repository (e.g. `https://github.com/sernseek/zed-dmrun`) with `extension.toml` at the repository root.
2. Fork `zed-industries/extensions`, add it as `extensions/dmrun`, register `[dmrun]` in `extensions.toml`, run `pnpm sort-extensions`, and open a Pull Request.
