# Hylo Cargo smoke app

A small project for exercising Hylo 0.0.9, Cargo, native interop, and editor support. It has been tested on macOS ARM64.

## Build and test

Run these commands from `hylo-smoke/` with Hylo 0.0.9, Cargo, Clang, and `ar` on your `PATH`.

```sh
cargo build --locked
cargo run --locked
cargo test --locked
```

The app prints three lines.

```text
Hello, Hylo!
café
5
```

The last line is the UTF-8 byte count of `café`. Rust stores the text and Hylo owns each handle through `Utf8Text`. Hylo uses C interop for number output. Set `HC`, `CC`, or `AR` to select a different executable.

The Hylo targets are declared in [Cargo.toml](Cargo.toml). [hylo-build](../hylo-build/README.md) builds `TextIO.hylomodule` from `Sources/TextIO/Native.hylo` and `Sources/TextIO/Text.hylo`. The targets import that module and link the same `libTextIO_native.a`. Cargo keeps the module and archive under its build script’s output directory. `cargo test` checks the demo’s exact output, stdin echo behavior, and the Hylo byte-count assertions.

## Read text from stdin

```sh
printf 'café\n' | cargo run --locked --quiet --bin hylo-text-echo
```

`readLine()` returns a `ReadLineResult`. Check `hasLine()` before moving its text into a local `Utf8Text` with `takeText()`. `isEndOfInput()` distinguishes EOF from a read failure. The echo program preserves whitespace, writes a newline after each line, and exits with status 1 if a read fails.

## Editor smoke test

Run the probe with Python 3 and `hylo-language-server` on `PATH`.

```sh
python3 tools/lsp_smoke.py
```

To test a local Swift build, pass its binary path explicitly. The probe prints the executable it selects. Upstream's debug build can reject its `--stdio` flag at startup. Use `swift build -c release --product hylo-language-server` for the upstream baseline.

```sh
python3 tools/lsp_smoke.py --server /path/to/.build/release/hylo-language-server
```

The script builds with Cargo first, then checks the language server over stdio. It sends the semantic-token capabilities Zed needs, including a full-token request with the optional range field omitted. This handshake requires LanguageServerProtocol 0.14.1 or later in the fork. `GAP` marks a false diagnostic or missing cross-file navigation or hover. The command fails if the build or handshake fails, or if same-file hover or the intentional type error is missing.

To check in Zed, install the dev extension from `../zed-hylo` and open `hylo-smoke/` as the project folder.

1. Open the app and test `main.hylo` files and inspect `import TextIO` and the calls below it.
2. Hover over the first `writeLine` call. Go to Definition should open `Sources/TextIO/Text.hylo`.
3. In `Text.hylo`, use Go to Definition on `nativeWriteLine`. Its Hylo declaration is in `Sources/TextIO/Native.hylo`. The C implementation is in `Native/smokeio.c`.
4. Temporarily add `let broken: Int = true` to the app's `main` and check for a type diagnostic. Undo the edit afterward.

On the installed server used for verification, both valid files reported `undefined module 'TextIO'`, and the hover and both definition checks reported gaps. The intentional `Bool`-to-`Int` error was detected.
