# Hylo for Zed

Open `.hylo` files for Tree-sitter highlighting. Install the Hylo language server for diagnostics, Go to Definition, hover, document symbols, and optional semantic highlighting.

The first release targets macOS ARM64 and Zed 1.29.2 with `hc 0.0.9` and `hylo-language-server v0.0.18`. The compiler is only needed to build or run Hylo programs. The language server uses the standard library from its own archive.

## Install

Install **Hylo** from the Zed Extensions panel once it is available there. To try the source locally, run `zed: install dev extension` and select the `zed-hylo` directory. See [Zed's dev extension setup](https://zed.dev/docs/extensions/developing-extensions) for build prerequisites.

On macOS ARM64, install [the v0.0.18 server archive](https://github.com/hylo-lang/hylo-language-server/releases/tag/v0.0.18). The wrapper keeps the executable and `Hylo_StandardLibrary.bundle` together while making the server available on `PATH`.

```sh
archive=$(mktemp)
server_dir="$HOME/.local/share/hylo-lsp/v0.0.18"
mkdir -p "$server_dir" "$HOME/.local/bin"
curl --fail --location --output "$archive" \
  https://github.com/hylo-lang/hylo-language-server/releases/download/v0.0.18/hylo-language-server-macos-arm64.tar.zst &&
tar -xf "$archive" -C "$server_dir" &&
rm "$archive"
```

After extraction succeeds, save the following as `~/.local/bin/hylo-language-server`. If you already have a working server on `PATH`, keep using it.

```sh
#!/bin/sh
exec "$HOME/.local/share/hylo-lsp/v0.0.18/hylo-language-server" "$@"
```

Run `chmod +x ~/.local/bin/hylo-language-server`. Ensure `~/.local/bin` is on your login shell's `PATH` (for zsh, add `export PATH="$HOME/.local/bin:$PATH"` to `~/.zprofile` if needed). Restart Zed and check `command -v hylo-language-server` in its terminal. If the executable starts but reports a standard-library error, check that `Hylo_StandardLibrary.bundle/Sources` is beside it in the extracted directory.

To layer semantic highlighting over the syntax highlights, add this to your Zed settings:

```json
{
  "languages": {
    "Hylo": { "semantic_tokens": "combined" }
  }
}
```

## Verify a release

From this directory, use Rust with `rustfmt` and `wasm32-wasip2`, Python 3.11+, and `tree-sitter-cli` 0.22.6:

```sh
cargo fmt --check
cargo build --locked --release --target wasm32-wasip2
python3 tests/check_highlights.py
```

Smoke-test the release commit with a fresh Zed profile, which you can open with `zed --user-data-dir <empty-directory>`. In a workspace where the server is absent from Zed's `PATH`, install the dev extension and open `main.hylo`. Check that Zed detects Hylo and highlights comments, names, types, and punctuation. Follow the server setup above, switch on `combined`, and reopen the file. Check that highlighting still looks right, Go to Definition on `add(10, 32)` opens its declaration, hover and the outline work, and changing `let broken: Int = 1` to `let broken: Int = true` raises a diagnostic that clears when you undo it.

The parser is pinned to the community [tree-sitter-hylo](https://github.com/natsukagami/tree-sitter-hylo) grammar. Its [license](languages/hylo/GRAMMAR-LICENSE) also accompanies the adapted highlight query.
