use std::collections::{HashMap, HashSet};
use crate::types::{
    CommandGroup, GeneratedScript, ITTool, InstallComplexity, PlatformDownload, PlatformOS,
    ToolCategoryId, ToolCommand,
};

pub fn filter_tools(
    tools: &'static [ITTool],
    category: ToolCategoryId,
    query: &str,
    favorites: &[String],
    complexity: Option<InstallComplexity>,
) -> Vec<&'static ITTool> {
    let normalized_query = query.trim().to_lowercase();

    tools
        .iter()
        .filter(|tool| {
            if category == ToolCategoryId::Favorites {
                if !favorites.iter().any(|f| f == tool.id) {
                    return false;
                }
            } else if category != ToolCategoryId::All && tool.category != category {
                return false;
            }

            if let Some(c) = complexity {
                if tool.install_complexity != c {
                    return false;
                }
            }

            if normalized_query.is_empty() {
                return true;
            }

            let q = normalized_query.as_str();
            if tool.name.to_lowercase().contains(q)
                || tool.developer.to_lowercase().contains(q)
                || tool.category_label.to_lowercase().contains(q)
                || tool.short_desc.to_lowercase().contains(q)
                || tool.overview.to_lowercase().contains(q)
                || tool.downloads.windows.cli_command.to_lowercase().contains(q)
                || tool.downloads.macos.cli_command.to_lowercase().contains(q)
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
        })
        .collect()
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
