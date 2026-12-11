use std::{fs, path::Path, process::Command};

#[test]
fn builds_new_project_with_transitive_modules_and_native_code() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path().join("fresh project");
    let root = root.as_path();
    let helper = env!("CARGO_MANIFEST_DIR")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    write(
        root,
        "Cargo.toml",
        &format!(
            r#"
[package]
name = "hylo-cargo-trial"
version = "0.1.0"
edition = "2024"

[build-dependencies]
hylo-build = {{ path = "{helper}" }}

[package.metadata.hylo.binaries]
hylo-cargo-trial = "Demo"

[package.metadata.hylo.modules.Demo]
sources = ["program.hylo"]
imports = ["Middle"]

[package.metadata.hylo.modules.Middle]
sources = ["library"]
imports = ["Base"]

[package.metadata.hylo.modules.Base]
sources = ["base.hylo"]
c-sources = ["c/left/value.c", "c/right/value.c"]
"#
        ),
    );
    write(
        root,
        "build.rs",
        "fn main() -> Result<(), Box<dyn std::error::Error>> { hylo_build::build() }\n",
    );
    write(root, "src/main.rs", "#![no_main]\n");
    write(
        root,
        "program.hylo",
        "import Middle\npublic fun main() { precondition(answer() == 42) }\n",
    );
    write(
        root,
        "library/answer.hylo",
        "import Base\npublic fun answer() -> Int { base() + adjustment() }\n",
    );
    write(
        root,
        "library/adjustment.hylo",
        "fun adjustment() -> Int { 1 }\n",
    );
    write(
        root,
        "base.hylo",
        r#"
@extern_c_indirect("left_value")
fun left() -> Int

@extern_c_indirect("right_value")
fun right() -> Int

public fun base() -> Int { left() + right() }
"#,
    );
    for (directory, value) in [("left", 20), ("right", 21)] {
        write(
            root,
            &format!("c/{directory}/value.c"),
            &format!(
                "#include <stdint.h>\nvoid {directory}_value(intptr_t *result) {{ *result = {value}; }}\n"
            ),
        );
    }

    let output = Command::new(env!("CARGO"))
        .args(["run", "--offline", "--quiet"])
        .current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("build-output"))
        .output()
        .expect("start Cargo in the new project");
    assert!(
        output.status.success(),
        "new project failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}
