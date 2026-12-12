//! Teyru support for Zed.
//!
//! Resolve the compiler in the worktree's environment, including remote projects.

use zed_extension_api as zed;

struct TeyruExtension;

impl zed::Extension for TeyruExtension {
    fn new() -> Self {
        TeyruExtension
    }

    fn language_server_command(
        &mut self,
        _id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = worktree
            .which("teyru")
            .ok_or_else(|| "Install the Teyru compiler and put teyru on PATH".to_owned())?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env: vec![],
        })
    }
}

zed::register_extension!(TeyruExtension);
