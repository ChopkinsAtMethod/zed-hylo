use zed_extension_api as zed;

struct HyloExtension;

impl zed::Extension for HyloExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let path = worktree.which("hylo-language-server").ok_or_else(|| {
            "hylo-language-server not found on Zed's PATH. Follow the Hylo extension README to install the server and its standard-library bundle."
                .to_string()
        })?;

        Ok(zed::Command {
            command: path,
            args: vec!["--stdio".to_string()],
            env: vec![],
        })
    }
}

zed::register_extension!(HyloExtension);
