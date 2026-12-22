import type {
  InstallAction,
  InstallJobState,
  ToolInstallProgress,
} from '../types/toolkit';
import {
  calculateOverallInstallProgress,
  createInitialJobItems,
} from './installProgress';

export interface QueuedInstallTask {
  toolId: string;
  action: InstallAction;
  deepClean?: boolean;
}

function getActionVerbForTasks(actions: InstallAction[]): string {
  if (actions.length === 0) return 'ดำเนินการ';
  const unique = new Set(actions);
  if (unique.size === 1) {
    if (unique.has('uninstall')) return 'ถอนการติดตั้ง';
    if (unique.has('update')) return 'อัปเดต';
    return 'ติดตั้ง';
  }
  return 'ดำเนินการ';
}

function getPrepMessage(action: InstallAction): string {
  if (action === 'uninstall') return 'กำลังเตรียมถอนการติดตั้ง...';
  if (action === 'update') return 'กำลังเตรียมการอัปเดต...';
  return 'กำลังเตรียมการติดตั้ง...';
}

function getQueuedMessage(action: InstallAction): string {
  if (action === 'uninstall') return 'รอคิวถอนการติดตั้ง...';
  if (action === 'update') return 'รอคิวอัปเดต...';
  return 'รอคิวติดตั้ง...';
}

export function isToolActiveOrQueuedInJob(job: InstallJobState, toolId: string): boolean {
  if (!job.isRunning) return false;
  const status = job.itemsByToolId[toolId]?.status;
  return status === 'starting' || status === 'running' || status === 'queued';
}

export function filterEnqueueableToolIds(toolIds: string[], job: InstallJobState): string[] {
  const seen = new Set<string>();
  const result: string[] = [];
  for (const id of toolIds) {
    if (seen.has(id)) continue;
    seen.add(id);
    if (!isToolActiveOrQueuedInJob(job, id)) {
      result.push(id);
    }
  }
  return result;
}

export function getWaitingQueuePosition(job: InstallJobState, toolId: string): number | null {
  if (!job.isRunning) return null;
  if (job.itemsByToolId[toolId]?.status !== 'queued') return null;

  let position = 0;
  for (const id of job.targetToolIds) {
    if (job.itemsByToolId[id]?.status === 'queued') {
      position += 1;
      if (id === toolId) return position;
    }
  }
  return null;
}

export function getWaitingQueueCount(job: InstallJobState): number {
  if (!job.isRunning) return 0;
  let count = 0;
  for (const id of job.targetToolIds) {
    if (job.itemsByToolId[id]?.status === 'queued') {
      count += 1;
    }
  }
  return count;
}

export function createQueuedInstallJob(
  tasks: QueuedInstallTask[],
  startedAtIso: string,
  jobId: string = `job-${Date.now()}`
): InstallJobState {
  const seen = new Set<string>();
  const uniqueTasks: QueuedInstallTask[] = [];
  for (const task of tasks) {
    if (seen.has(task.toolId)) continue;
    seen.add(task.toolId);
    uniqueTasks.push(task);
  }

  const ids = uniqueTasks.map((t) => t.toolId);
  const updateToolIds = uniqueTasks
    .filter((t) => t.action === 'update')
    .map((t) => t.toolId);
  const uninstallToolIds = uniqueTasks
    .filter((t) => t.action === 'uninstall')
    .map((t) => t.toolId);
  const prepVerb = getActionVerbForTasks(uniqueTasks.map((t) => t.action));

  const initialItems = createInitialJobItems(ids, startedAtIso, updateToolIds, uninstallToolIds);

  return {
    jobId,
    isRunning: ids.length > 0,
    targetToolIds: ids,
    currentToolId: ids[0] ?? null,
    currentIndex: ids.length > 0 ? 1 : 0,
    total: ids.length,
    completedIds: [],
    failed: [],
    itemsByToolId: initialItems,
    overallProgress: calculateOverallInstallProgress(ids, initialItems),
    statusMessage:
      ids.length > 0 ? `กำลังเตรียม${prepVerb} ${ids.length} โปรแกรม...` : null,
    logs: [],
    startedAt: startedAtIso,
    finishedAt: null,
    finished: ids.length === 0,
    cancelled: false,
  };
}

export function appendTasksToInstallJob(
  prev: InstallJobState,
  tasks: QueuedInstallTask[]
): { nextJob: InstallJobState; addedTasks: QueuedInstallTask[] } {
  const seen = new Set<string>();
  const addedTasks: QueuedInstallTask[] = [];

  for (const task of tasks) {
    if (seen.has(task.toolId)) continue;
    seen.add(task.toolId);
    if (isToolActiveOrQueuedInJob(prev, task.toolId)) continue;
    addedTasks.push(task);
  }

  if (addedTasks.length === 0) {
    return { nextJob: prev, addedTasks: [] };
  }

  const addedIdSet = new Set(addedTasks.map((t) => t.toolId));
  const nextTargetIds = [
    ...prev.targetToolIds.filter((id) => !addedIdSet.has(id)),
    ...addedTasks.map((t) => t.toolId),
  ];

  const nextItems: Record<string, ToolInstallProgress> = { ...prev.itemsByToolId };
  for (const task of addedTasks) {
    nextItems[task.toolId] = {
      toolId: task.toolId,
      action: task.action,
      status: 'queued',
      phase: 'queued',
      progress: 0,
      message: getQueuedMessage(task.action),
      logs: [],
    };
  }

  const nextCompleted = prev.completedIds.filter((id) => !addedIdSet.has(id));
  const nextFailed = prev.failed.filter((f) => !addedIdSet.has(f.toolId));
  const total = nextTargetIds.length;
  const activePos = prev.currentToolId ? nextTargetIds.indexOf(prev.currentToolId) : -1;

  const addedVerb = getActionVerbForTasks(addedTasks.map((t) => t.action));
  const statusMessage = `เพิ่ม ${addedTasks.length} รายการเข้าคิว${addedVerb}แล้ว (รวมทั้งหมด ${total} โปรแกรม)`;

  return {
    nextJob: {
      ...prev,
      isRunning: true,
      finished: false,
      cancelled: false,
      targetToolIds: nextTargetIds,
      currentIndex: activePos >= 0 ? activePos + 1 : prev.currentIndex,
      total,
      completedIds: nextCompleted,
      failed: nextFailed,
      itemsByToolId: nextItems,
      overallProgress: calculateOverallInstallProgress(nextTargetIds, nextItems),
      statusMessage,
    },
    addedTasks,
  };
}

export function markToolStartingInJob(
  prev: InstallJobState,
  task: QueuedInstallTask,
  startedAtIso: string
): InstallJobState {
  const nextTargetIds = prev.targetToolIds.includes(task.toolId)
    ? prev.targetToolIds
    : [...prev.targetToolIds, task.toolId];
  const index = nextTargetIds.indexOf(task.toolId) + 1;
  const total = nextTargetIds.length;

  const nextItems: Record<string, ToolInstallProgress> = {
    ...prev.itemsByToolId,
    [task.toolId]: {
      toolId: task.toolId,
      action: task.action,
      status: 'starting',
      phase: 'preparing',
      progress: 2,
      message: getPrepMessage(task.action),
      error: undefined,
      startedAt: startedAtIso,
      finishedAt: undefined,
      logs: [],
    },
  };

  const verb = getActionVerbForTasks([task.action]);

  return {
    ...prev,
    isRunning: true,
    finished: false,
    targetToolIds: nextTargetIds,
    currentToolId: task.toolId,
    currentIndex: index,
    total,
    itemsByToolId: nextItems,
    overallProgress: calculateOverallInstallProgress(nextTargetIds, nextItems),
    statusMessage: `กำลังเตรียม${verb} (${index}/${total})...`,
  };
}

export function markToolOutcomeInJob(
  prev: InstallJobState,
  toolId: string,
  outcome: {
    status: 'success' | 'error' | 'cancelled';
    message?: string;
    error?: string;
  },
  finishedAtIso: string
): InstallJobState {
  const existing: ToolInstallProgress = prev.itemsByToolId[toolId] ?? {
    toolId,
    status: 'starting',
    phase: 'preparing',
    progress: 0,
    logs: [],
  };
  const action: InstallAction = existing.action ?? 'install';

  let nextItem: ToolInstallProgress;
  let nextCompleted = prev.completedIds;
  let nextFailed = prev.failed;

  const verb = getActionVerbForTasks([action]);

  if (outcome.status === 'success') {
    nextItem = {
      ...existing,
      status: 'success',
      phase: 'completed',
      progress: 100,
      message: outcome.message ?? existing.message ?? `${verb}เรียบร้อยแล้ว`,
      error: undefined,
      finishedAt: existing.finishedAt ?? finishedAtIso,
    };
    if (!nextCompleted.includes(toolId)) {
      nextCompleted = [...nextCompleted, toolId];
    }
    nextFailed = nextFailed.filter((f) => f.toolId !== toolId);
  } else if (outcome.status === 'error') {
    const errText = outcome.error ?? existing.error ?? `${verb}ไม่สำเร็จ`;
    nextItem = {
      ...existing,
      status: 'error',
      phase: 'failed',
      error: errText,
      message: outcome.message ?? errText,
      finishedAt: existing.finishedAt ?? finishedAtIso,
    };
    nextCompleted = nextCompleted.filter((id) => id !== toolId);
    nextFailed = [
      ...nextFailed.filter((f) => f.toolId !== toolId),
      { toolId, error: errText },
    ];
  } else {
    nextItem = {
      ...existing,
      status: 'cancelled',
      phase: 'cancelled',
      message: outcome.message ?? `ยกเลิกการ${verb}แล้ว`,
      finishedAt: existing.finishedAt ?? finishedAtIso,
    };
    nextCompleted = nextCompleted.filter((id) => id !== toolId);
  }

  const nextItems: Record<string, ToolInstallProgress> = {
    ...prev.itemsByToolId,
    [toolId]: nextItem,
  };

  return {
    ...prev,
    completedIds: nextCompleted,
    failed: nextFailed,
    itemsByToolId: nextItems,
    overallProgress: calculateOverallInstallProgress(prev.targetToolIds, nextItems),
  };
}

export function cancelQueuedToolInJob(
  prev: InstallJobState,
  toolId: string,
  finishedAtIso: string
): { nextJob: InstallJobState; removed: boolean } {
  const existing = prev.itemsByToolId[toolId];
  if (!existing || existing.status !== 'queued') {
    return { nextJob: prev, removed: false };
  }

  const nextItems: Record<string, ToolInstallProgress> = {
    ...prev.itemsByToolId,
    [toolId]: {
      ...existing,
      status: 'cancelled',
      phase: 'cancelled',
      message: 'นำออกจากคิวแล้ว',
      finishedAt: finishedAtIso,
    },
  };

  return {
    nextJob: {
      ...prev,
      itemsByToolId: nextItems,
      overallProgress: calculateOverallInstallProgress(prev.targetToolIds, nextItems),
    },
    removed: true,
  };
}

export function cancelAllPendingInJob(
  prev: InstallJobState,
  finishedAtIso: string
): { nextJob: InstallJobState; cancelledQueuedIds: string[] } {
  const cancelledQueuedIds: string[] = [];
  const nextItems: Record<string, ToolInstallProgress> = { ...prev.itemsByToolId };

  for (const id of prev.targetToolIds) {
    const existing = nextItems[id];
    if (existing && existing.status === 'queued') {
      cancelledQueuedIds.push(id);
      nextItems[id] = {
        ...existing,
        status: 'cancelled',
        phase: 'cancelled',
        message: 'ยกเลิกแล้ว',
        finishedAt: finishedAtIso,
      };
    }
  }

  return {
    nextJob: {
      ...prev,
      cancelled: true,
      itemsByToolId: nextItems,
      overallProgress: calculateOverallInstallProgress(prev.targetToolIds, nextItems),
      statusMessage: 'กำลังยกเลิกคิวการดำเนินการ...',
    },
    cancelledQueuedIds,
  };
}

export function finalizeInstallJobSession(
  prev: InstallJobState,
  finishedAtIso: string,
  cancelledAll: boolean
): InstallJobState {
  const nextItems: Record<string, ToolInstallProgress> = { ...prev.itemsByToolId };

  if (cancelledAll) {
    for (const id of prev.targetToolIds) {
      const existing = nextItems[id];
      if (existing && existing.status === 'queued') {
        nextItems[id] = {
          ...existing,
          status: 'cancelled',
          phase: 'cancelled',
          message: 'ยกเลิกแล้ว',
          finishedAt: existing.finishedAt ?? finishedAtIso,
        };
      }
    }
  }

  const total = prev.targetToolIds.length;
  const succeededCount = prev.completedIds.length;
  const failedCount = prev.failed.length;
  const cancelledCount = prev.targetToolIds.filter(
    (id) => nextItems[id]?.status === 'cancelled'
  ).length;
  const actions: InstallAction[] = prev.targetToolIds.map(
    (id) => nextItems[id]?.action ?? 'install'
  );
  const verb = getActionVerbForTasks(actions);

  let statusMessage: string;
  if (cancelledAll) {
    statusMessage = 'ยกเลิกคิวการดำเนินการแล้ว';
  } else if (failedCount === 0 && cancelledCount === 0) {
    statusMessage = `${verb}สำเร็จ ${succeededCount}/${total} โปรแกรม — กำลังอัปเดตสถานะเครื่อง...`;
  } else if (succeededCount === 0 && failedCount === 0 && cancelledCount > 0) {
    statusMessage = `ยกเลิกการ${verb}แล้ว`;
  } else {
    const parts: string[] = [`สำเร็จ ${succeededCount}`];
    if (failedCount > 0) parts.push(`ไม่สำเร็จ ${failedCount}`);
    if (cancelledCount > 0) parts.push(`ยกเลิก ${cancelledCount}`);
    statusMessage = `${verb}เสร็จสิ้น (${parts.join(', ')})`;
  }

  return {
    ...prev,
    isRunning: false,
    finished: true,
    cancelled: cancelledAll || (succeededCount === 0 && failedCount === 0 && cancelledCount > 0),
    currentToolId: null,
    itemsByToolId: nextItems,
    overallProgress: calculateOverallInstallProgress(prev.targetToolIds, nextItems),
    statusMessage,
    finishedAt: finishedAtIso,
  };
}
