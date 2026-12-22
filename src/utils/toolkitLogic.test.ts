import test from 'node:test';
import assert from 'node:assert/strict';
import { IT_TOOLS, STARTER_PACKS } from '../data/tools';
import {
  filterCommands,
  filterTools,
  generateInstallScript,
  getCategoryCounts,
  getPlatformDownload,
  getUpgradeCliCommand,
  toggleIdInList,
} from './toolkitLogic';

test('catalog contains 30+ unique tools with complete Windows and macOS install guides', () => {
  assert.ok(IT_TOOLS.length >= 30, `Expected at least 30 tools, got ${IT_TOOLS.length}`);

  const ids = new Set(IT_TOOLS.map((t) => t.id));
  assert.equal(ids.size, IT_TOOLS.length, 'Tool IDs must be unique');

  for (const tool of IT_TOOLS) {
    assert.ok(tool.detailedInstall.windows.steps.length >= 1, `${tool.id} missing Windows install steps`);
    assert.ok(tool.detailedInstall.macos.steps.length >= 1, `${tool.id} missing macOS install steps`);
  }

  // Every starter pack references valid tool IDs
  for (const pack of STARTER_PACKS) {
    for (const toolId of pack.toolIds) {
      assert.ok(ids.has(toolId), `Starter pack ${pack.id} references unknown tool ${toolId}`);
    }
  }
});

test('filterTools filters by category, install complexity, and search query', () => {
  const complexTools = filterTools(IT_TOOLS, {
    category: 'all',
    query: '',
    favorites: [],
    complexity: 'complex',
  });
  assert.ok(complexTools.length >= 10);
  assert.ok(complexTools.every((t) => t.installComplexity === 'complex'));

  const vmTools = filterTools(IT_TOOLS, {
    category: 'virtualization-linux',
    query: '',
    favorites: [],
  });
  assert.equal(vmTools.length, 5);

  const burpResults = filterTools(IT_TOOLS, {
    category: 'all',
    query: 'PortSwigger',
    favorites: [],
  });
  assert.equal(burpResults.length, 1);
  assert.equal(burpResults[0].id, 'burpsuite');
});

test('getCategoryCounts calculates exact totals across all 8 domain categories', () => {
  const counts = getCategoryCounts(IT_TOOLS, ['vscode', 'docker', 'missing-id']);
  assert.equal(counts.all, IT_TOOLS.length);
  assert.equal(counts.favorites, 2);
  assert.equal(counts['os-boot'], 10);

  const sum =
    counts['code-ide'] +
    counts['web-runtime'] +
    counts['database-devops'] +
    counts['network-security'] +
    counts['virtualization-linux'] +
    counts['os-boot'] +
    counts['data-ai'] +
    counts['design-docs'];
  assert.equal(sum, IT_TOOLS.length);
});

test('getPlatformDownload switches installer metadata between Windows and macOS', () => {
  const flutter = IT_TOOLS.find((t) => t.id === 'flutter');
  assert.ok(flutter);

  const win = getPlatformDownload(flutter, 'windows');
  const mac = getPlatformDownload(flutter, 'macos');

  assert.equal(win.packageManager, 'winget');
  assert.match(win.cliCommand, /Google\.Flutter/);
  assert.equal(mac.packageManager, 'brew');
  assert.match(mac.cliCommand, /brew install --cask flutter/);
});

test('filterCommands filters by group and OS-specific shortcut text', () => {
  const vscode = IT_TOOLS.find((t) => t.id === 'vscode');
  assert.ok(vscode);

  const macCmdShortcuts = filterCommands(vscode.commands, 'cmd', 'shortcut', 'macos');
  assert.ok(macCmdShortcuts.length >= 2);
  assert.ok(macCmdShortcuts.every((c) => c.command.macos.toLowerCase().includes('cmd')));
});

test('generateInstallScript handles winget, wsl, brew, and single-OS tools cleanly', () => {
  const selected = IT_TOOLS.filter(
    (t) => t.id === 'vscode' || t.id === 'wsl-ubuntu' || t.id === 'multipass'
  );

  const winScript = generateInstallScript(selected, 'windows');
  assert.match(winScript.content, /winget install -e --id Microsoft\.VisualStudioCode --accept-package-agreements/);
  assert.match(winScript.content, /\nwsl --install -d Ubuntu\n/);
  assert.match(winScript.content, /winget install -e --id Canonical\.Multipass --accept-package-agreements/);

  const macScript = generateInstallScript(selected, 'macos');
  assert.match(macScript.content, /brew install --cask visual-studio-code/);
  assert.match(macScript.content, /# ข้าม WSL 2 \(Ubuntu\) \(รองรับเฉพาะ Windows\)/);
  assert.match(macScript.content, /brew install --cask multipass/);
});

test('toggleIdInList adds and removes IDs immutably', () => {
  const start = ['vscode'];
  const added = toggleIdInList(start, 'git');
  assert.deepEqual(added, ['vscode', 'git']);
  assert.deepEqual(toggleIdInList(added, 'vscode'), ['git']);
});

test('getUpgradeCliCommand and generateInstallScript emit upgrade commands for installed tools', () => {
  assert.equal(
    getUpgradeCliCommand('winget install -e --id Microsoft.VisualStudioCode'),
    'winget upgrade -e --id Microsoft.VisualStudioCode'
  );
  assert.equal(
    getUpgradeCliCommand('brew install --cask visual-studio-code'),
    'brew upgrade --cask visual-studio-code'
  );
  assert.equal(getUpgradeCliCommand('brew install git'), 'brew upgrade git');
  assert.equal(getUpgradeCliCommand('wsl --install -d Ubuntu'), 'wsl --update');

  const selected = IT_TOOLS.filter(
    (t) => t.id === 'vscode' || t.id === 'git' || t.id === 'wsl-ubuntu'
  );
  const winScript = generateInstallScript(selected, 'windows', ['vscode', 'wsl-ubuntu']);
  assert.match(winScript.content, /กำลังอัปเดต Visual Studio Code/);
  assert.match(
    winScript.content,
    /winget upgrade -e --id Microsoft\.VisualStudioCode --accept-package-agreements/
  );
  assert.match(winScript.content, /กำลังติดตั้ง Git/);
  assert.match(winScript.content, /winget install -e --id Git\.Git --accept-package-agreements/);
  assert.match(winScript.content, /\nwsl --update\n/);

  const macScript = generateInstallScript(selected, 'macos', ['vscode']);
  assert.match(macScript.content, /กำลังอัปเดต Visual Studio Code/);
  assert.match(macScript.content, /brew upgrade --cask visual-studio-code/);
  assert.match(macScript.content, /กำลังติดตั้ง Git/);
  assert.match(macScript.content, /brew install git/);

  // When availableUpdateIds is provided, up-to-date installed tools are skipped
  const checkedWinScript = generateInstallScript(selected, 'windows', ['vscode', 'git'], ['vscode']);
  assert.match(checkedWinScript.content, /winget upgrade -e --id Microsoft\.VisualStudioCode/);
  assert.match(checkedWinScript.content, /# ข้าม Git \(เป็นเวอร์ชันล่าสุดอยู่แล้ว\)/);
  assert.match(checkedWinScript.content, /\nwsl --install -d Ubuntu\n/);
});
