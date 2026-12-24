use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use crate::catalog_data::{find_probe, find_tool, IT_TOOLS, STARTER_PACKS};
use crate::compliance::{
    analyze_install_consent, is_cybersecurity_tool, is_safe_external_https_url,
    requires_elevated_install, sanitize_tool_ids,
};
use crate::install_progress::{
    build_history_entries_from_job, build_history_entry_for_tool,
    calculate_overall_install_progress, create_initial_job_items, detect_host_os,
    format_relative_time_thai, format_relative_time_thai_with_offset, format_scan_timestamp_thai,
    get_install_phase_label, is_os_mismatched, parse_iso_timestamp,
    parse_progress_from_output_line, HostOSDetectInput,
};
use crate::install_queue::{
    append_tasks_to_install_job, cancel_all_pending_in_job, cancel_queued_tool_in_job,
    create_queued_install_job, filter_enqueueable_tool_ids, finalize_install_job_session,
    get_waiting_queue_count, get_waiting_queue_position, is_tool_active_or_queued_in_job,
    mark_tool_outcome_in_job, mark_tool_starting_in_job,
};
use crate::system_check::{
    create_idle_install_job, generate_system_check_script, merge_installed_state,
    parse_system_check_result, reduce_install_progress_event, sanitize_version_string,
    should_trigger_focus_rescan, AUTO_RESCAN_COOLDOWN_MS,
};
use crate::toolkit_logic::{
    export_custom_pack_json, filter_commands, filter_tools, filter_tools_extended,
    generate_install_script, get_category_counts, get_platform_download, get_upgrade_cli_command,
    merge_queue_ids, parse_custom_pack_json, toggle_id_in_list, CatalogFilterOptions,
};
use crate::types::{
    CommandGroup, DetectedHostOS, HistoryStatus, InstallAction, InstallComplexity, InstallJobState,
    InstallPhase, InstallStatus, InstallStatusFilter, NativeInstallProgressEvent, PlatformOS,
    QueuedInstallTask, ToolCategoryId,
};
use crate::uninstall_policy::{get_tool_uninstall_policy, get_uninstall_cli_preview};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn s(v: &str) -> String {
    v.to_string()
}

#[test]
fn catalog_has_71_unique_tools_and_valid_starter_packs() {
    assert_eq!(IT_TOOLS.len(), 71);
    let ids: HashSet<&str> = IT_TOOLS.iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 71);

    for tool in IT_TOOLS {
        assert!(!tool.detailed_install.windows.steps.is_empty(), "{}", tool.id);
        assert!(!tool.detailed_install.macos.steps.is_empty(), "{}", tool.id);
        assert!(is_safe_external_https_url(tool.docs_url), "docs {}", tool.id);
        assert!(is_safe_external_https_url(tool.downloads.windows.url), "win {}", tool.id);
        assert!(is_safe_external_https_url(tool.downloads.macos.url), "mac {}", tool.id);
    }

    for pack in STARTER_PACKS {
        for tid in pack.tool_ids {
            assert!(ids.contains(tid), "pack {} -> {}", pack.id, tid);
        }
    }
}

#[test]
fn compliance_urls_ids_and_consent() {
    assert!(is_safe_external_https_url("https://code.visualstudio.com/"));
    assert!(!is_safe_external_https_url("http://example.com"));
    assert!(!is_safe_external_https_url("javascript:alert(1)"));
    assert!(!is_safe_external_https_url("file:///C:/Windows/System32/calc.exe"));
    assert!(!is_safe_external_https_url("data:text/html,<h1>x</h1>"));
    assert!(!is_safe_external_https_url("https://user:pass@example.com"));

    let cleaned = sanitize_tool_ids(
        &[
            s("vscode"),
            s(" vscode "),
            s("git; rm -rf /"),
            s("../etc/passwd"),
            s("android-studio"),
            s("$(whoami)"),
        ],
        64,
    );
    assert_eq!(cleaned, vec![s("vscode"), s("android-studio")]);

    let vscode = find_tool("vscode").unwrap();
    let nmap = find_tool("nmap").unwrap();
    let kali = find_tool("kali-linux").unwrap();
    assert!(!is_cybersecurity_tool(vscode.id));
    assert!(is_cybersecurity_tool(nmap.id));
    assert!(is_cybersecurity_tool(kali.id));
    assert!(requires_elevated_install("docker", PlatformOS::Windows));
    assert!(!requires_elevated_install("vscode", PlatformOS::Macos));

    let summary = analyze_install_consent(&[vscode, nmap, kali], PlatformOS::Windows);
    assert_eq!(summary.total_count, 3);
    assert!(summary.has_security_tools);
    assert!(summary.requires_admin_prompt);
    assert_eq!(summary.security_tool_names, vec![nmap.name, kali.name]);
}

#[test]
fn toolkit_logic_filters_counts_and_scripts() {
    let complex = filter_tools(
        IT_TOOLS,
        ToolCategoryId::All,
        "",
        &[],
        Some(InstallComplexity::Complex),
    );
    assert!(complex.len() >= 10);
    assert!(complex.iter().all(|t| t.install_complexity == InstallComplexity::Complex));

    let vm = filter_tools(IT_TOOLS, ToolCategoryId::VirtualizationLinux, "", &[], None);
    assert_eq!(vm.len(), 5);

    let burp = filter_tools(IT_TOOLS, ToolCategoryId::All, "PortSwigger", &[], None);
    assert_eq!(burp.len(), 1);
    assert_eq!(burp[0].id, "burpsuite");

    let counts = get_category_counts(IT_TOOLS, &[s("vscode"), s("docker"), s("missing-id")]);
    assert_eq!(counts[&ToolCategoryId::All], 71);
    assert_eq!(counts[&ToolCategoryId::Favorites], 2);
    assert_eq!(counts[&ToolCategoryId::OsBoot], 10);

    let flutter = find_tool("flutter").unwrap();
    assert!(get_platform_download(flutter, PlatformOS::Windows).cli_command.contains("Google.Flutter"));
    assert!(get_platform_download(flutter, PlatformOS::Macos).cli_command.contains("brew install --cask flutter"));

    let vscode = find_tool("vscode").unwrap();
    let mac_shortcuts = filter_commands(vscode.commands, "cmd", Some(CommandGroup::Shortcut), PlatformOS::Macos);
    assert!(mac_shortcuts.len() >= 2);

    assert_eq!(
        get_upgrade_cli_command("winget install -e --id Microsoft.VisualStudioCode"),
        "winget upgrade -e --id Microsoft.VisualStudioCode"
    );
    assert_eq!(
        get_upgrade_cli_command("brew install --cask visual-studio-code"),
        "brew upgrade --cask visual-studio-code"
    );
    assert_eq!(get_upgrade_cli_command("wsl --install -d Ubuntu"), "wsl --update");

    let git = find_tool("git").unwrap();
    let wsl = find_tool("wsl-ubuntu").unwrap();
    let win_script = generate_install_script(
        &[vscode, git, wsl],
        PlatformOS::Windows,
        &[s("vscode"), s("git")],
        Some(&[s("vscode")]),
    );
    assert!(win_script.content.contains("winget upgrade -e --id Microsoft.VisualStudioCode"));
    assert!(win_script.content.contains("# ข้าม Git (เป็นเวอร์ชันล่าสุดอยู่แล้ว)"));
    assert!(win_script.content.contains("\nwsl --install -d Ubuntu\n"));

    let added = toggle_id_in_list(&[s("vscode")], "git");
    assert_eq!(added, vec![s("vscode"), s("git")]);
    assert_eq!(toggle_id_in_list(&added, "vscode"), vec![s("git")]);

    // Extended filters: status filter, hide_unsupported_os, and Thai/English search aliases
    let installed_only = filter_tools_extended(
        IT_TOOLS,
        &CatalogFilterOptions {
            category: ToolCategoryId::All,
            query: "",
            favorites: &[],
            complexity: None,
            status_filter: InstallStatusFilter::Installed,
            installed_ids: &[s("vscode"), s("git")],
            updatable_ids: &[s("git")],
            hide_unsupported_os: false,
            selected_os: PlatformOS::Windows,
        },
    );
    assert_eq!(installed_only.len(), 2);

    let has_update_only = filter_tools_extended(
        IT_TOOLS,
        &CatalogFilterOptions {
            category: ToolCategoryId::All,
            query: "",
            favorites: &[],
            complexity: None,
            status_filter: InstallStatusFilter::HasUpdate,
            installed_ids: &[s("vscode"), s("git")],
            updatable_ids: &[s("git"), s("docker")],
            hide_unsupported_os: false,
            selected_os: PlatformOS::Windows,
        },
    );
    assert_eq!(has_update_only.len(), 1);
    assert_eq!(has_update_only[0].id, "git");

    let win_supported = filter_tools_extended(
        IT_TOOLS,
        &CatalogFilterOptions {
            category: ToolCategoryId::All,
            query: "",
            favorites: &[],
            complexity: None,
            status_filter: InstallStatusFilter::All,
            installed_ids: &[],
            updatable_ids: &[],
            hide_unsupported_os: true,
            selected_os: PlatformOS::Windows,
        },
    );
    assert!(!win_supported.iter().any(|t| t.id == "iterm2"));
    assert!(win_supported.iter().any(|t| t.id == "windows-terminal"));

    let thai_db = filter_tools(IT_TOOLS, ToolCategoryId::All, "ฐานข้อมูล", &[], None);
    assert!(thai_db.iter().any(|t| t.id == "postgresql"));
    assert!(thai_db.iter().any(|t| t.id == "dbeaver"));

    let csharp_alias = filter_tools(IT_TOOLS, ToolCategoryId::All, "csharp", &[], None);
    assert!(csharp_alias.iter().any(|t| t.id == "dotnet-sdk"));

    // Custom Pack Export/Import (.mitpack.json) strict allowlist validation
    let all_ids: Vec<&str> = IT_TOOLS.iter().map(|t| t.id).collect();
    let exported = export_custom_pack_json(
        "CS101 Lab",
        &[s("vscode"), s("git; rm -rf /"), s("python"), s("vscode")],
        &all_ids,
        PlatformOS::Windows,
        "2026-12-24T06:00:00.000Z",
    );
    let parsed_pack = parse_custom_pack_json(&exported, &all_ids);
    assert!(parsed_pack.ok);
    assert_eq!(parsed_pack.name.as_deref(), Some("CS101 Lab"));
    assert_eq!(parsed_pack.tool_ids, vec![s("vscode"), s("python")]);

    let dirty_import = parse_custom_pack_json(
        r#"{"mitPack":1,"name":"Lab","toolIds":["git","../evil","unknown-id","docker"]}"#,
        &all_ids,
    );
    assert!(dirty_import.ok);
    assert_eq!(dirty_import.tool_ids, vec![s("git"), s("docker")]);
    assert_eq!(dirty_import.ignored_ids, vec![s("../evil"), s("unknown-id")]);

    let bad_import = parse_custom_pack_json(r#"{"mitPack":1,"name":"Bad","toolIds":["evil;whoami"]}"#, &all_ids);
    assert!(!bad_import.ok);

    assert_eq!(
        merge_queue_ids(&[s("vscode"), s("git")], &[s("git"), s("python")]),
        vec![s("vscode"), s("git"), s("python")]
    );
}

#[test]
fn install_progress_and_relative_thai_time() {
    assert_eq!(
        detect_host_os(&HostOSDetectInput {
            native_platform: Some(PlatformOS::Macos),
            platform: Some("Win32"),
            ..Default::default()
        }),
        DetectedHostOS::Macos
    );
    assert_eq!(
        detect_host_os(&HostOSDetectInput {
            platform: Some("iPhone"),
            user_agent: Some("iPhone OS 18 Mac OS X"),
            ..Default::default()
        }),
        DetectedHostOS::Unknown
    );
    assert_eq!(
        detect_host_os(&HostOSDetectInput {
            platform: Some("Linux x86_64"),
            user_agent: Some("X11; Linux x86_64"),
            ..Default::default()
        }),
        DetectedHostOS::Linux
    );

    assert!(is_os_mismatched(PlatformOS::Macos, DetectedHostOS::Windows));
    assert!(!is_os_mismatched(PlatformOS::Windows, DetectedHostOS::Unknown));

    let mb = parse_progress_from_output_line(
        "\x1b[32m████████████░░░░░░░░  42.5 MB / 98.4 MB\x1b[0m",
        12,
        InstallPhase::Downloading,
    );
    assert_eq!(mb.phase, InstallPhase::Downloading);
    assert_eq!(mb.progress, 37);
    assert_eq!(mb.transferred_text.as_deref(), Some("42.5 MB / 98.4 MB"));
    assert!(mb.is_progress_only_line);

    let wsl = parse_progress_from_output_line("4\x005\x00.\x005\x00%", 12, InstallPhase::Downloading);
    assert_eq!(wsl.phase, InstallPhase::Downloading);
    assert_eq!(wsl.progress, 38);
    assert!(wsl.is_progress_only_line);

    let regress = parse_progress_from_output_line("15.0%", 82, InstallPhase::Installing);
    assert_eq!(regress.progress, 82);
    assert_eq!(regress.phase, InstallPhase::Installing);

    let done = parse_progress_from_output_line("Successfully installed", 82, InstallPhase::Installing);
    assert_eq!(done.phase, InstallPhase::Completed);
    assert_eq!(done.progress, 98);

    let now_ms = parse_iso_timestamp("2026-12-20T12:00:00.000Z").unwrap().0;
    assert_eq!(format_relative_time_thai("2026-12-20T11:59:40.000Z", now_ms), "เมื่อสักครู่");
    assert_eq!(format_relative_time_thai("2026-12-20T11:55:00.000Z", now_ms), "5 นาทีที่แล้ว");
    assert_eq!(format_relative_time_thai("2026-12-20T09:00:00.000Z", now_ms), "3 ชั่วโมงที่แล้ว");
    assert_eq!(format_relative_time_thai("2026-12-19T10:00:00.000Z", now_ms), "เมื่อวาน");
    assert_eq!(format_relative_time_thai("2026-12-10T10:00:00.000Z", now_ms), "10 ธ.ค. 2569");
    // Midnight ICT rollover for relative date (> 2 days ago)
    assert_eq!(
        format_relative_time_thai_with_offset("2026-12-10T18:30:00.000Z", now_ms, 420),
        "11 ธ.ค. 2569"
    );

    // Local timezone conversion for scan timestamp (UTC+7 ICT = +420 min)
    assert_eq!(
        format_scan_timestamp_thai(Some("2026-12-23T06:00:00.000Z"), 420).as_deref(),
        Some("23 ธ.ค. 2569 13:00")
    );
    // Crossing midnight into 00:00-06:59 ICT must advance day/month/BE year accurately
    assert_eq!(
        format_scan_timestamp_thai(Some("2026-12-23T17:30:00.000Z"), 420).as_deref(),
        Some("24 ธ.ค. 2569 00:30")
    );
    assert_eq!(
        format_scan_timestamp_thai(Some("2026-12-31T18:15:00.000Z"), 420).as_deref(),
        Some("1 ม.ค. 2570 01:15")
    );
    // Input with explicit +07:00 offset (from PowerShell Get-Date -o) must not double-shift
    assert_eq!(
        format_scan_timestamp_thai(Some("2026-12-23T13:00:00+07:00"), 420).as_deref(),
        Some("23 ธ.ค. 2569 13:00")
    );
    // Non-progress message containing 'o'/'O' must NOT be hidden as progress-only line
    let err_pct = parse_progress_from_output_line("Error 50%", 12, InstallPhase::Downloading);
    assert!(!err_pct.is_progress_only_line);
    let bar_o = parse_progress_from_output_line("oooo 50%", 12, InstallPhase::Downloading);
    assert!(bar_o.is_progress_only_line);

    let items = create_initial_job_items(&[s("vscode"), s("git")], "2026-12-20T16:00:00.000Z", &[], &[]);
    let mut state = InstallJobState {
        job_id: Some(s("job-1")),
        is_running: true,
        target_tool_ids: vec![s("vscode"), s("git")],
        current_tool_id: Some(s("vscode")),
        current_index: 1,
        total: 2,
        overall_progress: calculate_overall_install_progress(&[s("vscode"), s("git")], &items),
        items_by_tool_id: items,
        started_at: Some(s("2026-12-20T16:00:00.000Z")),
        ..create_idle_install_job()
    };
    state = reduce_install_progress_event(
        &state,
        &NativeInstallProgressEvent {
            job_id: Some(s("job-1")),
            tool_id: s("vscode"),
            action: None,
            index: Some(1),
            total: Some(2),
            status: InstallStatus::Success,
            message: Some(s("ติดตั้งเรียบร้อยแล้ว")),
            log_line: None,
            progress: None,
            phase: None,
            transferred_text: None,
        },
        "2026-12-20T16:01:00.000Z",
    );
    state = reduce_install_progress_event(
        &state,
        &NativeInstallProgressEvent {
            job_id: Some(s("job-1")),
            tool_id: s("git"),
            action: None,
            index: Some(2),
            total: Some(2),
            status: InstallStatus::Error,
            message: Some(s("เครือข่ายขัดข้อง")),
            log_line: None,
            progress: Some(35),
            phase: None,
            transferred_text: None,
        },
        "2026-12-20T16:02:00.000Z",
    );
    assert_eq!(state.overall_progress, 68);
    let hist = build_history_entries_from_job(
        &InstallJobState { is_running: false, finished: true, ..state },
        PlatformOS::Windows,
        "2026-12-20T16:05:00.000Z",
    );
    assert_eq!(hist.len(), 2);
    assert_eq!(hist[0].status, HistoryStatus::Completed);
    assert_eq!(hist[1].status, HistoryStatus::Failed);
}

#[test]
fn fifo_queue_and_uninstall_policy() {
    let initial = create_queued_install_job(
        &[
            QueuedInstallTask { tool_id: s("vscode"), action: InstallAction::Install, deep_clean: true },
            QueuedInstallTask { tool_id: s("vscode"), action: InstallAction::Update, deep_clean: true },
        ],
        "2026-12-20T17:00:00.000Z",
        "job-q1",
    );
    assert_eq!(initial.total, 1);

    let (mut state, added) = append_tasks_to_install_job(
        &initial,
        &[
            QueuedInstallTask { tool_id: s("vscode"), action: InstallAction::Install, deep_clean: true },
            QueuedInstallTask { tool_id: s("git"), action: InstallAction::Update, deep_clean: true },
            QueuedInstallTask { tool_id: s("nodejs"), action: InstallAction::Install, deep_clean: true },
        ],
    );
    assert_eq!(added.len(), 2);
    assert_eq!(get_waiting_queue_count(&state), 2);
    assert_eq!(get_waiting_queue_position(&state, "git"), Some(1));
    assert_eq!(get_waiting_queue_position(&state, "nodejs"), Some(2));
    assert!(is_tool_active_or_queued_in_job(&state, "vscode"));
    assert_eq!(
        filter_enqueueable_tool_ids(&[s("vscode"), s("git"), s("docker"), s("docker")], &state),
        vec![s("docker")]
    );

    let (_, removed_active) = cancel_queued_tool_in_job(&state, "vscode", "2026-12-20T17:00:05.000Z");
    assert!(!removed_active);
    let (next_s, removed_git) = cancel_queued_tool_in_job(&state, "git", "2026-12-20T17:00:06.000Z");
    assert!(removed_git);
    state = next_s;
    let (all_c, c_ids) = cancel_all_pending_in_job(&state, "2026-12-20T17:00:10.000Z");
    assert_eq!(c_ids, vec![s("nodejs")]);
    let fin = finalize_install_job_session(&all_c, "2026-12-20T17:00:11.000Z", true);
    assert!(fin.cancelled);

    let win_term = find_tool("windows-terminal").unwrap();
    let wsl_ubuntu = find_tool("wsl-ubuntu").unwrap();
    let kali = find_tool("kali-linux").unwrap();
    let vscode = find_tool("vscode").unwrap();
    let git = find_tool("git").unwrap();

    assert!(!get_tool_uninstall_policy(win_term, PlatformOS::Windows).can_auto_uninstall);
    assert!(!get_tool_uninstall_policy(wsl_ubuntu, PlatformOS::Windows).can_auto_uninstall);
    assert!(!get_tool_uninstall_policy(kali, PlatformOS::Windows).can_auto_uninstall);
    assert!(get_tool_uninstall_policy(kali, PlatformOS::Macos).can_auto_uninstall);
    let vscode_pol = get_tool_uninstall_policy(vscode, PlatformOS::Windows);
    assert!(vscode_pol.can_auto_uninstall);
    assert!(!vscode_pol.deep_clean_default, "vscode deep clean must be opt-in to protect ~/.vscode extensions");
    assert!(vscode_pol.deep_clean_warning.is_some());

    let git_pol = get_tool_uninstall_policy(git, PlatformOS::Windows);
    assert!(git_pol.can_auto_uninstall);
    assert!(git_pol.deep_clean_default);
    assert_eq!(
        git_pol.preserved_items.iter().filter(|s| s.contains(".gitconfig")).count(),
        1,
        "git uninstall policy must not duplicate .gitconfig mention"
    );
    assert_eq!(
        git_pol.preserved_items.iter().filter(|s| s.contains("SSH")).count(),
        1,
        "git uninstall policy must not duplicate SSH mention"
    );
    assert_eq!(
        get_uninstall_cli_preview(vscode, PlatformOS::Windows),
        "winget uninstall -e --id Microsoft.VisualStudioCode --purge"
    );
    assert_eq!(
        get_uninstall_cli_preview(git, PlatformOS::Macos),
        "brew uninstall git"
    );
    assert_eq!(get_install_phase_label(InstallPhase::Cleaning, InstallAction::Uninstall), "กำลังล้างไฟล์ตกค้าง");

    let mut rm_job = create_queued_install_job(
        &[QueuedInstallTask { tool_id: s("vscode"), action: InstallAction::Uninstall, deep_clean: true }],
        "2026-12-20T18:00:00.000Z",
        "job-rm-1",
    );
    rm_job = mark_tool_starting_in_job(
        &rm_job,
        &QueuedInstallTask { tool_id: s("vscode"), action: InstallAction::Uninstall, deep_clean: true },
        "2026-12-20T18:00:01.000Z",
    );
    rm_job = mark_tool_outcome_in_job(
        &rm_job,
        "vscode",
        InstallStatus::Success,
        Some(s("ถอนการติดตั้งสำเร็จและล้างไฟล์ตกค้าง 3 รายการ")),
        None,
        "2026-12-20T18:01:00.000Z",
    );
    let h = build_history_entry_for_tool(&rm_job, "vscode", PlatformOS::Windows, "2026-12-20T18:01:00.000Z").unwrap();
    assert_eq!(h.action, Some(InstallAction::Uninstall));
    assert_eq!(h.message, "ถอนการติดตั้งสำเร็จและล้างไฟล์ตกค้าง 3 รายการ");
}

#[test]
fn system_check_probes_parser_and_tauri_parity() {
    let all_ids: Vec<&str> = IT_TOOLS.iter().map(|t| t.id).collect();
    for tool in IT_TOOLS {
        let probe = find_probe(tool.id).expect("missing probe");
        if tool.supported_os.map(|l| l.contains(&PlatformOS::Windows)).unwrap_or(true) {
            assert!(
                !probe.windows.commands.is_empty()
                    || !probe.windows.paths.is_empty()
                    || probe.windows.wsl_distro.is_some()
                    || probe.windows.vbox_match.is_some(),
                "win probe {}",
                tool.id
            );
        }
        if tool.supported_os.map(|l| l.contains(&PlatformOS::Macos)).unwrap_or(true) {
            assert!(
                !probe.macos.commands.is_empty()
                    || !probe.macos.apps.is_empty()
                    || probe.macos.vbox_match.is_some(),
                "mac probe {}",
                tool.id
            );
        }
    }

    let ps1 = generate_system_check_script(IT_TOOLS, PlatformOS::Windows);
    assert_eq!(ps1.filename, "mit-system-check.ps1");
    assert!(ps1.content.contains("Set-Clipboard"));
    let sh = generate_system_check_script(IT_TOOLS, PlatformOS::Macos);
    assert_eq!(sh.filename, "mit-system-check.sh");
    assert!(sh.content.contains("pbcopy"));

    let noisy = r#"
PS C:\Users\Student> ./mit-system-check.ps1
{"mitSystemCheck":1,"os":"windows","scannedAt":"2026-12-20T07:00:00Z","installed":["vscode","git","nodejs","unknown-app","vscode"],"versions":{"nodejs":"v22.12.0","git":"git version 2.47.1.windows.1","unknown-app":"1.0.0"}}
"#;
    let parsed = parse_system_check_result(noisy, &all_ids, "2026-12-20T07:00:00Z");
    assert!(parsed.ok);
    assert_eq!(parsed.installed_ids, vec![s("vscode"), s("git"), s("nodejs")]);
    assert_eq!(parsed.ignored_ids, vec![s("unknown-app")]);
    assert_eq!(parsed.versions.get("git").map(|v| v.as_str()), Some("v2.47.1"));

    // Sanitize version strings cleanly
    assert_eq!(sanitize_version_string("git version 2.56.1.windows.2").as_deref(), Some("v2.56.1"));
    assert_eq!(sanitize_version_string("1.151.1").as_deref(), Some("v1.151.1"));
    assert_eq!(sanitize_version_string("V22.12.0").as_deref(), Some("v22.12.0"));
    assert_eq!(sanitize_version_string("  ·  "), None);

    // Attempt-3 false positive protection: free-form prose / error text must be rejected!
    let prose = parse_system_check_result(
        "Error: git not found, please go install python",
        &all_ids,
        "2026-12-20T07:00:00Z",
    );
    assert!(!prose.ok);
    assert!(prose.installed_ids.is_empty());

    let random_json = parse_system_check_result(
        r#"{"error":"git not found"}"#,
        &all_ids,
        "2026-12-20T07:00:00Z",
    );
    assert!(!random_json.ok);

    let mixed_list = parse_system_check_result(
        "error, git, python",
        &all_ids,
        "2026-12-20T07:00:00Z",
    );
    assert!(!mixed_list.ok);

    // Valid explicit structured lists still work
    let json_arr = parse_system_check_result(
        r#"["vscode", "git", "unknown-app"]"#,
        &all_ids,
        "2026-12-20T07:00:00Z",
    );
    assert!(json_arr.ok);
    assert_eq!(json_arr.installed_ids, vec![s("vscode"), s("git")]);
    assert_eq!(json_arr.ignored_ids, vec![s("unknown-app")]);

    let clean_csv = parse_system_check_result(
        "vscode, git, nodejs",
        &all_ids,
        "2026-12-20T07:00:00Z",
    );
    assert!(clean_csv.ok);
    assert_eq!(clean_csv.installed_ids, vec![s("vscode"), s("git"), s("nodejs")]);

    let clean_lines = parse_system_check_result(
        "vscode\ngit\npython\n",
        &all_ids,
        "2026-12-20T07:00:00Z",
    );
    assert!(clean_lines.ok);
    assert_eq!(clean_lines.installed_ids, vec![s("vscode"), s("git"), s("python")]);

    assert_eq!(
        merge_installed_state(&[s("vscode")], &[s("git"), s("vscode")], false),
        vec![s("vscode"), s("git")]
    );
    assert!(should_trigger_focus_rescan(None, 1000.0, AUTO_RESCAN_COOLDOWN_MS));
    assert!(!should_trigger_focus_rescan(Some(1000.0), 1000.0 + AUTO_RESCAN_COOLDOWN_MS - 1.0, AUTO_RESCAN_COOLDOWN_MS));
    assert!(should_trigger_focus_rescan(Some(1000.0), 1000.0 + AUTO_RESCAN_COOLDOWN_MS, AUTO_RESCAN_COOLDOWN_MS));

    // Verify src-tauri Rust backend security, probe parity, and no shell execution
    let root = repo_root();
    let scanner_rs = fs::read_to_string(root.join("src-tauri/src/scanner.rs")).unwrap();
    let installer_rs = fs::read_to_string(root.join("src-tauri/src/installer.rs")).unwrap();
    let uninstaller_rs = fs::read_to_string(root.join("src-tauri/src/uninstaller.rs")).unwrap();
    let doctor_rs = fs::read_to_string(root.join("src-tauri/src/doctor.rs")).unwrap();

    for tool in IT_TOOLS {
        assert!(scanner_rs.contains(&format!("\"{}\"", tool.id)), "scanner missing {}", tool.id);
    }
    for banned in [
        "Command::new(\"cmd\")",
        "Command::new(\"powershell\")",
        "Command::new(\"sh\")",
        "Command::new(\"bash\")",
        "\"-Command\"",
        "\"/c\"",
    ] {
        assert!(!installer_rs.contains(banned), "installer contains {banned}");
        assert!(!uninstaller_rs.contains(banned), "uninstaller contains {banned}");
        assert!(!doctor_rs.contains(banned), "doctor contains {banned}");
    }

    // Strict parity: every tool's catalog CLI command must match src-tauri/src/installer.rs INSTALL_SPECS
    // so InstallConsentModal and Batch Scripts never diverge from what the Rust backend actually executes.
    let specs_body = installer_rs
        .split("pub static INSTALL_SPECS")
        .nth(1)
        .and_then(|s| s.split("pub static MANUAL_DOWNLOAD_TOOLS").next())
        .expect("INSTALL_SPECS section in installer.rs");
    let manual_body = installer_rs
        .split("pub static MANUAL_DOWNLOAD_TOOLS")
        .nth(1)
        .and_then(|s| s.split("pub fn get_install_spec").next())
        .expect("MANUAL_DOWNLOAD_TOOLS section in installer.rs");

    for tool in IT_TOOLS {
        if tool.manual_download_only {
            assert!(
                manual_body.contains(&format!("\"{}\"", tool.id)),
                "manual tool {} missing from installer.rs MANUAL_DOWNLOAD_TOOLS",
                tool.id
            );
            continue;
        }

        let needle = format!("id: \"{}\",", tool.id);
        let entry_start = specs_body
            .find(&needle)
            .unwrap_or_else(|| panic!("tool {} missing from installer.rs INSTALL_SPECS", tool.id));
        let entry_slice = &specs_body[entry_start..];
        let entry_end = entry_slice
            .find("\n    },")
            .unwrap_or(entry_slice.len());
        let entry = &entry_slice[..entry_end];

        let win_part = entry
            .split("windows:")
            .nth(1)
            .and_then(|s| s.split("macos:").next())
            .expect("windows spec");
        let mac_part = entry.split("macos:").nth(1).expect("macos spec");

        let extract_expected_cli = |part: &str| -> Option<String> {
            let trimmed = part.trim();
            if trimmed.starts_with("None") {
                return None;
            }
            if let Some(rest) = trimmed.strip_prefix("winget_spec!(\"") {
                let pkg = rest.split('"').next()?;
                return Some(format!("winget install -e --id {pkg}"));
            }
            if let Some(rest) = trimmed.strip_prefix("brew_cask_spec!(\"") {
                let pkg = rest.split('"').next()?;
                return Some(format!("brew install --cask {pkg}"));
            }
            if let Some(rest) = trimmed.strip_prefix("brew_spec!(\"") {
                let pkg = rest.split('"').next()?;
                return Some(format!("brew install {pkg}"));
            }
            if trimmed.contains("bin: \"wsl\"") {
                let distro = trimmed.split("\"-d\",").nth(1)?.split('"').nth(1)?;
                return Some(format!("wsl --install -d {distro}"));
            }
            panic!("unexpected spec syntax for {}: {trimmed}", tool.id);
        };

        if let Some(win_cli) = extract_expected_cli(win_part) {
            assert_eq!(
                tool.downloads.windows.cli_command.trim(),
                win_cli,
                "Windows CLI parity mismatch for {}",
                tool.id
            );
        }
        if let Some(mac_cli) = extract_expected_cli(mac_part) {
            assert_eq!(
                tool.downloads.macos.cli_command.trim(),
                mac_cli,
                "macOS CLI parity mismatch for {}",
                tool.id
            );
        }
    }
}

#[test]
fn tauri_config_csp_versions_and_nsis_hooks() {
    let root = repo_root();
    let conf_raw = fs::read_to_string(root.join("src-tauri/tauri.conf.json")).unwrap();
    let conf: serde_json::Value = serde_json::from_str(&conf_raw).unwrap();

    assert_eq!(conf["identifier"], "com.mit.multiittool.rust");
    assert_eq!(conf["app"]["withGlobalTauri"], false);
    assert_eq!(conf["app"]["windows"][0]["dragDropEnabled"], false);
    assert_eq!(conf["build"]["devUrl"], "http://localhost:1420");
    assert_eq!(conf["app"]["security"]["csp"]["script-src"], "'self' 'wasm-unsafe-eval'");
    assert_eq!(conf["app"]["security"]["csp"]["object-src"], "'none'");
    assert_eq!(conf["app"]["security"]["csp"]["frame-ancestors"], "'none'");

    let cap: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("src-tauri/capabilities/default.json")).unwrap()).unwrap();
    assert_eq!(cap["windows"], serde_json::json!(["main"]));
    assert_eq!(cap["permissions"], serde_json::json!(["core:default"]));

    let hooks = fs::read_to_string(root.join("src-tauri/windows/hooks.nsh")).unwrap();
    assert!(hooks.contains("!macro NSIS_HOOK_POSTUNINSTALL"));
    assert!(hooks.contains("$UpdateMode <> 1"));
    assert!(hooks.contains("RmDir /r \"$LOCALAPPDATA\\${BUNDLEID}\""));
    assert!(hooks.contains("RmDir /r /REBOOTOK \"$LOCALAPPDATA\\${BUNDLEID}\""));
    assert!(hooks.contains("RmDir /r \"$APPDATA\\${BUNDLEID}\""));
    assert!(hooks.contains("DeleteRegKey SHCTX \"${MANUPRODUCTKEY}\""));

    let pkg: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("package.json")).unwrap()).unwrap();
    let tauri_ver = conf["version"].as_str().unwrap();
    let cargo_root = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let cargo_tauri = fs::read_to_string(root.join("src-tauri/Cargo.toml")).unwrap();
    assert_eq!(pkg["version"].as_str().unwrap(), tauri_ver);
    assert!(cargo_root.contains(&format!("version = \"{tauri_ver}\"")));
    assert!(cargo_tauri.contains(&format!("version = \"{tauri_ver}\"")));
}
