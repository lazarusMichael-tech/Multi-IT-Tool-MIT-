import assert from 'node:assert/strict';
import test from 'node:test';
import { IT_TOOLS } from '../data/tools';
import {
  buildHistoryEntryForTool,
  getInstallPhaseLabel,
} from './installProgress';
import {
  appendTasksToInstallJob,
  createQueuedInstallJob,
  finalizeInstallJobSession,
  markToolOutcomeInJob,
  markToolStartingInJob,
} from './installQueue';
import { getToolUninstallPolicy, getUninstallCliPreview } from './uninstallPolicy';

test('getToolUninstallPolicy protects OS-critical, WSL, and manual ISO tools while exposing safe preservedItems for all 71 tools', () => {
  assert.equal(IT_TOOLS.length, 71);

  for (const tool of IT_TOOLS) {
    const winPolicy = getToolUninstallPolicy(tool, 'windows');
    const macPolicy = getToolUninstallPolicy(tool, 'macos');
    assert.ok(winPolicy.preservedItems.length > 0, `missing windows preservedItems for ${tool.id}`);
    assert.ok(macPolicy.preservedItems.length > 0, `missing macos preservedItems for ${tool.id}`);

    if (tool.manualDownloadOnly) {
      assert.equal(winPolicy.canAutoUninstall, false, `manual tool ${tool.id} must be blocked on win`);
      assert.equal(macPolicy.canAutoUninstall, false, `manual tool ${tool.id} must be blocked on mac`);
      assert.ok(winPolicy.protectedReason);
    }
  }

  const winTerm = IT_TOOLS.find((t) => t.id === 'windows-terminal')!;
  const wslUbuntu = IT_TOOLS.find((t) => t.id === 'wsl-ubuntu')!;
  const kali = IT_TOOLS.find((t) => t.id === 'kali-linux')!;
  const vscode = IT_TOOLS.find((t) => t.id === 'vscode')!;

  assert.equal(getToolUninstallPolicy(winTerm, 'windows').canAutoUninstall, false);
  assert.equal(getToolUninstallPolicy(wslUbuntu, 'windows').canAutoUninstall, false);
  assert.equal(getToolUninstallPolicy(kali, 'windows').canAutoUninstall, false);
  assert.equal(getToolUninstallPolicy(kali, 'macos').canAutoUninstall, true);
  assert.equal(getToolUninstallPolicy(vscode, 'windows').canAutoUninstall, true);
  assert.equal(getToolUninstallPolicy(vscode, 'macos').canAutoUninstall, true);
});

test('getUninstallCliPreview formats winget --purge and brew uninstall commands cleanly', () => {
  const vscode = IT_TOOLS.find((t) => t.id === 'vscode')!;
  const git = IT_TOOLS.find((t) => t.id === 'git')!;

  assert.equal(
    getUninstallCliPreview(vscode, 'windows'),
    'winget uninstall -e --id Microsoft.VisualStudioCode --purge'
  );
  assert.equal(
    getUninstallCliPreview(vscode, 'macos'),
    'brew uninstall --cask visual-studio-code'
  );
  assert.equal(getUninstallCliPreview(git, 'macos'), 'brew uninstall git');
});

test('uninstall action integrates cleanly with phase labels, FIFO queue, and history builder', () => {
  assert.equal(getInstallPhaseLabel('queued', 'uninstall'), 'รอคิวถอนการติดตั้ง');
  assert.equal(getInstallPhaseLabel('uninstalling', 'uninstall'), 'กำลังถอนการติดตั้ง');
  assert.equal(getInstallPhaseLabel('cleaning', 'uninstall'), 'กำลังล้างไฟล์ตกค้าง');
  assert.equal(getInstallPhaseLabel('completed', 'uninstall'), 'ถอนการติดตั้งสำเร็จ');
  assert.equal(getInstallPhaseLabel('failed', 'uninstall'), 'ถอนการติดตั้งไม่สำเร็จ');

  let state = createQueuedInstallJob(
    [{ toolId: 'vscode', action: 'uninstall', deepClean: true }],
    '2026-12-20T18:00:00.000Z',
    'job-rm-1'
  );
  assert.equal(state.itemsByToolId.vscode.action, 'uninstall');
  assert.equal(state.itemsByToolId.vscode.message, 'กำลังเตรียมถอนการติดตั้ง...');

  state = appendTasksToInstallJob(state, [{ toolId: 'git', action: 'update' }]).nextJob;
  assert.equal(state.itemsByToolId.git.action, 'update');

  state = markToolOutcomeInJob(
    state,
    'vscode',
    {
      status: 'success',
      message: 'ถอนการติดตั้งสำเร็จและล้างไฟล์ตกค้าง 3 รายการ',
    },
    '2026-12-20T18:01:00.000Z'
  );
  state = markToolStartingInJob(
    state,
    { toolId: 'git', action: 'update' },
    '2026-12-20T18:01:01.000Z'
  );
  state = markToolOutcomeInJob(
    state,
    'git',
    { status: 'success', message: 'อัปเดตเรียบร้อยแล้ว' },
    '2026-12-20T18:02:00.000Z'
  );

  const finalized = finalizeInstallJobSession(state, '2026-12-20T18:02:00.000Z', false);
  assert.equal(finalized.isRunning, false);
  assert.match(finalized.statusMessage ?? '', /ดำเนินการสำเร็จ 2\/2/);

  const hUninstall = buildHistoryEntryForTool(
    finalized,
    'vscode',
    'windows',
    '2026-12-20T18:01:00.000Z'
  );
  assert.equal(hUninstall?.action, 'uninstall');
  assert.equal(hUninstall?.status, 'completed');
  assert.equal(hUninstall?.message, 'ถอนการติดตั้งสำเร็จและล้างไฟล์ตกค้าง 3 รายการ');
});
