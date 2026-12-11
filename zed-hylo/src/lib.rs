use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zed_extension_api as zed;

const SERVER: &str = "hylo-language-server";
const SERVER_VERSION: &str = "v0.1.0-cargo.2";
const RELEASE_DOWNLOADS: &str =
    "https://github.com/chhhopkins/hylo-language-server/releases/download";
const STDLIB_SOURCES: &str = "Hylo_StandardLibrary.bundle/Contents/Resources/Sources";
const READY_MARKER: &str = ".ready";

struct HyloExtension;

impl zed::Extension for HyloExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = if matches!(
            zed::current_platform(),
            (zed::Os::Mac, zed::Architecture::Aarch64)
        ) {
            let directory = format!("{SERVER}-{SERVER_VERSION}");
            if let Some(binary) = cached_server(Path::new(&directory)) {
                binary.to_string_lossy().into_owned()
            } else {
                zed::set_language_server_installation_status(
                    language_server_id,
                    &zed::LanguageServerInstallationStatus::Downloading,
                );
                let result = install_server(&directory);
                let status = match &result {
                    Ok(_) => zed::LanguageServerInstallationStatus::None,
                    Err(error) => zed::LanguageServerInstallationStatus::Failed(error.clone()),
                };
                zed::set_language_server_installation_status(language_server_id, &status);
                result?
            }
        } else {
            worktree.which(SERVER).ok_or_else(|| {
                "Automatic Hylo server installation supports Apple Silicon on macOS 26 or later. Set a custom server binary in Zed settings or install hylo-language-server on PATH."
                    .to_string()
            })?
        };

        Ok(zed::Command {
            command,
            args: vec!["--stdio".to_string()],
            env: worktree.shell_env(),
        })
    }
}

fn cached_server(directory: &Path) -> Option<PathBuf> {
    if !directory.join(READY_MARKER).is_file() {
        return None;
    }
    unpacked_server(directory)
}

fn unpacked_server(directory: &Path) -> Option<PathBuf> {
    let binary = directory.join(SERVER);
    (binary.is_file() && directory.join(STDLIB_SOURCES).is_dir()).then_some(binary)
}

fn install_server(directory: &str) -> zed::Result<String> {
    // A download interrupted before the ready marker was written can be started again.
    if let Err(error) = fs::remove_dir_all(directory) {
        if error.kind() != ErrorKind::NotFound {
            return Err(format!(
                "Could not clean the incomplete Hylo server install: {error}"
            ));
        }
    }

    let url = format!("{RELEASE_DOWNLOADS}/{SERVER_VERSION}/{SERVER}-macos-arm64.tar.gz");
    zed::download_file(&url, directory, zed::DownloadedFileType::GzipTar)
        .map_err(|error| format!("Could not download Hylo server {SERVER_VERSION}: {error}"))?;

    let directory = Path::new(directory);
    let binary = unpacked_server(directory).ok_or_else(|| {
        "The Hylo server archive is missing its executable or standard library.".to_string()
    })?;
    let command = binary.to_string_lossy().into_owned();
    zed::make_file_executable(&command)?;
    fs::write(directory.join(READY_MARKER), [])
        .map_err(|error| format!("Could not save the Hylo server install: {error}"))?;
    Ok(command)
}

zed::register_extension!(HyloExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_server_requires_a_completed_install_with_stdlib_sources() {
        let directory =
            std::env::temp_dir().join(format!("zed-hylo-bundle-test-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let binary = directory.join("hylo-language-server");
        let stdlib = directory.join("Hylo_StandardLibrary.bundle/Contents/Resources/Sources");
        std::fs::write(&binary, []).unwrap();
        assert_eq!(cached_server(&directory), None);

        std::fs::write(directory.join(".ready"), []).unwrap();
        assert_eq!(cached_server(&directory), None);

        std::fs::create_dir_all(&stdlib).unwrap();
        assert_eq!(cached_server(&directory), Some(binary.clone()));

        std::fs::remove_file(binary).unwrap();
        assert_eq!(cached_server(&directory), None);

        std::fs::remove_dir_all(directory).unwrap();
    }
}
