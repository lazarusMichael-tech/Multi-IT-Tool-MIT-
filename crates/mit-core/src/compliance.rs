use std::collections::HashSet;
use crate::types::{ITTool, PlatformOS};

const EXPLICIT_SECURITY_TOOL_IDS: &[&str] = &["wireshark", "nmap", "burpsuite", "kali-linux"];

const PRIVILEGED_WINDOWS_TOOL_IDS: &[&str] = &[
    "docker",
    "virtualbox",
    "wireshark",
    "nmap",
    "postgresql",
    "pgadmin",
    "mysql-workbench",
    "mysql-server",
    "mariadb",
    "arduino-ide",
    "laragon",
    "xampp",
    "wsl-ubuntu",
    "multipass",
    "kali-linux",
    "android-studio",
    "cpp-gcc",
    "dotnet-sdk",
    "visual-studio",
    "rider",
    "rufus",
    "balena-etcher",
    "git",
    "nodejs",
    "python",
    "java",
    "go",
    "r-lang",
    "rstudio",
    "php",
    "dbeaver",
    "blender",
];

const PRIVILEGED_MACOS_TOOL_IDS: &[&str] = &[
    "docker",
    "virtualbox",
    "wireshark",
    "xampp",
    "postgresql",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallConsentSummary {
    pub total_count: usize,
    pub package_manager_label: &'static str,
    pub requires_admin_prompt: bool,
    pub privileged_tool_names: Vec<&'static str>,
    pub has_security_tools: bool,
    pub security_tool_names: Vec<&'static str>,
}

/// Validates a single tool ID strictly against `^[a-z0-9][a-z0-9-]{0,63}$`.
pub fn is_valid_tool_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Validates, trims, deduplicates (preserving order), and caps tool IDs.
pub fn sanitize_tool_ids(input: &[String], max_batch: usize) -> Vec<String> {
    let mut valid = Vec::new();
    let mut seen = HashSet::new();
    for item in input {
        let trimmed = item.trim();
        if !is_valid_tool_id(trimmed) {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            valid.push(trimmed.to_string());
            if valid.len() >= max_batch {
                break;
            }
        }
    }
    valid
}

/// Checks if a tool requires ethical/academic-use consent under พ.ร.บ. คอมพิวเตอร์ฯ.
pub fn is_cybersecurity_tool(tool_id: &str) -> bool {
    EXPLICIT_SECURITY_TOOL_IDS.contains(&tool_id)
}

pub fn requires_elevated_install(tool_id: &str, os: PlatformOS) -> bool {
    match os {
        PlatformOS::Windows => PRIVILEGED_WINDOWS_TOOL_IDS.contains(&tool_id),
        PlatformOS::Macos => PRIVILEGED_MACOS_TOOL_IDS.contains(&tool_id),
    }
}

pub fn analyze_install_consent(tools: &[&'static ITTool], os: PlatformOS) -> InstallConsentSummary {
    let privileged_tool_names: Vec<&'static str> = tools
        .iter()
        .filter(|tool| requires_elevated_install(tool.id, os))
        .map(|tool| tool.name)
        .collect();

    let security_tool_names: Vec<&'static str> = tools
        .iter()
        .filter(|tool| is_cybersecurity_tool(tool.id))
        .map(|tool| tool.name)
        .collect();

    InstallConsentSummary {
        total_count: tools.len(),
        package_manager_label: match os {
            PlatformOS::Windows => "Windows winget / WSL",
            PlatformOS::Macos => "macOS Homebrew",
        },
        requires_admin_prompt: !privileged_tool_names.is_empty(),
        privileged_tool_names,
        has_security_tools: !security_tool_names.is_empty(),
        security_tool_names,
    }
}

/// Permits only clean HTTPS URLs without control characters, whitespace, or embedded credentials.
pub fn is_safe_external_https_url(raw_url: &str) -> bool {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let Some(rest) = trimmed.strip_prefix("https://") else {
        return false;
    };
    let authority_end = rest
        .find(['/', '?', '#'])
        .unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    // Strip optional :port while allowing bracketed IPv6 hosts
    let host = if authority.starts_with('[') {
        match authority.find(']') {
            Some(end) => {
                let tail = &authority[end + 1..];
                if !tail.is_empty() && !tail.starts_with(':') {
                    return false;
                }
                &authority[..=end]
            }
            None => return false,
        }
    } else {
        match authority.split_once(':') {
            Some((h, port)) => {
                if !port.is_empty() && !port.bytes().all(|b| b.is_ascii_digit()) {
                    return false;
                }
                h
            }
            None => authority,
        }
    };
    !host.is_empty()
}
