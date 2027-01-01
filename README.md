# Zed extension for Vox

> [!IMPORTANT]
> **AI-assisted project.** This extension and the language server it drives were written with AI
> coding agents (DeepSeek Harness + a deepseek model). Expect AI-typical rough edges — issues and
> pull requests are welcome.

Teaches Zed about the Vox language and connects the **vox-analyzer** language server.

- Language: the native **tree-sitter-vox** grammar from
  [`vox-grammar`](https://github.com/MimiRabbit87/vox-grammar), pinned by `rev` in `extension.toml`.
  It parses every file in `Lib/Code` without error nodes, so highlighting, rainbow brackets,
  auto-indent and the outline follow real Vox syntax. Brackets, quotes and Vox's `/- ... -/`
  doc comments close automatically, closing delimiters stay aligned with their opener, and
  pairs are suppressed inside comments and strings.
- Language server: [`vox-analyzer`](https://github.com/MimiRabbit87/vox-analyzer). Diagnostics,
  hover, go to definition, references, completion, rename, folding, formatting and inlay hints
  come from the server.

With `"semantic_tokens": "combined"` in Zed's settings the two layers are added on top of each
other; `"full"` hides the tree-sitter colours.

## How the server is found

`src/lib.rs`, in order:

1. `VOX_LSP_JS` from the shell environment (absolute path to a `vox-lsp.js`), for local
   experiments — the extension sandbox cannot read it, but `node` can;
2. otherwise it downloads `vox-lsp.js` for `SERVER_VERSION` from the analyzer's latest GitHub
   release into the extension's working directory (`vox-lsp-<version>.js`) and runs it with Node.

Zed only resolves relative paths for the *command* it spawns, not for arguments, so the script is
passed to `node` as an **absolute** path built from the extension's working directory
(`std::env::current_dir()`, which is the extension's cwd). Node comes from
`zed::node_binary_path()` (Zed's managed Node) and falls back to `node` on `PATH`.

## Build and install (development)

Requires Rust with the `wasm32-wasip2` target.

```powershell
cd zed-vox
.\build.ps1
```

Then in Zed: **Extensions → Install Dev Extension → select this folder**.

The grammar clone is handled by Zed; to rebuild the wasm used by `vox-analyzer`'s grammar check
run `..\scripts\build-grammar-wasm.ps1 -Install` from the analyzer checkout.

## Grammar build on Zed 1.31

Zed compiles `src/parser.c` itself before loading a language, but the C-to-Wasm compiler bundled
with Zed 1.31 (`%LOCALAPPDATA%\Zed\extensions\build\wasi-sdk`, a zig-based `clang` shim) emits a
module **without the `dylink.0` custom section**. Tree-sitter's Wasm loader requires it, so the
language fails with:

```
Failed to parse Wasm: failed to parse dylink section of Wasm module
```

Until this is fixed upstream, build the grammar with the project's own toolchain and let Zed reuse
it (the builder skips compiling when `grammars/vox.wasm` is newer than the checked-out
`src/parser.c`):

```powershell
..\scripts\build-grammar-wasm.ps1                    # writes ..\vox-grammar\vox.wasm
New-Item -ItemType Directory -Force grammars | Out-Null
Copy-Item ..\vox-grammar\vox.wasm grammars\vox.wasm
(Get-Item grammars\vox.wasm).LastWriteTime = Get-Date
```

`grammars/` is git-ignored (it contains the checked-out grammar and the compiled wasm).

## Releasing

1. Bump `version` in `extension.toml`.
2. Point `[grammars.vox].rev` at the new `vox-grammar` commit.
3. Bump `SERVER_VERSION` in `src/lib.rs` to the analyzer release to run.
4. Tag the extension repository (`git tag v0.3.0 && git push --tags`).

The Zed registry tracks the repository's tags; a published version is immutable, so every change
needs a new version number.

## Notes

- `.v` is also used by Verilog/V; use `.vox`, or disable the other language extension if the wrong
  language wins.
- You can test the server without Zed: `node vox-lsp.js --check demo.vox`.
- Check `zed: open log` if the server does not start; a grammar problem shows up as
  `failed to load language Vox`.
