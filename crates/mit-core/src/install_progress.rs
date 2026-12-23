use std::collections::{HashMap, HashSet};
use crate::types::{
    DetectedHostOS, DownloadHistoryEntry, HistoryMethod, HistoryStatus, InstallAction,
    InstallJobState, InstallPhase, InstallStatus, PlatformOS, ToolInstallProgress,
};

#[derive(Debug, Clone, Default)]
pub struct HostOSDetectInput<'a> {
    pub native_platform: Option<PlatformOS>,
    pub user_agent_data_platform: Option<&'a str>,
    pub platform: Option<&'a str>,
    pub user_agent: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedLineProgress {
    pub progress: u8,
    pub phase: InstallPhase,
    pub transferred_text: Option<String>,
    pub is_progress_only_line: bool,
    pub clean_line: Option<String>,
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.len() > h.len() {
        return false;
    }
    h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

pub fn detect_host_os(input: &HostOSDetectInput<'_>) -> DetectedHostOS {
    if let Some(native) = input.native_platform {
        return match native {
            PlatformOS::Windows => DetectedHostOS::Windows,
            PlatformOS::Macos => DetectedHostOS::Macos,
        };
    }

    let candidates: Vec<&str> = [
        input.user_agent_data_platform,
        input.platform,
        input.user_agent,
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.trim().is_empty())
    .collect();

    let combined = candidates.join(" ");
    let is_ios = contains_ignore_ascii_case(&combined, "iphone")
        || contains_ignore_ascii_case(&combined, "ipad")
        || contains_ignore_ascii_case(&combined, "ipod");
    let is_android = contains_ignore_ascii_case(&combined, "android");

    for sample in candidates {
        if contains_ignore_ascii_case(sample, "win") {
            return DetectedHostOS::Windows;
        }
        if contains_ignore_ascii_case(sample, "mac") && !is_ios {
            return DetectedHostOS::Macos;
        }
        if (contains_ignore_ascii_case(sample, "linux")
            || contains_ignore_ascii_case(sample, "x11"))
            && !is_android
        {
            return DetectedHostOS::Linux;
        }
    }

    DetectedHostOS::Unknown
}

pub const fn get_os_display_name(os: DetectedHostOS) -> &'static str {
    match os {
        DetectedHostOS::Windows => "Windows",
        DetectedHostOS::Macos => "macOS",
        DetectedHostOS::Linux => "Linux",
        DetectedHostOS::Unknown => "ไม่ทราบระบบปฏิบัติการ",
    }
}

pub const fn get_platform_display_name(os: PlatformOS) -> &'static str {
    match os {
        PlatformOS::Windows => "Windows",
        PlatformOS::Macos => "macOS",
    }
}

pub fn is_os_mismatched(selected_os: PlatformOS, host_os: DetectedHostOS) -> bool {
    match host_os {
        DetectedHostOS::Unknown => false,
        DetectedHostOS::Windows => selected_os != PlatformOS::Windows,
        DetectedHostOS::Macos => selected_os != PlatformOS::Macos,
        DetectedHostOS::Linux => true,
    }
}

/// Strips null bytes (e.g. WSL UTF-16LE output), ANSI OSC sequences, and ANSI CSI sequences.
pub fn strip_ansi_and_control(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b == 0 {
            i += 1;
            continue;
        }
        if b == 0x1b && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            // OSC: ESC ] ... BEL
            if next == b']' {
                i += 2;
                while i < bytes.len() && bytes[i] != 0x07 {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                continue;
            }
            // CSI: ESC [ [0-9;?]* [ -/]* [@-~]
            if next == b'[' {
                i += 2;
                while i < bytes.len() && matches!(bytes[i], b'0'..=b'9' | b';' | b'?') {
                    i += 1;
                }
                while i < bytes.len() && (0x20..=0x2f).contains(&bytes[i]) {
                    i += 1;
                }
                if i < bytes.len() && (0x40..=0x7e).contains(&bytes[i]) {
                    i += 1;
                }
                continue;
            }
        }
        // Decode UTF-8 char starting at i
        let ch = raw[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out.trim().to_string()
}

fn byte_unit_factor(unit: &str) -> Option<f64> {
    if unit.eq_ignore_ascii_case("b") {
        Some(1.0)
    } else if unit.eq_ignore_ascii_case("kb") {
        Some(1_000.0)
    } else if unit.eq_ignore_ascii_case("kib") {
        Some(1_024.0)
    } else if unit.eq_ignore_ascii_case("mb") {
        Some(1_000_000.0)
    } else if unit.eq_ignore_ascii_case("mib") {
        Some(1_048_576.0)
    } else if unit.eq_ignore_ascii_case("gb") {
        Some(1_000_000_000.0)
    } else if unit.eq_ignore_ascii_case("gib") {
        Some(1_073_741_824.0)
    } else {
        None
    }
}

fn parse_number_token(s: &str, start: usize) -> Option<(usize, usize, f64)> {
    let b = s.as_bytes();
    if start >= b.len() || !b[start].is_ascii_digit() {
        return None;
    }
    let mut end = start;
    while end < b.len() && b[end].is_ascii_digit() {
        end += 1;
    }
    if end + 1 < b.len() && b[end] == b'.' && b[end + 1].is_ascii_digit() {
        end += 1;
        while end < b.len() && b[end].is_ascii_digit() {
            end += 1;
        }
    }
    let val = s[start..end].parse::<f64>().ok()?;
    Some((start, end, val))
}

fn parse_unit_token(s: &str, start: usize) -> Option<(&str, usize, f64)> {
    let b = s.as_bytes();
    let mut i = start;
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    let unit_start = i;
    while i < b.len() && b[i].is_ascii_alphabetic() {
        i += 1;
    }
    if i == unit_start {
        return None;
    }
    let unit = &s[unit_start..i];
    let factor = byte_unit_factor(unit)?;
    Some((unit, i, factor))
}

fn parse_byte_ratio(line: &str) -> Option<(&str, &str, f64, &str, &str, f64)> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            if let Some((n1s, n1e, v1)) = parse_number_token(line, i) {
                if let Some((u1, after_u1, f1)) = parse_unit_token(line, n1e) {
                    let mut j = after_u1;
                    while j < b.len() && b[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if j < b.len() && b[j] == b'/' {
                        j += 1;
                        while j < b.len() && b[j].is_ascii_whitespace() {
                            j += 1;
                        }
                        if let Some((n2s, n2e, v2)) = parse_number_token(line, j) {
                            if let Some((u2, _after_u2, f2)) = parse_unit_token(line, n2e) {
                                return Some((
                                    &line[n1s..n1e],
                                    u1,
                                    v1 * f1,
                                    &line[n2s..n2e],
                                    u2,
                                    v2 * f2,
                                ));
                            }
                        }
                    }
                }
                i = n1e;
                continue;
            }
        }
        i += 1;
    }
    None
}

fn parse_percent(line: &str) -> Option<(usize, usize, f64)> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            if let Some((ns, ne, val)) = parse_number_token(line, i) {
                let mut j = ne;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < b.len() && b[j] == b'%' {
                    // Validate at most 3 integer digits before '.'
                    let int_len = line[ns..ne]
                        .split('.')
                        .next()
                        .map(|p| p.len())
                        .unwrap_or(0);
                    if int_len <= 3 && (0.0..=100.0).contains(&val) {
                        return Some((ns, j + 1, val));
                    }
                }
                i = ne;
                continue;
            }
        }
        i += 1;
    }
    None
}

fn is_progress_bar_only(line: &str) -> bool {
    line.chars().all(|c| {
        c.is_ascii_digit()
            || c.is_whitespace()
            || matches!(
                c,
                '#' | '█' | '░' | '▒' | '▓' | '■' | '□' | '▪' | '▫' | '▬'
                    | '=' | '>' | '<' | '-' | '_' | '|' | '\\' | '/' | '[' | ']'
                    | '(' | ')' | '.' | ',' | ':' | '%'
            )
    })
}

fn clamp_active_progress(prev: u8, candidate: f64, max: u8) -> u8 {
    let safe_prev = prev.min(max);
    let safe_cand = if candidate.is_finite() {
        candidate.round().clamp(0.0, max as f64) as u8
    } else {
        0
    };
    safe_prev.max(safe_cand)
}

pub fn parse_progress_from_output_line(
    raw_line: &str,
    prev_progress: u8,
    prev_phase: InstallPhase,
) -> ParsedLineProgress {
    let clean_line = strip_ansi_and_control(raw_line);
    if clean_line.is_empty()
        || matches!(clean_line.as_str(), "-" | "\\" | "|" | "/")
    {
        return ParsedLineProgress {
            progress: prev_progress.min(99),
            phase: prev_phase,
            transferred_text: None,
            is_progress_only_line: true,
            clean_line: None,
        };
    }

    let mut next_phase = prev_phase;
    let mut candidate_progress = prev_progress as f64;
    let mut transferred_text = None;
    let mut is_progress_only_line = false;

    if let Some((cur_str, cur_unit, cur_bytes, tot_str, tot_unit, tot_bytes)) =
        parse_byte_ratio(&clean_line)
    {
        if tot_bytes > 0.0 && cur_bytes.is_finite() {
            let ratio = (cur_bytes / tot_bytes).clamp(0.0, 1.0);
            candidate_progress = 10.0 + ratio * 62.0;
            next_phase = if matches!(prev_phase, InstallPhase::Installing | InstallPhase::Verifying)
            {
                prev_phase
            } else {
                InstallPhase::Downloading
            };
            transferred_text = Some(format!("{cur_str} {cur_unit} / {tot_str} {tot_unit}"));
            is_progress_only_line = true;
        }
    } else if let Some((ps, pe, raw_pct)) = parse_percent(&clean_line) {
        let ratio = raw_pct / 100.0;
        if prev_phase == InstallPhase::Installing {
            candidate_progress = 75.0 + ratio * 21.0;
            next_phase = InstallPhase::Installing;
        } else {
            candidate_progress = 10.0 + ratio * 62.0;
            next_phase = if prev_phase == InstallPhase::Verifying {
                InstallPhase::Verifying
            } else {
                InstallPhase::Downloading
            };
        }
        let remainder = format!("{}{}", &clean_line[..ps], &clean_line[pe..]);
        let rem_trimmed = remainder.trim();
        let rem_len = rem_trimmed.len();
        let is_bar_remainder = !rem_trimmed.is_empty()
            && rem_trimmed.chars().all(|c| {
                c.is_whitespace()
                    || matches!(
                        c,
                        '#' | 'o' | 'O' | '█' | '░' | '▒' | '▓' | '■' | '□'
                            | '=' | '-' | '>' | '<' | '|' | '[' | ']' | '(' | ')' | ':'
                    )
            });
        let has_dl_word = contains_ignore_ascii_case(&clean_line, "downloading")
            || contains_ignore_ascii_case(&clean_line, "progress")
            || clean_line.contains('#')
            || is_bar_remainder;
        is_progress_only_line = is_progress_bar_only(&clean_line) || (has_dl_word && rem_len <= 16);
    }

    let lower = clean_line.to_lowercase();
    let is_upgrade_already_installed_notice = lower.contains("trying to upgrade")
        || lower.contains("found an existing")
        || lower.contains("found existing")
        || lower.contains("cannot")
        || lower.contains("error")
        || lower.contains("fail");
    if lower.contains("successfully installed")
        || lower.contains("was successfully installed")
        || (lower.contains("already installed") && !is_upgrade_already_installed_notice)
    {
        candidate_progress = candidate_progress.max(98.0);
        next_phase = InstallPhase::Completed;
    } else if lower.contains("starting package install")
        || lower.contains("installing")
        || lower.contains("pouring")
        || lower.contains("moving app")
        || lower.contains("linking")
        || lower.contains("running installer")
    {
        candidate_progress = candidate_progress.max(82.0);
        next_phase = InstallPhase::Installing;
    } else if lower.contains("verified installer hash")
        || lower.contains("verifying")
        || lower.contains("checksum")
    {
        candidate_progress = candidate_progress.max(74.0);
        next_phase = InstallPhase::Verifying;
    } else if lower.contains("downloading ") || lower.contains("retrieving ") {
        candidate_progress = candidate_progress.max(12.0);
        if matches!(next_phase, InstallPhase::Queued | InstallPhase::Preparing) {
            next_phase = InstallPhase::Downloading;
        }
    } else if lower.contains("found ")
        || lower.contains("fetching ")
        || lower.contains("checking ")
    {
        candidate_progress = candidate_progress.max(8.0);
        if next_phase == InstallPhase::Queued {
            next_phase = InstallPhase::Preparing;
        }
    }

    let final_progress = clamp_active_progress(prev_progress, candidate_progress, 99);
    ParsedLineProgress {
        progress: final_progress,
        phase: next_phase,
        transferred_text,
        is_progress_only_line,
        clean_line: Some(clean_line),
    }
}

pub fn create_initial_job_items(
    tool_ids: &[String],
    started_at_iso: &str,
    update_tool_ids: &[String],
    uninstall_tool_ids: &[String],
) -> HashMap<String, ToolInstallProgress> {
    let update_set: HashSet<&str> = update_tool_ids.iter().map(|s| s.as_str()).collect();
    let uninstall_set: HashSet<&str> = uninstall_tool_ids.iter().map(|s| s.as_str()).collect();
    let mut items = HashMap::new();

    for (index, tool_id) in tool_ids.iter().enumerate() {
        let action = if uninstall_set.contains(tool_id.as_str()) {
            InstallAction::Uninstall
        } else if update_set.contains(tool_id.as_str()) {
            InstallAction::Update
        } else {
            InstallAction::Install
        };
        let start_msg = match action {
            InstallAction::Uninstall => "กำลังเตรียมถอนการติดตั้ง...",
            InstallAction::Update => "กำลังเตรียมการอัปเดต...",
            InstallAction::Install => "กำลังเตรียมการติดตั้ง...",
        };
        let queued_msg = match action {
            InstallAction::Uninstall => "รอคิวถอนการติดตั้ง...",
            InstallAction::Update => "รอคิวอัปเดต...",
            InstallAction::Install => "รอคิวติดตั้ง...",
        };

        if index == 0 {
            items.insert(
                tool_id.clone(),
                ToolInstallProgress {
                    tool_id: tool_id.clone(),
                    action: Some(action),
                    status: InstallStatus::Starting,
                    phase: InstallPhase::Preparing,
                    progress: 2,
                    transferred_text: None,
                    message: Some(start_msg.to_string()),
                    error: None,
                    started_at: Some(started_at_iso.to_string()),
                    finished_at: None,
                    logs: Vec::new(),
                },
            );
        } else {
            items.insert(
                tool_id.clone(),
                ToolInstallProgress {
                    tool_id: tool_id.clone(),
                    action: Some(action),
                    status: InstallStatus::Queued,
                    phase: InstallPhase::Queued,
                    progress: 0,
                    transferred_text: None,
                    message: Some(queued_msg.to_string()),
                    error: None,
                    started_at: None,
                    finished_at: None,
                    logs: Vec::new(),
                },
            );
        }
    }

    items
}

pub fn calculate_overall_install_progress(
    target_tool_ids: &[String],
    items_by_tool_id: &HashMap<String, ToolInstallProgress>,
) -> u8 {
    if !target_tool_ids.is_empty() {
        let total: f64 = target_tool_ids
            .iter()
            .map(|id| {
                items_by_tool_id
                    .get(id)
                    .map(|item| item.progress.min(100) as f64)
                    .unwrap_or(0.0)
            })
            .sum();
        return (total / target_tool_ids.len() as f64).round().clamp(0.0, 100.0) as u8;
    }

    if items_by_tool_id.is_empty() {
        return 0;
    }
    let total: f64 = items_by_tool_id
        .values()
        .map(|item| item.progress.min(100) as f64)
        .sum();
    (total / items_by_tool_id.len() as f64).round().clamp(0.0, 100.0) as u8
}

pub const fn get_install_phase_label(phase: InstallPhase, action: InstallAction) -> &'static str {
    match action {
        InstallAction::Uninstall => match phase {
            InstallPhase::Queued => "รอคิวถอนการติดตั้ง",
            InstallPhase::Preparing => "กำลังเตรียมถอนการติดตั้ง...",
            InstallPhase::Uninstalling => "กำลังถอนการติดตั้ง",
            InstallPhase::Cleaning => "กำลังล้างไฟล์ตกค้าง",
            InstallPhase::Completed => "ถอนการติดตั้งสำเร็จ",
            InstallPhase::Failed => "ถอนการติดตั้งไม่สำเร็จ",
            InstallPhase::Cancelled => "ยกเลิกแล้ว",
            _ => "กำลังถอนการติดตั้ง",
        },
        InstallAction::Update => match phase {
            InstallPhase::Queued => "รอคิวอัปเดต",
            InstallPhase::Preparing => "กำลังตรวจสอบอัปเดต...",
            InstallPhase::Downloading => "กำลังดาวน์โหลดอัปเดต",
            InstallPhase::Verifying => "กำลังตรวจสอบไฟล์",
            InstallPhase::Installing => "กำลังอัปเดตลงเครื่อง",
            InstallPhase::Completed => "อัปเดตสำเร็จ",
            InstallPhase::Failed => "อัปเดตไม่สำเร็จ",
            InstallPhase::Cancelled => "ยกเลิกแล้ว",
            _ => "กำลังดำเนินการ",
        },
        InstallAction::Install => match phase {
            InstallPhase::Queued => "รอคิวติดตั้ง",
            InstallPhase::Preparing => "กำลังเตรียมการ...",
            InstallPhase::Downloading => "กำลังดาวน์โหลด",
            InstallPhase::Verifying => "กำลังตรวจสอบไฟล์",
            InstallPhase::Installing => "กำลังติดตั้งลงเครื่อง",
            InstallPhase::Completed => "ติดตั้งสำเร็จ",
            InstallPhase::Failed => "ติดตั้งไม่สำเร็จ",
            InstallPhase::Cancelled => "ยกเลิกแล้ว",
            _ => "กำลังดำเนินการ",
        },
    }
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_before_year(year: i64) -> i64 {
    let y = year - 1970;
    if y >= 0 {
        y * 365 + (year - 1969) / 4 - (year - 1901) / 100 + (year - 1601) / 400
    } else {
        // Howard Hinnant civil-from-days inverted for pre-1970
        let era = (if year >= 0 { year } else { year - 399 }) / 400;
        let yoe = year - era * 400;
        let doy = 0i64;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }
}

/// Parses an ISO-8601 UTC timestamp like `2026-12-20T11:55:00.000Z` into `(epoch_ms, year, month, day)`.
pub fn parse_iso_timestamp(iso: &str) -> Option<(i64, i64, u32, u32)> {
    let s = iso.trim();
    if s.len() < 19 {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let sep1 = s.as_bytes().get(4).copied()?;
    if sep1 != b'-' {
        return None;
    }
    let month: u32 = s.get(5..7)?.parse().ok()?;
    if !(1..=12).contains(&month) || s.as_bytes().get(7).copied()? != b'-' {
        return None;
    }
    let day: u32 = s.get(8..10)?.parse().ok()?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let sep_t = s.as_bytes().get(10).copied()?;
    if sep_t != b'T' && sep_t != b' ' {
        return None;
    }
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    if s.as_bytes().get(13).copied()? != b':' {
        return None;
    }
    let minute: i64 = s.get(14..16)?.parse().ok()?;
    if s.as_bytes().get(16).copied()? != b':' {
        return None;
    }
    let second: i64 = s.get(17..19)?.parse().ok()?;

    let mut idx = 19;
    let mut millis: i64 = 0;
    if s.as_bytes().get(idx).copied() == Some(b'.') {
        idx += 1;
        let frac_start = idx;
        while idx < s.len() && s.as_bytes()[idx].is_ascii_digit() {
            idx += 1;
        }
        let frac = &s[frac_start..idx];
        let mut mul = 100;
        for b in frac.bytes().take(3) {
            millis += ((b - b'0') as i64) * mul;
            mul /= 10;
        }
    }

    let mut tz_offset_secs: i64 = 0;
    if let Some(tz_part) = s.get(idx..) {
        let tz = tz_part.trim();
        if let Some(rest) = tz.strip_prefix('+').or_else(|| tz.strip_prefix('-')) {
            let sign: i64 = if tz.starts_with('-') { -1 } else { 1 };
            let tz_h: i64 = rest.get(0..2).and_then(|v| v.parse().ok()).unwrap_or(0);
            let tz_m: i64 = rest
                .get(3..5)
                .or_else(|| rest.get(2..4))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            tz_offset_secs = sign * (tz_h * 3600 + tz_m * 60);
        }
    }

    let month_days = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut days = days_before_year(year);
    for m in 1..month {
        days += month_days[m as usize] as i64;
        if m == 2 && is_leap_year(year) {
            days += 1;
        }
    }
    days += (day - 1) as i64;

    let total_secs = days * 86_400 + hour * 3_600 + minute * 60 + second - tz_offset_secs;
    Some((total_secs * 1_000 + millis, year, month, day))
}

const THAI_MONTHS_SHORT: &[&str] = &[
    "",
    "ม.ค.",
    "ก.พ.",
    "มี.ค.",
    "เม.ย.",
    "พ.ค.",
    "มิ.ย.",
    "ก.ค.",
    "ส.ค.",
    "ก.ย.",
    "ต.ค.",
    "พ.ย.",
    "ธ.ค.",
];

/// Converts days since 1970-01-01 (Unix epoch) to proleptic Gregorian `(year, month, day)`.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}

/// Converts UTC `epoch_ms` plus `tz_offset_minutes` (east of UTC, e.g. +420 for ICT UTC+7)
/// into local `(year, month, day, hour, minute)`.
fn epoch_ms_to_local_parts(epoch_ms: i64, tz_offset_minutes: i32) -> (i64, u32, u32, u32, u32) {
    let local_secs = epoch_ms.div_euclid(1_000) + (tz_offset_minutes as i64) * 60;
    let days = local_secs.div_euclid(86_400);
    let secs_of_day = local_secs.rem_euclid(86_400);
    let hour = (secs_of_day / 3_600) as u32;
    let minute = ((secs_of_day % 3_600) / 60) as u32;
    let (year, month, day) = civil_from_days(days);
    (year, month, day, hour, minute)
}

pub fn format_relative_time_thai_with_offset(
    iso_timestamp: &str,
    now_ms: i64,
    tz_offset_minutes: i32,
) -> String {
    let Some((ts, _, _, _)) = parse_iso_timestamp(iso_timestamp) else {
        return "เมื่อสักครู่".to_string();
    };

    let diff_sec = ((now_ms - ts) / 1_000).max(0);
    if diff_sec < 45 {
        return "เมื่อสักครู่".to_string();
    }
    if diff_sec < 3_600 {
        let minutes = (diff_sec / 60).max(1);
        return format!("{minutes} นาทีที่แล้ว");
    }
    if diff_sec < 86_400 {
        let hours = (diff_sec / 3_600).max(1);
        return format!("{hours} ชั่วโมงที่แล้ว");
    }
    if diff_sec < 172_800 {
        return "เมื่อวาน".to_string();
    }

    let (year, month, day, _, _) = epoch_ms_to_local_parts(ts, tz_offset_minutes);
    let be_year = year + 543;
    let m_label = THAI_MONTHS_SHORT.get(month as usize).copied().unwrap_or("");
    format!("{day} {m_label} {be_year}")
}

pub fn format_relative_time_thai(iso_timestamp: &str, now_ms: i64) -> String {
    format_relative_time_thai_with_offset(iso_timestamp, now_ms, 0)
}

/// Formats an ISO-8601 timestamp into local Thai date & 24-hour time (`d ม.ค. พ.ศ. HH:MM`),
/// shifting by `tz_offset_minutes` (minutes east of UTC, e.g. `+420` for UTC+7 ICT)
/// so day/month/Buddhist-year rollovers around `00:00-06:59 ICT` are always accurate.
pub fn format_scan_timestamp_thai(iso: Option<&str>, tz_offset_minutes: i32) -> Option<String> {
    let raw = iso?;
    let (epoch_ms, _, _, _) = parse_iso_timestamp(raw)?;
    let (year, month, day, hour, minute) = epoch_ms_to_local_parts(epoch_ms, tz_offset_minutes);
    let be_year = year + 543;
    let m_label = THAI_MONTHS_SHORT.get(month as usize).copied().unwrap_or("");
    Some(format!("{day} {m_label} {be_year} {hour:02}:{minute:02}"))
}

pub fn build_history_entry_for_tool(
    job: &InstallJobState,
    tool_id: &str,
    os: PlatformOS,
    finished_at_iso: &str,
) -> Option<DownloadHistoryEntry> {
    let item = job.items_by_tool_id.get(tool_id);
    let action = item.and_then(|i| i.action).unwrap_or(InstallAction::Install);
    let is_completed = job.completed_ids.iter().any(|id| id == tool_id)
        || item.map(|i| i.status == InstallStatus::Success).unwrap_or(false);
    let failure = job.failed.iter().find(|f| f.tool_id == tool_id);
    let is_failed = failure.is_some()
        || item.map(|i| i.status == InstallStatus::Error).unwrap_or(false);
    let is_cancelled = item.map(|i| i.status == InstallStatus::Cancelled).unwrap_or(false)
        || (job.cancelled && !is_completed && !is_failed);

    let (status, phase, progress, message) = if is_completed {
        let msg = if action == InstallAction::Uninstall {
            match item.and_then(|i| i.message.as_deref()) {
                Some(m) if m.contains("ล้างไฟล์ตกค้าง") => m.to_string(),
                _ => "ถอนการติดตั้งสำเร็จ".to_string(),
            }
        } else if item.and_then(|i| i.message.as_deref()) == Some("เป็นเวอร์ชันล่าสุดอยู่แล้ว") {
            "เป็นเวอร์ชันล่าสุดอยู่แล้ว".to_string()
        } else if action == InstallAction::Update {
            "อัปเดตสำเร็จ".to_string()
        } else {
            "ติดตั้งสำเร็จ".to_string()
        };
        (HistoryStatus::Completed, InstallPhase::Completed, 100u8, msg)
    } else if is_failed {
        let fallback = match action {
            InstallAction::Uninstall => "ถอนการติดตั้งไม่สำเร็จ",
            InstallAction::Update => "อัปเดตไม่สำเร็จ",
            InstallAction::Install => "ติดตั้งไม่สำเร็จ",
        };
        let msg = failure
            .map(|f| f.error.clone())
            .or_else(|| item.and_then(|i| i.error.clone()))
            .unwrap_or_else(|| fallback.to_string());
        (
            HistoryStatus::Failed,
            InstallPhase::Failed,
            item.map(|i| i.progress).unwrap_or(0),
            msg,
        )
    } else if is_cancelled {
        let msg = match action {
            InstallAction::Uninstall => "ยกเลิกการถอนการติดตั้งแล้ว",
            InstallAction::Update => "ยกเลิกการอัปเดตแล้ว",
            InstallAction::Install => "ยกเลิกการติดตั้งแล้ว",
        };
        (
            HistoryStatus::Cancelled,
            InstallPhase::Cancelled,
            item.map(|i| i.progress).unwrap_or(0),
            msg.to_string(),
        )
    } else {
        return None;
    };

    let job_id = job.job_id.as_deref().unwrap_or("job");
    let ts_key = parse_iso_timestamp(finished_at_iso)
        .map(|(ms, ..)| ms)
        .unwrap_or(0);
    let logs = item.and_then(|i| {
        if i.logs.is_empty() {
            None
        } else {
            let start = i.logs.len().saturating_sub(20);
            Some(i.logs[start..].to_vec())
        }
    });

    Some(DownloadHistoryEntry {
        id: format!("{job_id}-{tool_id}-{ts_key}"),
        tool_id: tool_id.to_string(),
        action: Some(action),
        title: None,
        subtitle: None,
        os,
        method: HistoryMethod::NativeInstall,
        status,
        progress,
        phase,
        message,
        transferred_text: item.and_then(|i| i.transferred_text.clone()),
        timestamp: item
            .and_then(|i| i.finished_at.clone())
            .unwrap_or_else(|| finished_at_iso.to_string()),
        logs,
    })
}

pub fn build_history_entries_from_job(
    job: &InstallJobState,
    os: PlatformOS,
    finished_at_iso: &str,
) -> Vec<DownloadHistoryEntry> {
    let mut entries = Vec::new();
    let ids: Vec<&str> = if !job.target_tool_ids.is_empty() {
        job.target_tool_ids.iter().map(|s| s.as_str()).collect()
    } else {
        job.items_by_tool_id.keys().map(|s| s.as_str()).collect()
    };

    for id in ids {
        if let Some(entry) = build_history_entry_for_tool(job, id, os, finished_at_iso) {
            entries.push(entry);
        }
    }
    entries
}
