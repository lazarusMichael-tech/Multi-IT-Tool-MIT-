import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { IT_TOOLS } from '../data/tools';
import {
  AUTO_RESCAN_COOLDOWN_MS,
  createIdleInstallJob,
  generateSystemCheckScript,
  mergeInstalledState,
  parseSystemCheckResult,
  reduceInstallProgressEvent,
  shouldTriggerFocusRescan,
  SYSTEM_CHECK_PROBES,
} from './systemCheck';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '../..');

const ALL_TOOL_IDS = IT_TOOLS.map((t) => t.id);

test('every tool in IT_TOOLS has detection probes for its supported OS(es)', () => {
  for (const tool of IT_TOOLS) {
    const probe = SYSTEM_CHECK_PROBES[tool.id];
    assert.ok(probe, `Missing System Check probe for ${tool.id}`);

    const supportsWin = !tool.supportedOS || tool.supportedOS.includes('windows');
    const supportsMac = !tool.supportedOS || tool.supportedOS.includes('macos');

    const hasWinProbe = Boolean(
      probe.windows.commands?.length ||
        probe.windows.paths?.length ||
        probe.windows.wslDistro ||
        probe.windows.vboxMatch
    );
    const hasMacProbe = Boolean(
      probe.macos.commands?.length || probe.macos.apps?.length || probe.macos.vboxMatch
    );

    if (supportsWin) {
      assert.ok(hasWinProbe, `Missing Windows probe condition for ${tool.id}`);
    }
    if (supportsMac) {
      assert.ok(hasMacProbe, `Missing macOS probe condition for ${tool.id}`);
    }
  }
});

test('generateSystemCheckScript outputs read-only PowerShell and Bash scripts for all tools', () => {
  const win = generateSystemCheckScript(IT_TOOLS, 'windows');
  assert.equal(win.filename, 'mit-system-check.ps1');
  assert.match(win.content, /Set-Clipboard/);
  assert.match(win.content, /mitSystemCheck = 1/);
  assert.match(win.content, /'vscode'/);
  assert.match(win.content, /'wsl-ubuntu'/);
  assert.match(win.content, /'kali-linux'/);

  const mac = generateSystemCheckScript(IT_TOOLS, 'macos');
  assert.equal(mac.filename, 'mit-system-check.sh');
  assert.match(mac.content, /pbcopy/);
  assert.match(mac.content, /mitSystemCheck/);
  assert.match(mac.content, /Visual Studio Code\.app/);
  assert.match(mac.content, /add_installed "docker"/);
});

test('parseSystemCheckResult parses clean JSON, noisy terminal output, and normalizes versions', () => {
  const noisyOutput = `
PS C:\\Users\\Student> ./mit-system-check.ps1
สแกนเสร็จแล้ว! พบ 3 โปรแกรม และคัดลอกผลลัพธ์ลงคลิปบอร์ดแล้ว
{"mitSystemCheck":1,"os":"windows","scannedAt":"2026-12-20T07:00:00Z","installed":["vscode","git","nodejs","unknown-app","vscode"],"versions":{"nodejs":"v22.12.0","git":"git version 2.47.1.windows.1","unknown-app":"1.0.0"}}
PS C:\\Users\\Student>
`;

  const parsed = parseSystemCheckResult(noisyOutput, ALL_TOOL_IDS);
  assert.equal(parsed.ok, true);
  assert.deepEqual(parsed.installedIds, ['vscode', 'git', 'nodejs']);
  assert.deepEqual(parsed.ignoredIds, ['unknown-app']);
  assert.equal(parsed.detectedOS, 'windows');
  assert.equal(parsed.versions.nodejs, 'v22.12.0');
  assert.equal(parsed.versions.git, 'v2.47.1');
  assert.equal(parsed.versions['unknown-app'], undefined);
});

test('parseSystemCheckResult supports plain arrays and comma-separated tool IDs', () => {
  const arrResult = parseSystemCheckResult('["docker", "python", "fake"]', ALL_TOOL_IDS);
  assert.equal(arrResult.ok, true);
  assert.deepEqual(arrResult.installedIds, ['docker', 'python']);
  assert.deepEqual(arrResult.ignoredIds, ['fake']);

  const csvResult = parseSystemCheckResult('vscode, flutter, nmap', ALL_TOOL_IDS);
  assert.equal(csvResult.ok, true);
  assert.deepEqual(csvResult.installedIds, ['vscode', 'flutter', 'nmap']);
});

test('parseSystemCheckResult rejects empty or invalid input with Thai validation error', () => {
  const empty = parseSystemCheckResult('   ', ALL_TOOL_IDS);
  assert.equal(empty.ok, false);
  assert.ok(empty.error && empty.error.length > 0);

  const garbage = parseSystemCheckResult('hello world not a valid scan', ALL_TOOL_IDS);
  assert.equal(garbage.ok, false);
  assert.ok(garbage.error && garbage.error.includes('mitSystemCheck'));
});

test('mergeInstalledState handles replace and merge modes cleanly', () => {
  assert.deepEqual(
    mergeInstalledState(['vscode', 'git'], ['nodejs', 'docker'], 'replace'),
    ['nodejs', 'docker']
  );
  assert.deepEqual(
    mergeInstalledState(['vscode', 'git'], ['git', 'nodejs'], 'merge'),
    ['vscode', 'git', 'nodejs']
  );
});

test('shouldTriggerFocusRescan respects cooldown window', () => {
  assert.equal(shouldTriggerFocusRescan(null, 1000), true);
  assert.equal(shouldTriggerFocusRescan(1000, 1000 + AUTO_RESCAN_COOLDOWN_MS - 1), false);
  assert.equal(shouldTriggerFocusRescan(1000, 1000 + AUTO_RESCAN_COOLDOWN_MS), true);
});

test('Tauri Rust scanner covers all 71 catalog tools', () => {
  const scannerRs = fs.readFileSync(path.join(repoRoot, 'src-tauri/src/scanner.rs'), 'utf8');
  const probeBlockMatch = scannerRs.match(/pub static TOOL_PROBES:[\s\S]*?\n\];/);
  assert.ok(probeBlockMatch, 'Could not locate TOOL_PROBES block in scanner.rs');

  const rustProbeIds = Array.from(
    probeBlockMatch[0].matchAll(/ToolProbeEntry\s*\{\s*id:\s*"([^"]+)"/g),
    (m) => m[1]
  );

  assert.equal(rustProbeIds.length, 71);
  for (const tool of IT_TOOLS) {
    assert.ok(rustProbeIds.includes(tool.id), `Rust scanner missing probe for ${tool.id}`);
  }
});

test('Tauri Rust installer partitions all 61 installable and 10 manual tools without shell invocations', () => {
  const installerRs = fs.readFileSync(path.join(repoRoot, 'src-tauri/src/installer.rs'), 'utf8');

  const specsMatch = installerRs.match(/pub static INSTALL_SPECS:[\s\S]*?\n\];/);
  const manualMatch = installerRs.match(/pub static MANUAL_DOWNLOAD_TOOLS:[\s\S]*?\n\];/);
  assert.ok(specsMatch, 'Could not locate INSTALL_SPECS block in installer.rs');
  assert.ok(manualMatch, 'Could not locate MANUAL_DOWNLOAD_TOOLS block in installer.rs');

  const rustInstallIds = Array.from(
    specsMatch[0].matchAll(/InstallSpecEntry\s*\{\s*id:\s*"([^"]+)"/g),
    (m) => m[1]
  );
  const rustManualIds = Array.from(
    manualMatch[0].matchAll(/"([^"]+)"/g),
    (m) => m[1]
  );

  assert.equal(rustInstallIds.length, 61);
  assert.equal(rustManualIds.length, 10);

  for (const tool of IT_TOOLS) {
    if (tool.manualDownloadOnly) {
      assert.ok(
        rustManualIds.includes(tool.id),
        `Manual download tool ${tool.id} must be listed in MANUAL_DOWNLOAD_TOOLS`
      );
      assert.ok(
        !rustInstallIds.includes(tool.id),
        `Manual download tool ${tool.id} must not be in INSTALL_SPECS`
      );
    } else {
      assert.ok(
        rustInstallIds.includes(tool.id),
        `Installable tool ${tool.id} missing from Rust INSTALL_SPECS`
      );
    }
  }

  // Ensure installer never falls back to arbitrary shell invocation
  assert.doesNotMatch(installerRs, /Command::new\(["'](cmd|powershell|sh|bash)["']\)/);
  assert.doesNotMatch(installerRs, /["']-Command["']/);
  assert.doesNotMatch(installerRs, /["']\/c["']/);
});

test('reduceInstallProgressEvent tracks completed tools, errors, and bounded logs', () => {
  let state = createIdleInstallJob();
  state = reduceInstallProgressEvent(state, {
    toolId: 'vscode',
    index: 1,
    total: 2,
    status: 'starting',
    message: 'กำลังเริ่มติดตั้ง VS Code',
    logLine: '$ winget install Microsoft.VisualStudioCode',
  });
  state = reduceInstallProgressEvent(state, {
    toolId: 'vscode',
    index: 1,
    total: 2,
    status: 'success',
    message: 'ติดตั้งเรียบร้อยแล้ว',
  });
  state = reduceInstallProgressEvent(state, {
    toolId: 'docker',
    index: 2,
    total: 2,
    status: 'error',
    message: 'ไม่พบ winget',
  });

  assert.deepEqual(state.completedIds, ['vscode']);
  assert.equal(state.failed.length, 1);
  assert.equal(state.failed[0].toolId, 'docker');
  assert.equal(state.logs.length, 1);
});
