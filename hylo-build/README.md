# Hylo modules in Cargo

`hylo-build` is a build dependency for Cargo packages that use Hylo 0.0.9. It reads the module graph from the package manifest, builds dependencies before their consumers, and links each Cargo binary with its own Hylo modules and C archives.

## Use it in a new project

Add the following to the package's `Cargo.toml`. Adjust the path to the `hylo-build` checkout and substitute the package's actual Cargo binary name for `my-app`.

```toml
[build-dependencies]
hylo-build = { path = "../hylo-build" }

[package.metadata.hylo.binaries]
my-app = "App"

[package.metadata.hylo.modules.Answer]
sources = ["hylo/answer.hylo"]

[package.metadata.hylo.modules.App]
sources = ["hylo/main.hylo"]
imports = ["Answer"]
```

Call the helper from the package's `build.rs`.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    hylo_build::build()
}
```

Put `#![no_main]` in the Rust source for the Cargo binary, such as `src/main.rs`. Put `public fun answer() -> Int { 42 }` in `hylo/answer.hylo`. Give `hylo/main.hylo` the executable entry point.

```hylo
import Answer

public fun main() {
  precondition(answer() == 42)
}
```

Run `cargo run` with Hylo 0.0.9 and Clang on `PATH`. For a module with C code, add `c-sources = ["native/bridge.c"]` to that module and make `ar` available. `HC`, `CC`, and `AR` can select other executables. For local C headers, add `cargo::rerun-if-changed` for the header paths in your build script.

`sources` accepts Hylo files or source directories. Paths resolve from the package manifest. `imports` names modules declared in the same package. Each `binaries` key names an existing Cargo binary and its value selects that binary's Hylo entry module. The helper builds for the host and writes generated files to `OUT_DIR/hylo-build`.

[hylo-smoke](../hylo-smoke/README.md) shows two binary targets sharing a module and a C library, with Hylo assertions run by `cargo test`.
