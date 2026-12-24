use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

use chrono::Utc;

use crate::installer::{
    build_installer_command, compute_error_progress, describe_installer_exit_code,
    execute_streaming_command, get_install_spec, is_brew_not_installed, is_known_install_spec,
    is_manual_download_tool, is_reboot_required_exit_code, is_safe_winget_id,
    is_winget_not_tracked, match_winget_id_to_tool, strip_terminal_sequences,
    terminate_process_tree, InstallFailure, InstallerState, NativeInstallBatchResult,
    NativeInstallProgressEvent, PlatformInstallSpec, RunningJobGuard,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseRoot {
    LocalAppData,
    RoamingAppData,
    Home,
    MacAppSupport,
    MacCaches,
    MacPreferences,
    MacSavedState,
}

#[derive(Debug, Clone, Copy)]
pub enum CleanupTarget {
    Exact {
        root: BaseRoot,
        rel: &'static str,
    },
    PrefixInDir {
        root: BaseRoot,
        parent: &'static str,
        prefix: &'static str,
    },
}

struct ToolCleanupSpec {
    id: &'static str,
    windows: &'static [CleanupTarget],
    macos: &'static [CleanupTarget],
}

/// Hardcoded relative paths for safe app-owned cache, updater, and config residue cleanup.
/// NEVER includes user projects, SSH/GPG/Git configs, databases, VMs, vaults, or AI models.
static CLEANUP_SPECS: &[ToolCleanupSpec] = &[
    ToolCleanupSpec {
        id: "vscode",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Code" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Programs/Microsoft VS Code" },
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".vscode" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Code" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.microsoft.VSCode" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.microsoft.VSCode.ShipIt" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.microsoft.VSCode.plist" },
            CleanupTarget::Exact { root: BaseRoot::MacSavedState, rel: "com.microsoft.VSCode.savedState" },
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".vscode" },
        ],
    },
    ToolCleanupSpec {
        id: "cursor",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Cursor" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Programs/cursor" },
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".cursor" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Cursor" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.todesktop.230313mzl4w4u92" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.todesktop.230313mzl4w4u92.ShipIt" },
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".cursor" },
        ],
    },
    ToolCleanupSpec {
        id: "github-desktop",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "GitHubDesktop" },
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "GitHub Desktop" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "GitHub Desktop" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.github.GitHubClient" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.github.GitHubClient.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "intellij",
        windows: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::RoamingAppData, parent: "JetBrains", prefix: "IntelliJIdea" },
            CleanupTarget::PrefixInDir { root: BaseRoot::LocalAppData, parent: "JetBrains", prefix: "IntelliJIdea" },
            CleanupTarget::PrefixInDir { root: BaseRoot::RoamingAppData, parent: "JetBrains", prefix: "IdeaIC" },
            CleanupTarget::PrefixInDir { root: BaseRoot::LocalAppData, parent: "JetBrains", prefix: "IdeaIC" },
        ],
        macos: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::MacAppSupport, parent: "JetBrains", prefix: "IntelliJIdea" },
            CleanupTarget::PrefixInDir { root: BaseRoot::MacCaches, parent: "JetBrains", prefix: "IntelliJIdea" },
            CleanupTarget::PrefixInDir { root: BaseRoot::MacAppSupport, parent: "JetBrains", prefix: "IdeaIC" },
            CleanupTarget::PrefixInDir { root: BaseRoot::MacCaches, parent: "JetBrains", prefix: "IdeaIC" },
        ],
    },
    ToolCleanupSpec {
        id: "pycharm",
        windows: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::RoamingAppData, parent: "JetBrains", prefix: "PyCharm" },
            CleanupTarget::PrefixInDir { root: BaseRoot::LocalAppData, parent: "JetBrains", prefix: "PyCharm" },
        ],
        macos: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::MacAppSupport, parent: "JetBrains", prefix: "PyCharm" },
            CleanupTarget::PrefixInDir { root: BaseRoot::MacCaches, parent: "JetBrains", prefix: "PyCharm" },
        ],
    },
    ToolCleanupSpec {
        id: "rider",
        windows: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::RoamingAppData, parent: "JetBrains", prefix: "Rider" },
            CleanupTarget::PrefixInDir { root: BaseRoot::LocalAppData, parent: "JetBrains", prefix: "Rider" },
        ],
        macos: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::MacAppSupport, parent: "JetBrains", prefix: "Rider" },
            CleanupTarget::PrefixInDir { root: BaseRoot::MacCaches, parent: "JetBrains", prefix: "Rider" },
        ],
    },
    ToolCleanupSpec {
        id: "android-studio",
        windows: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::RoamingAppData, parent: "Google", prefix: "AndroidStudio" },
            CleanupTarget::PrefixInDir { root: BaseRoot::LocalAppData, parent: "Google", prefix: "AndroidStudio" },
        ],
        macos: &[
            CleanupTarget::PrefixInDir { root: BaseRoot::MacAppSupport, parent: "Google", prefix: "AndroidStudio" },
            CleanupTarget::PrefixInDir { root: BaseRoot::MacCaches, parent: "Google", prefix: "AndroidStudio" },
        ],
    },
    ToolCleanupSpec {
        id: "neovim",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "nvim-data" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".local/share/nvim" },
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".cache/nvim" },
        ],
    },
    ToolCleanupSpec {
        id: "nodejs",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "npm-cache" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".npm/_cacache" },
        ],
    },
    ToolCleanupSpec {
        id: "python",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "pip/Cache" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "pip" },
        ],
    },
    ToolCleanupSpec {
        id: "postman",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Postman" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Postman" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Postman" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.postmanlabs.mac" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.postmanlabs.mac.ShipIt" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.postmanlabs.mac.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "bruno",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "bruno" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "bruno-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "bruno" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.usebruno.app" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.usebruno.app.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "docker",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Docker" },
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Docker Desktop" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Docker/log" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.docker.docker" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.docker.docker.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "dbeaver",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "DBeaverData/drivers" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "DBeaver" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.jkiss.dbeaver.core.product" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "org.jkiss.dbeaver.core.product.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "mongodb",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "MongoDB Compass" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "MongoDBCompass" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "MongoDB Compass" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.mongodb.compass" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.mongodb.compass.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "redis",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "RedisInsight" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "redis-insight-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "RedisInsight" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.redislabs.RedisInsight" },
        ],
    },
    ToolCleanupSpec {
        id: "pgadmin",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "pgadmin" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "pgadmin" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "pgAdmin" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "org.pgadmin.pgadmin4.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "termius",
        windows: &[
            BaseRoot::RoamingAppData.exact("Termius"),
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "termius-app-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Termius" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.termius-dmg.mac" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.termius-dmg.mac.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "filezilla",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "FileZilla" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.filezilla-project.filezilla" },
        ],
    },
    ToolCleanupSpec {
        id: "wireshark",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Wireshark" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.wireshark.Wireshark" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "org.wireshark.Wireshark.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "burpsuite",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "BurpSuite" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".BurpSuite" },
        ],
    },
    ToolCleanupSpec {
        id: "ollama",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Ollama" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Programs/Ollama" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Ollama" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.electron.ollama" },
        ],
    },
    ToolCleanupSpec {
        id: "anaconda",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".conda/pkgs" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".conda/pkgs" },
        ],
    },
    ToolCleanupSpec {
        id: "miniconda",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".conda/pkgs" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".conda/pkgs" },
        ],
    },
    ToolCleanupSpec {
        id: "jupyter",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "jupyter" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "jupyter" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".jupyter" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "jupyter" },
        ],
    },
    ToolCleanupSpec {
        id: "figma",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Figma" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Figma" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Figma" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.figma.Desktop" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.figma.Desktop.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "obsidian",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "obsidian" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "obsidian-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "obsidian" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "md.obsidian" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "md.obsidian.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "notion",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Notion" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "notion-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Notion" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "notion.id" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "notion.id.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "blender",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "Blender Foundation/Blender" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "Blender Foundation/Blender" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "Blender" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.blenderfoundation.blender" },
        ],
    },
    ToolCleanupSpec {
        id: "drawio",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "draw.io" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "draw.io-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "draw.io" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.jgraph.drawio.desktop" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.jgraph.drawio.desktop.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "balena-etcher",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "balena-etcher" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "balena_etcher_updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "balena-etcher" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "io.balena.etcher" },
        ],
    },
    ToolCleanupSpec {
        id: "iterm2",
        windows: &[],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "iTerm2" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.googlecode.iterm2" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.googlecode.iterm2.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "laravel-herd",
        windows: &[],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "de.beyondco.herd" },
        ],
    },
    ToolCleanupSpec {
        id: "kali-linux",
        windows: &[],
        // macOS installs UTM cask; preserve user VMs under Group Containers while clearing cache.
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.utmapp.UTM" },
        ],
    },
    ToolCleanupSpec {
        id: "virtualbox",
        windows: &[],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.virtualbox.app.VirtualBox" },
        ],
    },
    ToolCleanupSpec {
        id: "sqlite-browser",
        windows: &[],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.sqlitebrowser.sqlitebrowser.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "mysql-workbench",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "MySQL/Workbench/cache" },
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "MySQL/Workbench/log" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "com.oracle.workbench.MySQLWorkbench" },
        ],
    },
    ToolCleanupSpec {
        id: "arduino-ide",
        // Preserves user sketches in Documents/Arduino and board packages in LocalAppData/Arduino15.
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "arduino-ide" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "arduino-ide-updater" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "arduino-ide" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "cc.arduino.IDE2" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "cc.arduino.IDE2.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "rust",
        // Clears only Cargo crate download cache; preserves user Rust projects.
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".cargo/registry/cache" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".cargo/registry/cache" },
        ],
    },
    ToolCleanupSpec {
        id: "rstudio",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::RoamingAppData, rel: "RStudio" },
            CleanupTarget::Exact { root: BaseRoot::LocalAppData, rel: "RStudio" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::MacAppSupport, rel: "RStudio" },
            CleanupTarget::Exact { root: BaseRoot::MacCaches, rel: "org.rstudio.RStudio" },
            CleanupTarget::Exact { root: BaseRoot::MacPreferences, rel: "com.rstudio.desktop.plist" },
        ],
    },
    ToolCleanupSpec {
        id: "bun",
        windows: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".bun/install/cache" },
        ],
        macos: &[
            CleanupTarget::Exact { root: BaseRoot::Home, rel: ".bun/install/cache" },
        ],
    },
];

impl BaseRoot {
    const fn exact(self, rel: &'static str) -> CleanupTarget {
        CleanupTarget::Exact { root: self, rel }
    }
}

/// Protected folder/file names that must NEVER appear inside any cleanup target path.
static PROTECTED_COMPONENTS: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".gitconfig",
    "documents",
    "desktop",
    "downloads",
    "pictures",
    "videos",
    "music",
    "virtualbox vms",
    "htdocs",
    "www",
    "models",
    "windows",
    "system32",
    "program files",
    "program files (x86)",
    "system",
    "usr",
    "etc",
    "applications",
];

pub fn get_protected_uninstall_reason(tool_id: &str, os_key: &str) -> Option<&'static str> {
    if is_manual_download_tool(tool_id) {
        return Some(
            "รายการนี้เป็นไฟล์ ISO หรือตัวติดตั้งจากเว็บไซต์ทางการ ไม่สามารถถอนการติดตั้งอัตโนมัติได้",
        );
    }

    match (tool_id, os_key) {
        ("windows-terminal", "windows") => {
            Some("Windows Terminal เป็นเทอร์มินัลหลักของระบบ Windows เพื่อความปลอดภัยจึงยกเว้นการลบอัตโนมัติ")
        }
        ("wsl-ubuntu", "windows") => {
            Some("WSL 2 (Ubuntu) เก็บดิสก์อิมเมจและไฟล์โปรเจกต์ Linux ทั้งหมด หากต้องการลบกรุณาจัดการเองด้วย wsl --unregister")
        }
        ("kali-linux", "windows") => {
            Some("Kali Linux (WSL) เก็บดิสก์อิมเมจและข้อมูลแล็บทั้งหมด เพื่อป้องกันข้อมูลสูญหายจึงยกเว้นการลบอัตโนมัติ")
        }
        _ => None,
    }
}

pub fn resolve_uninstall_command(
    spec: &PlatformInstallSpec,
    discovered_winget_id: Option<&str>,
) -> Option<(&'static str, Vec<String>)> {
    match spec.bin {
        "winget" => {
            let pkg_id = if let Some(override_id) = discovered_winget_id {
                if is_safe_winget_id(override_id) && match_winget_id_to_tool(override_id).is_some()
                {
                    override_id
                } else {
                    return None;
                }
            } else {
                let pos = spec.args.iter().position(|arg| *arg == "--id")?;
                let id = *spec.args.get(pos + 1)?;
                if !is_safe_winget_id(id) {
                    return None;
                }
                id
            };

            Some((
                "winget",
                vec![
                    "uninstall".to_string(),
                    "-e".to_string(),
                    "--id".to_string(),
                    pkg_id.to_string(),
                    "--purge".to_string(),
                    "--accept-source-agreements".to_string(),
                    "--disable-interactivity".to_string(),
                ],
            ))
        }
        "brew" => {
            let pkg = spec.args.last()?;
            let is_cask = spec.args.contains(&"--cask");
            let mut args = vec!["uninstall".to_string()];
            if is_cask {
                args.push("--cask".to_string());
            }
            args.push((*pkg).to_string());
            Some(("brew", args))
        }
        _ => None,
    }
}

/// Parses read-only `winget list` table output to find the exact installed ID for a catalog tool.
pub fn parse_winget_list_id_for_tool(raw_output: &str, target_tool_id: &str) -> Option<String> {
    let mut in_table = false;

    for raw_line in raw_output.lines() {
        let line = strip_terminal_sequences(raw_line);
        if line.is_empty() {
            continue;
        }

        if !in_table {
            if line.len() >= 20 && line.chars().all(|c| c == '-') {
                in_table = true;
            }
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 2 {
            continue;
        }

        for (idx, tok) in tokens.iter().enumerate() {
            if idx == 0 && !tok.contains('.') {
                continue;
            }
            if is_safe_winget_id(tok) && match_winget_id_to_tool(tok) == Some(target_tool_id) {
                return Some((*tok).to_string());
            }
        }
    }

    None
}

pub fn is_safe_relative_cleanup_path(rel: &str) -> bool {
    if rel.is_empty() || rel.len() > 160 {
        return false;
    }
    if rel.starts_with('/') || rel.starts_with('\\') {
        return false;
    }
    if rel.contains('\0') || rel.contains(':') || rel.contains('*') || rel.contains('?') {
        return false;
    }

    let path = Path::new(rel);
    let mut has_normal = false;
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => {
                has_normal = true;
                let lower = seg.to_string_lossy().to_ascii_lowercase();
                if PROTECTED_COMPONENTS.contains(&lower.as_str()) {
                    return false;
                }
            }
            _ => return false,
        }
    }

    has_normal
}

#[derive(Debug, Clone, Default)]
pub struct RootDirs {
    pub local_app_data: Option<PathBuf>,
    pub roaming_app_data: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub mac_app_support: Option<PathBuf>,
    pub mac_caches: Option<PathBuf>,
    pub mac_preferences: Option<PathBuf>,
    pub mac_saved_state: Option<PathBuf>,
}

impl RootDirs {
    pub fn from_env() -> Self {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        let roaming_app_data = std::env::var_os("APPDATA").map(PathBuf::from);

        let mac_app_support = home.as_ref().map(|h| h.join("Library/Application Support"));
        let mac_caches = home.as_ref().map(|h| h.join("Library/Caches"));
        let mac_preferences = home.as_ref().map(|h| h.join("Library/Preferences"));
        let mac_saved_state = home
            .as_ref()
            .map(|h| h.join("Library/Saved Application State"));

        Self {
            local_app_data,
            roaming_app_data,
            home,
            mac_app_support,
            mac_caches,
            mac_preferences,
            mac_saved_state,
        }
    }

    fn get(&self, root: BaseRoot) -> Option<&Path> {
        match root {
            BaseRoot::LocalAppData => self.local_app_data.as_deref(),
            BaseRoot::RoamingAppData => self.roaming_app_data.as_deref(),
            BaseRoot::Home => self.home.as_deref(),
            BaseRoot::MacAppSupport => self.mac_app_support.as_deref(),
            BaseRoot::MacCaches => self.mac_caches.as_deref(),
            BaseRoot::MacPreferences => self.mac_preferences.as_deref(),
            BaseRoot::MacSavedState => self.mac_saved_state.as_deref(),
        }
    }
}

#[derive(Debug, Default)]
pub struct CleanupReport {
    pub removed: Vec<String>,
    pub skipped: Vec<String>,
}

fn join_relative(base: &Path, rel: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for part in rel.split('/') {
        if !part.is_empty() {
            out.push(part);
        }
    }
    out
}

fn is_symlink_or_reparse(meta: &std::fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn remove_verified_path(base_root: &Path, candidate: &Path, report: &mut CleanupReport) {
    let meta = match std::fs::symlink_metadata(candidate) {
        Ok(m) => m,
        Err(_) => return,
    };

    if is_symlink_or_reparse(&meta) {
        report
            .skipped
            .push(format!("{} (ข้าม symlink/junction เพื่อความปลอดภัย)", candidate.display()));
        return;
    }

    let (Ok(canon_base), Ok(canon_target)) = (
        std::fs::canonicalize(base_root),
        std::fs::canonicalize(candidate),
    ) else {
        return;
    };

    if canon_target == canon_base || !canon_target.starts_with(&canon_base) {
        report
            .skipped
            .push(format!("{} (อยู่นอกขอบเขตที่อนุญาต)", candidate.display()));
        return;
    }

    let remove_res = if meta.is_dir() {
        std::fs::remove_dir_all(&canon_target)
    } else {
        std::fs::remove_file(&canon_target)
    };

    match remove_res {
        Ok(()) => report.removed.push(candidate.display().to_string()),
        Err(err) => report
            .skipped
            .push(format!("{} ({err})", candidate.display())),
    }
}

fn get_cleanup_targets(tool_id: &str, os_key: &str) -> &'static [CleanupTarget] {
    let Some(entry) = CLEANUP_SPECS.iter().find(|s| s.id == tool_id) else {
        return &[];
    };
    match os_key {
        "windows" => entry.windows,
        "macos" => entry.macos,
        _ => &[],
    }
}

pub fn cleanup_app_residue_in_roots(
    tool_id: &str,
    os_key: &str,
    roots: &RootDirs,
) -> CleanupReport {
    let mut report = CleanupReport::default();
    let targets = get_cleanup_targets(tool_id, os_key);

    for target in targets {
        match *target {
            CleanupTarget::Exact { root, rel } => {
                if !is_safe_relative_cleanup_path(rel) {
                    continue;
                }
                let Some(base) = roots.get(root) else {
                    continue;
                };
                let candidate = join_relative(base, rel);
                remove_verified_path(base, &candidate, &mut report);
            }
            CleanupTarget::PrefixInDir {
                root,
                parent,
                prefix,
            } => {
                if !is_safe_relative_cleanup_path(parent) || prefix.is_empty() {
                    continue;
                }
                let Some(base) = roots.get(root) else {
                    continue;
                };
                let parent_dir = join_relative(base, parent);
                let Ok(parent_meta) = std::fs::symlink_metadata(&parent_dir) else {
                    continue;
                };
                if !parent_meta.is_dir() || is_symlink_or_reparse(&parent_meta) {
                    continue;
                }
                let Ok(entries) = std::fs::read_dir(&parent_dir) else {
                    continue;
                };
                let prefix_lower = prefix.to_ascii_lowercase();
                for entry in entries.flatten() {
                    let file_name = entry.file_name();
                    let name_str = file_name.to_string_lossy();
                    if name_str.to_ascii_lowercase().starts_with(&prefix_lower) {
                        remove_verified_path(base, &entry.path(), &mut report);
                    }
                }
            }
        }
    }

    report
}

pub async fn uninstall_single_tool<F>(
    state: &InstallerState,
    tool_id: String,
    deep_clean: bool,
    mut on_progress: F,
) -> NativeInstallBatchResult
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
    let os_key = if cfg!(target_os = "macos") {
        "macos"
    } else {
        "windows"
    };
    let job_id = format!("uninstall-{}", Utc::now().timestamp_millis());

    if state
        .is_running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: Vec::new(),
            error: Some("มีกระบวนการติดตั้ง อัปเดต หรือถอนการติดตั้งกำลังทำงานอยู่แล้ว".to_string()),
        };
    }

    let _guard = RunningJobGuard { state };
    state.is_cancelled.store(false, Ordering::SeqCst);

    if let Some(reason) = get_protected_uninstall_reason(&tool_id, os_key) {
        on_progress(NativeInstallProgressEvent {
            job_id,
            tool_id: tool_id.clone(),
            action: Some("uninstall"),
            index: 1,
            total: 1,
            status: "error",
            message: Some(reason.to_string()),
            log_line: None,
            progress: Some(0),
            phase: Some("failed"),
            transferred_text: None,
        });
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: vec![InstallFailure {
                tool_id,
                error: reason.to_string(),
            }],
            error: Some(reason.to_string()),
        };
    }

    let Some(spec) = get_install_spec(&tool_id, os_key) else {
        let error = if is_known_install_spec(&tool_id) {
            format!("โปรแกรม \"{tool_id}\" ไม่รองรับการถอนการติดตั้งอัตโนมัติบนระบบปฏิบัติการนี้")
        } else {
            format!("ไม่พบคำสั่งถอนการติดตั้งที่รองรับสำหรับโปรแกรมรหัส \"{tool_id}\"")
        };
        on_progress(NativeInstallProgressEvent {
            job_id,
            tool_id: tool_id.clone(),
            action: Some("uninstall"),
            index: 1,
            total: 1,
            status: "error",
            message: Some(error.clone()),
            log_line: None,
            progress: Some(0),
            phase: Some("failed"),
            transferred_text: None,
        });
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: vec![InstallFailure { tool_id, error: error.clone() }],
            error: Some(error),
        };
    };

    let discovered_id = state.get_discovered_winget_id(&tool_id);
    let Some((bin, args_owned)) = resolve_uninstall_command(spec, discovered_id.as_deref()) else {
        let error = "ไม่สามารถสร้างคำสั่งถอนการติดตั้งที่ปลอดภัยสำหรับโปรแกรมนี้ได้".to_string();
        on_progress(NativeInstallProgressEvent {
            job_id,
            tool_id: tool_id.clone(),
            action: Some("uninstall"),
            index: 1,
            total: 1,
            status: "error",
            message: Some(error.clone()),
            log_line: None,
            progress: Some(0),
            phase: Some("failed"),
            transferred_text: None,
        });
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: vec![InstallFailure { tool_id, error: error.clone() }],
            error: Some(error),
        };
    };

    let arg_refs: Vec<&str> = args_owned.iter().map(String::as_str).collect();
    let cmd_preview = format!("{bin} {}", arg_refs.join(" "));
    let mut current_progress: u8 = 5;
    let mut current_phase: &'static str = "preparing";
    let mut last_transferred: Option<String> = None;
    let mut saw_real_download_metric = false;

    on_progress(NativeInstallProgressEvent {
        job_id: job_id.clone(),
        tool_id: tool_id.clone(),
        action: Some("uninstall"),
        index: 1,
        total: 1,
        status: "starting",
        message: Some(format!("กำลังเริ่มถอนการติดตั้ง ({cmd_preview})")),
        log_line: Some(format!("$ {cmd_preview}")),
        progress: Some(current_progress),
        phase: Some(current_phase),
        transferred_text: None,
    });

    let mut run_result = execute_streaming_command(
        state,
        &job_id,
        &tool_id,
        "uninstall",
        false,
        1,
        1,
        bin,
        &arg_refs,
        &mut current_progress,
        &mut current_phase,
        &mut last_transferred,
        &mut saw_real_download_metric,
        &mut on_progress,
    )
    .await;

    if let Some(msg) = run_result.spawn_error {
        on_progress(NativeInstallProgressEvent {
            job_id,
            tool_id: tool_id.clone(),
            action: Some("uninstall"),
            index: 1,
            total: 1,
            status: "error",
            message: Some(msg.clone()),
            log_line: None,
            progress: Some(current_progress),
            phase: Some("failed"),
            transferred_text: last_transferred,
        });
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: vec![InstallFailure { tool_id, error: msg }],
            error: None,
        };
    }

    if run_result.cancelled_now || state.is_cancelled.load(Ordering::SeqCst) {
        on_progress(NativeInstallProgressEvent {
            job_id,
            tool_id: tool_id.clone(),
            action: Some("uninstall"),
            index: 1,
            total: 1,
            status: "cancelled",
            message: Some("ยกเลิกการถอนการติดตั้งแล้ว".to_string()),
            log_line: None,
            progress: Some(current_progress),
            phase: Some("cancelled"),
            transferred_text: last_transferred,
        });
        return NativeInstallBatchResult {
            ok: false,
            cancelled: true,
            installed: Vec::new(),
            failed: Vec::new(),
            error: None,
        };
    }

    if run_result.timed_out {
        let err_progress = compute_error_progress(
            current_progress,
            current_phase,
            run_result.last_real_download_progress,
        );
        let msg = "การถอนการติดตั้งใช้เวลานานเกินกำหนดและถูกหยุดอัตโนมัติ (อาจมีหน้าต่าง UAC หรือตัวถอนการติดตั้งรอการกดยืนยันซ่อนอยู่ — ไม่ได้ล้างไฟล์ตกค้างเพื่อความปลอดภัย)".to_string();
        on_progress(NativeInstallProgressEvent {
            job_id,
            tool_id: tool_id.clone(),
            action: Some("uninstall"),
            index: 1,
            total: 1,
            status: "error",
            message: Some(msg.clone()),
            log_line: None,
            progress: Some(err_progress),
            phase: Some("failed"),
            transferred_text: last_transferred,
        });
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: vec![InstallFailure { tool_id, error: msg }],
            error: None,
        };
    }

    // Fallback on Windows: if the hardcoded ID isn't found in winget's DB (e.g. versioned Node/Python),
    // query `winget list` read-only (cancellable via `cancel_rx`) and retry once if a safe matching catalog ID is discovered.
    let first_code = run_result.exit_status.as_ref().ok().and_then(|s| s.code());
    if bin == "winget"
        && run_result.exit_status.as_ref().map(|s| !s.success()).unwrap_or(false)
        && is_winget_not_tracked(bin, first_code, &run_result.captured_lines)
    {
        let mut cancel_rx = state.cancel_tx.subscribe();
        let mut list_cancelled = state.is_cancelled.load(Ordering::SeqCst);
        let mut list_stdout: Option<String> = None;

        if !list_cancelled {
            let mut list_cmd = build_installer_command(
                "winget",
                &["list", "--accept-source-agreements", "--disable-interactivity"],
            );
            if let Ok(child) = list_cmd.spawn() {
                let child_pid = child.id();
                if let Ok(mut slot) = state.active_pid.lock() {
                    *slot = child_pid;
                }
                if state.is_cancelled.load(Ordering::SeqCst) {
                    list_cancelled = true;
                    if let Some(pid) = child_pid {
                        terminate_process_tree(pid);
                    }
                    drop(child);
                } else {
                    tokio::select! {
                        biased;
                        _ = cancel_rx.changed() => {
                            list_cancelled = true;
                            if let Some(pid) = child_pid {
                                terminate_process_tree(pid);
                            }
                        }
                        res = tokio::time::timeout(Duration::from_secs(15), child.wait_with_output()) => {
                            match res {
                                Ok(Ok(output)) => {
                                    list_stdout = Some(String::from_utf8_lossy(&output.stdout).into_owned());
                                }
                                Err(_) => {
                                    if let Some(pid) = child_pid {
                                        terminate_process_tree(pid);
                                    }
                                }
                                Ok(Err(_)) => {}
                            }
                        }
                    }
                }
                if let Ok(mut slot) = state.active_pid.lock() {
                    *slot = None;
                }
            }
        }

        if list_cancelled || state.is_cancelled.load(Ordering::SeqCst) {
            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "cancelled",
                message: Some("ยกเลิกการถอนการติดตั้งแล้ว".to_string()),
                log_line: None,
                progress: Some(current_progress),
                phase: Some("cancelled"),
                transferred_text: last_transferred,
            });
            return NativeInstallBatchResult {
                ok: false,
                cancelled: true,
                installed: Vec::new(),
                failed: Vec::new(),
                error: None,
            };
        }

        if let Some(stdout) = list_stdout {
            if let Some(found_id) = parse_winget_list_id_for_tool(&stdout, &tool_id) {
                let already_tried = args_owned.iter().any(|a| a.eq_ignore_ascii_case(&found_id));
                if !already_tried {
                    if let Some((fb_bin, fb_args)) =
                        resolve_uninstall_command(spec, Some(&found_id))
                    {
                        let fb_refs: Vec<&str> = fb_args.iter().map(String::as_str).collect();
                        let fb_preview = format!("{fb_bin} {}", fb_refs.join(" "));
                        on_progress(NativeInstallProgressEvent {
                            job_id: job_id.clone(),
                            tool_id: tool_id.clone(),
                            action: Some("uninstall"),
                            index: 1,
                            total: 1,
                            status: "running",
                            message: Some(format!("พบแพ็กเกจเวอร์ชันที่ติดตั้งจริง ({found_id}) — กำลังถอนการติดตั้ง...")),
                            log_line: Some(format!("$ {fb_preview}")),
                            progress: Some(current_progress),
                            phase: Some("uninstalling"),
                            transferred_text: last_transferred.clone(),
                        });
                        run_result = execute_streaming_command(
                            state,
                            &job_id,
                            &tool_id,
                            "uninstall",
                            false,
                            1,
                            1,
                            fb_bin,
                            &fb_refs,
                            &mut current_progress,
                            &mut current_phase,
                            &mut last_transferred,
                            &mut saw_real_download_metric,
                            &mut on_progress,
                        )
                        .await;
                    }
                }
            }
        }

        if let Some(msg) = run_result.spawn_error {
            let err_progress = compute_error_progress(
                current_progress,
                current_phase,
                run_result.last_real_download_progress,
            );
            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            return NativeInstallBatchResult {
                ok: false,
                cancelled: false,
                installed: Vec::new(),
                failed: vec![InstallFailure { tool_id, error: msg }],
                error: None,
            };
        }

        if run_result.cancelled_now || state.is_cancelled.load(Ordering::SeqCst) {
            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "cancelled",
                message: Some("ยกเลิกการถอนการติดตั้งแล้ว".to_string()),
                log_line: None,
                progress: Some(current_progress),
                phase: Some("cancelled"),
                transferred_text: last_transferred,
            });
            return NativeInstallBatchResult {
                ok: false,
                cancelled: true,
                installed: Vec::new(),
                failed: Vec::new(),
                error: None,
            };
        }

        if run_result.timed_out {
            let err_progress = compute_error_progress(
                current_progress,
                current_phase,
                run_result.last_real_download_progress,
            );
            let msg = "การถอนการติดตั้งใช้เวลานานเกินกำหนดและถูกหยุดอัตโนมัติ (ไม่ได้ล้างไฟล์ตกค้างเพื่อความปลอดภัย)".to_string();
            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            return NativeInstallBatchResult {
                ok: false,
                cancelled: false,
                installed: Vec::new(),
                failed: vec![InstallFailure { tool_id, error: msg }],
                error: None,
            };
        }
    }

    let err_progress = compute_error_progress(
        current_progress,
        current_phase,
        run_result.last_real_download_progress,
    );

    match run_result.exit_status {
        Ok(status) if status.success() || is_reboot_required_exit_code(bin, status.code()) => {
            let needs_reboot = is_reboot_required_exit_code(bin, status.code());
            let mut done_msg = if needs_reboot {
                "ถอนการติดตั้งเรียบร้อยแล้ว (แนะนำรีสตาร์ทเครื่อง)".to_string()
            } else {
                "ถอนการติดตั้งเรียบร้อยแล้ว".to_string()
            };

            if deep_clean && !state.is_cancelled.load(Ordering::SeqCst) {
                current_progress = current_progress.max(84);
                on_progress(NativeInstallProgressEvent {
                    job_id: job_id.clone(),
                    tool_id: tool_id.clone(),
                    action: Some("uninstall"),
                    index: 1,
                    total: 1,
                    status: "running",
                    message: Some("กำลังล้างไฟล์ตกค้างและแคชของโปรแกรม...".to_string()),
                    log_line: Some("กำลังตรวจสอบและล้างไฟล์ตกค้างเฉพาะส่วนของโปรแกรม (ไม่แตะต้องโปรเจกต์/ข้อมูลผู้ใช้)".to_string()),
                    progress: Some(current_progress),
                    phase: Some("cleaning"),
                    transferred_text: None,
                });

                let tid_for_clean = tool_id.clone();
                let cleanup_report = tokio::task::spawn_blocking(move || {
                    cleanup_app_residue_in_roots(&tid_for_clean, os_key, &RootDirs::from_env())
                })
                .await
                .unwrap_or_default();

                for removed_path in &cleanup_report.removed {
                    on_progress(NativeInstallProgressEvent {
                        job_id: job_id.clone(),
                        tool_id: tool_id.clone(),
                        action: Some("uninstall"),
                        index: 1,
                        total: 1,
                        status: "running",
                        message: None,
                        log_line: Some(format!("ลบแล้ว: {removed_path}")),
                        progress: Some(92),
                        phase: Some("cleaning"),
                        transferred_text: None,
                    });
                }

                for skipped_path in &cleanup_report.skipped {
                    on_progress(NativeInstallProgressEvent {
                        job_id: job_id.clone(),
                        tool_id: tool_id.clone(),
                        action: Some("uninstall"),
                        index: 1,
                        total: 1,
                        status: "running",
                        message: None,
                        log_line: Some(format!("ข้าม: {skipped_path}")),
                        progress: Some(95),
                        phase: Some("cleaning"),
                        transferred_text: None,
                    });
                }

                if !cleanup_report.removed.is_empty() {
                    done_msg = format!(
                        "ถอนการติดตั้งสำเร็จและล้างไฟล์ตกค้าง {} รายการ",
                        cleanup_report.removed.len()
                    );
                } else {
                    done_msg = "ถอนการติดตั้งสำเร็จ (ไม่พบไฟล์ตกค้างเพิ่มเติม)".to_string();
                }
            }

            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "success",
                message: Some(done_msg),
                log_line: None,
                progress: Some(100),
                phase: Some("completed"),
                transferred_text: None,
            });

            NativeInstallBatchResult {
                ok: true,
                cancelled: false,
                installed: vec![tool_id],
                failed: Vec::new(),
                error: None,
            }
        }
        Ok(status) => {
            let msg = if is_winget_not_tracked(bin, status.code(), &run_result.captured_lines) {
                "ไม่พบโปรแกรมนี้ในฐานข้อมูล winget (อาจติดตั้งด้วยตัวติดตั้งอื่น) กรุณาถอนการติดตั้งผ่าน Windows Settings > Apps โดยระบบจะไม่ล้างไฟล์ตกค้างเพื่อความปลอดภัย".to_string()
            } else if is_brew_not_installed(bin, &run_result.captured_lines) {
                "โปรแกรมนี้ไม่ได้ติดตั้งผ่าน Homebrew กรุณาลบผ่านโฟลเดอร์ Applications ของ macOS โดยระบบจะไม่ล้างไฟล์ตกค้างเพื่อความปลอดภัย".to_string()
            } else {
                format!(
                    "{} (ไม่ได้ล้างไฟล์ตกค้างเพื่อความปลอดภัย)",
                    describe_installer_exit_code(bin, status.code(), "ถอนการติดตั้ง")
                )
            };
            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            NativeInstallBatchResult {
                ok: false,
                cancelled: false,
                installed: Vec::new(),
                failed: vec![InstallFailure { tool_id, error: msg }],
                error: None,
            }
        }
        Err(err) => {
            let msg = format!("เกิดข้อผิดพลาดระหว่างรอผลถอนการติดตั้ง ({err})");
            on_progress(NativeInstallProgressEvent {
                job_id,
                tool_id: tool_id.clone(),
                action: Some("uninstall"),
                index: 1,
                total: 1,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            NativeInstallBatchResult {
                ok: false,
                cancelled: false,
                installed: Vec::new(),
                failed: vec![InstallFailure { tool_id, error: msg }],
                error: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_temp_test_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mit-uninstall-test-{name}-{}-{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn protects_system_and_manual_tools_from_auto_uninstall() {
        assert!(get_protected_uninstall_reason("windows-terminal", "windows").is_some());
        assert!(get_protected_uninstall_reason("wsl-ubuntu", "windows").is_some());
        assert!(get_protected_uninstall_reason("kali-linux", "windows").is_some());
        assert!(get_protected_uninstall_reason("windows-11", "windows").is_some());
        assert!(get_protected_uninstall_reason("cisco-packet-tracer", "macos").is_some());
        assert!(get_protected_uninstall_reason("vmware-workstation-pro", "windows").is_some());

        // macOS kali-linux uses UTM cask (VMs are preserved), and normal tools are allowed
        assert!(get_protected_uninstall_reason("kali-linux", "macos").is_none());
        assert!(get_protected_uninstall_reason("vscode", "windows").is_none());
        assert!(get_protected_uninstall_reason("git", "windows").is_none());
        assert!(get_protected_uninstall_reason("python", "macos").is_none());
    }

    #[test]
    fn path_safety_validator_blocks_dangerous_paths_and_all_specs_pass() {
        for bad in [
            "",
            "../Code",
            "Code/../Other",
            "/etc/passwd",
            "C:/Windows/System32",
            "App/*",
            "App?.cfg",
            ".ssh",
            ".ssh/id_rsa",
            ".gnupg",
            ".gitconfig",
            "Documents/MyProject",
            "Desktop/app",
            "Downloads/setup.exe",
            "VirtualBox VMs/Ubuntu",
            "xampp/htdocs",
            "laragon/www",
            ".ollama/models",
            "System32",
            "Program Files/Foo",
        ] {
            assert!(
                !is_safe_relative_cleanup_path(bad),
                "expected unsafe path to be rejected: {bad}"
            );
        }

        assert!(is_safe_relative_cleanup_path("Code"));
        assert!(is_safe_relative_cleanup_path("Programs/Microsoft VS Code"));
        assert!(is_safe_relative_cleanup_path(".vscode"));
        assert!(is_safe_relative_cleanup_path("MySQL/Workbench/cache"));

        for spec in CLEANUP_SPECS {
            for target in spec.windows.iter().chain(spec.macos.iter()) {
                match *target {
                    CleanupTarget::Exact { rel, .. } => {
                        assert!(
                            is_safe_relative_cleanup_path(rel),
                            "unsafe exact path in CLEANUP_SPECS for {}: {rel}",
                            spec.id
                        );
                    }
                    CleanupTarget::PrefixInDir { parent, prefix, .. } => {
                        assert!(
                            is_safe_relative_cleanup_path(parent),
                            "unsafe parent path in CLEANUP_SPECS for {}: {parent}",
                            spec.id
                        );
                        assert!(!prefix.is_empty());
                    }
                }
            }
        }
    }

    #[test]
    fn resolves_uninstall_commands_safely_for_winget_and_brew() {
        let vscode_win = get_install_spec("vscode", "windows").unwrap();
        let (bin, args) = resolve_uninstall_command(vscode_win, None).unwrap();
        assert_eq!(bin, "winget");
        assert_eq!(
            args,
            vec![
                "uninstall",
                "-e",
                "--id",
                "Microsoft.VisualStudioCode",
                "--purge",
                "--accept-source-agreements",
                "--disable-interactivity"
            ]
        );

        let node_win = get_install_spec("nodejs", "windows").unwrap();
        let (_, node_args) =
            resolve_uninstall_command(node_win, Some("OpenJS.NodeJS.24")).unwrap();
        assert_eq!(node_args[3], "OpenJS.NodeJS.24");

        // Reject arbitrary non-catalog override IDs
        assert!(resolve_uninstall_command(node_win, Some("Evil.App;whoami")).is_none());
        assert!(resolve_uninstall_command(node_win, Some("Unknown.Package")).is_none());

        let vscode_mac = get_install_spec("vscode", "macos").unwrap();
        let (mb, ma) = resolve_uninstall_command(vscode_mac, None).unwrap();
        assert_eq!(mb, "brew");
        assert_eq!(ma, vec!["uninstall", "--cask", "visual-studio-code"]);

        let git_mac = get_install_spec("git", "macos").unwrap();
        let (gb, ga) = resolve_uninstall_command(git_mac, None).unwrap();
        assert_eq!(gb, "brew");
        assert_eq!(ga, vec!["uninstall", "git"]);
    }

    #[test]
    fn parses_winget_list_table_for_versioned_catalog_ids() {
        let sample = r#"
Name                                 Id                           Version      Source
-------------------------------------------------------------------------------------
CapCut                               ByteDance.CapCut             5.1.0        winget
Node.js                              OpenJS.NodeJS.24             24.18.0      winget
Python 3.15.3 (64-bit)               Python.Python.3.15           3.15.3       winget
"#;
        assert_eq!(
            parse_winget_list_id_for_tool(sample, "nodejs").as_deref(),
            Some("OpenJS.NodeJS.24")
        );
        assert_eq!(
            parse_winget_list_id_for_tool(sample, "python").as_deref(),
            Some("Python.Python.3.15")
        );
        assert_eq!(parse_winget_list_id_for_tool(sample, "vscode"), None);
    }

    #[test]
    fn deep_cleanup_removes_only_target_app_residue_and_preserves_siblings_and_models() {
        let root = make_temp_test_root("residue");
        let local = root.join("local");
        let roaming = root.join("roaming");
        let home = root.join("home");

        let pycharm_dir = roaming.join("JetBrains").join("PyCharmCE2025.1");
        let intellij_dir = roaming.join("JetBrains").join("IntelliJIdea2025.1");
        let ollama_app = local.join("Ollama");
        let ollama_models = home.join(".ollama").join("models");
        std::fs::create_dir_all(&pycharm_dir).unwrap();
        std::fs::create_dir_all(&intellij_dir).unwrap();
        std::fs::create_dir_all(&ollama_app).unwrap();
        std::fs::create_dir_all(&ollama_models).unwrap();
        std::fs::write(pycharm_dir.join("cache.dat"), b"x").unwrap();
        std::fs::write(intellij_dir.join("keep.dat"), b"y").unwrap();
        std::fs::write(ollama_app.join("app.log"), b"z").unwrap();
        std::fs::write(ollama_models.join("model.gguf"), b"keep-model").unwrap();

        let roots = RootDirs {
            local_app_data: Some(local.clone()),
            roaming_app_data: Some(roaming.clone()),
            home: Some(home.clone()),
            ..RootDirs::default()
        };

        let py_report = cleanup_app_residue_in_roots("pycharm", "windows", &roots);
        assert_eq!(py_report.removed.len(), 1);
        assert!(!pycharm_dir.exists());
        assert!(intellij_dir.exists(), "sibling JetBrains IDE must remain untouched");

        let ollama_report = cleanup_app_residue_in_roots("ollama", "windows", &roots);
        assert_eq!(ollama_report.removed.len(), 1);
        assert!(!ollama_app.exists());
        assert!(ollama_models.exists(), ".ollama/models must remain untouched");

        // Test symlink safety (skip gracefully if OS denies non-admin symlink creation on Windows)
        let outside_dir = root.join("outside-secret");
        std::fs::create_dir_all(&outside_dir).unwrap();
        let outside_file = outside_dir.join("secret.txt");
        std::fs::write(&outside_file, b"keep").unwrap();
        let link_path = roaming.join("Code");

        #[cfg(unix)]
        let link_res = std::os::unix::fs::symlink(&outside_dir, &link_path);
        #[cfg(windows)]
        let link_res = std::os::windows::fs::symlink_dir(&outside_dir, &link_path);

        if link_res.is_ok() {
            let link_report = cleanup_app_residue_in_roots("vscode", "windows", &roots);
            assert!(link_report.removed.is_empty());
            assert!(!link_report.skipped.is_empty());
            assert!(outside_file.exists(), "symlink target must never be deleted");
        }

        let _ = std::fs::remove_dir_all(&root);
    }
}
