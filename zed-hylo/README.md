# Hylo for Zed

Open `.hylo` files for Tree-sitter highlighting, diagnostics, hover, Go to Definition, and document symbols.

## Install

Install **Hylo** from Zed's Extensions panel. To try the source before its registry release, run `zed: install dev extension` and select the `zed-hylo` directory. See [Zed's dev extension setup](https://zed.dev/docs/extensions/developing-extensions).

On Apple Silicon, Zed downloads and caches the [Cargo-aware Hylo server preview](https://github.com/chhhopkins/hylo-language-server/releases/tag/v0.1.0-cargo.2) with its standard-library bundle. The binary requires macOS 26 or later. On other platforms, the extension looks for an installed `hylo-language-server` on `PATH`. You can choose your own build by setting `lsp.hylo-lsp.binary.path` and `lsp.hylo-lsp.binary.arguments` (use `["--stdio"]`) in Zed settings.

Open the directory containing your `Cargo.toml` and make Cargo available on Zed's `PATH` for import resolution in Cargo projects. Use `hc 0.0.9` to build and run those projects.

For semantic highlighting, set `languages.Hylo.semantic_tokens` to `"combined"` in Zed settings.

## Verify a release

Run these commands from the extension directory with `wasm32-wasip2`, Python 3.11 or later, and Tree-sitter CLI 0.22.6.

```sh
cargo fmt --check
cargo test --locked
cargo build --locked --release --target wasm32-wasip2
python3 tests/check_highlights.py
```

Start a fresh Zed profile with `zed --user-data-dir <empty-directory>`. Install the dev extension from the release commit and open a Cargo-based Hylo project with a module import, such as `hylo-smoke`. Check that Zed starts the downloaded server, highlights `.hylo` files, and shows hover and Go to Definition on an imported function. Introduce a type error and check that Zed reports it and clears it when you undo the edit. Reopen the project to verify the cached server starts again.

The parser is pinned to the community [tree-sitter-hylo](https://github.com/natsukagami/tree-sitter-hylo) grammar. Its [license](languages/hylo/GRAMMAR-LICENSE) accompanies the adapted highlight query.
