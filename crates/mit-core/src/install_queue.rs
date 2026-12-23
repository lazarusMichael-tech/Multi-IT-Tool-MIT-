use std::collections::HashSet;
use crate::install_progress::{calculate_overall_install_progress, create_initial_job_items};
use crate::types::{
    InstallAction, InstallFailure, InstallJobState, InstallPhase, InstallStatus, QueuedInstallTask,
    ToolInstallProgress,
};

fn get_action_verb_for_tasks(actions: &[InstallAction]) -> &'static str {
    if actions.is_empty() {
        return "ดำเนินการ";
    }
    let first = actions[0];
    if actions.iter().all(|&a| a == first) {
        match first {
            InstallAction::Uninstall => "ถอนการติดตั้ง",
            InstallAction::Update => "อัปเดต",
            InstallAction::Install => "ติดตั้ง",
        }
    } else {
        "ดำเนินการ"
    }
}

const fn get_prep_message(action: InstallAction) -> &'static str {
    match action {
        InstallAction::Uninstall => "กำลังเตรียมถอนการติดตั้ง...",
        InstallAction::Update => "กำลังเตรียมการอัปเดต...",
        InstallAction::Install => "กำลังเตรียมการติดตั้ง...",
    }
}

const fn get_queued_message(action: InstallAction) -> &'static str {
    match action {
        InstallAction::Uninstall => "รอคิวถอนการติดตั้ง...",
        InstallAction::Update => "รอคิวอัปเดต...",
        InstallAction::Install => "รอคิวติดตั้ง...",
    }
}

pub fn is_tool_active_or_queued_in_job(job: &InstallJobState, tool_id: &str) -> bool {
    if !job.is_running {
        return false;
    }
    matches!(
        job.items_by_tool_id.get(tool_id).map(|i| i.status),
        Some(InstallStatus::Starting | InstallStatus::Running | InstallStatus::Queued)
    )
}

pub fn filter_enqueueable_tool_ids(tool_ids: &[String], job: &InstallJobState) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for id in tool_ids {
        if seen.insert(id.as_str()) && !is_tool_active_or_queued_in_job(job, id) {
            result.push(id.clone());
        }
    }
    result
}

pub fn get_waiting_queue_position(job: &InstallJobState, tool_id: &str) -> Option<usize> {
    if !job.is_running {
        return None;
    }
    if job.items_by_tool_id.get(tool_id).map(|i| i.status) != Some(InstallStatus::Queued) {
        return None;
    }
    let mut position = 0;
    for id in &job.target_tool_ids {
        if job.items_by_tool_id.get(id).map(|i| i.status) == Some(InstallStatus::Queued) {
            position += 1;
            if id == tool_id {
                return Some(position);
            }
        }
    }
    None
}

pub fn get_waiting_queue_count(job: &InstallJobState) -> usize {
    if !job.is_running {
        return 0;
    }
    job.target_tool_ids
        .iter()
        .filter(|id| job.items_by_tool_id.get(*id).map(|i| i.status) == Some(InstallStatus::Queued))
        .count()
}

pub fn create_queued_install_job(
    tasks: &[QueuedInstallTask],
    started_at_iso: &str,
    job_id: &str,
) -> InstallJobState {
    let mut seen = HashSet::new();
    let mut unique_tasks = Vec::new();
    for task in tasks {
        if seen.insert(task.tool_id.as_str()) {
            unique_tasks.push(task);
        }
    }

    let ids: Vec<String> = unique_tasks.iter().map(|t| t.tool_id.clone()).collect();
    let update_ids: Vec<String> = unique_tasks
        .iter()
        .filter(|t| t.action == InstallAction::Update)
        .map(|t| t.tool_id.clone())
        .collect();
    let uninstall_ids: Vec<String> = unique_tasks
        .iter()
        .filter(|t| t.action == InstallAction::Uninstall)
        .map(|t| t.tool_id.clone())
        .collect();
    let actions: Vec<InstallAction> = unique_tasks.iter().map(|t| t.action).collect();
    let prep_verb = get_action_verb_for_tasks(&actions);

    let initial_items = create_initial_job_items(&ids, started_at_iso, &update_ids, &uninstall_ids);
    let overall = calculate_overall_install_progress(&ids, &initial_items);
    let total = ids.len();

    InstallJobState {
        job_id: Some(job_id.to_string()),
        is_running: total > 0,
        current_tool_id: ids.first().cloned(),
        current_index: usize::from(total > 0),
        total,
        status_message: if total > 0 {
            Some(format!("กำลังเตรียม{prep_verb} {total} โปรแกรม..."))
        } else {
            None
        },
        target_tool_ids: ids,
        completed_ids: Vec::new(),
        failed: Vec::new(),
        items_by_tool_id: initial_items,
        overall_progress: overall,
        logs: Vec::new(),
        started_at: Some(started_at_iso.to_string()),
        finished_at: None,
        finished: total == 0,
        cancelled: false,
    }
}

pub fn append_tasks_to_install_job(
    prev: &InstallJobState,
    tasks: &[QueuedInstallTask],
) -> (InstallJobState, Vec<QueuedInstallTask>) {
    let mut seen = HashSet::new();
    let mut added_tasks = Vec::new();
    for task in tasks {
        if seen.insert(task.tool_id.as_str())
            && !is_tool_active_or_queued_in_job(prev, &task.tool_id)
        {
            added_tasks.push(task.clone());
        }
    }

    if added_tasks.is_empty() {
        return (prev.clone(), Vec::new());
    }

    let added_set: HashSet<&str> = added_tasks.iter().map(|t| t.tool_id.as_str()).collect();
    let mut next_target_ids: Vec<String> = prev
        .target_tool_ids
        .iter()
        .filter(|id| !added_set.contains(id.as_str()))
        .cloned()
        .collect();
    next_target_ids.extend(added_tasks.iter().map(|t| t.tool_id.clone()));

    let mut next_items = prev.items_by_tool_id.clone();
    for task in &added_tasks {
        next_items.insert(
            task.tool_id.clone(),
            ToolInstallProgress {
                tool_id: task.tool_id.clone(),
                action: Some(task.action),
                status: InstallStatus::Queued,
                phase: InstallPhase::Queued,
                progress: 0,
                transferred_text: None,
                message: Some(get_queued_message(task.action).to_string()),
                error: None,
                started_at: None,
                finished_at: None,
                logs: Vec::new(),
            },
        );
    }

    let next_completed: Vec<String> = prev
        .completed_ids
        .iter()
        .filter(|id| !added_set.contains(id.as_str()))
        .cloned()
        .collect();
    let next_failed: Vec<InstallFailure> = prev
        .failed
        .iter()
        .filter(|f| !added_set.contains(f.tool_id.as_str()))
        .cloned()
        .collect();
    let total = next_target_ids.len();
    let current_index = prev
        .current_tool_id
        .as_deref()
        .and_then(|cid| next_target_ids.iter().position(|id| id == cid))
        .map(|pos| pos + 1)
        .unwrap_or(prev.current_index);

    let added_actions: Vec<InstallAction> = added_tasks.iter().map(|t| t.action).collect();
    let verb = get_action_verb_for_tasks(&added_actions);
    let overall = calculate_overall_install_progress(&next_target_ids, &next_items);

    let next_job = InstallJobState {
        is_running: true,
        finished: false,
        cancelled: false,
        target_tool_ids: next_target_ids,
        current_index,
        total,
        completed_ids: next_completed,
        failed: next_failed,
        items_by_tool_id: next_items,
        overall_progress: overall,
        status_message: Some(format!(
            "เพิ่ม {} รายการเข้าคิว{verb}แล้ว (รวมทั้งหมด {total} โปรแกรม)",
            added_tasks.len()
        )),
        ..prev.clone()
    };

    (next_job, added_tasks)
}

pub fn mark_tool_starting_in_job(
    prev: &InstallJobState,
    task: &QueuedInstallTask,
    started_at_iso: &str,
) -> InstallJobState {
    let mut next_target_ids = prev.target_tool_ids.clone();
    if !next_target_ids.iter().any(|id| id == &task.tool_id) {
        next_target_ids.push(task.tool_id.clone());
    }
    let index = next_target_ids
        .iter()
        .position(|id| id == &task.tool_id)
        .map(|p| p + 1)
        .unwrap_or(1);
    let total = next_target_ids.len();

    let mut next_items = prev.items_by_tool_id.clone();
    next_items.insert(
        task.tool_id.clone(),
        ToolInstallProgress {
            tool_id: task.tool_id.clone(),
            action: Some(task.action),
            status: InstallStatus::Starting,
            phase: InstallPhase::Preparing,
            progress: 2,
            transferred_text: None,
            message: Some(get_prep_message(task.action).to_string()),
            error: None,
            started_at: Some(started_at_iso.to_string()),
            finished_at: None,
            logs: Vec::new(),
        },
    );

    let verb = get_action_verb_for_tasks(&[task.action]);
    let overall = calculate_overall_install_progress(&next_target_ids, &next_items);

    InstallJobState {
        is_running: true,
        finished: false,
        target_tool_ids: next_target_ids,
        current_tool_id: Some(task.tool_id.clone()),
        current_index: index,
        total,
        items_by_tool_id: next_items,
        overall_progress: overall,
        status_message: Some(format!("กำลังเตรียม{verb} ({index}/{total})...")),
        ..prev.clone()
    }
}

pub fn mark_tool_outcome_in_job(
    prev: &InstallJobState,
    tool_id: &str,
    status: InstallStatus,
    message: Option<String>,
    error: Option<String>,
    finished_at_iso: &str,
) -> InstallJobState {
    let mut item = prev
        .items_by_tool_id
        .get(tool_id)
        .cloned()
        .unwrap_or(ToolInstallProgress {
            tool_id: tool_id.to_string(),
            action: None,
            status: InstallStatus::Starting,
            phase: InstallPhase::Preparing,
            progress: 0,
            transferred_text: None,
            message: None,
            error: None,
            started_at: None,
            finished_at: None,
            logs: Vec::new(),
        });

    let action = item.action.unwrap_or(InstallAction::Install);
    let verb = get_action_verb_for_tasks(&[action]);
    let mut next_completed = prev.completed_ids.clone();
    let mut next_failed = prev.failed.clone();

    match status {
        InstallStatus::Success => {
            item.status = InstallStatus::Success;
            item.phase = InstallPhase::Completed;
            item.progress = 100;
            item.message = message
                .or_else(|| item.message.clone())
                .or_else(|| Some(format!("{verb}เรียบร้อยแล้ว")));
            item.error = None;
            if item.finished_at.is_none() {
                item.finished_at = Some(finished_at_iso.to_string());
            }
            if !next_completed.iter().any(|id| id == tool_id) {
                next_completed.push(tool_id.to_string());
            }
            next_failed.retain(|f| f.tool_id != tool_id);
        }
        InstallStatus::Error => {
            let err_text = error
                .or_else(|| item.error.clone())
                .unwrap_or_else(|| format!("{verb}ไม่สำเร็จ"));
            item.status = InstallStatus::Error;
            item.phase = InstallPhase::Failed;
            item.error = Some(err_text.clone());
            item.message = message.or_else(|| Some(err_text.clone()));
            if item.finished_at.is_none() {
                item.finished_at = Some(finished_at_iso.to_string());
            }
            next_completed.retain(|id| id != tool_id);
            next_failed.retain(|f| f.tool_id != tool_id);
            next_failed.push(InstallFailure {
                tool_id: tool_id.to_string(),
                error: err_text,
            });
        }
        _ => {
            item.status = InstallStatus::Cancelled;
            item.phase = InstallPhase::Cancelled;
            item.message = message.or_else(|| Some(format!("ยกเลิกการ{verb}แล้ว")));
            if item.finished_at.is_none() {
                item.finished_at = Some(finished_at_iso.to_string());
            }
            next_completed.retain(|id| id != tool_id);
        }
    }

    let mut next_items = prev.items_by_tool_id.clone();
    next_items.insert(tool_id.to_string(), item);
    let overall = calculate_overall_install_progress(&prev.target_tool_ids, &next_items);

    InstallJobState {
        completed_ids: next_completed,
        failed: next_failed,
        items_by_tool_id: next_items,
        overall_progress: overall,
        ..prev.clone()
    }
}

pub fn cancel_queued_tool_in_job(
    prev: &InstallJobState,
    tool_id: &str,
    finished_at_iso: &str,
) -> (InstallJobState, bool) {
    let Some(existing) = prev.items_by_tool_id.get(tool_id) else {
        return (prev.clone(), false);
    };
    if existing.status != InstallStatus::Queued {
        return (prev.clone(), false);
    }

    let mut next_items = prev.items_by_tool_id.clone();
    let mut updated = existing.clone();
    updated.status = InstallStatus::Cancelled;
    updated.phase = InstallPhase::Cancelled;
    updated.message = Some("นำออกจากคิวแล้ว".to_string());
    updated.finished_at = Some(finished_at_iso.to_string());
    next_items.insert(tool_id.to_string(), updated);

    let overall = calculate_overall_install_progress(&prev.target_tool_ids, &next_items);
    (
        InstallJobState {
            items_by_tool_id: next_items,
            overall_progress: overall,
            ..prev.clone()
        },
        true,
    )
}

pub fn cancel_all_pending_in_job(
    prev: &InstallJobState,
    finished_at_iso: &str,
) -> (InstallJobState, Vec<String>) {
    let mut cancelled_queued_ids = Vec::new();
    let mut next_items = prev.items_by_tool_id.clone();

    for id in &prev.target_tool_ids {
        if let Some(existing) = next_items.get_mut(id) {
            if existing.status == InstallStatus::Queued {
                cancelled_queued_ids.push(id.clone());
                existing.status = InstallStatus::Cancelled;
                existing.phase = InstallPhase::Cancelled;
                existing.message = Some("ยกเลิกแล้ว".to_string());
                existing.finished_at = Some(finished_at_iso.to_string());
            }
        }
    }

    let overall = calculate_overall_install_progress(&prev.target_tool_ids, &next_items);
    (
        InstallJobState {
            cancelled: true,
            items_by_tool_id: next_items,
            overall_progress: overall,
            status_message: Some("กำลังยกเลิกคิวการดำเนินการ...".to_string()),
            ..prev.clone()
        },
        cancelled_queued_ids,
    )
}

pub fn finalize_install_job_session(
    prev: &InstallJobState,
    finished_at_iso: &str,
    cancelled_all: bool,
) -> InstallJobState {
    let mut next_items = prev.items_by_tool_id.clone();

    if cancelled_all {
        for id in &prev.target_tool_ids {
            if let Some(existing) = next_items.get_mut(id) {
                if existing.status == InstallStatus::Queued {
                    existing.status = InstallStatus::Cancelled;
                    existing.phase = InstallPhase::Cancelled;
                    existing.message = Some("ยกเลิกแล้ว".to_string());
                    if existing.finished_at.is_none() {
                        existing.finished_at = Some(finished_at_iso.to_string());
                    }
                }
            }
        }
    }

    let total = prev.target_tool_ids.len();
    let succeeded_count = prev.completed_ids.len();
    let failed_count = prev.failed.len();
    let cancelled_count = prev
        .target_tool_ids
        .iter()
        .filter(|id| next_items.get(*id).map(|i| i.status) == Some(InstallStatus::Cancelled))
        .count();
    let actions: Vec<InstallAction> = prev
        .target_tool_ids
        .iter()
        .map(|id| next_items.get(id).and_then(|i| i.action).unwrap_or(InstallAction::Install))
        .collect();
    let verb = get_action_verb_for_tasks(&actions);

    let status_message = if cancelled_all {
        "ยกเลิกคิวการดำเนินการแล้ว".to_string()
    } else if failed_count == 0 && cancelled_count == 0 {
        format!("{verb}สำเร็จ {succeeded_count}/{total} โปรแกรม — กำลังอัปเดตสถานะเครื่อง...")
    } else if succeeded_count == 0 && failed_count == 0 && cancelled_count > 0 {
        format!("ยกเลิกการ{verb}แล้ว")
    } else {
        let mut parts = vec![format!("สำเร็จ {succeeded_count}")];
        if failed_count > 0 {
            parts.push(format!("ไม่สำเร็จ {failed_count}"));
        }
        if cancelled_count > 0 {
            parts.push(format!("ยกเลิก {cancelled_count}"));
        }
        format!("{verb}เสร็จสิ้น ({})", parts.join(", "))
    };

    let overall = calculate_overall_install_progress(&prev.target_tool_ids, &next_items);
    InstallJobState {
        is_running: false,
        finished: true,
        cancelled: cancelled_all
            || (succeeded_count == 0 && failed_count == 0 && cancelled_count > 0),
        current_tool_id: None,
        items_by_tool_id: next_items,
        overall_progress: overall,
        status_message: Some(status_message),
        finished_at: Some(finished_at_iso.to_string()),
        ..prev.clone()
    }
}
