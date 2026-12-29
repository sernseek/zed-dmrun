use std::fs;
use zed_extension_api::{self as zed, serde_json, settings::LspSettings, LanguageServerId, Result};

const RELEASE_REPO: &str = "sernseek/dmrun";
const PINNED_LSP_TAG: &str = concat!("vscode-v", env!("CARGO_PKG_VERSION"));

struct DmrunExtension {
    cached_binary_path: Option<String>,
}

impl DmrunExtension {
    fn language_server_binary(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<(String, Vec<String>, Vec<(String, String)>)> {
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
        let binary_settings = lsp_settings.as_ref().and_then(|s| s.binary.as_ref());

        let args = binary_settings
            .and_then(|b| b.arguments.clone())
            .unwrap_or_default();
        let mut env = worktree.shell_env();
        if let Some(custom_env) = binary_settings.and_then(|b| b.env.as_ref()) {
            for (k, v) in custom_env {
                env.push((k.clone(), v.clone()));
            }
        }

        // 1. User-configured explicit binary path in Zed settings.json.
        if let Some(path) = binary_settings.and_then(|b| b.path.clone()) {
            if !path.trim().is_empty() && !path.eq_ignore_ascii_case("builtin") {
                return Ok((path, args, env));
            }
        }

        // 2. Installed `dmrun-lsp` in PATH.
        if let Some(path) = worktree.which("dmrun-lsp") {
            return Ok((path, args, env));
        }

        // 3. Previously cached download in this Zed session.
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).map_or(false, |m| m.is_file()) {
                return Ok((path.clone(), args, env));
            }
        }

        // 4. Download matching prebuilt `dmrun-lsp` archive from GitHub Releases.
        // Prefer the latest release if it includes `dmrun-lsp` assets; otherwise fall back
        // to the pinned `vscode-v<version>` release tag so desktop client releases on the
        // same repository never shadow LSP binaries.
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let (platform, arch) = zed::current_platform();
        let (target_slug, is_zip) = match (platform, arch) {
            (zed::Os::Linux, zed::Architecture::X8664) => ("linux-x64", false),
            (zed::Os::Linux, zed::Architecture::Aarch64) => ("linux-arm64", false),
            (zed::Os::Mac, zed::Architecture::X8664) => ("darwin-x64", false),
            (zed::Os::Mac, zed::Architecture::Aarch64) => ("darwin-arm64", false),
            (zed::Os::Windows, zed::Architecture::X8664) => ("win32-x64", true),
            (zed::Os::Windows, zed::Architecture::Aarch64) => ("win32-arm64", true),
            _ => {
                return Err(format!(
                    "Unsupported platform for prebuilt dmrun-lsp: {platform:?}/{arch:?}. Install dmrun-lsp on PATH or set lsp.dmrun-lsp.binary.path."
                ));
            }
        };

        let ext = if is_zip { "zip" } else { "tar.gz" };
        let asset_name = format!("dmrun-lsp-{target_slug}.{ext}");

        let latest_release = zed::latest_github_release(
            RELEASE_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )
        .ok()
        .filter(|rel| rel.assets.iter().any(|a| a.name == asset_name));

        let release = match latest_release {
            Some(rel) => rel,
            None => zed::github_release_by_tag_name(RELEASE_REPO, PINNED_LSP_TAG)?,
        };

        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| {
                format!(
                    "No prebuilt asset '{asset_name}' found in {RELEASE_REPO} release '{}'.",
                    release.version
                )
            })?;

        let version_dir = format!("dmrun-lsp-{}", release.version);
        let exe_name = match platform {
            zed::Os::Windows => "dmrun-lsp.exe",
            _ => "dmrun-lsp",
        };
        let binary_path = format!("{version_dir}/{exe_name}");

        if !fs::metadata(&binary_path).map_or(false, |m| m.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::download_file(
                &asset.download_url,
                &version_dir,
                if is_zip {
                    zed::DownloadedFileType::Zip
                } else {
                    zed::DownloadedFileType::GzipTar
                },
            )
            .map_err(|e| format!("Failed to download {asset_name}: {e}"))?;

            zed::make_file_executable(&binary_path)?;

            // Prune older cached dmrun-lsp versions in the extension workdir.
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    if let Some(s) = name.to_str() {
                        if s.starts_with("dmrun-lsp-") && s != version_dir {
                            let _ = fs::remove_dir_all(entry.path());
                        }
                    }
                }
            }
        }

        self.cached_binary_path = Some(binary_path.clone());
        Ok((binary_path, args, env))
    }
}

impl zed::Extension for DmrunExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let (command, args, env) = self.language_server_binary(language_server_id, worktree)?;
        Ok(zed::Command { command, args, env })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let opts = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.initialization_options);
        Ok(opts)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.settings);
        Ok(settings)
    }
}

zed::register_extension!(DmrunExtension);
