use std::collections::{HashMap, HashSet};
use crate::compliance::is_valid_tool_id;
use crate::types::{
    CommandGroup, CustomPackFile, GeneratedScript, ITTool, InstallComplexity, InstallStatusFilter,
    ParsedCustomPack, PlatformDownload, PlatformOS, ToolCategoryId, ToolCommand,
};

fn matches_search_aliases(tool: &ITTool, q: &str) -> bool {
    const ALIAS_RULES: &[(&[&str], &[ToolCategoryId], &[&str])] = &[
        (
            &["ฐานข้อมูล", "ดาต้าเบส", "db", "sql", "database"],
            &[ToolCategoryId::DatabaseDevops],
            &["postgresql", "mysql-server", "mysql-workbench", "mariadb", "mongodb", "redis", "sqlite-browser", "dbeaver", "pgadmin"],
        ),
        (
            &["เขียนเว็บ", "ทำเว็บ", "frontend", "backend", "fullstack", "web"],
            &[ToolCategoryId::WebRuntime],
            &["vscode", "nodejs", "bun", "php", "xampp", "laragon", "laravel-herd", "postman", "bruno", "docker"],
        ),
        (
            &["จำลองเครื่อง", "จำลอง", "vm", "virtual", "ลินุกซ์", "linux"],
            &[ToolCategoryId::VirtualizationLinux],
            &["virtualbox", "vmware-workstation-pro", "wsl-ubuntu", "multipass", "kali-linux", "ubuntu-desktop", "linux-mint", "fedora", "arch-linux"],
        ),
        (
            &["แฮก", "ไซเบอร์", "เครือข่าย", "เน็ตเวิร์ก", "ctf", "pentest", "cyber", "security", "network"],
            &[ToolCategoryId::NetworkSecurity],
            &["wireshark", "nmap", "burpsuite", "kali-linux", "cisco-packet-tracer", "termius", "putty", "filezilla"],
        ),
        (
            &["ai", "เอไอ", "ข้อมูล", "สถิติ", "ml", "machine learning", "llm", "data"],
            &[ToolCategoryId::DataAi],
            &["python", "anaconda", "miniconda", "jupyter", "ollama", "r-lang", "rstudio", "cursor"],
        ),
        (
            &["ออกแบบ", "ดีไซน์", "3d", "จดโน้ต", "โน้ต", "แผนภาพ", "diagram", "flowchart", "ux", "ui"],
            &[ToolCategoryId::DesignDocs],
            &["figma", "blender", "obsidian", "notion", "drawio"],
        ),
        (
            &["แฟลช", "บูต", "ลงวินโดวส์", "usb", "iso", "boot", "os"],
            &[ToolCategoryId::OsBoot],
            &["rufus", "balena-etcher", "windows-11", "windows-10", "windows-server-2022", "windows-server-2025", "ubuntu-desktop", "linux-mint", "fedora", "arch-linux"],
        ),
        (
            &["เทอร์มินัล", "terminal", "shell", "ssh"],
            &[],
            &["windows-terminal", "iterm2", "termius", "putty", "wsl-ubuntu", "git"],
        ),
        (
            &["c#", "csharp", "dotnet", ".net"],
            &[],
            &["dotnet-sdk", "visual-studio", "rider"],
        ),
        (
            &["c++", "cpp", "gcc", "mingw", "iot", "ไมโครคอนโทรลเลอร์"],
            &[],
            &["cpp-gcc", "arduino-ide", "vscode"],
        ),
        (
            &["มือถือ", "mobile", "แอนดรอยด์", "android", "ios"],
            &[],
            &["flutter", "android-studio", "java"],
        ),
        (
            &["api", "rest", "http"],
            &[],
            &["postman", "bruno"],
        ),
    ];

    for (keywords, cats, ids) in ALIAS_RULES {
        if keywords
            .iter()
            .any(|kw| q.contains(kw) || (q.len() >= 2 && kw.contains(q)))
            && (cats.contains(&tool.category) || ids.contains(&tool.id))
        {
            return true;
        }
    }
    false
}

fn tool_matches_query(tool: &ITTool, normalized_query: &str) -> bool {
    if normalized_query.is_empty() {
        return true;
    }

    let q = normalized_query;
    if tool.id.contains(q)
        || tool.name.to_lowercase().contains(q)
        || tool.developer.to_lowercase().contains(q)
        || tool.category_label.to_lowercase().contains(q)
        || tool.short_desc.to_lowercase().contains(q)
        || tool.overview.to_lowercase().contains(q)
        || tool.downloads.windows.cli_command.to_lowercase().contains(q)
        || tool.downloads.macos.cli_command.to_lowercase().contains(q)
        || matches_search_aliases(tool, q)
    {
        return true;
    }

    if tool.detailed_install.windows.steps.iter().any(|s| {
        s.title.to_lowercase().contains(q) || s.detail.to_lowercase().contains(q)
    }) || tool.detailed_install.macos.steps.iter().any(|s| {
        s.title.to_lowercase().contains(q) || s.detail.to_lowercase().contains(q)
    }) {
        return true;
    }

    tool.commands.iter().any(|cmd| {
        cmd.label.to_lowercase().contains(q)
            || cmd.description.to_lowercase().contains(q)
            || cmd.command.windows.to_lowercase().contains(q)
            || cmd.command.macos.to_lowercase().contains(q)
    })
}

pub struct CatalogFilterOptions<'a> {
    pub category: ToolCategoryId,
    pub query: &'a str,
    pub favorites: &'a [String],
    pub complexity: Option<InstallComplexity>,
    pub status_filter: InstallStatusFilter,
    pub installed_ids: &'a [String],
    pub updatable_ids: &'a [String],
    pub hide_unsupported_os: bool,
    pub selected_os: PlatformOS,
}

pub fn filter_tools_extended(
    tools: &'static [ITTool],
    opts: &CatalogFilterOptions<'_>,
) -> Vec<&'static ITTool> {
    let normalized_query = opts.query.trim().to_lowercase();
    let installed_set: HashSet<&str> = opts.installed_ids.iter().map(String::as_str).collect();
    let updatable_set: HashSet<&str> = opts.updatable_ids.iter().map(String::as_str).collect();

    tools
        .iter()
        .filter(|tool| {
            if opts.category == ToolCategoryId::Favorites {
                if !opts.favorites.iter().any(|f| f == tool.id) {
                    return false;
                }
            } else if opts.category != ToolCategoryId::All && tool.category != opts.category {
                return false;
            }

            if let Some(c) = opts.complexity {
                if tool.install_complexity != c {
                    return false;
                }
            }

            if opts.hide_unsupported_os && !is_tool_supported_on_os(tool, opts.selected_os) {
                return false;
            }

            match opts.status_filter {
                InstallStatusFilter::All => {}
                InstallStatusFilter::Installed => {
                    if !installed_set.contains(tool.id) {
                        return false;
                    }
                }
                InstallStatusFilter::NotInstalled => {
                    if installed_set.contains(tool.id) {
                        return false;
                    }
                }
                InstallStatusFilter::HasUpdate => {
                    if !installed_set.contains(tool.id) || !updatable_set.contains(tool.id) {
                        return false;
                    }
                }
            }

            tool_matches_query(tool, &normalized_query)
        })
        .collect()
}

pub fn filter_tools(
    tools: &'static [ITTool],
    category: ToolCategoryId,
    query: &str,
    favorites: &[String],
    complexity: Option<InstallComplexity>,
) -> Vec<&'static ITTool> {
    filter_tools_extended(
        tools,
        &CatalogFilterOptions {
            category,
            query,
            favorites,
            complexity,
            status_filter: InstallStatusFilter::All,
            installed_ids: &[],
            updatable_ids: &[],
            hide_unsupported_os: false,
            selected_os: PlatformOS::Windows,
        },
    )
}

pub fn get_category_counts(
    tools: &[ITTool],
    favorites: &[String],
) -> HashMap<ToolCategoryId, usize> {
    let mut counts = HashMap::new();
    counts.insert(ToolCategoryId::All, tools.len());
    counts.insert(ToolCategoryId::CodeIde, 0);
    counts.insert(ToolCategoryId::WebRuntime, 0);
    counts.insert(ToolCategoryId::DatabaseDevops, 0);
    counts.insert(ToolCategoryId::NetworkSecurity, 0);
    counts.insert(ToolCategoryId::VirtualizationLinux, 0);
    counts.insert(ToolCategoryId::OsBoot, 0);
    counts.insert(ToolCategoryId::DataAi, 0);
    counts.insert(ToolCategoryId::DesignDocs, 0);

    for tool in tools {
        *counts.entry(tool.category).or_insert(0) += 1;
    }

    let fav_count = favorites
        .iter()
        .filter(|id| tools.iter().any(|t| t.id == id.as_str()))
        .count();
    counts.insert(ToolCategoryId::Favorites, fav_count);
    counts
}

pub fn is_tool_supported_on_os(tool: &ITTool, os: PlatformOS) -> bool {
    match tool.supported_os {
        None => true,
        Some(list) => list.contains(&os),
    }
}

pub fn can_auto_install_tool_on_os(tool: &ITTool, os: PlatformOS) -> bool {
    if tool.manual_download_only || !is_tool_supported_on_os(tool, os) {
        return false;
    }
    let cmd = tool.downloads.get(os).cli_command.trim();
    match os {
        PlatformOS::Windows => cmd.starts_with("winget ") || cmd.starts_with("wsl "),
        PlatformOS::Macos => cmd.starts_with("brew "),
    }
}

pub fn get_platform_download(tool: &'static ITTool, os: PlatformOS) -> &'static PlatformDownload {
    tool.downloads.get(os)
}

pub fn filter_commands(
    commands: &'static [ToolCommand],
    query: &str,
    group: Option<CommandGroup>,
    os: PlatformOS,
) -> Vec<&'static ToolCommand> {
    let normalized_query = query.trim().to_lowercase();
    commands
        .iter()
        .filter(|cmd| {
            if let Some(g) = group {
                if cmd.group != g {
                    return false;
                }
            }
            if normalized_query.is_empty() {
                return true;
            }
            let q = normalized_query.as_str();
            cmd.label.to_lowercase().contains(q)
                || cmd.description.to_lowercase().contains(q)
                || cmd.command.get(os).to_lowercase().contains(q)
        })
        .collect()
}

pub fn get_upgrade_cli_command(cli_command: &str) -> String {
    let trimmed = cli_command.trim();
    if let Some(rest) = trimmed.strip_prefix("winget install ") {
        return format!("winget upgrade {rest}");
    }
    if let Some(rest) = trimmed.strip_prefix("brew install ") {
        return format!("brew upgrade {rest}");
    }
    if trimmed.starts_with("wsl --install") {
        return "wsl --update".to_string();
    }
    trimmed.to_string()
}

pub fn generate_install_script(
    tools: &[&ITTool],
    os: PlatformOS,
    installed_ids: &[String],
    available_update_ids: Option<&[String]>,
) -> GeneratedScript {
    let installed_set: HashSet<&str> = installed_ids.iter().map(|s| s.as_str()).collect();
    let update_set: Option<HashSet<&str>> =
        available_update_ids.map(|ids| ids.iter().map(|s| s.as_str()).collect());

    if os == PlatformOS::Windows {
        let mut lines = vec![
            "# Multi IT Tool (MIT) — Windows Batch Installer (PowerShell + winget)".to_string(),
            "# วิธีใช้: คลิกขวาแล้วเลือก Run with PowerShell หรือวางคำสั่งใน PowerShell".to_string(),
            String::new(),
        ];

        if tools.is_empty() {
            lines.push("# ยังไม่มีโปรแกรมในคิวติดตั้ง — กรุณาเลือกโปรแกรมอย่างน้อย 1 รายการ".to_string());
            return GeneratedScript {
                filename: "mit-setup-windows.ps1",
                shell_label: "PowerShell (winget)",
                content: format!("{}\n", lines.join("\n")),
            };
        }

        for tool in tools {
            if !is_tool_supported_on_os(tool, PlatformOS::Windows) {
                lines.push(format!("# ข้าม {} (รองรับเฉพาะ macOS)", tool.name));
                lines.push(String::new());
                continue;
            }
            if tool.manual_download_only || !can_auto_install_tool_on_os(tool, PlatformOS::Windows) {
                lines.push(format!(
                    "Write-Host \"เปิดหน้าดาวน์โหลดทางการของ {}...\" -ForegroundColor Yellow",
                    tool.name
                ));
                lines.push(format!("Start-Process \"{}\"", tool.downloads.windows.url));
                lines.push(String::new());
                continue;
            }
            let is_installed = installed_set.contains(tool.id);
            if is_installed {
                if let Some(ref up_set) = update_set {
                    if !up_set.contains(tool.id) {
                        lines.push(format!("# ข้าม {} (เป็นเวอร์ชันล่าสุดอยู่แล้ว)", tool.name));
                        lines.push(String::new());
                        continue;
                    }
                }
            }
            let is_update = is_installed
                && update_set
                    .as_ref()
                    .map(|s| s.contains(tool.id))
                    .unwrap_or(true);
            let raw_cmd = tool.downloads.windows.cli_command;
            let cmd = if is_update {
                get_upgrade_cli_command(raw_cmd)
            } else {
                raw_cmd.to_string()
            };
            let is_winget = cmd.starts_with("winget ");
            let verb = if is_update { "กำลังอัปเดต" } else { "กำลังติดตั้ง" };
            lines.push(format!("Write-Host \"{verb} {}...\" -ForegroundColor Cyan", tool.name));
            if is_winget {
                lines.push(format!(
                    "{cmd} --accept-package-agreements --accept-source-agreements"
                ));
            } else {
                lines.push(cmd);
            }
            lines.push(String::new());
        }

        lines.push("Write-Host \"ติดตั้งเครื่องมือทั้งหมดเรียบร้อยแล้ว!\" -ForegroundColor Green".to_string());
        return GeneratedScript {
            filename: "mit-setup-windows.ps1",
            shell_label: "PowerShell (winget)",
            content: lines.join("\n"),
        };
    }

    let mut lines = vec![
        "#!/usr/bin/env bash".to_string(),
        "# Multi IT Tool (MIT) — macOS Batch Installer (Homebrew)".to_string(),
        "# วิธีใช้: chmod +x mit-setup-macos.sh && ./mit-setup-macos.sh".to_string(),
        String::new(),
    ];

    if tools.is_empty() {
        lines.push("# ยังไม่มีโปรแกรมในคิวติดตั้ง — กรุณาเลือกโปรแกรมอย่างน้อย 1 รายการ".to_string());
        return GeneratedScript {
            filename: "mit-setup-macos.sh",
            shell_label: "Terminal / zsh (Homebrew)",
            content: format!("{}\n", lines.join("\n")),
        };
    }

    lines.extend([
        "if ! command -v brew >/dev/null 2>&1; then".to_string(),
        "  echo \"ไม่พบ Homebrew กำลังติดตั้ง Homebrew...\"".to_string(),
        "  /bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"".to_string(),
        "fi".to_string(),
        String::new(),
    ]);

    for tool in tools {
        if !is_tool_supported_on_os(tool, PlatformOS::Macos) {
            lines.push(format!("# ข้าม {} (รองรับเฉพาะ Windows)", tool.name));
            lines.push(String::new());
            continue;
        }
        if tool.manual_download_only || !can_auto_install_tool_on_os(tool, PlatformOS::Macos) {
            lines.push(format!("echo \"เปิดหน้าดาวน์โหลดทางการของ {}...\"", tool.name));
            lines.push(format!("open \"{}\"", tool.downloads.macos.url));
            lines.push(String::new());
            continue;
        }
        let is_installed = installed_set.contains(tool.id);
        if is_installed {
            if let Some(ref up_set) = update_set {
                if !up_set.contains(tool.id) {
                    lines.push(format!("# ข้าม {} (เป็นเวอร์ชันล่าสุดอยู่แล้ว)", tool.name));
                    lines.push(String::new());
                    continue;
                }
            }
        }
        let is_update = is_installed
            && update_set
                .as_ref()
                .map(|s| s.contains(tool.id))
                .unwrap_or(true);
        let raw_cmd = tool.downloads.macos.cli_command;
        let cmd = if is_update {
            get_upgrade_cli_command(raw_cmd)
        } else {
            raw_cmd.to_string()
        };
        let verb = if is_update { "กำลังอัปเดต" } else { "กำลังติดตั้ง" };
        lines.push(format!("echo \"{verb} {}...\"", tool.name));
        lines.push(cmd);
        lines.push(String::new());
    }

    lines.push("echo \"ติดตั้งเครื่องมือทั้งหมดเรียบร้อยแล้ว!\"".to_string());
    GeneratedScript {
        filename: "mit-setup-macos.sh",
        shell_label: "Terminal / zsh (Homebrew)",
        content: lines.join("\n"),
    }
}

pub fn toggle_id_in_list(list: &[String], id: &str) -> Vec<String> {
    if list.iter().any(|item| item == id) {
        list.iter().filter(|item| item.as_str() != id).cloned().collect()
    } else {
        let mut next = list.to_vec();
        next.push(id.to_string());
        next
    }
}

/// Appends unique tool IDs to an existing queue while preserving order.
pub fn merge_queue_ids(existing: &[String], incoming: &[String]) -> Vec<String> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out = Vec::with_capacity(existing.len() + incoming.len());
    for id in existing.iter().chain(incoming.iter()) {
        if seen.insert(id.as_str()) {
            out.push(id.clone());
        }
    }
    out
}

/// Serializes a shareable Custom Starter Pack (`.mitpack.json`) containing only valid catalog IDs.
pub fn export_custom_pack_json(
    name: &str,
    tool_ids: &[String],
    valid_tool_ids: &[&str],
    os: PlatformOS,
    exported_at_iso: &str,
) -> String {
    let valid_set: HashSet<&str> = valid_tool_ids.iter().copied().collect();
    let mut seen = HashSet::new();
    let clean_ids: Vec<String> = tool_ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| is_valid_tool_id(id) && valid_set.contains(id) && seen.insert(*id))
        .map(str::to_string)
        .collect();

    let clean_name = name.trim();
    let pack = CustomPackFile {
        mit_pack: 1,
        name: if clean_name.is_empty() {
            "MIT Custom Pack".to_string()
        } else {
            clean_name.chars().take(80).collect()
        },
        description: Some("ชุดโปรแกรมส่งออกจาก Multi IT Tool (MIT)".to_string()),
        os: Some(os),
        tool_ids: clean_ids,
        exported_at: Some(exported_at_iso.to_string()),
    };

    serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".to_string())
}

/// Strictly parses and allowlist-validates an imported `.mitpack.json` file.
/// Never accepts arbitrary commands, URLs, or unknown tool IDs.
pub fn parse_custom_pack_json(raw_input: &str, valid_tool_ids: &[&str]) -> ParsedCustomPack {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return ParsedCustomPack {
            ok: false,
            name: None,
            tool_ids: Vec::new(),
            ignored_ids: Vec::new(),
            error: Some("ไฟล์โปรไฟล์ว่างเปล่า กรุณาเลือกไฟล์ .mitpack.json ที่ถูกต้อง".to_string()),
        };
    }

    let valid_set: HashSet<&str> = valid_tool_ids.iter().copied().collect();
    let Ok(pack) = serde_json::from_str::<CustomPackFile>(trimmed) else {
        return ParsedCustomPack {
            ok: false,
            name: None,
            tool_ids: Vec::new(),
            ignored_ids: Vec::new(),
            error: Some("รูปแบบไฟล์ไม่ถูกต้อง กรุณาเลือกไฟล์ .mitpack.json ที่ส่งออกจาก Multi IT Tool".to_string()),
        };
    };

    if pack.mit_pack != 1 || pack.tool_ids.is_empty() {
        return ParsedCustomPack {
            ok: false,
            name: None,
            tool_ids: Vec::new(),
            ignored_ids: Vec::new(),
            error: Some("ไม่พบรายการโปรแกรมในไฟล์โปรไฟล์ (.mitpack.json)".to_string()),
        };
    }

    let mut seen = HashSet::new();
    let mut accepted = Vec::new();
    let mut ignored = Vec::new();
    for raw_id in pack.tool_ids {
        let id = raw_id.trim();
        if id.is_empty() {
            continue;
        }
        if !is_valid_tool_id(id) || !valid_set.contains(id) {
            ignored.push(id.chars().take(48).collect());
            continue;
        }
        if seen.insert(id.to_string()) {
            accepted.push(id.to_string());
        }
    }

    if accepted.is_empty() {
        return ParsedCustomPack {
            ok: false,
            name: None,
            tool_ids: Vec::new(),
            ignored_ids: ignored,
            error: Some("ไม่พบรหัสโปรแกรมที่รองรับในคลัง MIT ภายในไฟล์นี้".to_string()),
        };
    }

    let clean_name = pack.name.trim();
    let name = if clean_name.is_empty() {
        None
    } else {
        Some(clean_name.chars().take(80).collect())
    };

    ParsedCustomPack {
        ok: true,
        name,
        tool_ids: accepted,
        ignored_ids: ignored,
        error: None,
    }
}
