import assert from 'node:assert/strict';
import test from 'node:test';
import { buildHistoryEntryForTool } from './installProgress';
import {
  appendTasksToInstallJob,
  cancelAllPendingInJob,
  cancelQueuedToolInJob,
  createQueuedInstallJob,
  filterEnqueueableToolIds,
  finalizeInstallJobSession,
  getWaitingQueueCount,
  getWaitingQueuePosition,
  isToolActiveOrQueuedInJob,
  markToolOutcomeInJob,
  markToolStartingInJob,
} from './installQueue';
import { reduceInstallProgressEvent } from './systemCheck';

test('createQueuedInstallJob and appendTasksToInstallJob preserve FIFO order and deduplicate active/queued IDs', () => {
  const startedAt = '2026-12-20T17:00:00.000Z';
  const initial = createQueuedInstallJob(
    [
      { toolId: 'vscode', action: 'install' },
      { toolId: 'vscode', action: 'update' },
    ],
    startedAt,
    'job-q1'
  );

  assert.equal(initial.isRunning, true);
  assert.deepEqual(initial.targetToolIds, ['vscode']);
  assert.equal(initial.total, 1);
  assert.equal(initial.currentToolId, 'vscode');
  assert.equal(getWaitingQueueCount(initial), 0);

  const { nextJob: afterAppend, addedTasks } = appendTasksToInstallJob(initial, [
    { toolId: 'vscode', action: 'install' }, // duplicate of active tool -> skip
    { toolId: 'git', action: 'update' },
    { toolId: 'nodejs', action: 'install' },
    { toolId: 'git', action: 'update' }, // duplicate inside same batch -> skip
  ]);

  assert.deepEqual(addedTasks, [
    { toolId: 'git', action: 'update' },
    { toolId: 'nodejs', action: 'install' },
  ]);
  assert.deepEqual(afterAppend.targetToolIds, ['vscode', 'git', 'nodejs']);
  assert.equal(afterAppend.total, 3);
  assert.equal(afterAppend.currentIndex, 1);
  assert.equal(afterAppend.itemsByToolId.git.status, 'queued');
  assert.equal(afterAppend.itemsByToolId.git.action, 'update');
  assert.equal(afterAppend.itemsByToolId.nodejs.status, 'queued');
  assert.equal(getWaitingQueueCount(afterAppend), 2);
  assert.equal(getWaitingQueuePosition(afterAppend, 'vscode'), null);
  assert.equal(getWaitingQueuePosition(afterAppend, 'git'), 1);
  assert.equal(getWaitingQueuePosition(afterAppend, 'nodejs'), 2);
  assert.equal(isToolActiveOrQueuedInJob(afterAppend, 'vscode'), true);
  assert.equal(isToolActiveOrQueuedInJob(afterAppend, 'git'), true);
  assert.equal(isToolActiveOrQueuedInJob(afterAppend, 'docker'), false);
  assert.deepEqual(
    filterEnqueueableToolIds(['vscode', 'git', 'docker', 'docker'], afterAppend),
    ['docker']
  );
});

test('sequential FIFO execution keeps session metadata and avoids premature finished/cancelled flags', () => {
  const startedAt = '2026-12-20T17:00:00.000Z';
  let state = createQueuedInstallJob([{ toolId: 'vscode', action: 'install' }], startedAt, 'session-99');
  state = appendTasksToInstallJob(state, [
    { toolId: 'git', action: 'update' },
    { toolId: 'docker', action: 'install' },
  ]).nextJob;

  // Tool 1 completes
  state = markToolOutcomeInJob(state, 'vscode', { status: 'success' }, '2026-12-20T17:01:00.000Z');
  assert.equal(state.isRunning, true);
  assert.deepEqual(state.completedIds, ['vscode']);

  // Tool 2 starts and receives single-tool Rust event (index: 1, total: 1, fresh rust jobId)
  state = markToolStartingInJob(
    state,
    { toolId: 'git', action: 'update' },
    '2026-12-20T17:01:01.000Z'
  );
  state = reduceInstallProgressEvent(state, {
    jobId: 'rust-job-2',
    toolId: 'git',
    action: 'update',
    index: 1,
    total: 1,
    status: 'running',
    progress: 50,
    phase: 'downloading',
  });

  assert.equal(state.jobId, 'session-99');
  assert.equal(state.total, 3);
  assert.equal(state.currentIndex, 2);
  assert.equal(state.itemsByToolId.git.progress, 50);

  // Cancelling active tool 2 while tool 3 is still queued must NOT mark whole session cancelled
  state = reduceInstallProgressEvent(state, {
    jobId: 'rust-job-2',
    toolId: 'git',
    action: 'update',
    index: 1,
    total: 1,
    status: 'cancelled',
    progress: 50,
    message: 'ยกเลิกการอัปเดตแล้ว',
  });
  assert.equal(state.cancelled, false);
  state = markToolOutcomeInJob(
    state,
    'git',
    { status: 'cancelled', message: 'ยกเลิกการอัปเดตแล้ว' },
    '2026-12-20T17:01:30.000Z'
  );

  // Tool 3 starts and fails
  state = markToolStartingInJob(
    state,
    { toolId: 'docker', action: 'install' },
    '2026-12-20T17:01:31.000Z'
  );
  state = markToolOutcomeInJob(
    state,
    'docker',
    { status: 'error', error: 'เครือข่ายขัดข้อง' },
    '2026-12-20T17:02:00.000Z'
  );

  const finalized = finalizeInstallJobSession(state, '2026-12-20T17:02:00.000Z', false);
  assert.equal(finalized.isRunning, false);
  assert.equal(finalized.finished, true);
  assert.equal(finalized.cancelled, false);
  assert.equal(finalized.currentToolId, null);
  assert.equal(finalized.statusMessage, 'ดำเนินการเสร็จสิ้น (สำเร็จ 1, ไม่สำเร็จ 1, ยกเลิก 1)');

  const h1 = buildHistoryEntryForTool(finalized, 'vscode', 'windows', '2026-12-20T17:01:00.000Z');
  const h2 = buildHistoryEntryForTool(finalized, 'git', 'windows', '2026-12-20T17:01:30.000Z');
  const h3 = buildHistoryEntryForTool(finalized, 'docker', 'windows', '2026-12-20T17:02:00.000Z');
  assert.equal(h1?.status, 'completed');
  assert.equal(h1?.message, 'ติดตั้งสำเร็จ');
  assert.equal(h2?.status, 'cancelled');
  assert.equal(h2?.message, 'ยกเลิกการอัปเดตแล้ว');
  assert.equal(h3?.status, 'failed');
  assert.equal(h3?.message, 'เครือข่ายขัดข้อง');
});

test('re-queuing a failed tool moves it to the back of the queue and clears its failure state', () => {
  let state = createQueuedInstallJob(
    [
      { toolId: 'vscode', action: 'install' },
      { toolId: 'git', action: 'install' },
    ],
    '2026-12-20T17:00:00.000Z',
    'session-requeue'
  );
  state = markToolOutcomeInJob(
    state,
    'vscode',
    { status: 'error', error: 'timeout' },
    '2026-12-20T17:00:30.000Z'
  );
  state = markToolStartingInJob(
    state,
    { toolId: 'git', action: 'install' },
    '2026-12-20T17:00:31.000Z'
  );

  const { nextJob, addedTasks } = appendTasksToInstallJob(state, [
    { toolId: 'vscode', action: 'install' },
  ]);
  assert.deepEqual(addedTasks, [{ toolId: 'vscode', action: 'install' }]);
  assert.deepEqual(nextJob.targetToolIds, ['git', 'vscode']);
  assert.equal(nextJob.failed.length, 0);
  assert.equal(nextJob.itemsByToolId.vscode.status, 'queued');
  assert.equal(getWaitingQueuePosition(nextJob, 'vscode'), 1);
});

test('cancelQueuedToolInJob removes only the waiting item while cancelAllPendingInJob marks all waiting items', () => {
  let state = createQueuedInstallJob(
    [
      { toolId: 'vscode', action: 'install' },
      { toolId: 'git', action: 'install' },
      { toolId: 'nodejs', action: 'install' },
    ],
    '2026-12-20T17:00:00.000Z',
    'session-cancel'
  );

  // Removing active item via cancelQueuedToolInJob must be a no-op
  const noop = cancelQueuedToolInJob(state, 'vscode', '2026-12-20T17:00:05.000Z');
  assert.equal(noop.removed, false);

  // Removing waiting item #1 leaves active item and waiting item #2 untouched
  const removedGit = cancelQueuedToolInJob(state, 'git', '2026-12-20T17:00:06.000Z');
  assert.equal(removedGit.removed, true);
  state = removedGit.nextJob;
  assert.equal(state.cancelled, false);
  assert.equal(state.itemsByToolId.vscode.status, 'starting');
  assert.equal(state.itemsByToolId.git.status, 'cancelled');
  assert.equal(state.itemsByToolId.nodejs.status, 'queued');
  assert.equal(getWaitingQueuePosition(state, 'nodejs'), 1);

  // Cancel all remaining queued items
  const allCancelled = cancelAllPendingInJob(state, '2026-12-20T17:00:10.000Z');
  assert.deepEqual(allCancelled.cancelledQueuedIds, ['nodejs']);
  assert.equal(allCancelled.nextJob.cancelled, true);
  assert.equal(allCancelled.nextJob.itemsByToolId.nodejs.status, 'cancelled');

  const final = finalizeInstallJobSession(
    allCancelled.nextJob,
    '2026-12-20T17:00:11.000Z',
    true
  );
  assert.equal(final.isRunning, false);
  assert.equal(final.finished, true);
  assert.equal(final.cancelled, true);
  assert.equal(final.statusMessage, 'ยกเลิกคิวการดำเนินการแล้ว');
});
