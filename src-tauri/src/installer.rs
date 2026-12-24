use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use chrono::{SecondsFormat, Utc};
use regex::Regex;
use serde::Serialize;
use tokio::io::AsyncReadExt;
use tokio::process::Command as TokioCommand;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

pub struct PlatformInstallSpec {
    pub bin: &'static str,
    pub args: &'static [&'static str],
}

pub struct InstallSpecEntry {
    pub id: &'static str,
    pub windows: Option<PlatformInstallSpec>,
    pub macos: Option<PlatformInstallSpec>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeInstallProgressEvent {
    pub job_id: String,
    pub tool_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<&'static str>,
    pub index: usize,
    pub total: usize,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_line: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferred_text: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallFailure {
    pub tool_id: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeInstallBatchResult {
    pub ok: bool,
    pub cancelled: bool,
    pub installed: Vec<String>,
    pub failed: Vec<InstallFailure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CancelInstallResult {
    pub cancelled: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ToolUpdateInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    pub available_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckPayload {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub os: &'static str,
    pub checked_at: String,
    pub updates: HashMap<String, ToolUpdateInfo>,
}

macro_rules! winget_spec {
    ($id:expr) => {
        Some(PlatformInstallSpec {
            bin: "winget",
            args: &[
                "install",
                "-e",
                "--id",
                $id,
                "--accept-package-agreements",
                "--accept-source-agreements",
            ],
        })
    };
}

macro_rules! brew_spec {
    ($pkg:expr) => {
        Some(PlatformInstallSpec {
            bin: "brew",
            args: &["install", $pkg],
        })
    };
}

macro_rules! brew_cask_spec {
    ($pkg:expr) => {
        Some(PlatformInstallSpec {
            bin: "brew",
            args: &["install", "--cask", $pkg],
        })
    };
}

/// Strict allowlist of 61 native OS install commands executed directly without any shell.
pub static INSTALL_SPECS: &[InstallSpecEntry] = &[
    InstallSpecEntry {
        id: "vscode",
        windows: winget_spec!("Microsoft.VisualStudioCode"),
        macos: brew_cask_spec!("visual-studio-code"),
    },
    InstallSpecEntry {
        id: "git",
        windows: winget_spec!("Git.Git"),
        macos: brew_spec!("git"),
    },
    InstallSpecEntry {
        id: "github-desktop",
        windows: winget_spec!("GitHub.GitHubDesktop"),
        macos: brew_cask_spec!("github"),
    },
    InstallSpecEntry {
        id: "intellij",
        windows: winget_spec!("JetBrains.IntelliJIDEA.Community"),
        macos: brew_cask_spec!("intellij-idea-ce"),
    },
    InstallSpecEntry {
        id: "pycharm",
        windows: winget_spec!("JetBrains.PyCharm.Community"),
        macos: brew_cask_spec!("pycharm-ce"),
    },
    InstallSpecEntry {
        id: "android-studio",
        windows: winget_spec!("Google.AndroidStudio"),
        macos: brew_cask_spec!("android-studio"),
    },
    InstallSpecEntry {
        id: "neovim",
        windows: winget_spec!("Neovim.Neovim"),
        macos: brew_spec!("neovim"),
    },
    InstallSpecEntry {
        id: "nodejs",
        windows: winget_spec!("OpenJS.NodeJS.LTS"),
        macos: brew_spec!("node@22"),
    },
    InstallSpecEntry {
        id: "python",
        windows: winget_spec!("Python.Python.3.13"),
        macos: brew_spec!("python"),
    },
    InstallSpecEntry {
        id: "java",
        windows: winget_spec!("EclipseAdoptium.Temurin.21.JDK"),
        macos: brew_cask_spec!("temurin@21"),
    },
    InstallSpecEntry {
        id: "flutter",
        windows: winget_spec!("Google.Flutter"),
        macos: brew_cask_spec!("flutter"),
    },
    InstallSpecEntry {
        id: "go",
        windows: winget_spec!("GoLang.Go"),
        macos: brew_spec!("go"),
    },
    InstallSpecEntry {
        id: "postman",
        windows: winget_spec!("Postman.Postman"),
        macos: brew_cask_spec!("postman"),
    },
    InstallSpecEntry {
        id: "docker",
        windows: winget_spec!("Docker.DockerDesktop"),
        macos: brew_cask_spec!("docker"),
    },
    InstallSpecEntry {
        id: "dbeaver",
        windows: winget_spec!("dbeaver.dbeaver"),
        macos: brew_cask_spec!("dbeaver-community"),
    },
    InstallSpecEntry {
        id: "mysql-workbench",
        windows: winget_spec!("Oracle.MySQLWorkbench"),
        macos: brew_cask_spec!("mysqlworkbench"),
    },
    InstallSpecEntry {
        id: "postgresql",
        windows: winget_spec!("PostgreSQL.PostgreSQL.17"),
        macos: brew_spec!("postgresql@17"),
    },
    InstallSpecEntry {
        id: "pgadmin",
        windows: winget_spec!("PostgreSQL.pgAdmin"),
        macos: brew_cask_spec!("pgadmin4"),
    },
    InstallSpecEntry {
        id: "mongodb",
        windows: winget_spec!("MongoDB.Compass.Full"),
        macos: brew_cask_spec!("mongodb-compass"),
    },
    InstallSpecEntry {
        id: "xampp",
        windows: winget_spec!("ApacheFriends.Xampp.8.2"),
        macos: brew_cask_spec!("xampp"),
    },
    InstallSpecEntry {
        id: "redis",
        windows: winget_spec!("Redis.RedisInsight"),
        macos: brew_cask_spec!("redis-insight"),
    },
    InstallSpecEntry {
        id: "wireshark",
        windows: winget_spec!("WiresharkFoundation.Wireshark"),
        macos: brew_cask_spec!("wireshark"),
    },
    InstallSpecEntry {
        id: "nmap",
        windows: winget_spec!("Insecure.Nmap"),
        macos: brew_spec!("nmap"),
    },
    InstallSpecEntry {
        id: "burpsuite",
        windows: winget_spec!("PortSwigger.BurpSuite.Community"),
        macos: brew_cask_spec!("burp-suite"),
    },
    InstallSpecEntry {
        id: "termius",
        windows: winget_spec!("Termius.Termius"),
        macos: brew_cask_spec!("termius"),
    },
    InstallSpecEntry {
        id: "filezilla",
        windows: winget_spec!("TimKosse.FileZilla.Client"),
        macos: brew_cask_spec!("filezilla"),
    },
    InstallSpecEntry {
        id: "putty",
        windows: winget_spec!("PuTTY.PuTTY"),
        macos: brew_spec!("putty"),
    },
    InstallSpecEntry {
        id: "wsl-ubuntu",
        windows: Some(PlatformInstallSpec {
            bin: "wsl",
            args: &["--install", "-d", "Ubuntu"],
        }),
        macos: None,
    },
    InstallSpecEntry {
        id: "multipass",
        windows: winget_spec!("Canonical.Multipass"),
        macos: brew_cask_spec!("multipass"),
    },
    InstallSpecEntry {
        id: "virtualbox",
        windows: winget_spec!("Oracle.VirtualBox"),
        macos: brew_cask_spec!("virtualbox"),
    },
    InstallSpecEntry {
        id: "kali-linux",
        windows: Some(PlatformInstallSpec {
            bin: "wsl",
            args: &["--install", "-d", "kali-linux"],
        }),
        macos: brew_cask_spec!("utm"),
    },
    InstallSpecEntry {
        id: "anaconda",
        windows: winget_spec!("Anaconda.Anaconda3"),
        macos: brew_cask_spec!("anaconda"),
    },
    InstallSpecEntry {
        id: "miniconda",
        windows: winget_spec!("Anaconda.Miniconda3"),
        macos: brew_cask_spec!("miniconda"),
    },
    InstallSpecEntry {
        id: "jupyter",
        windows: winget_spec!("ProjectJupyter.JupyterLab"),
        macos: brew_spec!("jupyterlab"),
    },
    InstallSpecEntry {
        id: "ollama",
        windows: winget_spec!("Ollama.Ollama"),
        macos: brew_cask_spec!("ollama"),
    },
    InstallSpecEntry {
        id: "figma",
        windows: winget_spec!("Figma.Figma"),
        macos: brew_cask_spec!("figma"),
    },
    InstallSpecEntry {
        id: "obsidian",
        windows: winget_spec!("Obsidian.Obsidian"),
        macos: brew_cask_spec!("obsidian"),
    },
    InstallSpecEntry {
        id: "notion",
        windows: winget_spec!("Notion.Notion"),
        macos: brew_cask_spec!("notion"),
    },
    InstallSpecEntry {
        id: "blender",
        windows: winget_spec!("BlenderFoundation.Blender"),
        macos: brew_cask_spec!("blender"),
    },
    InstallSpecEntry {
        id: "mysql-server",
        windows: winget_spec!("Oracle.MySQL"),
        macos: brew_spec!("mysql"),
    },
    InstallSpecEntry {
        id: "sqlite-browser",
        windows: winget_spec!("DBBrowserForSQLite.DBBrowserForSQLite"),
        macos: brew_cask_spec!("db-browser-for-sqlite"),
    },
    InstallSpecEntry {
        id: "laragon",
        windows: winget_spec!("LeNgocKhoa.Laragon"),
        macos: None,
    },
    InstallSpecEntry {
        id: "laravel-herd",
        windows: None,
        macos: brew_cask_spec!("herd"),
    },
    InstallSpecEntry {
        id: "cpp-gcc",
        windows: winget_spec!("MSYS2.MSYS2"),
        macos: brew_spec!("gcc"),
    },
    InstallSpecEntry {
        id: "dotnet-sdk",
        windows: winget_spec!("Microsoft.DotNet.SDK.8"),
        macos: brew_cask_spec!("dotnet-sdk"),
    },
    InstallSpecEntry {
        id: "visual-studio",
        windows: winget_spec!("Microsoft.VisualStudio.2022.Community"),
        macos: None,
    },
    InstallSpecEntry {
        id: "rider",
        windows: winget_spec!("JetBrains.Rider"),
        macos: brew_cask_spec!("rider"),
    },
    InstallSpecEntry {
        id: "drawio",
        windows: winget_spec!("JGraph.Draw"),
        macos: brew_cask_spec!("drawio"),
    },
    InstallSpecEntry {
        id: "windows-terminal",
        windows: winget_spec!("Microsoft.WindowsTerminal"),
        macos: None,
    },
    InstallSpecEntry {
        id: "iterm2",
        windows: None,
        macos: brew_cask_spec!("iterm2"),
    },
    InstallSpecEntry {
        id: "cursor",
        windows: winget_spec!("Anysphere.Cursor"),
        macos: brew_cask_spec!("cursor"),
    },
    InstallSpecEntry {
        id: "bruno",
        windows: winget_spec!("Bruno.Bruno"),
        macos: brew_cask_spec!("bruno"),
    },
    InstallSpecEntry {
        id: "rufus",
        windows: winget_spec!("Rufus.Rufus"),
        macos: None,
    },
    InstallSpecEntry {
        id: "balena-etcher",
        windows: winget_spec!("Balena.Etcher"),
        macos: brew_cask_spec!("balenaetcher"),
    },
    InstallSpecEntry {
        id: "arduino-ide",
        windows: winget_spec!("ArduinoSA.IDE.stable"),
        macos: brew_cask_spec!("arduino-ide"),
    },
    InstallSpecEntry {
        id: "mariadb",
        windows: winget_spec!("MariaDB.Server"),
        macos: brew_spec!("mariadb"),
    },
    InstallSpecEntry {
        id: "rust",
        windows: winget_spec!("Rustlang.Rustup"),
        macos: brew_spec!("rust"),
    },
    InstallSpecEntry {
        id: "r-lang",
        windows: winget_spec!("RProject.R"),
        macos: brew_spec!("r"),
    },
    InstallSpecEntry {
        id: "rstudio",
        windows: winget_spec!("Posit.RStudio"),
        macos: brew_cask_spec!("rstudio"),
    },
    InstallSpecEntry {
        id: "php",
        windows: winget_spec!("PHP.PHP.8.4"),
        macos: brew_spec!("php"),
    },
    InstallSpecEntry {
        id: "bun",
        windows: winget_spec!("Oven-sh.Bun"),
        macos: brew_spec!("bun"),
    },
];

/// ISO images or official portal downloads that must never be auto-installed via package manager.
pub static MANUAL_DOWNLOAD_TOOLS: &[&str] = &[
    "cisco-packet-tracer",
    "vmware-workstation-pro",
    "windows-11",
    "windows-10",
    "windows-server-2022",
    "windows-server-2025",
    "ubuntu-desktop",
    "linux-mint",
    "fedora",
    "arch-linux",
];

pub fn get_install_spec(tool_id: &str, os_key: &str) -> Option<&'static PlatformInstallSpec> {
    let entry = INSTALL_SPECS.iter().find(|spec| spec.id == tool_id)?;
    match os_key {
        "windows" => entry.windows.as_ref(),
        "macos" => entry.macos.as_ref(),
        _ => None,
    }
}

pub fn is_known_install_spec(tool_id: &str) -> bool {
    INSTALL_SPECS.iter().any(|spec| spec.id == tool_id)
}

pub fn is_manual_download_tool(tool_id: &str) -> bool {
    MANUAL_DOWNLOAD_TOOLS.contains(&tool_id)
}

/// Resolves the actual binary and arguments to run for install vs. update mode.
pub fn resolve_command_for_mode(
    spec: &PlatformInstallSpec,
    is_update: bool,
) -> (&'static str, Vec<&'static str>) {
    if !is_update {
        return (spec.bin, spec.args.to_vec());
    }

    match spec.bin {
        "winget" | "brew" if spec.args.first() == Some(&"install") => {
            let mut args = Vec::with_capacity(spec.args.len());
            args.push("upgrade");
            args.extend_from_slice(&spec.args[1..]);
            (spec.bin, args)
        }
        "wsl" => ("wsl", vec!["--update"]),
        _ => (spec.bin, spec.args.to_vec()),
    }
}

/// Resolves command arguments with an optional regex-validated winget package ID discovered
/// from a read-only `winget upgrade` scan (e.g. upgrading `OpenJS.NodeJS.24` instead of `.LTS`).
pub fn resolve_command_with_override(
    spec: &PlatformInstallSpec,
    is_update: bool,
    discovered_winget_id: Option<&str>,
) -> (&'static str, Vec<String>) {
    if is_update && spec.bin == "winget" {
        if let Some(pkg_id) = discovered_winget_id {
            if is_safe_winget_id(pkg_id) && match_winget_id_to_tool(pkg_id).is_some() {
                return (
                    "winget",
                    vec![
                        "upgrade".to_string(),
                        "-e".to_string(),
                        "--id".to_string(),
                        pkg_id.to_string(),
                        "--accept-package-agreements".to_string(),
                        "--accept-source-agreements".to_string(),
                    ],
                );
            }
        }
    }

    let (bin, args) = resolve_command_for_mode(spec, is_update);
    (bin, args.into_iter().map(|s| s.to_string()).collect())
}

pub(crate) fn is_safe_winget_id(raw_id: &str) -> bool {
    static SAFE_ID_RE: OnceLock<Regex> = OnceLock::new();
    let re = SAFE_ID_RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._+-]{1,95}$").expect("valid safe winget id regex")
    });
    re.is_match(raw_id)
}

/// Strictly maps an official winget package ID back to its MIT catalog `tool_id`.
/// Rejects all unknown / non-catalog IDs.
pub fn match_winget_id_to_tool(raw_id: &str) -> Option<&'static str> {
    if !is_safe_winget_id(raw_id) {
        return None;
    }

    // 1) Exact match against hardcoded INSTALL_SPECS winget IDs
    for spec in INSTALL_SPECS {
        if let Some(win) = &spec.windows {
            if win.bin == "winget" {
                if let Some(pos) = win.args.iter().position(|arg| *arg == "--id") {
                    if let Some(spec_id) = win.args.get(pos + 1) {
                        if spec_id.eq_ignore_ascii_case(raw_id) {
                            return Some(spec.id);
                        }
                    }
                }
            }
        }
    }

    // 2) Version-suffixed official ID families (e.g., OpenJS.NodeJS.24, Python.Python.3.15)
    static FAMILY_MATCHERS: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let families = FAMILY_MATCHERS.get_or_init(|| {
        vec![
            (Regex::new(r"(?i)^OpenJS\.NodeJS(?:\.LTS|\.\d+)?$").unwrap(), "nodejs"),
            (Regex::new(r"(?i)^Python\.Python\.3\.\d+$").unwrap(), "python"),
            (Regex::new(r"(?i)^EclipseAdoptium\.Temurin\.\d+\.JDK$").unwrap(), "java"),
            (Regex::new(r"(?i)^PostgreSQL\.PostgreSQL\.\d+$").unwrap(), "postgresql"),
            (Regex::new(r"(?i)^Microsoft\.DotNet\.SDK\.\d+$").unwrap(), "dotnet-sdk"),
            (Regex::new(r"(?i)^ApacheFriends\.Xampp\.\d+(?:\.\d+)?$").unwrap(), "xampp"),
            (Regex::new(r"(?i)^Microsoft\.VisualStudio\.\d{4}\.(?:Community|Professional|Enterprise)$").unwrap(), "visual-studio"),
            (Regex::new(r"(?i)^JetBrains\.IntelliJIDEA\.(?:Community|Ultimate)$").unwrap(), "intellij"),
            (Regex::new(r"(?i)^JetBrains\.PyCharm\.(?:Community|Professional)$").unwrap(), "pycharm"),
            (Regex::new(r"(?i)^Microsoft\.WSL$").unwrap(), "wsl-ubuntu"),
            (Regex::new(r"(?i)^PHP\.PHP(?:\.NTS)?\.\d+\.\d+$").unwrap(), "php"),
        ]
    });

    for (re, tool_id) in families {
        if re.is_match(raw_id) {
            return Some(tool_id);
        }
    }

    None
}

fn is_valid_version_token(token: &str) -> bool {
    let trimmed = token.trim();
    if trimmed.is_empty() || trimmed.len() > 48 {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(lower.as_str(), "winget" | "msstore" | "unknown") {
        return false;
    }
    trimmed.chars().any(|c| c.is_ascii_digit())
}

/// Parses read-only `winget upgrade` table output into catalog-filtered update metadata
/// plus validated version-family package ID overrides.
pub fn parse_winget_upgrade_output(
    raw_output: &str,
) -> (HashMap<String, ToolUpdateInfo>, HashMap<String, String>) {
    let mut updates: HashMap<String, ToolUpdateInfo> = HashMap::new();
    let mut discovered_ids: HashMap<String, String> = HashMap::new();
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

        // Skip separator lines from secondary tables (locale-independent: do not rely on
        // English-only footer strings like "upgrades available" to stop scanning).
        if line.len() >= 20 && line.chars().all(|c| c == '-') {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 4 {
            continue;
        }

        let mut matched: Option<(usize, &'static str)> = None;
        for (idx, tok) in tokens.iter().enumerate() {
            if idx == 0 {
                // Skip pure display-name token unless it looks like a publisher.id
                if !tok.contains('.') {
                    continue;
                }
            }
            if let Some(tool_id) = match_winget_id_to_tool(tok) {
                matched = Some((idx, tool_id));
                break;
            }
        }

        let Some((id_idx, tool_id)) = matched else {
            continue;
        };

        let (current_ver, avail_idx) = if matches!(tokens.get(id_idx + 1), Some(&"<") | Some(&">"))
            && id_idx + 3 < tokens.len()
        {
            (
                format!("{} {}", tokens[id_idx + 1], tokens[id_idx + 2]),
                id_idx + 3,
            )
        } else if id_idx + 2 < tokens.len() {
            (tokens[id_idx + 1].to_string(), id_idx + 2)
        } else {
            continue;
        };

        if current_ver.trim().eq_ignore_ascii_case("unknown") {
            continue;
        }

        let Some(available_raw) = tokens.get(avail_idx) else {
            continue;
        };
        if !is_valid_version_token(available_raw) {
            continue;
        }
        if current_ver.trim().eq_ignore_ascii_case(available_raw.trim()) {
            continue;
        }

        let clean_current: String = current_ver.chars().take(40).collect();
        let clean_available: String = available_raw.chars().take(40).collect();

        updates.insert(
            tool_id.to_string(),
            ToolUpdateInfo {
                current_version: Some(clean_current),
                available_version: clean_available,
            },
        );

        if tool_id != "wsl-ubuntu" {
            discovered_ids.insert(tool_id.to_string(), tokens[id_idx].to_string());
        }
    }

    (updates, discovered_ids)
}

fn match_brew_name_to_tool(name: &str) -> Option<&'static str> {
    let lower = name.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return None;
    }

    for spec in INSTALL_SPECS {
        if let Some(mac) = &spec.macos {
            if mac.bin == "brew" {
                if let Some(pkg) = mac.args.last() {
                    if pkg.eq_ignore_ascii_case(&lower) {
                        return Some(spec.id);
                    }
                }
            }
        }
    }

    match lower.as_str() {
        "node" | "node@20" | "node@22" | "node@24" => Some("nodejs"),
        "postgresql" | "postgresql@15" | "postgresql@16" | "postgresql@17" => Some("postgresql"),
        "php" | "php@8.2" | "php@8.3" | "php@8.4" | "php@8.5" => Some("php"),
        _ => None,
    }
}

/// Parses `brew outdated --json=v2` output and filters strictly to MIT catalog tools.
pub fn parse_brew_outdated_json(raw_json: &str) -> HashMap<String, ToolUpdateInfo> {
    let mut updates: HashMap<String, ToolUpdateInfo> = HashMap::new();
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(raw_json) else {
        return updates;
    };

    for section in ["formulae", "casks"] {
        let Some(entries) = parsed.get(section).and_then(|v| v.as_array()) else {
            continue;
        };
        for entry in entries {
            let Some(name) = entry.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(tool_id) = match_brew_name_to_tool(name) else {
                continue;
            };
            let Some(avail_raw) = entry.get("current_version").and_then(|v| v.as_str()) else {
                continue;
            };
            if !is_valid_version_token(avail_raw) {
                continue;
            }

            let installed_ver = entry
                .get("installed_versions")
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.first())
                .and_then(|v| v.as_str())
                .map(|s| s.chars().take(40).collect::<String>());

            if let Some(ref cur) = installed_ver {
                if cur.trim().eq_ignore_ascii_case(avail_raw.trim()) {
                    continue;
                }
            }

            updates.insert(
                tool_id.to_string(),
                ToolUpdateInfo {
                    current_version: installed_ver,
                    available_version: avail_raw.chars().take(40).collect(),
                },
            );
        }
    }

    updates
}

/// Performs a read-only check for available updates via `winget upgrade` / `brew outdated`.
/// Never modifies the host system and never runs a shell.
/// Returns `ok: false` with an explicit error on timeout, spawn error, or non-zero failure
/// so the frontend preserves its previous `availableUpdates` instead of clearing them.
pub async fn check_available_updates(
    state: &InstallerState,
    requested_ids: Option<Vec<String>>,
) -> UpdateCheckPayload {
    let os_key = if cfg!(target_os = "macos") {
        "macos"
    } else {
        "windows"
    };

    let mut updates: HashMap<String, ToolUpdateInfo> = HashMap::new();
    let mut ok = false;
    let mut error: Option<String> = None;

    if cfg!(target_os = "macos") {
        let mut cmd = build_installer_command("brew", &["outdated", "--json=v2"]);
        match tokio::time::timeout(Duration::from_secs(30), cmd.output()).await {
            Ok(Ok(output)) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if output.status.success() {
                    if serde_json::from_str::<serde_json::Value>(&stdout).is_ok() {
                        updates = parse_brew_outdated_json(&stdout);
                        ok = true;
                    } else {
                        error = Some("ไม่สามารถอ่านผลลัพธ์ JSON จาก Homebrew ได้".to_string());
                    }
                } else {
                    let code = output
                        .status
                        .code()
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| "unknown".to_string());
                    error = Some(format!("ตรวจสอบอัปเดต Homebrew ไม่สำเร็จ (exit code: {code})"));
                }
            }
            Ok(Err(err)) => {
                error = Some(missing_binary_hint("brew", &err));
            }
            Err(_) => {
                error = Some("ตรวจสอบอัปเดต Homebrew เกินเวลาที่กำหนด (timeout 30 วินาที)".to_string());
            }
        }
    } else {
        let mut cmd = build_installer_command(
            "winget",
            &[
                "upgrade",
                "--source",
                "winget",
                "--accept-source-agreements",
                "--disable-interactivity",
            ],
        );
        match tokio::time::timeout(Duration::from_secs(35), cmd.output()).await {
            Ok(Ok(output)) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let captured = vec![stdout.to_string(), stderr.to_string()];
                let status_code = output.status.code();
                if output.status.success()
                    || is_already_up_to_date("winget", status_code, &captured)
                    || is_winget_not_tracked("winget", status_code, &captured)
                {
                    let (parsed_updates, discovered_ids) = parse_winget_upgrade_output(&stdout);
                    state.record_discovered_winget_ids(discovered_ids);
                    updates = parsed_updates;
                    ok = true;
                } else {
                    let code = status_code
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| "unknown".to_string());
                    error = Some(format!("ตรวจสอบอัปเดต winget ไม่สำเร็จ (exit code: {code})"));
                }
            }
            Ok(Err(err)) => {
                error = Some(missing_binary_hint("winget", &err));
            }
            Err(_) => {
                error = Some("ตรวจสอบอัปเดต winget เกินเวลาที่กำหนด (timeout 35 วินาที — ลองกดตรวจสอบอีกครั้งเมื่อเครือข่ายพร้อม)".to_string());
            }
        }
    }

    if ok {
        if let Some(ids) = requested_ids {
            if !ids.is_empty() {
                let allowed: HashSet<String> = ids.into_iter().collect();
                updates.retain(|tool_id, _| allowed.contains(tool_id));
            }
        }
    }

    UpdateCheckPayload {
        ok,
        error,
        os: os_key,
        checked_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        updates,
    }
}

/// Returns true when the package manager reports the app is already at the latest version.
pub fn is_already_up_to_date(
    bin: &str,
    status_code: Option<i32>,
    captured_output: &[String],
) -> bool {
    const WINGET_UPDATE_NOT_APPLICABLE: i32 = 0x8A15_002B_u32 as i32; // -1978335189
    const WINGET_NO_APPLICABLE_UPGRADE: i32 = 0x8A15_0061_u32 as i32; // -1978335135

    if bin == "winget"
        && matches!(
            status_code,
            Some(WINGET_UPDATE_NOT_APPLICABLE) | Some(WINGET_NO_APPLICABLE_UPGRADE)
        )
    {
        return true;
    }

    let joined = captured_output.join("\n").to_ascii_lowercase();
    if joined.contains("no available upgrade found")
        || joined.contains("no newer package versions are available")
        || joined.contains("no applicable update found")
    {
        return true;
    }

    bin == "brew" && joined.contains("already installed") && joined.contains("up-to-date")
}

/// Returns true when winget cannot find a package ID in its installed database
/// (e.g., the user originally installed the tool manually via `.exe`).
pub fn is_winget_not_tracked(
    bin: &str,
    status_code: Option<i32>,
    captured_output: &[String],
) -> bool {
    const WINGET_NO_APPLICATIONS_FOUND: i32 = 0x8A15_0014_u32 as i32; // -1978335212

    if bin != "winget" {
        return false;
    }
    if status_code == Some(WINGET_NO_APPLICATIONS_FOUND) {
        return true;
    }
    captured_output
        .iter()
        .any(|line| line.to_ascii_lowercase().contains("no installed package found matching input criteria"))
}

pub(crate) fn is_brew_not_installed(bin: &str, captured_output: &[String]) -> bool {
    bin == "brew"
        && captured_output
            .iter()
            .any(|line| line.to_ascii_lowercase().contains("not installed"))
}

/// Returns true when the installer/uninstaller succeeded but Windows requests a reboot
/// (e.g. MSI `ERROR_SUCCESS_REBOOT_REQUIRED = 3010` or winget `0x8A150011`).
pub fn is_reboot_required_exit_code(bin: &str, status_code: Option<i32>) -> bool {
    const ERROR_SUCCESS_REBOOT_REQUIRED: i32 = 3010;
    const WINGET_REBOOT_REQUIRED_FOR_INSTALL: i32 = 0x8A15_0011_u32 as i32; // -1978335215
    const WINGET_REBOOT_INITIATED: i32 = 0x8A15_0012_u32 as i32; // -1978335214

    bin == "winget"
        && matches!(
            status_code,
            Some(ERROR_SUCCESS_REBOOT_REQUIRED)
                | Some(WINGET_REBOOT_REQUIRED_FOR_INSTALL)
                | Some(WINGET_REBOOT_INITIATED)
        )
}

/// Translates common Windows / winget / MSI exit codes into clear Thai guidance for students.
pub fn describe_installer_exit_code(
    bin: &str,
    status_code: Option<i32>,
    action_verb: &str,
) -> String {
    const ERROR_CANCELLED: i32 = 1223;
    const ERROR_INSTALL_USEREXIT: i32 = 1602;
    const ERROR_INSTALL_FAILURE: i32 = 1603;
    const ERROR_INSTALL_ALREADY_RUNNING: i32 = 1618;
    const WINGET_INSTALLER_ABORTED: i32 = 0x8A15_0010_u32 as i32; // -1978335216
    const WINGET_HASH_MISMATCH: i32 = 0x8A15_0019_u32 as i32; // -1978335207
    const WINGET_NO_NETWORK: i32 = 0x8A15_000E_u32 as i32; // -1978335218
    const WINGET_INSTALL_IN_PROGRESS: i32 = 0x8A15_002D_u32 as i32; // -1978335187
    const WINGET_PACKAGE_IN_USE: i32 = 0x8A15_0039_u32 as i32; // -1978335175
    const WINGET_ELEVATION_REQUIRED: i32 = 0x8A15_0056_u32 as i32; // -1978335146
    const WINHTTP_NAME_NOT_RESOLVED: i32 = 0x8007_2EE7_u32 as i32; // -2147012889

    if bin == "winget" {
        match status_code {
            Some(ERROR_CANCELLED | ERROR_INSTALL_USEREXIT | WINGET_INSTALLER_ABORTED) => {
                return format!("การ{action_verb}ถูกยกเลิก (ผู้ใช้กดปฏิเสธหน้าต่างสิทธิ์ผู้ดูแลระบบ UAC หรือปิดตัวติดตั้ง)");
            }
            Some(WINGET_ELEVATION_REQUIRED) => {
                return format!("การ{action_verb}จำเป็นต้องใช้สิทธิ์ผู้ดูแลระบบ (Administrator) กรุณากดยืนยันหน้าต่าง UAC");
            }
            Some(WINGET_HASH_MISMATCH) => {
                return "ตรวจสอบ Hash ของไฟล์ติดตั้งไม่ผ่าน (เซิร์ฟเวอร์ต้นทางอาจกำลังอัปเดตเวอร์ชันใหม่ กรุณาลองใหม่ภายหลังหรือดาวน์โหลดเอง)".to_string();
            }
            Some(WINGET_NO_NETWORK | WINHTTP_NAME_NOT_RESOLVED) => {
                return "ไม่สามารถเชื่อมต่ออินเทอร์เน็ตหรือคลังแพ็กเกจได้ กรุณาตรวจสอบเครือข่ายแล้วลองใหม่".to_string();
            }
            Some(ERROR_INSTALL_ALREADY_RUNNING | WINGET_INSTALL_IN_PROGRESS) => {
                return "มีตัวติดตั้ง Windows Installer อื่นกำลังทำงานอยู่ในระบบ กรุณารอสักครู่แล้วลองใหม่".to_string();
            }
            Some(ERROR_INSTALL_FAILURE | WINGET_PACKAGE_IN_USE) => {
                return format!("การ{action_verb}ไม่สำเร็จ (อาจมีโปรแกรมดังกล่าวเปิดใช้งานค้างอยู่ กรุณาปิดโปรแกรมนั้นก่อนแล้วลองใหม่)");
            }
            _ => {}
        }
    }

    let code_label = status_code
        .map(|c| c.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    format!("การ{action_verb}สิ้นสุดด้วยรหัสสถานะ {code_label}")
}

/// Thread-safe singleton state tracking active native install execution and cancellation.
pub struct InstallerState {
    pub(crate) is_running: AtomicBool,
    pub(crate) is_cancelled: AtomicBool,
    pub(crate) active_pid: Mutex<Option<u32>>,
    discovered_winget_ids: Mutex<HashMap<String, String>>,
    pub(crate) cancel_tx: watch::Sender<u64>,
}

impl Default for InstallerState {
    fn default() -> Self {
        Self::new()
    }
}

impl InstallerState {
    pub fn new() -> Self {
        let (cancel_tx, _) = watch::channel(0u64);
        Self {
            is_running: AtomicBool::new(false),
            is_cancelled: AtomicBool::new(false),
            active_pid: Mutex::new(None),
            discovered_winget_ids: Mutex::new(HashMap::new()),
            cancel_tx,
        }
    }

    pub fn record_discovered_winget_ids(&self, map: HashMap<String, String>) {
        if let Ok(mut slot) = self.discovered_winget_ids.lock() {
            *slot = map;
        }
    }

    pub fn get_discovered_winget_id(&self, tool_id: &str) -> Option<String> {
        self.discovered_winget_ids
            .lock()
            .ok()
            .and_then(|slot| slot.get(tool_id).cloned())
    }

    pub fn cancel(&self) -> CancelInstallResult {
        self.is_cancelled.store(true, Ordering::SeqCst);
        self.cancel_tx.send_modify(|seq| *seq = seq.wrapping_add(1));

        let pid = self.active_pid.lock().ok().and_then(|mut slot| slot.take());
        let was_running = self.is_running.load(Ordering::SeqCst);

        if let Some(pid) = pid {
            terminate_process_tree(pid);
            return CancelInstallResult { cancelled: true };
        }

        CancelInstallResult {
            cancelled: was_running,
        }
    }
}

pub(crate) struct RunningJobGuard<'a> {
    pub(crate) state: &'a InstallerState,
}

impl Drop for RunningJobGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.state.active_pid.lock() {
            *slot = None;
        }
        self.state.is_running.store(false, Ordering::SeqCst);
    }
}

#[cfg(windows)]
pub(crate) fn terminate_process_tree(pid: u32) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn();
}

#[cfg(not(windows))]
pub(crate) fn terminate_process_tree(pid: u32) {
    // Commands spawned on Unix use `process_group(0)` so PGID == PID.
    // Signal the entire process group (e.g. `brew` + child `curl`/`ruby`) cleanly without any shell.
    let pgid = format!("-{pid}");
    let _ = std::process::Command::new("kill")
        .args(["-TERM", &pgid])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub(crate) fn build_installer_command(bin: &str, args: &[&str]) -> TokioCommand {
    let mut std_cmd = std::process::Command::new(bin);
    std_cmd
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        std_cmd.process_group(0);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std_cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

        // Ensure WinGet portable shims are visible even if installed after app launch
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let winget_links = format!(r"{local_app_data}\Microsoft\WinGet\Links");
            let current_path = std::env::var("PATH").unwrap_or_default();
            if !current_path
                .to_ascii_lowercase()
                .contains(&winget_links.to_ascii_lowercase())
            {
                std_cmd.env("PATH", format!("{winget_links};{current_path}"));
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let current_path = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".into());
        std_cmd.env("PATH", format!("/opt/homebrew/bin:/usr/local/bin:{current_path}"));
    }

    let mut cmd = TokioCommand::from(std_cmd);
    cmd.kill_on_drop(true);
    cmd
}

fn missing_binary_hint(bin: &str, err: &std::io::Error) -> String {
    match bin {
        "brew" => "ไม่พบ Homebrew ในเครื่อง กรุณาติดตั้ง Homebrew ก่อนใช้งาน One-Click Install".to_string(),
        "winget" => "ไม่พบ winget (App Installer) ในเครื่อง กรุณาอัปเดต App Installer จาก Microsoft Store".to_string(),
        _ => format!("ไม่พบคำสั่ง {bin} ({err})"),
    }
}

pub(crate) fn strip_terminal_sequences(raw: &str) -> String {
    static OSC_RE: OnceLock<Regex> = OnceLock::new();
    static CSI_RE: OnceLock<Regex> = OnceLock::new();

    let no_nulls = raw.replace('\0', "");
    let osc_re = OSC_RE.get_or_init(|| Regex::new(r"\x1B\][^\x07]*\x07").expect("valid OSC regex"));
    let csi_re =
        CSI_RE.get_or_init(|| Regex::new(r"\x1B\[[0-9;?]*[ -/]*[@-~]").expect("valid CSI regex"));

    let without_osc = osc_re.replace_all(&no_nulls, "");
    let without_csi = csi_re.replace_all(&without_osc, "");
    without_csi.trim().to_string()
}

fn byte_unit_factor(unit: &str) -> f64 {
    match unit.to_ascii_lowercase().as_str() {
        "b" => 1.0,
        "kb" => 1_000.0,
        "kib" => 1_024.0,
        "mb" => 1_000_000.0,
        "mib" => 1_048_576.0,
        "gb" => 1_000_000_000.0,
        "gib" => 1_073_741_824.0,
        _ => 1.0,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedOutputProgress {
    clean_line: String,
    progress: u8,
    phase: &'static str,
    transferred_text: Option<String>,
    is_progress_only: bool,
    has_real_download_metric: bool,
    download_metric_progress: Option<u8>,
}

/// Computes an honest error progress percentage reflecting actual transferred bytes/phase,
/// preventing a failed install/uninstall from sticking at a misleading 98-99% red bar.
pub(crate) fn compute_error_progress(
    current_progress: u8,
    current_phase: &str,
    last_real_download_progress: Option<u8>,
) -> u8 {
    match current_phase {
        "preparing" | "queued" => current_progress.min(15),
        "downloading" | "verifying" => last_real_download_progress
            .unwrap_or_else(|| current_progress.min(72))
            .min(72),
        "installing" => last_real_download_progress
            .map(|dl| current_progress.min(85).max(dl))
            .unwrap_or_else(|| current_progress.min(85)),
        "uninstalling" => current_progress.min(75),
        "cleaning" => current_progress.min(90),
        "completed" => last_real_download_progress.unwrap_or(72).min(85),
        _ => current_progress.min(85),
    }
}

fn phase_status_message(phase: &'static str, action_label: &str) -> &'static str {
    if action_label == "uninstall" {
        return match phase {
            "preparing" => "กำลังเตรียมถอนการติดตั้ง...",
            "uninstalling" => "กำลังถอนการติดตั้งโปรแกรม...",
            "cleaning" => "กำลังล้างไฟล์ตกค้างและแคช...",
            "completed" => "ถอนการติดตั้งเรียบร้อยแล้ว",
            "failed" => "ถอนการติดตั้งไม่สำเร็จ",
            "cancelled" => "ยกเลิกการถอนการติดตั้งแล้ว",
            _ => "กำลังดำเนินการ...",
        };
    }

    if action_label == "update" {
        return match phase {
            "preparing" => "กำลังตรวจสอบอัปเดต...",
            "downloading" => "กำลังดาวน์โหลดอัปเดต...",
            "verifying" => "กำลังตรวจสอบความถูกต้องของไฟล์...",
            "installing" => "กำลังอัปเดตลงเครื่อง...",
            "completed" => "อัปเดตเรียบร้อยแล้ว",
            "failed" => "อัปเดตไม่สำเร็จ",
            "cancelled" => "ยกเลิกการอัปเดตแล้ว",
            _ => "กำลังดำเนินการ...",
        };
    }

    match phase {
        "preparing" => "กำลังเตรียมการติดตั้ง...",
        "downloading" => "กำลังดาวน์โหลดไฟล์ติดตั้ง...",
        "verifying" => "กำลังตรวจสอบความถูกต้องของไฟล์...",
        "installing" => "กำลังติดตั้งลงเครื่อง...",
        "completed" => "ติดตั้งเรียบร้อยแล้ว",
        "failed" => "ติดตั้งไม่สำเร็จ",
        "cancelled" => "ยกเลิกการติดตั้งแล้ว",
        _ => "กำลังดำเนินการ...",
    }
}

fn parse_installer_output_line(
    raw: &str,
    prev_progress: u8,
    prev_phase: &'static str,
) -> Option<ParsedOutputProgress> {
    static BYTE_RATIO_RE: OnceLock<Regex> = OnceLock::new();
    static PERCENT_RE: OnceLock<Regex> = OnceLock::new();
    static BAR_ONLY_RE: OnceLock<Regex> = OnceLock::new();

    let clean_line = strip_terminal_sequences(raw);
    if clean_line.is_empty() || matches!(clean_line.as_str(), "-" | "\\" | "|" | "/") {
        return None;
    }

    let byte_ratio_re = BYTE_RATIO_RE.get_or_init(|| {
        Regex::new(r"(?i)(\d+(?:\.\d+)?)\s*(B|KB|KiB|MB|MiB|GB|GiB)\s*/\s*(\d+(?:\.\d+)?)\s*(B|KB|KiB|MB|MiB|GB|GiB)")
            .expect("valid byte ratio regex")
    });
    let percent_re =
        PERCENT_RE.get_or_init(|| Regex::new(r"(\d{1,3}(?:\.\d+)?)\s*%").expect("valid pct regex"));
    let bar_only_re = BAR_ONLY_RE.get_or_init(|| {
        Regex::new(r"^[\s#█░▒▓■□▪▫▬=><\-_|\\/\[\]().,:%0-9]+$").expect("valid bar regex")
    });

    let mut next_phase = prev_phase;
    let mut candidate = prev_progress as f64;
    let mut transferred_text = None;
    let mut is_progress_only = false;
    let mut has_real_download_metric = false;
    let mut download_metric_progress = None;

    if let Some(caps) = byte_ratio_re.captures(&clean_line) {
        let cur_val = caps[1].parse::<f64>().unwrap_or(0.0);
        let cur_unit = &caps[2];
        let tot_val = caps[3].parse::<f64>().unwrap_or(0.0);
        let tot_unit = &caps[4];
        let total_bytes = tot_val * byte_unit_factor(tot_unit);

        if total_bytes > 0.0 {
            let ratio = ((cur_val * byte_unit_factor(cur_unit)) / total_bytes).clamp(0.0, 1.0);
            let dl_pct = (10.0 + ratio * 62.0).round().clamp(10.0, 72.0) as u8;
            candidate = dl_pct as f64;
            next_phase = if matches!(prev_phase, "verifying" | "installing") {
                prev_phase
            } else {
                "downloading"
            };
            transferred_text = Some(format!("{} {} / {} {}", &caps[1], cur_unit, &caps[3], tot_unit));
            is_progress_only = true;
            has_real_download_metric = true;
            download_metric_progress = Some(dl_pct);
        }
    } else if let Some(caps) = percent_re.captures(&clean_line) {
        let pct = caps[1].parse::<f64>().unwrap_or(-1.0);
        if (0.0..=100.0).contains(&pct) {
            let ratio = pct / 100.0;
            if prev_phase == "installing" {
                candidate = 75.0 + ratio * 20.0;
                next_phase = "installing";
            } else {
                let dl_pct = (10.0 + ratio * 62.0).round().clamp(10.0, 72.0) as u8;
                candidate = dl_pct as f64;
                next_phase = if prev_phase == "verifying" {
                    "verifying"
                } else {
                    "downloading"
                };
                download_metric_progress = Some(dl_pct);
            }
            has_real_download_metric = true;
            let without_pct = percent_re.replace_all(&clean_line, "");
            is_progress_only = bar_only_re.is_match(&clean_line) || without_pct.trim().len() <= 16;
        }
    }

    let lower = clean_line.to_ascii_lowercase();
    let is_upgrade_already_installed_notice = lower.contains("trying to upgrade")
        || lower.contains("found an existing")
        || lower.contains("found existing")
        || lower.contains("cannot")
        || lower.contains("error")
        || lower.contains("fail");
    let is_explicit_error_line = lower.contains("installer hash does not match")
        || lower.contains("download failed")
        || lower.contains("installer failed")
        || lower.contains("installation failed")
        || lower.contains("failed with exit code");

    if is_explicit_error_line {
        // Do not advance progress on explicit installer failure lines.
        candidate = prev_progress as f64;
    } else if lower.contains("successfully uninstalled") {
        candidate = candidate.max(78.0);
        next_phase = "uninstalling";
    } else if lower.contains("starting package uninstall")
        || lower.contains("uninstalling")
        || lower.contains("removing ")
    {
        candidate = candidate.max(32.0);
        if !matches!(next_phase, "cleaning" | "completed") {
            next_phase = "uninstalling";
        }
    } else if lower.contains("successfully installed")
        || lower.contains("was successfully installed")
        || (lower.contains("already installed") && !is_upgrade_already_installed_notice)
    {
        candidate = candidate.max(98.0);
        next_phase = "completed";
    } else if lower.contains("starting package install")
        || lower.contains("installing")
        || lower.contains("pouring")
        || lower.contains("moving app")
        || lower.contains("linking")
        || lower.contains("running installer")
    {
        candidate = candidate.max(82.0);
        next_phase = "installing";
    } else if lower.contains("verified installer hash")
        || lower.contains("verifying")
        || lower.contains("checksum")
    {
        candidate = candidate.max(74.0);
        next_phase = "verifying";
    } else if lower.contains("downloading ") || lower.contains("retrieving ") {
        candidate = candidate.max(12.0);
        if matches!(next_phase, "queued" | "preparing") {
            next_phase = "downloading";
        }
    } else if lower.contains("found ") || lower.contains("fetching ") || lower.contains("checking ")
    {
        candidate = candidate.max(8.0);
        if next_phase == "queued" {
            next_phase = "preparing";
        }
    }

    let phase_ceiling: u8 = if next_phase == "completed" { 98 } else { 95 };
    let clamped = (candidate.round() as u8)
        .max(prev_progress)
        .min(phase_ceiling);

    Some(ParsedOutputProgress {
        clean_line,
        progress: clamped,
        phase: next_phase,
        transferred_text,
        is_progress_only,
        has_real_download_metric,
        download_metric_progress,
    })
}

fn sanitize_log_line(raw: &str) -> Option<String> {
    let cleaned = strip_terminal_sequences(raw);
    if cleaned.is_empty() {
        return None;
    }
    if matches!(cleaned.as_str(), "-" | "\\" | "|" | "/") {
        return None;
    }
    Some(cleaned.chars().take(180).collect::<String>())
}

/// Decodes streaming UTF-8 bytes across arbitrary chunk boundaries without corrupting
/// multi-byte characters (such as Thai text or `█` progress blocks) split across 4 KB reads.
pub(crate) fn decode_utf8_incremental(carry: &mut Vec<u8>, chunk: &[u8], out: &mut String) {
    carry.extend_from_slice(chunk);
    loop {
        match std::str::from_utf8(carry) {
            Ok(valid) => {
                out.push_str(valid);
                carry.clear();
                break;
            }
            Err(err) => {
                let valid_up_to = err.valid_up_to();
                if valid_up_to > 0 {
                    if let Ok(valid) = std::str::from_utf8(&carry[..valid_up_to]) {
                        out.push_str(valid);
                    }
                }
                if let Some(error_len) = err.error_len() {
                    out.push('\u{FFFD}');
                    carry.drain(..valid_up_to + error_len);
                } else {
                    if valid_up_to > 0 {
                        carry.drain(..valid_up_to);
                    }
                    break;
                }
            }
        }
    }
}

pub(crate) fn flush_utf8_carry(carry: &mut Vec<u8>, out: &mut String) {
    if !carry.is_empty() {
        out.push_str(&String::from_utf8_lossy(carry));
        carry.clear();
    }
}

fn spawn_stream_reader<R>(mut reader: R, tx: mpsc::UnboundedSender<String>)
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut buf = [0u8; 4096];
        let mut utf8_carry: Vec<u8> = Vec::with_capacity(8);
        let mut pending = String::new();

        loop {
            match reader.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    decode_utf8_incremental(&mut utf8_carry, &buf[..n], &mut pending);

                    let mut last_idx = 0;
                    for (idx, ch) in pending.char_indices() {
                        if ch == '\n' || ch == '\r' {
                            if let Some(clean) = sanitize_log_line(&pending[last_idx..idx]) {
                                let _ = tx.send(clean);
                            }
                            last_idx = idx + ch.len_utf8();
                        }
                    }

                    if last_idx > 0 {
                        pending.drain(..last_idx);
                    }
                    if pending.len() > 1024 {
                        if let Some(clean) = sanitize_log_line(&pending) {
                            let _ = tx.send(clean);
                        }
                        pending.clear();
                    }
                }
                Err(_) => break,
            }
        }

        flush_utf8_carry(&mut utf8_carry, &mut pending);
        if let Some(clean) = sanitize_log_line(&pending) {
            let _ = tx.send(clean);
        }
    });
}

enum SingleInstallOutcome {
    Success,
    Cancelled,
    Failed(String),
}

/// Maximum wall-clock time allowed for a single native install/update/uninstall subprocess
/// to prevent hidden UAC or NSIS prompts from locking `InstallerState.is_running` forever.
pub(crate) const COMMAND_OVERALL_TIMEOUT: Duration = Duration::from_secs(20 * 60);

pub(crate) struct CommandRunResult {
    pub(crate) exit_status: std::io::Result<std::process::ExitStatus>,
    pub(crate) cancelled_now: bool,
    pub(crate) timed_out: bool,
    pub(crate) captured_lines: Vec<String>,
    pub(crate) spawn_error: Option<String>,
    pub(crate) last_real_download_progress: Option<u8>,
}

async fn kill_and_reap_child(child: &mut tokio::process::Child) -> std::io::Result<std::process::ExitStatus> {
    if let Some(pid) = child.id() {
        terminate_process_tree(pid);
    }
    let _ = child.kill().await;
    match tokio::time::timeout(Duration::from_secs(5), child.wait()).await {
        Ok(res) => res,
        Err(_) => Err(std::io::Error::new(
            ErrorKind::TimedOut,
            "timed out waiting for terminated child process to exit",
        )),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn execute_streaming_command<F>(
    state: &InstallerState,
    job_id: &str,
    tool_id: &str,
    action_label: &'static str,
    is_update: bool,
    index: usize,
    total: usize,
    bin: &'static str,
    args: &[&str],
    current_progress: &mut u8,
    current_phase: &mut &'static str,
    last_transferred: &mut Option<String>,
    saw_real_download_metric: &mut bool,
    on_progress: &mut F,
) -> CommandRunResult
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
    execute_streaming_command_with_timeout(
        state,
        job_id,
        tool_id,
        action_label,
        is_update,
        index,
        total,
        bin,
        args,
        COMMAND_OVERALL_TIMEOUT,
        current_progress,
        current_phase,
        last_transferred,
        saw_real_download_metric,
        on_progress,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn execute_streaming_command_with_timeout<F>(
    state: &InstallerState,
    job_id: &str,
    tool_id: &str,
    action_label: &'static str,
    _is_update: bool,
    index: usize,
    total: usize,
    bin: &'static str,
    args: &[&str],
    overall_timeout: Duration,
    current_progress: &mut u8,
    current_phase: &mut &'static str,
    last_transferred: &mut Option<String>,
    saw_real_download_metric: &mut bool,
    on_progress: &mut F,
) -> CommandRunResult
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
    let mut last_update_at = Instant::now();
    let mut cancel_rx = state.cancel_tx.subscribe();

    // Prevent cancel race condition: if cancel arrived before subscribe(), abort before spawn().
    if state.is_cancelled.load(Ordering::SeqCst) {
        return CommandRunResult {
            exit_status: Err(std::io::Error::new(ErrorKind::Interrupted, "cancelled")),
            cancelled_now: true,
            timed_out: false,
            captured_lines: Vec::new(),
            spawn_error: None,
            last_real_download_progress: None,
        };
    }

    let mut cmd = build_installer_command(bin, args);
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            let msg = if err.kind() == ErrorKind::NotFound {
                missing_binary_hint(bin, &err)
            } else {
                format!("ไม่สามารถเรียกใช้งาน {bin} ได้ ({err})")
            };
            return CommandRunResult {
                exit_status: Err(err),
                cancelled_now: false,
                timed_out: false,
                captured_lines: Vec::new(),
                spawn_error: Some(msg),
                last_real_download_progress: None,
            };
        }
    };

    if let Ok(mut slot) = state.active_pid.lock() {
        *slot = child.id();
    }

    // Re-check cancel right after publishing active_pid in case cancel() ran mid-spawn.
    if state.is_cancelled.load(Ordering::SeqCst) {
        let exit_status = kill_and_reap_child(&mut child).await;
        if let Ok(mut slot) = state.active_pid.lock() {
            *slot = None;
        }
        return CommandRunResult {
            exit_status,
            cancelled_now: true,
            timed_out: false,
            captured_lines: Vec::new(),
            spawn_error: None,
            last_real_download_progress: None,
        };
    }

    let (log_tx, mut log_rx) = mpsc::unbounded_channel::<String>();
    if let Some(stdout) = child.stdout.take() {
        spawn_stream_reader(stdout, log_tx.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_stream_reader(stderr, log_tx.clone());
    }
    drop(log_tx);

    let mut heartbeat = tokio::time::interval(Duration::from_millis(1200));
    // Consume initial immediate tick so nudges happen only during quiet phases.
    heartbeat.tick().await;

    let deadline = tokio::time::sleep(overall_timeout);
    tokio::pin!(deadline);

    let mut captured_lines: Vec<String> = Vec::new();
    let mut last_real_download_progress: Option<u8> = None;
    let record_line = |clean: &str, captured: &mut Vec<String>| {
        if captured.len() >= 120 {
            captured.remove(0);
        }
        captured.push(clean.to_string());
    };

    let handle_output_line = |line: String,
                                  current_progress: &mut u8,
                                  current_phase: &mut &'static str,
                                  last_transferred: &mut Option<String>,
                                  saw_real_download_metric: &mut bool,
                                  last_real_download_progress: &mut Option<u8>,
                                  last_update_at: &mut Instant,
                                  captured_lines: &mut Vec<String>,
                                  on_progress: &mut F| {
        if let Some(parsed) =
            parse_installer_output_line(&line, *current_progress, current_phase)
        {
            if !parsed.is_progress_only {
                record_line(&parsed.clean_line, captured_lines);
            }

            let phase_changed = parsed.phase != *current_phase;
            let progress_changed = parsed.progress != *current_progress;
            let transferred_changed =
                parsed.transferred_text.is_some() && parsed.transferred_text != *last_transferred;

            *current_progress = parsed.progress;
            *current_phase = parsed.phase;
            if let Some(ref tx) = parsed.transferred_text {
                *last_transferred = Some(tx.clone());
            }
            if parsed.has_real_download_metric {
                *saw_real_download_metric = true;
            }
            if let Some(dl_p) = parsed.download_metric_progress {
                *last_real_download_progress = Some(
                    last_real_download_progress
                        .map(|prev| prev.max(dl_p))
                        .unwrap_or(dl_p),
                );
            }
            *last_update_at = Instant::now();

            if parsed.is_progress_only {
                if progress_changed || phase_changed || transferred_changed {
                    on_progress(NativeInstallProgressEvent {
                        job_id: job_id.to_string(),
                        tool_id: tool_id.to_string(),
                        action: Some(action_label),
                        index,
                        total,
                        status: "running",
                        message: if phase_changed {
                            Some(phase_status_message(current_phase, action_label).to_string())
                        } else {
                            None
                        },
                        log_line: None,
                        progress: Some(*current_progress),
                        phase: Some(*current_phase),
                        transferred_text: last_transferred.clone(),
                    });
                }
            } else {
                on_progress(NativeInstallProgressEvent {
                    job_id: job_id.to_string(),
                    tool_id: tool_id.to_string(),
                    action: Some(action_label),
                    index,
                    total,
                    status: "running",
                    message: if phase_changed {
                        Some(phase_status_message(current_phase, action_label).to_string())
                    } else {
                        None
                    },
                    log_line: Some(parsed.clean_line),
                    progress: Some(*current_progress),
                    phase: Some(*current_phase),
                    transferred_text: last_transferred.clone(),
                });
            }
        }
    };

    let mut cancelled_now = false;
    let mut timed_out = false;
    let exit_status = loop {
        tokio::select! {
            biased;
            _ = cancel_rx.changed() => {
                cancelled_now = true;
                break kill_and_reap_child(&mut child).await;
            }
            _ = &mut deadline => {
                timed_out = true;
                break kill_and_reap_child(&mut child).await;
            }
            maybe_line = log_rx.recv() => {
                if let Some(line) = maybe_line {
                    handle_output_line(
                        line,
                        current_progress,
                        current_phase,
                        last_transferred,
                        saw_real_download_metric,
                        &mut last_real_download_progress,
                        &mut last_update_at,
                        &mut captured_lines,
                        on_progress,
                    );
                } else {
                    break tokio::select! {
                        biased;
                        _ = cancel_rx.changed() => {
                            cancelled_now = true;
                            kill_and_reap_child(&mut child).await
                        }
                        _ = &mut deadline => {
                            timed_out = true;
                            kill_and_reap_child(&mut child).await
                        }
                        status = child.wait() => status,
                    };
                }
            }
            _ = heartbeat.tick() => {
                if last_update_at.elapsed() >= Duration::from_millis(2500) {
                    let cap = match *current_phase {
                        "preparing" => 15,
                        "uninstalling" => 70,
                        "downloading" => {
                            if *saw_real_download_metric {
                                *current_progress
                            } else {
                                68
                            }
                        }
                        "verifying" => 78,
                        "installing" => 95,
                        _ => *current_progress,
                    };
                    if *current_progress < cap {
                        *current_progress = (*current_progress + 1).min(cap);
                        on_progress(NativeInstallProgressEvent {
                            job_id: job_id.to_string(),
                            tool_id: tool_id.to_string(),
                            action: Some(action_label),
                            index,
                            total,
                            status: "running",
                            message: None,
                            log_line: None,
                            progress: Some(*current_progress),
                            phase: Some(*current_phase),
                            transferred_text: last_transferred.clone(),
                        });
                    }
                }
            }
        }
    };

    while let Ok(line) = log_rx.try_recv() {
        handle_output_line(
            line,
            current_progress,
            current_phase,
            last_transferred,
            saw_real_download_metric,
            &mut last_real_download_progress,
            &mut last_update_at,
            &mut captured_lines,
            on_progress,
        );
    }

    if let Ok(mut slot) = state.active_pid.lock() {
        *slot = None;
    }

    CommandRunResult {
        exit_status,
        cancelled_now,
        timed_out,
        captured_lines,
        spawn_error: None,
        last_real_download_progress,
    }
}

async fn run_single_install<F>(
    state: &InstallerState,
    job_id: &str,
    tool_id: &str,
    is_update: bool,
    index: usize,
    total: usize,
    on_progress: &mut F,
) -> SingleInstallOutcome
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
    let action_label = if is_update { "update" } else { "install" };
    let os_key = if cfg!(target_os = "macos") {
        "macos"
    } else {
        "windows"
    };

    let Some(spec) = get_install_spec(tool_id, os_key) else {
        let error = if is_manual_download_tool(tool_id) {
            format!(
                "รายการ \"{tool_id}\" เป็นไฟล์ ISO หรือต้องดาวน์โหลดจากเว็บไซต์ทางการโดยตรง กรุณากดปุ่มดาวน์โหลดในหน้ารายละเอียด"
            )
        } else if is_known_install_spec(tool_id) {
            format!(
                "โปรแกรม \"{tool_id}\" ไม่รองรับการ{}อัตโนมัติบนระบบปฏิบัติการนี้ กรุณาดูรายละเอียดหรือดาวน์โหลดเองในหน้าโปรแกรม",
                if is_update { "อัปเดต" } else { "ติดตั้ง" }
            )
        } else {
            format!("ไม่พบคำสั่งติดตั้งที่รองรับสำหรับโปรแกรมรหัส \"{tool_id}\"")
        };
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            action: Some(action_label),
            index,
            total,
            status: "error",
            message: Some(error.clone()),
            log_line: None,
            progress: Some(0),
            phase: Some("failed"),
            transferred_text: None,
        });
        return SingleInstallOutcome::Failed(error);
    };

    let discovered_id = if is_update {
        state.get_discovered_winget_id(tool_id)
    } else {
        None
    };
    let (bin, args_owned) = resolve_command_with_override(spec, is_update, discovered_id.as_deref());
    let arg_refs: Vec<&str> = args_owned.iter().map(String::as_str).collect();
    let cmd_preview = format!("{bin} {}", arg_refs.join(" "));
    let mut current_progress: u8 = 4;
    let mut current_phase: &'static str = "preparing";
    let mut last_transferred: Option<String> = None;
    let mut saw_real_download_metric = false;

    on_progress(NativeInstallProgressEvent {
        job_id: job_id.to_string(),
        tool_id: tool_id.to_string(),
        action: Some(action_label),
        index,
        total,
        status: "starting",
        message: Some(format!(
            "{} ({cmd_preview})",
            if is_update {
                "กำลังเริ่มอัปเดต"
            } else {
                "กำลังเริ่มติดตั้ง"
            }
        )),
        log_line: Some(format!("$ {cmd_preview}")),
        progress: Some(current_progress),
        phase: Some(current_phase),
        transferred_text: None,
    });

    let mut run_result = execute_streaming_command(
        state,
        job_id,
        tool_id,
        action_label,
        is_update,
        index,
        total,
        bin,
        &arg_refs,
        &mut current_progress,
        &mut current_phase,
        &mut last_transferred,
        &mut saw_real_download_metric,
        on_progress,
    )
    .await;

    if let Some(msg) = run_result.spawn_error {
        let err_progress = compute_error_progress(
            current_progress,
            current_phase,
            run_result.last_real_download_progress,
        );
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            action: Some(action_label),
            index,
            total,
            status: "error",
            message: Some(msg.clone()),
            log_line: None,
            progress: Some(err_progress),
            phase: Some("failed"),
            transferred_text: last_transferred,
        });
        return SingleInstallOutcome::Failed(msg);
    }

    if run_result.cancelled_now || state.is_cancelled.load(Ordering::SeqCst) {
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            action: Some(action_label),
            index,
            total,
            status: "cancelled",
            message: Some(
                if is_update {
                    "ยกเลิกการอัปเดตแล้ว"
                } else {
                    "ยกเลิกการติดตั้งแล้ว"
                }
                .to_string(),
            ),
            log_line: None,
            progress: Some(current_progress),
            phase: Some("cancelled"),
            transferred_text: last_transferred,
        });
        return SingleInstallOutcome::Cancelled;
    }

    if run_result.timed_out {
        let err_progress = compute_error_progress(
            current_progress,
            current_phase,
            run_result.last_real_download_progress,
        );
        let msg = format!(
            "การ{}ใช้เวลานานเกินกำหนดและถูกหยุดอัตโนมัติ (อาจมีหน้าต่าง UAC หรือตัวติดตั้งรอการกดยืนยันซ่อนอยู่)",
            if is_update { "อัปเดต" } else { "ติดตั้ง" }
        );
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            action: Some(action_label),
            index,
            total,
            status: "error",
            message: Some(msg.clone()),
            log_line: None,
            progress: Some(err_progress),
            phase: Some("failed"),
            transferred_text: last_transferred,
        });
        return SingleInstallOutcome::Failed(msg);
    }

    // Fallback: if winget upgrade cannot find the app in winget's DB (e.g. installed manually via .exe),
    // automatically run `winget install` to pull/register the latest version cleanly.
    let first_code = run_result.exit_status.as_ref().ok().and_then(|s| s.code());
    if is_update
        && run_result.exit_status.as_ref().map(|s| !s.success()).unwrap_or(false)
        && is_winget_not_tracked(bin, first_code, &run_result.captured_lines)
    {
        let fallback_preview = format!("{} {}", spec.bin, spec.args.join(" "));
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            action: Some(action_label),
            index,
            total,
            status: "running",
            message: Some("กำลังติดตั้งเวอร์ชันล่าสุดผ่าน winget...".to_string()),
            log_line: Some(format!(
                "ไม่พบแพ็กเกจในฐานข้อมูล winget — กำลังติดตั้งเวอร์ชันล่าสุดทับแทน ($ {fallback_preview})"
            )),
            progress: Some(current_progress),
            phase: Some("preparing"),
            transferred_text: last_transferred.clone(),
        });

        run_result = execute_streaming_command(
            state,
            job_id,
            tool_id,
            action_label,
            is_update,
            index,
            total,
            spec.bin,
            spec.args,
            &mut current_progress,
            &mut current_phase,
            &mut last_transferred,
            &mut saw_real_download_metric,
            on_progress,
        )
        .await;

        if let Some(msg) = run_result.spawn_error {
            let err_progress = compute_error_progress(
                current_progress,
                current_phase,
                run_result.last_real_download_progress,
            );
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            return SingleInstallOutcome::Failed(msg);
        }

        if run_result.cancelled_now || state.is_cancelled.load(Ordering::SeqCst) {
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "cancelled",
                message: Some("ยกเลิกการอัปเดตแล้ว".to_string()),
                log_line: None,
                progress: Some(current_progress),
                phase: Some("cancelled"),
                transferred_text: last_transferred,
            });
            return SingleInstallOutcome::Cancelled;
        }

        if run_result.timed_out {
            let err_progress = compute_error_progress(
                current_progress,
                current_phase,
                run_result.last_real_download_progress,
            );
            let msg = "การอัปเดตใช้เวลานานเกินกำหนดและถูกหยุดอัตโนมัติ (อาจมีหน้าต่าง UAC หรือตัวติดตั้งรอการกดยืนยันซ่อนอยู่)".to_string();
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            return SingleInstallOutcome::Failed(msg);
        }
    }

    let err_progress = compute_error_progress(
        current_progress,
        current_phase,
        run_result.last_real_download_progress,
    );

    match run_result.exit_status {
        Ok(status) if status.success() => {
            let up_to_date =
                is_update && is_already_up_to_date(bin, status.code(), &run_result.captured_lines);
            let done_msg = if up_to_date {
                "เป็นเวอร์ชันล่าสุดอยู่แล้ว"
            } else if is_update {
                "อัปเดตเรียบร้อยแล้ว"
            } else {
                "ติดตั้งเรียบร้อยแล้ว"
            };
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "success",
                message: Some(done_msg.to_string()),
                log_line: None,
                progress: Some(100),
                phase: Some("completed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Success
        }
        Ok(status) if is_reboot_required_exit_code(bin, status.code()) => {
            let done_msg = if is_update {
                "อัปเดตเรียบร้อยแล้ว (แนะนำรีสตาร์ทเครื่องเพื่อให้การตั้งค่ามีผลสมบูรณ์)"
            } else {
                "ติดตั้งเรียบร้อยแล้ว (แนะนำรีสตาร์ทเครื่องเพื่อให้การตั้งค่ามีผลสมบูรณ์)"
            };
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "success",
                message: Some(done_msg.to_string()),
                log_line: None,
                progress: Some(100),
                phase: Some("completed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Success
        }
        Ok(status) if is_already_up_to_date(bin, status.code(), &run_result.captured_lines) => {
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "success",
                message: Some("เป็นเวอร์ชันล่าสุดอยู่แล้ว".to_string()),
                log_line: None,
                progress: Some(100),
                phase: Some("completed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Success
        }
        Ok(status) if is_update && is_brew_not_installed(bin, &run_result.captured_lines) => {
            let _ = status;
            let msg = "โปรแกรมนี้ไม่ได้ติดตั้งผ่าน Homebrew กรุณาดาวน์โหลดเวอร์ชันล่าสุดจากเว็บไซต์ทางการ"
                .to_string();
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Failed(msg)
        }
        Ok(status) => {
            let msg = describe_installer_exit_code(
                bin,
                status.code(),
                if is_update { "อัปเดต" } else { "ติดตั้ง" },
            );
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Failed(msg)
        }
        Err(err) => {
            let msg = format!(
                "เกิดข้อผิดพลาดระหว่างรอผล{} ({err})",
                if is_update { "อัปเดต" } else { "ติดตั้ง" }
            );
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                action: Some(action_label),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(err_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Failed(msg)
        }
    }
}

/// Executes a sequential batch of allowlisted tool installations with live progress events.
pub async fn install_tools_batch<F>(
    state: &InstallerState,
    tool_ids: Vec<String>,
    on_progress: F,
) -> NativeInstallBatchResult
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
    let empty_updates = HashSet::new();
    install_tools_batch_with_updates(state, tool_ids, &empty_updates, on_progress).await
}

/// Executes a sequential batch where tools present in `update_ids` run in upgrade mode.
pub async fn install_tools_batch_with_updates<F>(
    state: &InstallerState,
    tool_ids: Vec<String>,
    update_ids: &HashSet<String>,
    mut on_progress: F,
) -> NativeInstallBatchResult
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
    if tool_ids.is_empty() {
        return NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: Vec::new(),
            error: Some("กรุณาเลือกโปรแกรมอย่างน้อย 1 รายการ".to_string()),
        };
    }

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
            error: Some("มีกระบวนการติดตั้งหรืออัปเดตกำลังทำงานอยู่แล้ว".to_string()),
        };
    }

    let _guard = RunningJobGuard { state };
    state.is_cancelled.store(false, Ordering::SeqCst);

    let mut seen = HashSet::new();
    let unique_ids: Vec<String> = tool_ids
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect();

    let job_id = format!("job-{}", Utc::now().timestamp_millis());
    let total = unique_ids.len();
    let mut installed = Vec::new();
    let mut failed = Vec::new();

    for (idx, tool_id) in unique_ids.iter().enumerate() {
        if state.is_cancelled.load(Ordering::SeqCst) {
            break;
        }
        let is_update = update_ids.contains(tool_id);
        match run_single_install(
            state,
            &job_id,
            tool_id,
            is_update,
            idx + 1,
            total,
            &mut on_progress,
        )
        .await
        {
            SingleInstallOutcome::Success => installed.push(tool_id.clone()),
            SingleInstallOutcome::Cancelled => break,
            SingleInstallOutcome::Failed(error) => failed.push(InstallFailure {
                tool_id: tool_id.clone(),
                error,
            }),
        }
    }

    let cancelled = state.is_cancelled.load(Ordering::SeqCst);
    NativeInstallBatchResult {
        ok: failed.is_empty() && !cancelled,
        cancelled,
        installed,
        failed,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_and_manual_tools_partition_all_71_tools() {
        assert_eq!(INSTALL_SPECS.len(), 61);
        assert_eq!(MANUAL_DOWNLOAD_TOOLS.len(), 10);

        let mut seen = HashSet::new();
        for spec in INSTALL_SPECS {
            assert!(seen.insert(spec.id), "duplicate install spec: {}", spec.id);
            assert!(
                !is_manual_download_tool(spec.id),
                "manual tool {} must not appear in INSTALL_SPECS",
                spec.id
            );
            assert!(
                spec.windows.is_some() || spec.macos.is_some(),
                "install spec {} must support at least one OS",
                spec.id
            );
            if let Some(win) = &spec.windows {
                assert!(
                    matches!(win.bin, "winget" | "wsl"),
                    "unexpected windows bin for {}: {}",
                    spec.id,
                    win.bin
                );
            }
            if let Some(mac) = &spec.macos {
                assert_eq!(mac.bin, "brew", "unexpected macos bin for {}", spec.id);
            }
        }

        for manual_id in MANUAL_DOWNLOAD_TOOLS {
            assert!(
                seen.insert(manual_id),
                "duplicate manual download tool: {manual_id}"
            );
            assert!(get_install_spec(manual_id, "windows").is_none());
            assert!(get_install_spec(manual_id, "macos").is_none());
        }

        assert_eq!(seen.len(), 71);
    }

    #[tokio::test]
    async fn blocks_untrusted_and_injection_tool_ids_without_spawning() {
        assert!(get_install_spec("vscode; rm -rf /", "macos").is_none());
        assert!(get_install_spec("__proto__", "windows").is_none());

        let state = InstallerState::new();
        let mut events = Vec::new();
        let result = install_tools_batch(
            &state,
            vec!["not-a-valid-tool; whoami".to_string()],
            |ev| events.push(ev),
        )
        .await;

        assert!(!result.ok);
        assert!(result.installed.is_empty());
        assert_eq!(result.failed.len(), 1);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].status, "error");
    }

    #[test]
    fn parses_winget_ansi_byte_ratio_progress_lines() {
        let line = "\x1B[32m████████████░░░░░░░░  42.5 MB / 98.4 MB\x1B[0m";
        let parsed = parse_installer_output_line(line, 12, "downloading")
            .expect("should parse winget byte ratio");
        assert_eq!(parsed.phase, "downloading");
        assert_eq!(parsed.transferred_text.as_deref(), Some("42.5 MB / 98.4 MB"));
        assert!(parsed.is_progress_only);
        assert!(parsed.has_real_download_metric);
        assert_eq!(parsed.progress, 37);
    }

    #[test]
    fn parses_brew_curl_and_wsl_utf16_percentage_lines() {
        let curl_line = "############################################ 60.0%";
        let curl_parsed = parse_installer_output_line(curl_line, 10, "downloading")
            .expect("should parse curl percent");
        assert_eq!(curl_parsed.phase, "downloading");
        assert_eq!(curl_parsed.progress, 47);
        assert!(curl_parsed.is_progress_only);
        assert!(curl_parsed.has_real_download_metric);

        let wsl_line = "4\x005\x00.\x002\x00%";
        let wsl_parsed = parse_installer_output_line(wsl_line, 12, "downloading")
            .expect("should parse WSL UTF-16 percent");
        assert_eq!(wsl_parsed.phase, "downloading");
        assert_eq!(wsl_parsed.progress, 38);
        assert!(wsl_parsed.is_progress_only);
    }

    #[test]
    fn parses_milestone_transitions_monotonically() {
        let s1 = parse_installer_output_line("Found Microsoft Visual Studio Code", 4, "preparing")
            .expect("found milestone");
        assert_eq!(s1.phase, "preparing");
        assert_eq!(s1.progress, 8);
        assert!(!s1.is_progress_only);

        let s2 = parse_installer_output_line("Downloading https://example.com/setup.exe", s1.progress, s1.phase)
            .expect("downloading milestone");
        assert_eq!(s2.phase, "downloading");
        assert_eq!(s2.progress, 12);

        let s3 = parse_installer_output_line("Successfully verified installer hash", s2.progress, s2.phase)
            .expect("verifying milestone");
        assert_eq!(s3.phase, "verifying");
        assert_eq!(s3.progress, 74);

        let s4 = parse_installer_output_line("Starting package install...", s3.progress, s3.phase)
            .expect("installing milestone");
        assert_eq!(s4.phase, "installing");
        assert_eq!(s4.progress, 82);

        let back = parse_installer_output_line("20.0%", s4.progress, s4.phase)
            .expect("monotonic guard");
        assert_eq!(back.progress, 82);
        assert_eq!(back.phase, "installing");
    }

    #[test]
    fn resolves_upgrade_commands_for_all_package_managers() {
        let winget_spec = get_install_spec("vscode", "windows").expect("vscode win spec");
        let (win_bin, win_args) = resolve_command_for_mode(winget_spec, true);
        assert_eq!(win_bin, "winget");
        assert_eq!(win_args[0], "upgrade");
        assert!(win_args.contains(&"Microsoft.VisualStudioCode"));

        let brew_cask_spec = get_install_spec("vscode", "macos").expect("vscode mac spec");
        let (mac_bin, mac_args) = resolve_command_for_mode(brew_cask_spec, true);
        assert_eq!(mac_bin, "brew");
        assert_eq!(mac_args, vec!["upgrade", "--cask", "visual-studio-code"]);

        let brew_formula_spec = get_install_spec("git", "macos").expect("git mac spec");
        let (git_bin, git_args) = resolve_command_for_mode(brew_formula_spec, true);
        assert_eq!(git_bin, "brew");
        assert_eq!(git_args, vec!["upgrade", "git"]);

        let wsl_spec = get_install_spec("wsl-ubuntu", "windows").expect("wsl spec");
        let (wsl_bin, wsl_args) = resolve_command_for_mode(wsl_spec, true);
        assert_eq!(wsl_bin, "wsl");
        assert_eq!(wsl_args, vec!["--update"]);

        let (_, install_args) = resolve_command_for_mode(winget_spec, false);
        assert_eq!(install_args[0], "install");
    }

    #[test]
    fn detects_winget_up_to_date_and_not_tracked_codes_and_messages() {
        assert!(is_already_up_to_date("winget", Some(-1_978_335_189), &[]));
        assert!(is_already_up_to_date("winget", Some(-1_978_335_135), &[]));
        assert!(is_already_up_to_date(
            "winget",
            Some(1),
            &["No available upgrade found.".to_string()]
        ));
        assert!(is_already_up_to_date(
            "brew",
            Some(0),
            &["Warning: git 2.47.0 already installed and up-to-date".to_string()]
        ));
        assert!(!is_already_up_to_date("winget", Some(1), &["Network error".to_string()]));

        assert!(is_winget_not_tracked("winget", Some(-1_978_335_212), &[]));
        assert!(is_winget_not_tracked(
            "winget",
            Some(1),
            &["No installed package found matching input criteria.".to_string()]
        ));
        assert!(!is_winget_not_tracked(
            "brew",
            Some(1),
            &["No installed package found matching input criteria.".to_string()]
        ));
    }

    #[test]
    fn parses_real_winget_upgrade_table_including_versioned_families() {
        let sample = r#"
Name                                  Id                             Version      Available    Source
-----------------------------------------------------------------------------------------------------
CapCut                                ByteDance.CapCut               9.7.1.4203   10.0.0.4298  winget
Docker Desktop                        Docker.DockerDesktop           4.78.0       4.103.0      winget
JetBrains Rider 2026.2.1              JetBrains.Rider                2026.2.1     2026.2.4.1   winget
Microsoft .NET SDK 8.0.424 (x64)      Microsoft.DotNet.SDK.8         8.0.424      8.0.428      winget
Microsoft Visual Studio Code (User)   Microsoft.VisualStudioCode     1.150.0      1.151.1      winget
Node.js                               OpenJS.NodeJS.24               24.18.0      24.22.3      winget
Obsidian                              Obsidian.Obsidian              < 1.13.7     1.15.1       winget
Python 3.15.2 (64-bit)                Python.Python.3.15             3.15.2       3.15.3       winget
Windows Subsystem for Linux           Microsoft.WSL                  2.7.8.0      3.0.5        winget
9 upgrades available.
"#;

        let (updates, discovered) = parse_winget_upgrade_output(sample);
        assert!(!updates.contains_key("capcut"));
        assert_eq!(updates["docker"].available_version, "4.103.0");
        assert_eq!(updates["rider"].available_version, "2026.2.4.1");
        assert_eq!(updates["dotnet-sdk"].available_version, "8.0.428");
        assert_eq!(updates["vscode"].available_version, "1.151.1");
        assert_eq!(updates["nodejs"].available_version, "24.22.3");
        assert_eq!(updates["obsidian"].current_version.as_deref(), Some("< 1.13.7"));
        assert_eq!(updates["obsidian"].available_version, "1.15.1");
        assert_eq!(updates["python"].available_version, "3.15.3");
        assert_eq!(updates["wsl-ubuntu"].available_version, "3.0.5");

        assert_eq!(discovered["nodejs"], "OpenJS.NodeJS.24");
        assert_eq!(discovered["python"], "Python.Python.3.15");
        assert!(!discovered.contains_key("wsl-ubuntu"));

        // Ensure discovered version-family ID is used for exact upgrade
        let node_spec = get_install_spec("nodejs", "windows").unwrap();
        let (bin, args) = resolve_command_with_override(node_spec, true, Some("OpenJS.NodeJS.24"));
        assert_eq!(bin, "winget");
        assert_eq!(args[0], "upgrade");
        assert_eq!(args[3], "OpenJS.NodeJS.24");
    }

    #[test]
    fn parses_brew_outdated_json_v2_and_filters_to_catalog() {
        let sample = r#"{
          "formulae": [
            { "name": "git", "installed_versions": ["2.47.0"], "current_version": "2.48.1" },
            { "name": "node@22", "installed_versions": ["22.11.0"], "current_version": "22.12.0" },
            { "name": "some-unknown-cli", "installed_versions": ["1.0.0"], "current_version": "2.0.0" }
          ],
          "casks": [
            { "name": "visual-studio-code", "installed_versions": ["1.95.0"], "current_version": "1.96.2" },
            { "name": "unknown-cask", "installed_versions": ["1.0"], "current_version": "1.1" }
          ]
        }"#;

        let updates = parse_brew_outdated_json(sample);
        assert_eq!(updates.len(), 3);
        assert_eq!(updates["git"].available_version, "2.48.1");
        assert_eq!(updates["nodejs"].available_version, "22.12.0");
        assert_eq!(updates["vscode"].available_version, "1.96.2");
    }

    #[tokio::test]
    async fn installer_state_enforces_single_process_lock_and_resets_cancel_for_next_queued_call() {
        let state = InstallerState::new();

        // Simulate an already-running OS installer process: concurrent call must be rejected.
        state.is_running.store(true, Ordering::SeqCst);
        let concurrent = install_tools_batch_with_updates(
            &state,
            vec!["windows-11".to_string()],
            &HashSet::new(),
            |_| {},
        )
        .await;
        assert!(!concurrent.ok);
        assert_eq!(
            concurrent.error.as_deref(),
            Some("มีกระบวนการติดตั้งหรืออัปเดตกำลังทำงานอยู่แล้ว")
        );

        // Simulate cancellation of the previous process and release of the lock.
        let _ = state.cancel();
        assert!(state.is_cancelled.load(Ordering::SeqCst));
        state.is_running.store(false, Ordering::SeqCst);

        // Next sequential queued call (using a manual-download ID so no external binary runs)
        // must reset `is_cancelled` to false and execute cleanly instead of aborting immediately.
        let mut events = Vec::new();
        let next = install_tools_batch_with_updates(
            &state,
            vec!["windows-11".to_string()],
            &HashSet::new(),
            |ev| events.push(ev),
        )
        .await;
        assert!(!next.cancelled);
        assert!(!state.is_cancelled.load(Ordering::SeqCst));
        assert!(!state.is_running.load(Ordering::SeqCst));
        assert_eq!(next.failed.len(), 1);
        assert_eq!(next.failed[0].tool_id, "windows-11");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].status, "error");
    }

    #[test]
    fn decodes_multibyte_utf8_across_chunk_boundaries_without_corruption() {
        let original = "กำลังติดตั้ง ████████░░░░ 50% สำเร็จ";
        let bytes = original.as_bytes();
        // Split every 2 bytes so 3-byte Thai and block chars are guaranteed to split across chunks.
        let mut carry = Vec::new();
        let mut decoded = String::new();
        for chunk in bytes.chunks(2) {
            decode_utf8_incremental(&mut carry, chunk, &mut decoded);
        }
        flush_utf8_carry(&mut carry, &mut decoded);
        assert_eq!(decoded, original);
    }

    #[test]
    fn does_not_jump_to_98_on_existing_package_upgrade_notice_and_caps_error_progress() {
        let notice = parse_installer_output_line(
            "Found an existing package already installed. Trying to upgrade the installed package...",
            8,
            "preparing",
        )
        .expect("should parse line");
        assert_ne!(notice.phase, "completed");
        assert!(notice.progress < 90);

        let dl_full = parse_installer_output_line(
            "████████████████████  100.0 MB / 100.0 MB",
            12,
            "downloading",
        )
        .expect("should parse 100% download");
        assert_eq!(dl_full.progress, 72);
        assert_eq!(dl_full.download_metric_progress, Some(72));

        // Failure right after 100% download during verification/install must never report 99%.
        assert_eq!(compute_error_progress(74, "verifying", Some(72)), 72);
        assert_eq!(compute_error_progress(95, "installing", Some(72)), 85);
        assert_eq!(compute_error_progress(98, "completed", Some(72)), 72);
        assert_eq!(compute_error_progress(37, "downloading", Some(37)), 37);
    }

    #[test]
    fn parses_winget_upgrade_table_with_localized_headers_and_footers() {
        let thai_sample = "\
ชื่อ                                  รหัส                           เวอร์ชัน      พร้อมใช้งาน   แหล่งที่มา
-----------------------------------------------------------------------------------------------------
Git                                   Git.Git                        2.55.0       2.56.1       winget
Visual Studio Code                    Microsoft.VisualStudioCode     1.150.0      1.151.1      winget
มีการอัปเกรด 2 รายการที่พร้อมใช้งาน
-----------------------------------------------------------------------------------------------------
Node.js                               OpenJS.NodeJS.24               24.18.0      24.22.3      winget
Unknown Tool                          Python.Python.3.13             Unknown      3.13.2       winget
";
        let (updates, _) = parse_winget_upgrade_output(thai_sample);
        assert_eq!(updates.get("git").map(|u| u.available_version.as_str()), Some("2.56.1"));
        assert_eq!(updates.get("vscode").map(|u| u.available_version.as_str()), Some("1.151.1"));
        assert_eq!(updates.get("nodejs").map(|u| u.available_version.as_str()), Some("24.22.3"));
        assert!(!updates.contains_key("python"), "Unknown current version must be skipped");
    }

    #[tokio::test]
    async fn execute_streaming_command_aborts_before_spawn_when_pre_cancelled() {
        let state = InstallerState::new();
        state.is_cancelled.store(true, Ordering::SeqCst);

        let mut progress = 4u8;
        let mut phase = "preparing";
        let mut transferred = None;
        let mut saw_metric = false;
        let res = execute_streaming_command_with_timeout(
            &state,
            "job-cancel-race",
            "git",
            "install",
            false,
            1,
            1,
            "nonexistent-binary-that-must-not-spawn",
            &[],
            Duration::from_secs(5),
            &mut progress,
            &mut phase,
            &mut transferred,
            &mut saw_metric,
            &mut |_| {},
        )
        .await;

        assert!(res.cancelled_now);
        assert!(!res.timed_out);
        assert!(res.spawn_error.is_none());
    }

    #[tokio::test]
    async fn execute_streaming_command_enforces_overall_timeout_and_releases_pid() {
        let state = InstallerState::new();
        let mut progress = 4u8;
        let mut phase = "preparing";
        let mut transferred = None;
        let mut saw_metric = false;

        let (bin, args): (&'static str, &[&str]) = if cfg!(windows) {
            ("ping", &["-n", "6", "127.0.0.1"])
        } else {
            ("sleep", &["5"])
        };

        let res = execute_streaming_command_with_timeout(
            &state,
            "job-timeout",
            "git",
            "install",
            false,
            1,
            1,
            bin,
            args,
            Duration::from_millis(150),
            &mut progress,
            &mut phase,
            &mut transferred,
            &mut saw_metric,
            &mut |_| {},
        )
        .await;

        assert!(res.timed_out);
        assert!(!res.cancelled_now);
        assert!(state.active_pid.lock().unwrap().is_none());
    }

    #[test]
    fn recognizes_reboot_codes_friendly_exit_errors_and_ide_families() {
        assert!(is_reboot_required_exit_code("winget", Some(3010)));
        assert!(is_reboot_required_exit_code("winget", Some(-1_978_335_215)));
        assert!(!is_reboot_required_exit_code("brew", Some(3010)));

        let uac_msg = describe_installer_exit_code("winget", Some(1223), "ติดตั้ง");
        assert!(uac_msg.contains("UAC"));
        let hash_msg = describe_installer_exit_code("winget", Some(-1_978_335_207), "ติดตั้ง");
        assert!(hash_msg.contains("Hash"));
        let net_msg = describe_installer_exit_code("winget", Some(-1_978_335_218), "อัปเดต");
        assert!(net_msg.contains("อินเทอร์เน็ต"));

        assert_eq!(match_winget_id_to_tool("ProjectJupyter.JupyterLab"), Some("jupyter"));
        assert_eq!(match_winget_id_to_tool("JetBrains.IntelliJIDEA.Ultimate"), Some("intellij"));
        assert_eq!(match_winget_id_to_tool("JetBrains.PyCharm.Professional"), Some("pycharm"));
        assert_eq!(match_winget_id_to_tool("Microsoft.VisualStudio.2022.Enterprise"), Some("visual-studio"));
    }
}
