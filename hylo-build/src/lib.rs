//! Build Hylo 0.0.9 modules declared in a Cargo package's metadata.

mod manifest;

use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use manifest::Project;

type BuildResult<T> = Result<T, Box<dyn Error>>;
const HYLO_VERSION: &str = "0.0.9";

/// Compile the modules and emit Cargo linker arguments for the configured binaries.
///
/// Call this from the package's `build.rs`. Source paths are relative to its manifest.
pub fn build() -> BuildResult<()> {
    let root = cargo_directory("CARGO_MANIFEST_DIR")?;
    let manifest = root.join("Cargo.toml");
    println!("cargo::rerun-if-changed={}", manifest.display());
    let project = Project::read(&manifest)?;
    let order = project.dependency_order(project.modules.keys().map(String::as_str))?;

    if env::var("HOST")? != env::var("TARGET")? {
        return Err("hylo-build currently builds for the host only".into());
    }
    let output = cargo_directory("OUT_DIR")?.join("hylo-build");
    fs::create_dir_all(&output)?;
    let hc = tool(&root, "HC", "hc");
    let cc = tool(&root, "CC", "clang");
    let ar = tool(&root, "AR", "ar");
    println!("cargo::rerun-if-env-changed=PATH");

    let version = stdout(Command::new(&hc).arg("--version"))
        .map_err(|error| format!("Set HC to Hylo {HYLO_VERSION}. {error}"))?;
    if version != HYLO_VERSION {
        return Err(
            format!("hylo-build needs Hylo {HYLO_VERSION}, found {version}. Set HC.").into(),
        );
    }
    let stdlib = PathBuf::from(stdout(Command::new(&hc).arg("--print-stdlib-root"))?);
    println!("cargo::rerun-if-changed={}", stdlib.display());
    let shims = output.join("stdlib_shims.o");
    compile_c(&cc, &stdlib.join("Sources/shims.c"), &shims)?;

    for name in order {
        let module = &project.modules[name];
        let mut compile = Command::new(&hc);
        compile
            .args(["--no-caching", "--module-name", name, "--emit", "object"])
            .arg("--module-search-path")
            .arg(&output)
            .arg("--emit-module-to")
            .arg(output.join(format!("{name}.hylomodule")))
            .arg("-o")
            .arg(output.join(format!("hylo_{name}.o")));
        for import in &module.imports {
            compile.arg("--import").arg(import);
        }
        for source in &module.sources {
            let source = root.join(source);
            println!("cargo::rerun-if-changed={}", source.display());
            compile.arg(source);
        }
        run(&mut compile)?;

        if !module.c_sources.is_empty() {
            let archive = native_archive(&output, name);
            // ar replaces named members, so recreate the archive when a C source is removed.
            match fs::remove_file(&archive) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
            let mut make_archive = Command::new(&ar);
            make_archive.arg("crs").arg(&archive);
            for (index, source) in module.c_sources.iter().enumerate() {
                let source = root.join(source);
                println!("cargo::rerun-if-changed={}", source.display());
                let object = output.join(format!("native_{name}_{index}.o"));
                compile_c(&cc, &source, &object)?;
                make_archive.arg(object);
            }
            run(&mut make_archive)?;
        }
    }

    for (binary, entry) in &project.binaries {
        let mut modules = project.dependency_order([entry.as_str()])?;
        modules.reverse();
        for name in &modules {
            link(binary, &output.join(format!("hylo_{name}.o")));
        }
        link(binary, &shims);
        for name in modules {
            if !project.modules[name].c_sources.is_empty() {
                link(binary, &native_archive(&output, name));
            }
        }
    }
    Ok(())
}

fn cargo_directory(variable: &str) -> BuildResult<PathBuf> {
    env::var_os(variable)
        .map(PathBuf::from)
        .ok_or_else(|| format!("Cargo did not set {variable}").into())
}

fn tool(root: &Path, variable: &str, default: &str) -> PathBuf {
    println!("cargo::rerun-if-env-changed={variable}");
    let tool = PathBuf::from(env::var_os(variable).unwrap_or_else(|| default.into()));
    if tool.components().count() > 1 {
        let tool = root.join(tool);
        println!("cargo::rerun-if-changed={}", tool.display());
        return tool;
    }
    tool
}

fn native_archive(output: &Path, module: &str) -> PathBuf {
    output.join(format!("lib{module}_native.a"))
}

fn link(binary: &str, path: &Path) {
    println!("cargo::rustc-link-arg-bin={binary}={}", path.display());
}

fn compile_c(cc: &Path, source: &Path, object: &Path) -> BuildResult<()> {
    run(Command::new(cc).arg("-c").arg(source).arg("-o").arg(object))
}

fn stdout(command: &mut Command) -> BuildResult<String> {
    let output = command
        .output()
        .map_err(|error| format!("could not start {command:?}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{command:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn run(command: &mut Command) -> BuildResult<()> {
    let status = command
        .status()
        .map_err(|error| format!("could not start {command:?}: {error}"))?;
    if !status.success() {
        return Err(format!("{command:?} failed with {status}").into());
    }
    Ok(())
}
