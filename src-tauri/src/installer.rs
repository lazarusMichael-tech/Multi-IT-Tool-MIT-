use std::collections::HashSet;
use std::io::ErrorKind;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use chrono::Utc;
use serde::Serialize;
use tokio::io::AsyncReadExt;
use tokio::process::Command as TokioCommand;
use tokio::sync::{mpsc, watch};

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

fn sanitize_log_line(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if matches!(trimmed, "-" | "\\" | "|" | "/") {
        return None;
    }
    Some(trimmed.chars().take(180).collect::<String>())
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
        });
        return SingleInstallOutcome::Failed(error);
    };

    let cmd_preview = format!("{} {}", spec.bin, spec.args.join(" "));
    on_progress(NativeInstallProgressEvent {
        job_id: job_id.to_string(),
        tool_id: tool_id.to_string(),
        index,
        total,
        status: "starting",
        message: Some(format!("กำลังเริ่มติดตั้ง ({cmd_preview})")),
        log_line: Some(format!("$ {cmd_preview}")),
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
                    on_progress(NativeInstallProgressEvent {
                        job_id: job_id.to_string(),
                        tool_id: tool_id.to_string(),
                        index,
                        total,
                        status: "running",
                        message: None,
                        log_line: Some(line),
                    });
                } else {
                    break child.wait().await;
                }
            }
        }
    };

    while let Ok(line) = log_rx.try_recv() {
        on_progress(NativeInstallProgressEvent {
            job_id: job_id.to_string(),
            tool_id: tool_id.to_string(),
            index,
            total,
            status: "running",
            message: None,
            log_line: Some(line),
        });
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
}
