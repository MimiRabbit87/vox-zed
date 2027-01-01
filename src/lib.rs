use zed_extension_api::{self as zed, Command, DownloadedFileType, LanguageServerId, Result, Worktree};

/// Release of the analyzer whose `vox-lsp.js` this extension runs. Bump it
/// together with the `vox-analyzer` release; a new version is a fresh download.
const SERVER_VERSION: &str = "0.24.4";

/// Asset attached to every tagged `vox-analyzer` release.
const SERVER_URL: &str =
    "https://github.com/MimiRabbit87/vox-analyzer/releases/latest/download/vox-lsp.js";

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

    /// Absolute path of `vox-lsp.js`, downloading this version on first use.
    ///
    /// Zed only resolves relative paths for the *command* it spawns; a path
    /// handed to `node` as an argument is resolved against the project root, so
    /// it has to be absolute. The extension's own working directory is the
    /// process cwd, which is how the prefix is derived (same trick as the
    /// svelte/vue extensions use for their `node_modules` paths).
    fn server_script(&mut self, language_server_id: &LanguageServerId, worktree: &Worktree) -> Result<String> {
        if let Some(path) = Self::server_override(worktree) {
            return Ok(path);
        }

        let file_name = format!("vox-lsp-{SERVER_VERSION}.js");
        let script = std::env::current_dir()
            .map_err(|error| format!("cannot resolve the extension working directory: {error}"))?
            .join(&file_name);

        // An interrupted download leaves a truncated file behind, and the
        // extension would keep running it (`SyntaxError: Unexpected end of
        // input`). The real bundle is about 780 KB, so anything far smaller is
        // incomplete and gets fetched again.
        const MIN_SERVER_BYTES: u64 = 200_000;
        let complete = |path: &std::path::Path| -> bool {
            std::fs::metadata(path)
                .map(|meta| meta.len() >= MIN_SERVER_BYTES)
                .unwrap_or(false)
        };

        if !complete(&script) {
            let _ = std::fs::remove_file(&script);
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::download_file(SERVER_URL, &file_name, DownloadedFileType::Uncompressed)
                .map_err(|error| format!("failed to download vox-lsp {SERVER_VERSION}: {error}"))?;
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::None,
            );
            if !complete(&script) {
                return Err(format!(
                    "downloaded vox-lsp {SERVER_VERSION} is incomplete ({} bytes); delete {} and reload the extension",
                    std::fs::metadata(&script).map(|meta| meta.len()).unwrap_or(0),
                    script.display()
                ));
            }
        }

        Ok(script.to_string_lossy().into_owned())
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
