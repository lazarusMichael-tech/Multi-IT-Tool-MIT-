use std::collections::HashSet;
use std::io::ErrorKind;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use chrono::Utc;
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

/// Strict allowlist of 54 native OS install commands executed directly without any shell.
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
        windows: winget_spec!("Jupyter.JupyterLab"),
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
];

/// ISO images or official portal downloads that must never be auto-installed via package manager.
pub static MANUAL_DOWNLOAD_TOOLS: &[&str] = &[
    "cisco-packet-tracer",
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

/// Thread-safe singleton state tracking active native install execution and cancellation.
pub struct InstallerState {
    is_running: AtomicBool,
    is_cancelled: AtomicBool,
    active_pid: Mutex<Option<u32>>,
    cancel_tx: watch::Sender<u64>,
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
            cancel_tx,
        }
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

struct RunningJobGuard<'a> {
    state: &'a InstallerState,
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
fn terminate_process_tree(pid: u32) {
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
fn terminate_process_tree(_pid: u32) {
    // Non-Windows cancellation terminates the spawned child via `tokio::select!` + `child.kill()`.
}

fn build_installer_command(bin: &str, args: &[&str]) -> TokioCommand {
    let mut std_cmd = std::process::Command::new(bin);
    std_cmd
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std_cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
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

fn strip_terminal_sequences(raw: &str) -> String {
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
}

fn phase_status_message(phase: &'static str) -> &'static str {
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

    if let Some(caps) = byte_ratio_re.captures(&clean_line) {
        let cur_val = caps[1].parse::<f64>().unwrap_or(0.0);
        let cur_unit = &caps[2];
        let tot_val = caps[3].parse::<f64>().unwrap_or(0.0);
        let tot_unit = &caps[4];
        let total_bytes = tot_val * byte_unit_factor(tot_unit);

        if total_bytes > 0.0 {
            let ratio = ((cur_val * byte_unit_factor(cur_unit)) / total_bytes).clamp(0.0, 1.0);
            candidate = 10.0 + ratio * 62.0;
            next_phase = if matches!(prev_phase, "verifying" | "installing") {
                prev_phase
            } else {
                "downloading"
            };
            transferred_text = Some(format!("{} {} / {} {}", &caps[1], cur_unit, &caps[3], tot_unit));
            is_progress_only = true;
            has_real_download_metric = true;
        }
    } else if let Some(caps) = percent_re.captures(&clean_line) {
        let pct = caps[1].parse::<f64>().unwrap_or(-1.0);
        if (0.0..=100.0).contains(&pct) {
            let ratio = pct / 100.0;
            if prev_phase == "installing" {
                candidate = 75.0 + ratio * 21.0;
                next_phase = "installing";
            } else {
                candidate = 10.0 + ratio * 62.0;
                next_phase = if prev_phase == "verifying" {
                    "verifying"
                } else {
                    "downloading"
                };
            }
            has_real_download_metric = true;
            let without_pct = percent_re.replace_all(&clean_line, "");
            is_progress_only = bar_only_re.is_match(&clean_line) || without_pct.trim().len() <= 16;
        }
    }

    let lower = clean_line.to_ascii_lowercase();
    if lower.contains("successfully installed")
        || lower.contains("already installed")
        || lower.contains("was successfully installed")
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

    let clamped = (candidate.round() as u8).max(prev_progress).min(99);

    Some(ParsedOutputProgress {
        clean_line,
        progress: clamped,
        phase: next_phase,
        transferred_text,
        is_progress_only,
        has_real_download_metric,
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

fn spawn_stream_reader<R>(mut reader: R, tx: mpsc::UnboundedSender<String>)
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut buf = [0u8; 4096];
        let mut pending = String::new();

        loop {
            match reader.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    let chunk = String::from_utf8_lossy(&buf[..n]);
                    pending.push_str(&chunk);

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

async fn run_single_install<F>(
    state: &InstallerState,
    job_id: &str,
    tool_id: &str,
    index: usize,
    total: usize,
    on_progress: &mut F,
) -> SingleInstallOutcome
where
    F: FnMut(NativeInstallProgressEvent) + Send,
{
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
                "โปรแกรม \"{tool_id}\" ไม่รองรับการติดตั้งอัตโนมัติบนระบบปฏิบัติการนี้ กรุณาดูรายละเอียดหรือดาวน์โหลดเองในหน้าโปรแกรม"
            )
        } else {
            format!("ไม่พบคำสั่งติดตั้งที่รองรับสำหรับโปรแกรมรหัส \"{tool_id}\"")
        };
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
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

    let cmd_preview = format!("{} {}", spec.bin, spec.args.join(" "));
    let mut current_progress: u8 = 4;
    let mut current_phase: &'static str = "preparing";
    let mut last_transferred: Option<String> = None;
    let mut saw_real_download_metric = false;
    let mut last_update_at = Instant::now();

    on_progress(NativeInstallProgressEvent {
        job_id: job_id.to_string(),
        tool_id: tool_id.to_string(),
        index,
        total,
        status: "starting",
        message: Some(format!("กำลังเริ่มติดตั้ง ({cmd_preview})")),
        log_line: Some(format!("$ {cmd_preview}")),
        progress: Some(current_progress),
        phase: Some(current_phase),
        transferred_text: None,
    });

    let mut cancel_rx = state.cancel_tx.subscribe();
    let mut cmd = build_installer_command(spec.bin, spec.args);
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            let msg = if err.kind() == ErrorKind::NotFound {
                missing_binary_hint(spec.bin, &err)
            } else {
                format!("ไม่สามารถเรียกใช้งาน {} ได้ ({err})", spec.bin)
            };
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(current_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            return SingleInstallOutcome::Failed(msg);
        }
    };

    if let Ok(mut slot) = state.active_pid.lock() {
        *slot = child.id();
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

    let handle_output_line = |line: String,
                                  current_progress: &mut u8,
                                  current_phase: &mut &'static str,
                                  last_transferred: &mut Option<String>,
                                  saw_real_download_metric: &mut bool,
                                  last_update_at: &mut Instant,
                                  on_progress: &mut F| {
        if let Some(parsed) =
            parse_installer_output_line(&line, *current_progress, *current_phase)
        {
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
            *last_update_at = Instant::now();

            if parsed.is_progress_only {
                if progress_changed || phase_changed || transferred_changed {
                    on_progress(NativeInstallProgressEvent {
                        job_id: job_id.to_string(),
                        tool_id: tool_id.to_string(),
                        index,
                        total,
                        status: "running",
                        message: if phase_changed {
                            Some(phase_status_message(*current_phase).to_string())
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
                    index,
                    total,
                    status: "running",
                    message: if phase_changed {
                        Some(phase_status_message(*current_phase).to_string())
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
    let exit_status = loop {
        tokio::select! {
            biased;
            _ = cancel_rx.changed() => {
                cancelled_now = true;
                let _ = child.kill().await;
                break child.wait().await;
            }
            maybe_line = log_rx.recv() => {
                if let Some(line) = maybe_line {
                    handle_output_line(
                        line,
                        &mut current_progress,
                        &mut current_phase,
                        &mut last_transferred,
                        &mut saw_real_download_metric,
                        &mut last_update_at,
                        on_progress,
                    );
                } else {
                    break child.wait().await;
                }
            }
            _ = heartbeat.tick() => {
                if last_update_at.elapsed() >= Duration::from_millis(2500) {
                    let cap = match current_phase {
                        "preparing" => 15,
                        "downloading" => {
                            if saw_real_download_metric {
                                current_progress
                            } else {
                                68
                            }
                        }
                        "verifying" => 78,
                        "installing" => 95,
                        _ => current_progress,
                    };
                    if current_progress < cap {
                        current_progress = (current_progress + 1).min(cap);
                        on_progress(NativeInstallProgressEvent {
                            job_id: job_id.to_string(),
                            tool_id: tool_id.to_string(),
                            index,
                            total,
                            status: "running",
                            message: None,
                            log_line: None,
                            progress: Some(current_progress),
                            phase: Some(current_phase),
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
            &mut current_progress,
            &mut current_phase,
            &mut last_transferred,
            &mut saw_real_download_metric,
            &mut last_update_at,
            on_progress,
        );
    }

    if let Ok(mut slot) = state.active_pid.lock() {
        *slot = None;
    }

    if cancelled_now || state.is_cancelled.load(Ordering::SeqCst) {
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            index,
            total,
            status: "cancelled",
            message: Some("ยกเลิกการติดตั้งแล้ว".to_string()),
            log_line: None,
            progress: Some(current_progress),
            phase: Some("cancelled"),
            transferred_text: last_transferred,
        });
        return SingleInstallOutcome::Cancelled;
    }

    match exit_status {
        Ok(status) if status.success() => {
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                index,
                total,
                status: "success",
                message: Some("ติดตั้งเรียบร้อยแล้ว".to_string()),
                log_line: None,
                progress: Some(100),
                phase: Some("completed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Success
        }
        Ok(status) => {
            let code_label = status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "unknown".to_string());
            let msg = format!("การติดตั้งสิ้นสุดด้วยรหัสสถานะ {code_label}");
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(current_progress),
                phase: Some("failed"),
                transferred_text: last_transferred,
            });
            SingleInstallOutcome::Failed(msg)
        }
        Err(err) => {
            let msg = format!("เกิดข้อผิดพลาดระหว่างรอผลติดตั้ง ({err})");
            on_progress(NativeInstallProgressEvent {
                job_id: job_id.to_string(),
                tool_id: tool_id.to_string(),
                index,
                total,
                status: "error",
                message: Some(msg.clone()),
                log_line: None,
                progress: Some(current_progress),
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
            error: Some("มีกระบวนการติดตั้งกำลังทำงานอยู่แล้ว".to_string()),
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
        match run_single_install(state, &job_id, tool_id, idx + 1, total, &mut on_progress).await {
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
    fn allowlist_and_manual_tools_partition_all_63_tools() {
        assert_eq!(INSTALL_SPECS.len(), 54);
        assert_eq!(MANUAL_DOWNLOAD_TOOLS.len(), 9);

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

        assert_eq!(seen.len(), 63);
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

        let wsl_line = "4\05\0.\02\0%";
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
}
