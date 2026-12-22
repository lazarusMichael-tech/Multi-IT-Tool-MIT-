import assert from 'node:assert/strict';
import test from 'node:test';
import type { InstallJobState } from '../types/toolkit';
import {
  buildHistoryEntriesFromJob,
  calculateOverallInstallProgress,
  createInitialJobItems,
  detectHostOS,
  formatRelativeTimeThai,
  getInstallPhaseLabel,
  isOSMismatched,
  parseProgressFromOutputLine,
} from './installProgress';
import { createIdleInstallJob, reduceInstallProgressEvent } from './systemCheck';

test('detectHostOS identifies Windows, macOS, Linux, mobile exclusions, native override, and unknown', () => {
  assert.equal(detectHostOS({ nativePlatform: 'macos', platform: 'Win32' }), 'macos');
  assert.equal(detectHostOS({ userAgentDataPlatform: 'Windows', platform: 'MacIntel' }), 'windows');
  assert.equal(detectHostOS({ platform: 'MacIntel', userAgent: 'Mozilla/5.0 Macintosh' }), 'macos');
  assert.equal(detectHostOS({ platform: 'iPhone', userAgent: 'iPhone OS 18 Mac OS X' }), 'unknown');
  assert.equal(detectHostOS({ platform: 'iPad', userAgent: 'iPad CPU OS 18 like Mac OS X' }), 'unknown');
  assert.equal(detectHostOS({ platform: 'Linux x86_64', userAgent: 'X11; Linux x86_64' }), 'linux');
  assert.equal(detectHostOS({ platform: 'Linux armv8l', userAgent: 'Android 14 Mobile Linux' }), 'unknown');
  assert.equal(detectHostOS({ userAgentDataPlatform: '', platform: '', userAgent: '' }), 'unknown');
});

test('isOSMismatched flags real mismatches and ignores unknown host OS', () => {
  assert.equal(isOSMismatched('windows', 'windows'), false);
  assert.equal(isOSMismatched('macos', 'macos'), false);
  assert.equal(isOSMismatched('macos', 'windows'), true);
  assert.equal(isOSMismatched('windows', 'macos'), true);
  assert.equal(isOSMismatched('windows', 'linux'), true);
  assert.equal(isOSMismatched('macos', 'linux'), true);
  assert.equal(isOSMismatched('windows', 'unknown'), false);
  assert.equal(isOSMismatched('macos', 'unknown'), false);
});

test('parseProgressFromOutputLine handles winget byte ratios (KB, MB, GB) and ANSI bars', () => {
  const mb = parseProgressFromOutputLine(
    '\x1B[32m████████████░░░░░░░░  42.5 MB / 98.4 MB\x1B[0m',
    12,
    'downloading'
  );
  assert.equal(mb.phase, 'downloading');
  assert.equal(mb.progress, 37);
  assert.equal(mb.transferredText, '42.5 MB / 98.4 MB');
  assert.equal(mb.isProgressOnlyLine, true);

  const kbToMb = parseProgressFromOutputLine('512 KB / 100 MB', 10, 'downloading');
  assert.equal(kbToMb.phase, 'downloading');
  assert.equal(kbToMb.progress, 10);
  assert.equal(kbToMb.transferredText, '512 KB / 100 MB');
  assert.equal(kbToMb.isProgressOnlyLine, true);

  const gb = parseProgressFromOutputLine('1.2 GB / 2.4 GB', 12, 'downloading');
  assert.equal(gb.phase, 'downloading');
  assert.equal(gb.progress, 41);
  assert.equal(gb.transferredText, '1.2 GB / 2.4 GB');
});

test('parseProgressFromOutputLine handles percentages during download, install, and WSL UTF-16 output', () => {
  const dl = parseProgressFromOutputLine('################ 60.0%', 10, 'downloading');
  assert.equal(dl.phase, 'downloading');
  assert.equal(dl.progress, 47);
  assert.equal(dl.isProgressOnlyLine, true);

  const inst = parseProgressFromOutputLine('50.0%', 82, 'installing');
  assert.equal(inst.phase, 'installing');
  assert.equal(inst.progress, 86);
  assert.equal(inst.isProgressOnlyLine, true);

  const wsl = parseProgressFromOutputLine('4\x005\x00.\x005\x00%', 12, 'downloading');
  assert.equal(wsl.phase, 'downloading');
  assert.equal(wsl.progress, 38);
  assert.equal(wsl.isProgressOnlyLine, true);
});

test('parseProgressFromOutputLine tracks milestone transitions and enforces monotonicity', () => {
  const m1 = parseProgressFromOutputLine('Found Visual Studio Code', 4, 'preparing');
  assert.equal(m1.phase, 'preparing');
  assert.equal(m1.progress, 8);
  assert.equal(m1.isProgressOnlyLine, false);

  const m2 = parseProgressFromOutputLine('Downloading https://example.com/app.exe', m1.progress, m1.phase);
  assert.equal(m2.phase, 'downloading');
  assert.equal(m2.progress, 12);

  const m3 = parseProgressFromOutputLine('Successfully verified installer hash', m2.progress, m2.phase);
  assert.equal(m3.phase, 'verifying');
  assert.equal(m3.progress, 74);

  const m4 = parseProgressFromOutputLine('Starting package install...', m3.progress, m3.phase);
  assert.equal(m4.phase, 'installing');
  assert.equal(m4.progress, 82);

  const regress = parseProgressFromOutputLine('15.0%', m4.progress, m4.phase);
  assert.equal(regress.progress, 82);
  assert.equal(regress.phase, 'installing');

  const done = parseProgressFromOutputLine('Successfully installed', m4.progress, m4.phase);
  assert.equal(done.phase, 'completed');
  assert.equal(done.progress, 98);
});

test('reduceInstallProgressEvent computes overall progress, filters bar redraws, and preserves failures', () => {
  const startedAt = '2026-12-20T16:00:00.000Z';
  const items = createInitialJobItems(['vscode', 'git'], startedAt);
  let state: InstallJobState = {
    ...createIdleInstallJob(),
    jobId: 'job-1',
    isRunning: true,
    targetToolIds: ['vscode', 'git'],
    currentToolId: 'vscode',
    currentIndex: 1,
    total: 2,
    itemsByToolId: items,
    overallProgress: calculateOverallInstallProgress(['vscode', 'git'], items),
    startedAt,
  };
  assert.equal(state.overallProgress, 1);

  state = reduceInstallProgressEvent(state, {
    jobId: 'job-1',
    toolId: 'vscode',
    index: 1,
    total: 2,
    status: 'running',
    logLine: '████████░░░░░░░░  50.0 MB / 100.0 MB',
  });
  assert.equal(state.itemsByToolId.vscode.progress, 41);
  assert.equal(state.itemsByToolId.vscode.transferredText, '50.0 MB / 100.0 MB');
  assert.equal(state.logs.length, 0);
  assert.equal(state.overallProgress, 21);

  state = reduceInstallProgressEvent(state, {
    jobId: 'job-1',
    toolId: 'vscode',
    index: 1,
    total: 2,
    status: 'running',
    logLine: 'Starting package install...',
  });
  assert.equal(state.itemsByToolId.vscode.phase, 'installing');
  assert.equal(state.itemsByToolId.vscode.progress, 82);
  assert.equal(state.logs.length, 1);

  state = reduceInstallProgressEvent(state, {
    jobId: 'job-1',
    toolId: 'vscode',
    index: 1,
    total: 2,
    status: 'success',
    message: 'ติดตั้งเรียบร้อยแล้ว',
  });
  assert.equal(state.itemsByToolId.vscode.progress, 100);
  assert.equal(state.overallProgress, 50);

  state = reduceInstallProgressEvent(state, {
    jobId: 'job-1',
    toolId: 'git',
    index: 2,
    total: 2,
    status: 'error',
    progress: 35,
    message: 'เครือข่ายขัดข้อง',
  });
  assert.equal(state.itemsByToolId.git.phase, 'failed');
  assert.equal(state.itemsByToolId.git.progress, 35);
  assert.equal(state.overallProgress, 68);

  const history = buildHistoryEntriesFromJob(
    { ...state, isRunning: false, finished: true },
    'windows',
    '2026-12-20T16:05:00.000Z'
  );
  assert.equal(history.length, 2);
  assert.equal(history[0].status, 'completed');
  assert.equal(history[0].progress, 100);
  assert.equal(history[1].status, 'failed');
  assert.equal(history[1].message, 'เครือข่ายขัดข้อง');
});

test('formatRelativeTimeThai formats seconds, minutes, hours, yesterday, and older dates', () => {
  const now = Date.parse('2026-12-20T12:00:00.000Z');
  assert.equal(formatRelativeTimeThai('2026-12-20T11:59:40.000Z', now), 'เมื่อสักครู่');
  assert.equal(formatRelativeTimeThai('2026-12-20T11:55:00.000Z', now), '5 นาทีที่แล้ว');
  assert.equal(formatRelativeTimeThai('2026-12-20T09:00:00.000Z', now), '3 ชั่วโมงที่แล้ว');
  assert.equal(formatRelativeTimeThai('2026-12-19T10:00:00.000Z', now), 'เมื่อวาน');
  const older = formatRelativeTimeThai('2026-12-10T10:00:00.000Z', now);
  assert.ok(older.length > 0 && older !== 'เมื่อวาน');
});

test('update action sets tailored Thai phase labels, initial items, and history entries', () => {
  assert.equal(getInstallPhaseLabel('queued', 'update'), 'รอคิวอัปเดต');
  assert.equal(getInstallPhaseLabel('preparing', 'update'), 'กำลังตรวจสอบอัปเดต...');
  assert.equal(getInstallPhaseLabel('downloading', 'update'), 'กำลังดาวน์โหลดอัปเดต');
  assert.equal(getInstallPhaseLabel('installing', 'update'), 'กำลังอัปเดตลงเครื่อง');
  assert.equal(getInstallPhaseLabel('completed', 'update'), 'อัปเดตสำเร็จ');
  assert.equal(getInstallPhaseLabel('failed', 'update'), 'อัปเดตไม่สำเร็จ');
  assert.equal(getInstallPhaseLabel('completed', 'install'), 'ติดตั้งสำเร็จ');

  const startedAt = '2026-12-20T16:00:00.000Z';
  const items = createInitialJobItems(['vscode', 'git'], startedAt, ['vscode']);
  assert.equal(items.vscode.action, 'update');
  assert.equal(items.vscode.message, 'กำลังเตรียมการอัปเดต...');
  assert.equal(items.git.action, 'install');
  assert.equal(items.git.message, 'รอคิวติดตั้ง...');

  let state: InstallJobState = {
    ...createIdleInstallJob(),
    jobId: 'job-upd-1',
    isRunning: true,
    targetToolIds: ['vscode', 'git'],
    currentToolId: 'vscode',
    currentIndex: 1,
    total: 2,
    itemsByToolId: items,
    overallProgress: calculateOverallInstallProgress(['vscode', 'git'], items),
    startedAt,
  };

  state = reduceInstallProgressEvent(state, {
    jobId: 'job-upd-1',
    toolId: 'vscode',
    action: 'update',
    status: 'success',
    message: 'เป็นเวอร์ชันล่าสุดอยู่แล้ว',
  });
  state = reduceInstallProgressEvent(state, {
    jobId: 'job-upd-1',
    toolId: 'git',
    action: 'install',
    status: 'success',
    message: 'ติดตั้งเรียบร้อยแล้ว',
  });

  const history = buildHistoryEntriesFromJob(
    { ...state, isRunning: false, finished: true },
    'windows',
    '2026-12-20T16:02:00.000Z'
  );
  assert.equal(history[0].action, 'update');
  assert.equal(history[0].message, 'เป็นเวอร์ชันล่าสุดอยู่แล้ว');
  assert.equal(history[1].action, 'install');
  assert.equal(history[1].message, 'ติดตั้งสำเร็จ');
});
