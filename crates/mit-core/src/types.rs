use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformOS {
    Windows,
    Macos,
}

impl PlatformOS {
    pub const fn as_str(self) -> &'static str {
        match self {
            PlatformOS::Windows => "windows",
            PlatformOS::Macos => "macos",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectedHostOS {
    Windows,
    Macos,
    Linux,
    Unknown,
}

impl DetectedHostOS {
    pub const fn to_platform_os(self) -> Option<PlatformOS> {
        match self {
            DetectedHostOS::Windows => Some(PlatformOS::Windows),
            DetectedHostOS::Macos => Some(PlatformOS::Macos),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InstallAction {
    #[default]
    Install,
    Update,
    Uninstall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InstallPhase {
    #[default]
    Queued,
    Preparing,
    Downloading,
    Verifying,
    Installing,
    Uninstalling,
    Cleaning,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InstallStatus {
    #[default]
    Queued,
    Starting,
    Running,
    Success,
    Error,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HistoryStatus {
    #[default]
    Completed,
    Failed,
    Cancelled,
    Opened,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum HistoryMethod {
    #[default]
    NativeInstall,
    ManualDownload,
    ScriptDownload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallComplexity {
    Easy,
    Moderate,
    Complex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolCategoryId {
    All,
    CodeIde,
    WebRuntime,
    DatabaseDevops,
    NetworkSecurity,
    VirtualizationLinux,
    OsBoot,
    DataAi,
    DesignDocs,
    Favorites,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageManager {
    Winget,
    Brew,
}

impl PackageManager {
    pub const fn as_str(self) -> &'static str {
        match self {
            PackageManager::Winget => "winget",
            PackageManager::Brew => "brew",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandGroup {
    Cli,
    Shortcut,
    Config,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolIconKey {
    Vscode,
    Git,
    Github,
    Intellij,
    Pycharm,
    Androidstudio,
    Neovim,
    Nodejs,
    Python,
    Java,
    Flutter,
    Go,
    Postman,
    Docker,
    Dbeaver,
    Mysql,
    Postgresql,
    Mongodb,
    Xampp,
    Redis,
    Wireshark,
    Nmap,
    Burpsuite,
    Termius,
    Filezilla,
    Putty,
    Ubuntu,
    Virtualbox,
    Kalilinux,
    Anaconda,
    Jupyter,
    Ollama,
    Figma,
    Obsidian,
    Notion,
    Blender,
    Sqlite,
    Laragon,
    Cplusplus,
    Dotnet,
    Visualstudio,
    Cisco,
    Drawio,
    Terminal,
    Cursor,
    Bruno,
    Windows11,
    Windows10,
    Windowsserver,
    Linux,
    Linuxmint,
    Fedora,
    Archlinux,
    Rufus,
    Balenaetcher,
    Iterm2,
    Multipass,
    Miniconda,
    Pgadmin,
    Laravel,
    Rider,
    Arduino,
    Mariadb,
    Vmware,
    Rust,
    R,
    Rstudio,
    Php,
    Bun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformMap<T: 'static> {
    pub windows: T,
    pub macos: T,
}

impl<T: 'static> PlatformMap<T> {
    pub const fn get(&self, os: PlatformOS) -> &T {
        match os {
            PlatformOS::Windows => &self.windows,
            PlatformOS::Macos => &self.macos,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OsPair {
    pub windows: &'static str,
    pub macos: &'static str,
}

impl OsPair {
    pub const fn get(&self, os: PlatformOS) -> &'static str {
        match os {
            PlatformOS::Windows => self.windows,
            PlatformOS::Macos => self.macos,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformDownload {
    pub url: &'static str,
    pub installer_label: &'static str,
    pub file_size: &'static str,
    pub package_manager: PackageManager,
    pub cli_command: &'static str,
    pub requirements: &'static str,
    pub architecture_note: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallStep {
    pub title: &'static str,
    pub detail: &'static str,
    pub command: Option<&'static str>,
    pub warning: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TroubleshootingItem {
    pub problem: &'static str,
    pub solution: &'static str,
    pub command: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailedInstallGuide {
    pub estimated_time: &'static str,
    pub prerequisites: &'static [&'static str],
    pub steps: &'static [InstallStep],
    pub verify_command: Option<&'static str>,
    pub verify_expected: Option<&'static str>,
    pub troubleshooting: &'static [TroubleshootingItem],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuideStep {
    pub title: &'static str,
    pub description: &'static str,
    pub code_snippet: Option<OsPair>,
    pub tip: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolCommand {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub group: CommandGroup,
    pub command: OsPair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecommendedAddon {
    pub name: &'static str,
    pub detail: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ITTool {
    pub id: &'static str,
    pub name: &'static str,
    pub developer: &'static str,
    pub category: ToolCategoryId,
    pub category_label: &'static str,
    pub license: &'static str,
    pub install_complexity: InstallComplexity,
    pub short_desc: &'static str,
    pub overview: &'static str,
    pub student_use_cases: &'static [&'static str],
    pub recommended_addons: &'static [RecommendedAddon],
    pub accent_color: &'static str,
    pub icon_key: ToolIconKey,
    pub docs_url: &'static str,
    pub manual_download_only: bool,
    pub supported_os: Option<&'static [PlatformOS]>,
    pub downloads: PlatformMap<PlatformDownload>,
    pub detailed_install: PlatformMap<DetailedInstallGuide>,
    pub guide_steps: &'static [GuideStep],
    pub commands: &'static [ToolCommand],
}

#[derive(Debug, Clone, Copy)]
pub struct StarterPack {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub tool_ids: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub struct CategoryMeta {
    pub id: ToolCategoryId,
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ComplexityMeta {
    pub label: &'static str,
    pub short_label: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct WindowsProbe {
    pub commands: &'static [&'static str],
    pub paths: &'static [&'static str],
    pub wsl_distro: Option<&'static str>,
    pub vbox_match: Option<&'static str>,
    pub version_cmd: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct MacosProbe {
    pub commands: &'static [&'static str],
    pub apps: &'static [&'static str],
    pub vbox_match: Option<&'static str>,
    pub version_cmd: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolDetectionProbeEntry {
    pub id: &'static str,
    pub windows: WindowsProbe,
    pub macos: MacosProbe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolInstallProgress {
    pub tool_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<InstallAction>,
    pub status: InstallStatus,
    pub phase: InstallPhase,
    pub progress: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferred_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    #[serde(default)]
    pub logs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadHistoryEntry {
    pub id: String,
    pub tool_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<InstallAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub os: PlatformOS,
    pub method: HistoryMethod,
    pub status: HistoryStatus,
    pub progress: u8,
    pub phase: InstallPhase,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferred_text: Option<String>,
    pub timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallFailure {
    pub tool_id: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallJobState {
    pub job_id: Option<String>,
    pub is_running: bool,
    pub target_tool_ids: Vec<String>,
    pub current_tool_id: Option<String>,
    pub current_index: usize,
    pub total: usize,
    pub completed_ids: Vec<String>,
    pub failed: Vec<InstallFailure>,
    pub items_by_tool_id: HashMap<String, ToolInstallProgress>,
    pub overall_progress: u8,
    pub status_message: Option<String>,
    pub logs: Vec<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub finished: bool,
    pub cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemCheckPayload {
    #[serde(default)]
    pub mit_system_check: u8,
    #[serde(default)]
    pub os: Option<PlatformOS>,
    #[serde(default)]
    pub scanned_at: Option<String>,
    #[serde(default)]
    pub installed: Vec<String>,
    #[serde(default)]
    pub versions: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolUpdateInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    pub available_version: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckPayload {
    #[serde(default = "default_true")]
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub os: Option<PlatformOS>,
    #[serde(default)]
    pub checked_at: Option<String>,
    #[serde(default)]
    pub updates: HashMap<String, ToolUpdateInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSystemCheckResult {
    pub ok: bool,
    pub installed_ids: Vec<String>,
    pub versions: HashMap<String, String>,
    pub ignored_ids: Vec<String>,
    pub detected_os: Option<PlatformOS>,
    pub scanned_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeInstallProgressEvent {
    #[serde(default)]
    pub job_id: Option<String>,
    pub tool_id: String,
    #[serde(default)]
    pub action: Option<InstallAction>,
    #[serde(default)]
    pub index: Option<usize>,
    #[serde(default)]
    pub total: Option<usize>,
    pub status: InstallStatus,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub log_line: Option<String>,
    #[serde(default)]
    pub progress: Option<u8>,
    #[serde(default)]
    pub phase: Option<InstallPhase>,
    #[serde(default)]
    pub transferred_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeInstallBatchResult {
    pub ok: bool,
    #[serde(default)]
    pub cancelled: bool,
    #[serde(default)]
    pub installed: Vec<String>,
    #[serde(default)]
    pub failed: Vec<InstallFailure>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelInstallResult {
    pub cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedInstallTask {
    pub tool_id: String,
    pub action: InstallAction,
    pub deep_clean: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum InstallStatusFilter {
    #[default]
    All,
    NotInstalled,
    Installed,
    HasUpdate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomPackFile {
    #[serde(default)]
    pub mit_pack: u8,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os: Option<PlatformOS>,
    #[serde(default)]
    pub tool_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exported_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCustomPack {
    pub ok: bool,
    pub name: Option<String>,
    pub tool_ids: Vec<String>,
    pub ignored_ids: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoctorCheckStatus {
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvDoctorCheck {
    pub id: String,
    pub title: String,
    pub status: DoctorCheckStatus,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_command: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvDoctorReport {
    pub os: PlatformOS,
    pub checked_at: String,
    #[serde(default)]
    pub checks: Vec<EnvDoctorCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedScript {
    pub filename: &'static str,
    pub shell_label: &'static str,
    pub content: String,
}
