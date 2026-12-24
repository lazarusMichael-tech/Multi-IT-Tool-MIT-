use std::collections::{HashMap, HashSet};
use crate::catalog_data::find_probe;
use crate::install_progress::{
    calculate_overall_install_progress, parse_progress_from_output_line,
};
use crate::types::{
    GeneratedScript, ITTool, InstallAction, InstallFailure, InstallJobState, InstallPhase,
    InstallStatus, NativeInstallProgressEvent, ParsedSystemCheckResult, PlatformOS,
    SystemCheckPayload, ToolInstallProgress,
};

pub const AUTO_RESCAN_COOLDOWN_MS: f64 = 120_000.0;

pub fn should_trigger_focus_rescan(last_scan_ms: Option<f64>, now_ms: f64, cooldown_ms: f64) -> bool {
    match last_scan_ms {
        None => true,
        Some(prev) => (now_ms - prev) >= cooldown_ms,
    }
}

pub fn sanitize_version_string(raw: &str) -> Option<String> {
    let cleaned: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return None;
    }
    // Extract first v?\d+\.\d+(?:\.\d+)? (case-insensitive 'v')
    let bytes = cleaned.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        let has_v = bytes[i] == b'v' || bytes[i] == b'V';
        if has_v {
            i += 1;
        }
        let d1_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i > d1_start && i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let digits = &cleaned[d1_start..i];
            return Some(format!("v{digits}"));
        }
        i = start + 1;
    }

    let fallback: String = cleaned
        .trim_matches(|c: char| c == '·' || c == '.' || c.is_whitespace())
        .chars()
        .take(24)
        .collect();
    if fallback.is_empty() {
        None
    } else {
        Some(fallback)
    }
}

pub fn generate_system_check_script(tools: &[ITTool], os: PlatformOS) -> GeneratedScript {
    if os == PlatformOS::Windows {
        let mut lines = vec![
            "# Multi IT Tool (MIT) — Windows System Check (Read-Only)".to_string(),
            "# วิธีใช้: เปิด PowerShell แล้ววางสคริปต์นี้ ผลลัพธ์จะถูกคัดลอกลงคลิปบอร์ดอัตโนมัติ".to_string(),
            "$ErrorActionPreference = \"SilentlyContinue\"".to_string(),
            "$installed = @()".to_string(),
            "$versions = @{}".to_string(),
            "$wslList = if (Get-Command wsl -ErrorAction SilentlyContinue) { (wsl -l -q 2>$null) -join \"`n\" } else { \"\" }".to_string(),
            "$vboxVms = if (Get-Command VBoxManage -ErrorAction SilentlyContinue) { (VBoxManage list vms 2>$null) -join \"`n\" } else { \"\" }".to_string(),
            String::new(),
        ];

        for tool in tools {
            let mut checks = Vec::new();
            if let Some(probe) = find_probe(tool.id) {
                for cmd in probe.windows.commands {
                    if *cmd == "python" {
                        // Exclude Windows Store App Execution Alias stub (`...\WindowsApps\python.exe`)
                        checks.push("(Get-Command 'python' -All -ErrorAction SilentlyContinue | Where-Object { $_.Source -and $_.Source -notlike '*\\WindowsApps\\*' } | Select-Object -First 1)".to_string());
                    } else {
                        checks.push(format!("(Get-Command '{cmd}' -ErrorAction SilentlyContinue)"));
                    }
                }
                for p in probe.windows.paths {
                    checks.push(format!("(Test-Path \"{p}\")"));
                }
                if let Some(distro) = probe.windows.wsl_distro {
                    checks.push(format!("($wslList -match '{distro}')"));
                }
                if let Some(vm) = probe.windows.vbox_match {
                    checks.push(format!("($vboxVms -match '{vm}')"));
                }
                let cond = if checks.is_empty() {
                    "$false".to_string()
                } else {
                    checks.join(" -or ")
                };
                lines.push(format!("if ({cond}) {{"));
                lines.push(format!("  $installed += '{}'", tool.id));
                if let Some(vcmd) = probe.windows.version_cmd {
                    lines.push(format!(
                        "  $v = {vcmd}; if ($v) {{ $versions['{}'] = \"$v\".Trim() }}",
                        tool.id
                    ));
                }
                lines.push("}".to_string());
            } else {
                lines.push("if ($false) {".to_string());
                lines.push(format!("  $installed += '{}'", tool.id));
                lines.push("}".to_string());
            }
        }

        lines.extend([
            String::new(),
            "$result = [ordered]@{".to_string(),
            "  mitSystemCheck = 1".to_string(),
            "  os = \"windows\"".to_string(),
            "  scannedAt = (Get-Date).ToString(\"o\")".to_string(),
            "  installed = $installed".to_string(),
            "  versions = $versions".to_string(),
            "} | ConvertTo-Json -Compress".to_string(),
            String::new(),
            "Set-Clipboard -Value $result".to_string(),
            "Write-Host \"\"".to_string(),
            "Write-Host \"สแกนเสร็จแล้ว! พบ $($installed.Count) โปรแกรม และคัดลอกผลลัพธ์ลงคลิปบอร์ดแล้ว (กด Ctrl+V ในแอป MIT)\" -ForegroundColor Green".to_string(),
            "Write-Output $result".to_string(),
        ]);

        return GeneratedScript {
            filename: "mit-system-check.ps1",
            shell_label: "Windows PowerShell",
            content: lines.join("\n"),
        };
    }

    let mut lines = vec![
        "#!/usr/bin/env bash".to_string(),
        "# Multi IT Tool (MIT) — macOS System Check (Read-Only)".to_string(),
        "# วิธีใช้: เปิด Terminal แล้ววางสคริปต์นี้ ผลลัพธ์จะถูกคัดลอกลงคลิปบอร์ดอัตโนมัติ".to_string(),
        "INSTALLED=\"\"".to_string(),
        "VERSIONS=\"\"".to_string(),
        "VBOX_VMS=$(command -v VBoxManage >/dev/null 2>&1 && VBoxManage list vms 2>/dev/null || true)".to_string(),
        String::new(),
        "add_installed() {".to_string(),
        "  [ -n \"$INSTALLED\" ] && INSTALLED=\"$INSTALLED,\"".to_string(),
        "  INSTALLED=\"${INSTALLED}\\\"$1\\\"\"".to_string(),
        "}".to_string(),
        "add_version() {".to_string(),
        "  [ -n \"$VERSIONS\" ] && VERSIONS=\"$VERSIONS,\"".to_string(),
        "  VERSIONS=\"${VERSIONS}\\\"$1\\\":\\\"$2\\\"\"".to_string(),
        "}".to_string(),
        String::new(),
    ];

    for tool in tools {
        let mut checks = Vec::new();
        if let Some(probe) = find_probe(tool.id) {
            match tool.id {
                "java" => {
                    checks.push("/usr/libexec/java_home >/dev/null 2>&1".to_string());
                }
                "cpp-gcc" => {
                    checks.push("xcode-select -p >/dev/null 2>&1".to_string());
                    checks.push("[ -x \"/opt/homebrew/bin/g++\" ] || [ -x \"/usr/local/bin/g++\" ]".to_string());
                }
                "miniconda" => {
                    checks.push("[ -e \"$HOME/miniconda3/bin/conda\" ] || [ -e \"/opt/miniconda3/bin/conda\" ] || [ -d \"/opt/homebrew/Caskroom/miniconda\" ] || [ -d \"/usr/local/Caskroom/miniconda\" ]".to_string());
                }
                _ => {
                    for cmd in probe.macos.commands {
                        checks.push(format!("command -v \"{cmd}\" >/dev/null 2>&1"));
                    }
                }
            }
            for app in probe.macos.apps {
                checks.push(format!(
                    "[ -e \"/Applications/{app}\" ] || [ -e \"$HOME/Applications/{app}\" ]"
                ));
            }
            if let Some(vm) = probe.macos.vbox_match {
                checks.push(format!("echo \"$VBOX_VMS\" | grep -iq \"{vm}\""));
            }
            let cond = if checks.is_empty() {
                "false".to_string()
            } else {
                checks.join(" || ")
            };
            lines.push(format!("if {cond}; then"));
            lines.push(format!("  add_installed \"{}\"", tool.id));
            if let Some(vcmd) = probe.macos.version_cmd {
                lines.push(format!(
                    "  v=$({vcmd} | tr -d '\"' | tr -d '\\n' | head -c 40)"
                ));
                lines.push(format!("  [ -n \"$v\" ] && add_version \"{}\" \"$v\"", tool.id));
            }
            lines.push("fi".to_string());
        } else {
            lines.push("if false; then".to_string());
            lines.push(format!("  add_installed \"{}\"", tool.id));
            lines.push("fi".to_string());
        }
    }

    lines.extend([
        String::new(),
        "NOW=$(date -u +\"%Y-%m-%dT%H:%M:%SZ\")".to_string(),
        "RESULT=\"{\\\"mitSystemCheck\\\":1,\\\"os\\\":\\\"macos\\\",\\\"scannedAt\\\":\\\"$NOW\\\",\\\"installed\\\":[$INSTALLED],\\\"versions\\\":{$VERSIONS}}\"".to_string(),
        "printf \"%s\" \"$RESULT\" | pbcopy".to_string(),
        "echo \"\"".to_string(),
        "echo \"สแกนเสร็จแล้ว! คัดลอกผลลัพธ์ลงคลิปบอร์ดแล้ว (กด Cmd+V ในแอป MIT)\"".to_string(),
        "echo \"$RESULT\"".to_string(),
    ]);

    GeneratedScript {
        filename: "mit-system-check.sh",
        shell_label: "macOS Terminal (zsh / bash)",
        content: lines.join("\n"),
    }
}

pub fn parse_system_check_result(
    raw_input: &str,
    valid_tool_ids: &[&str],
    now_iso: &str,
) -> ParsedSystemCheckResult {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return ParsedSystemCheckResult {
            ok: false,
            installed_ids: Vec::new(),
            versions: HashMap::new(),
            ignored_ids: Vec::new(),
            detected_os: None,
            scanned_at: None,
            error: Some("กรุณาวางผลลัพธ์ที่ได้จากการรันสคริปต์ก่อนกดนำเข้า".to_string()),
        };
    }

    let valid_set: HashSet<&str> = valid_tool_ids.iter().copied().collect();

    // Attempt 1: Structured JSON object extracted from noisy terminal output
    // Requires an explicit `"installed"` array field so arbitrary JSON objects do not false-positive.
    if let (Some(first), Some(last)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if last > first {
            let candidate = &trimmed[first..=last];
            if let Ok(raw_val) = serde_json::from_str::<serde_json::Value>(candidate) {
                let has_installed_array = raw_val
                    .as_object()
                    .and_then(|obj| obj.get("installed"))
                    .and_then(|v| v.as_array())
                    .is_some();
                if has_installed_array {
                    if let Ok(payload) = serde_json::from_value::<SystemCheckPayload>(raw_val) {
                        let mut installed_ids = Vec::new();
                        let mut ignored_ids = Vec::new();
                        let mut seen = HashSet::new();

                        for item in payload.installed {
                            let id = item.trim();
                            if id.is_empty() || !seen.insert(id.to_string()) {
                                continue;
                            }
                            if valid_set.contains(id) {
                                installed_ids.push(id.to_string());
                            } else {
                                ignored_ids.push(id.to_string());
                            }
                        }

                        let mut versions = HashMap::new();
                        for (id, raw_ver) in payload.versions {
                            if !valid_set.contains(id.as_str()) {
                                continue;
                            }
                            if let Some(clean_ver) = sanitize_version_string(&raw_ver) {
                                versions.insert(id, clean_ver);
                            }
                        }

                        let scanned_at = payload
                            .scanned_at
                            .filter(|s| !s.trim().is_empty())
                            .or_else(|| Some(now_iso.to_string()));

                        return ParsedSystemCheckResult {
                            ok: true,
                            installed_ids,
                            versions,
                            ignored_ids,
                            detected_os: payload.os,
                            scanned_at,
                            error: None,
                        };
                    }
                }
            }
        }
    }

    // Attempt 2: Plain JSON array of tool IDs (entire trimmed input must be a JSON array)
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        if let Ok(arr) = serde_json::from_str::<Vec<String>>(trimmed) {
            let mut installed_ids = Vec::new();
            let mut ignored_ids = Vec::new();
            let mut seen = HashSet::new();
            let mut all_valid_slugs = true;
            for item in arr {
                let id = item.trim();
                if id.is_empty() {
                    continue;
                }
                if !is_strict_tool_slug(id) {
                    all_valid_slugs = false;
                    break;
                }
                if !seen.insert(id.to_string()) {
                    continue;
                }
                if valid_set.contains(id) {
                    installed_ids.push(id.to_string());
                } else {
                    ignored_ids.push(id.to_string());
                }
            }
            if all_valid_slugs {
                return ParsedSystemCheckResult {
                    ok: true,
                    installed_ids,
                    versions: HashMap::new(),
                    ignored_ids,
                    detected_os: None,
                    scanned_at: Some(now_iso.to_string()),
                    error: None,
                };
            }
        }
    }

    // Attempt 3: Explicit newline / comma / semicolon list of strict catalog tool IDs ONLY.
    // Never tokenize free-form prose by spaces (prevents false positives like
    // "Error: git not found, please go install python").
    let mut matched = Vec::new();
    let mut seen_tokens = HashSet::new();
    let mut all_catalog_ids = true;
    for raw_tok in trimmed.split(['\n', '\r', ',', ';']) {
        let token = raw_tok.trim().trim_matches(|c| c == '"' || c == '\'').trim();
        if token.is_empty() {
            continue;
        }
        if !is_strict_tool_slug(token) || !valid_set.contains(token) {
            all_catalog_ids = false;
            break;
        }
        if seen_tokens.insert(token.to_string()) {
            matched.push(token.to_string());
        }
    }

    if all_catalog_ids && !matched.is_empty() {
        return ParsedSystemCheckResult {
            ok: true,
            installed_ids: matched,
            versions: HashMap::new(),
            ignored_ids: Vec::new(),
            detected_os: None,
            scanned_at: Some(now_iso.to_string()),
            error: None,
        };
    }

    ParsedSystemCheckResult {
        ok: false,
        installed_ids: Vec::new(),
        versions: HashMap::new(),
        ignored_ids: Vec::new(),
        detected_os: None,
        scanned_at: None,
        error: Some(
            "รูปแบบผลลัพธ์ไม่ถูกต้อง กรุณาคัดลอก JSON ที่ขึ้นต้นด้วย {\"mitSystemCheck\":1,...} จาก PowerShell หรือ Terminal".to_string(),
        ),
    }
}

fn is_strict_tool_slug(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn merge_installed_state(current_ids: &[String], scanned_ids: &[String], replace: bool) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    if !replace {
        for id in current_ids {
            if seen.insert(id.as_str()) {
                result.push(id.clone());
            }
        }
    }
    for id in scanned_ids {
        if seen.insert(id.as_str()) {
            result.push(id.clone());
        }
    }
    result
}

pub fn create_idle_install_job() -> InstallJobState {
    InstallJobState {
        job_id: None,
        is_running: false,
        target_tool_ids: Vec::new(),
        current_tool_id: None,
        current_index: 0,
        total: 0,
        completed_ids: Vec::new(),
        failed: Vec::new(),
        items_by_tool_id: HashMap::new(),
        overall_progress: 0,
        status_message: None,
        logs: Vec::new(),
        started_at: None,
        finished_at: None,
        finished: false,
        cancelled: false,
    }
}

pub fn reduce_install_progress_event(
    prev: &InstallJobState,
    event: &NativeInstallProgressEvent,
    now_iso: &str,
) -> InstallJobState {
    let prev_item = prev
        .items_by_tool_id
        .get(&event.tool_id)
        .cloned()
        .unwrap_or(ToolInstallProgress {
            tool_id: event.tool_id.clone(),
            action: None,
            status: InstallStatus::Queued,
            phase: InstallPhase::Queued,
            progress: 0,
            transferred_text: None,
            message: None,
            error: None,
            started_at: None,
            finished_at: None,
            logs: Vec::new(),
        });

    let parsed_log = event
        .log_line
        .as_deref()
        .map(|line| parse_progress_from_output_line(line, prev_item.progress, prev_item.phase));

    let log_entry = match (&event.log_line, &parsed_log) {
        (Some(_), Some(p)) if !p.is_progress_only_line => p.clean_line.clone(),
        (Some(raw), None) => Some(raw.clone()),
        _ => None,
    };

    let mut next_logs = prev.logs.clone();
    let mut next_item_logs = prev_item.logs.clone();
    if let Some(entry) = log_entry {
        next_logs.push(entry.clone());
        if next_logs.len() > 80 {
            let drain = next_logs.len() - 80;
            next_logs.drain(0..drain);
        }
        next_item_logs.push(entry);
        if next_item_logs.len() > 40 {
            let drain = next_item_logs.len() - 40;
            next_item_logs.drain(0..drain);
        }
    }

    let mut next_phase = prev_item.phase;
    let mut next_progress = prev_item.progress;
    let mut next_error = prev_item.error.clone();
    let mut next_started_at = prev_item.started_at.clone();
    let mut next_finished_at = prev_item.finished_at.clone();

    let next_action = event.action.or(prev_item.action);
    let fail_fallback = match next_action {
        Some(InstallAction::Uninstall) => "ถอนการติดตั้งไม่สำเร็จ",
        Some(InstallAction::Update) => "อัปเดตไม่สำเร็จ",
        _ => "ติดตั้งไม่สำเร็จ",
    };

    match event.status {
        InstallStatus::Starting => {
            next_phase = event.phase.unwrap_or(InstallPhase::Preparing);
            next_progress = prev_item.progress.max(event.progress.unwrap_or(4).min(99));
            if next_started_at.is_none() {
                next_started_at = Some(now_iso.to_string());
            }
            next_finished_at = None;
            next_error = None;
        }
        InstallStatus::Running => {
            if next_started_at.is_none() {
                next_started_at = Some(now_iso.to_string());
            }
            let from_event = event.progress.unwrap_or(prev_item.progress);
            let from_log = parsed_log
                .as_ref()
                .map(|p| p.progress)
                .unwrap_or(prev_item.progress);
            next_progress = prev_item.progress.max(from_event).max(from_log).min(99);
            next_phase = event
                .phase
                .or_else(|| parsed_log.as_ref().map(|p| p.phase))
                .unwrap_or(prev_item.phase);
            if next_phase == InstallPhase::Queued {
                next_phase = InstallPhase::Preparing;
            }
        }
        InstallStatus::Success => {
            next_phase = InstallPhase::Completed;
            next_progress = 100;
            next_finished_at = Some(now_iso.to_string());
            next_error = None;
        }
        InstallStatus::Error => {
            next_phase = InstallPhase::Failed;
            next_progress = event.progress.unwrap_or(prev_item.progress).min(99);
            next_error = Some(
                event
                    .message
                    .clone()
                    .unwrap_or_else(|| fail_fallback.to_string()),
            );
            next_finished_at = Some(now_iso.to_string());
        }
        InstallStatus::Cancelled => {
            next_phase = InstallPhase::Cancelled;
            next_progress = event.progress.unwrap_or(prev_item.progress).min(99);
            next_finished_at = Some(now_iso.to_string());
        }
        InstallStatus::Queued => {}
    }

    let next_item = ToolInstallProgress {
        tool_id: prev_item.tool_id,
        action: next_action,
        status: event.status,
        phase: next_phase,
        progress: next_progress,
        transferred_text: event
            .transferred_text
            .clone()
            .or_else(|| parsed_log.and_then(|p| p.transferred_text))
            .or(prev_item.transferred_text),
        message: event.message.clone().or(prev_item.message),
        error: next_error,
        started_at: next_started_at,
        finished_at: next_finished_at,
        logs: next_item_logs,
    };

    let mut next_items = prev.items_by_tool_id.clone();
    next_items.insert(event.tool_id.clone(), next_item);

    let mut next_target_ids = prev.target_tool_ids.clone();
    if !next_target_ids.iter().any(|id| id == &event.tool_id) {
        next_target_ids.push(event.tool_id.clone());
    }

    let mut next_completed = prev.completed_ids.clone();
    if event.status == InstallStatus::Success && !next_completed.iter().any(|id| id == &event.tool_id)
    {
        next_completed.push(event.tool_id.clone());
    }

    let mut next_failed = prev.failed.clone();
    if event.status == InstallStatus::Error {
        next_failed.retain(|f| f.tool_id != event.tool_id);
        next_failed.push(InstallFailure {
            tool_id: event.tool_id.clone(),
            error: event
                .message
                .clone()
                .unwrap_or_else(|| fail_fallback.to_string()),
        });
    } else if event.status == InstallStatus::Success {
        next_failed.retain(|f| f.tool_id != event.tool_id);
    }

    let preserve_active_session = prev.is_running && !prev.target_tool_ids.is_empty();
    let next_job_id = if preserve_active_session && prev.job_id.is_some() {
        prev.job_id.clone()
    } else {
        event.job_id.clone().or_else(|| prev.job_id.clone())
    };
    let next_total = next_target_ids.len().max(event.total.unwrap_or(prev.total));
    let tool_pos = next_target_ids.iter().position(|id| id == &event.tool_id);
    let next_current_index = if preserve_active_session
        && next_target_ids.len() > 1
        && event.total == Some(1)
    {
        tool_pos.map(|p| p + 1).unwrap_or(prev.current_index)
    } else {
        event.index.unwrap_or(prev.current_index)
    };
    let has_remaining_queued = next_target_ids.iter().any(|id| {
        id != &event.tool_id
            && next_items.get(id).map(|i| i.status) == Some(InstallStatus::Queued)
    });

    let overall = calculate_overall_install_progress(&next_target_ids, &next_items);
    InstallJobState {
        job_id: next_job_id,
        target_tool_ids: next_target_ids,
        current_tool_id: Some(event.tool_id.clone()),
        current_index: next_current_index,
        total: next_total,
        completed_ids: next_completed,
        failed: next_failed,
        items_by_tool_id: next_items,
        overall_progress: overall,
        status_message: event.message.clone().or_else(|| prev.status_message.clone()),
        logs: next_logs,
        cancelled: (event.status == InstallStatus::Cancelled && !has_remaining_queued)
            || prev.cancelled,
        ..prev.clone()
    }
}
