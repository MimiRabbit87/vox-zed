use zed_extension_api::{self as zed, Command, DownloadedFileType, LanguageServerId, Result, Worktree};

/// Release of the analyzer whose `vox-lsp.js` this extension runs. Bump it
/// together with the `vox-analyzer` release; each version is downloaded into
/// its own directory, so an update is a fresh download.
const SERVER_VERSION: &str = "0.22.0";

/// Asset attached to every tagged `vox-analyzer` release.
const SERVER_URL: &str =
    "https://github.com/MimiRabbit87/vox-analyzer/releases/latest/download/vox-lsp.js";

/// Local bundle of a development checkout, used before any download.
const DEV_SERVER_JS: &str = "D:\\vox_projects\\vox_analyzer\\release\\vox-analyzer\\vox-lsp.js";

struct VoxExtension {
    cached_command: Option<Command>,
}

impl VoxExtension {
    /// `VOX_LSP_JS` in the shell environment, for local experiments.
    fn server_override(worktree: &Worktree) -> Option<String> {
        worktree
            .shell_env()
            .into_iter()
            .find(|(key, _)| key == "VOX_LSP_JS")
            .map(|(_, value)| value)
            .filter(|value| !value.trim().is_empty())
    }

    /// Path of `vox-lsp.js`, downloading this version on first use.
    ///
    /// Paths returned from `language_server_command` are resolved against the
    /// extension's working directory, so the relative path below is enough.
    fn server_script(&mut self, language_server_id: &LanguageServerId, worktree: &Worktree) -> Result<String> {
        if let Some(path) = Self::server_override(worktree) {
            return Ok(path);
        }
        if std::path::Path::new(DEV_SERVER_JS).exists() {
            return Ok(DEV_SERVER_JS.to_string());
        }

        let relative = format!("vox-lsp/{SERVER_VERSION}/vox-lsp.js");
        if !std::path::Path::new(&relative).exists() {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::download_file(SERVER_URL, &relative, DownloadedFileType::Uncompressed).map_err(
                |error| format!("failed to download vox-lsp {SERVER_VERSION}: {error}"),
            )?;
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::None,
            );
        }
        Ok(relative)
    }

    /// `node` managed by Zed when available, then PATH, then plain `node`.
    fn node_binary(worktree: &Worktree) -> String {
        if let Ok(path) = zed::node_binary_path() {
            return path;
        }
        worktree.which("node").unwrap_or_else(|| "node".to_string())
    }
}

impl zed::Extension for VoxExtension {
    fn new() -> Self {
        Self {
            cached_command: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        if let Some(command) = &self.cached_command {
            return Ok(command.clone());
        }

        // `vox-lsp` is a Node script: run it with node instead of the `.cmd`
        // shim, which Zed cannot execute directly on Windows.
        let script = self.server_script(language_server_id, worktree)?;
        let command = Command {
            command: Self::node_binary(worktree),
            args: vec![script, "--stdio".to_string()],
            env: Default::default(),
        };
        self.cached_command = Some(command.clone());
        Ok(command)
    }
}

zed::register_extension!(VoxExtension);
