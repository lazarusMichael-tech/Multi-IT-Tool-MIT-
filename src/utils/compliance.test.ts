import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { IT_TOOLS } from '../data/tools';
import type { NativeInstallProgressEvent } from '../types/toolkit';
import {
  analyzeInstallConsent,
  isCybersecurityTool,
  isSafeExternalHttpsUrl,
  requiresElevatedInstall,
} from './compliance';
import {
  createTauriDesktopBridge,
  detectDesktopPlatform,
  isAllowedExternalHttpsUrl,
  isTauriRuntime,
  sanitizeToolIds,
} from './desktopBridge';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '../..');

test('isAllowedExternalHttpsUrl permits only clean https URLs without credentials', () => {
  assert.equal(isAllowedExternalHttpsUrl('https://code.visualstudio.com/'), true);
  assert.equal(isAllowedExternalHttpsUrl('http://example.com'), false);
  assert.equal(isAllowedExternalHttpsUrl('javascript:alert(1)'), false);
  assert.equal(isAllowedExternalHttpsUrl('file:///C:/Windows/System32/calc.exe'), false);
  assert.equal(isAllowedExternalHttpsUrl('data:text/html,<h1>x</h1>'), false);
  assert.equal(isAllowedExternalHttpsUrl('https://user:pass@example.com'), false);
});

test('sanitizeToolIds strips shell injection payloads and deduplicates valid IDs', () => {
  const result = sanitizeToolIds([
    'vscode',
    'vscode',
    'git; rm -rf /',
    '../etc/passwd',
    'android-studio',
    '$(whoami)',
    123,
  ]);
  assert.deepEqual(result, ['vscode', 'android-studio']);
});

test('isTauriRuntime and detectDesktopPlatform detect runtime environment cleanly', () => {
  assert.equal(isTauriRuntime({}), false);
  assert.equal(isTauriRuntime(null), false);
  assert.equal(isTauriRuntime({ __TAURI_INTERNALS__: {} }), true);

  assert.equal(detectDesktopPlatform('MacIntel'), 'macos');
  assert.equal(detectDesktopPlatform('Win32'), 'windows');
});

test('createTauriDesktopBridge maps invoke/listen calls and handles early unsubscribe safely', async () => {
  const calls: Array<{ cmd: string; args?: unknown }> = [];
  let resolveListen!: (fn: () => void) => void;
  let unlistenCalled = 0;
  const listeners: Array<(ev: { payload: NativeInstallProgressEvent }) => void> = [];
  const received: NativeInstallProgressEvent[] = [];

  const bridge = createTauriDesktopBridge({
    platform: 'windows',
    invokeFn: (async (cmd: string, args?: unknown) => {
      calls.push({ cmd, args });
      if (cmd === 'mit_cancel_install') return { cancelled: true };
      return { ok: true, installed: [], failed: [] };
    }) as typeof import('@tauri-apps/api/core').invoke,
    listenFn: ((_eventName: string, handler: (ev: { payload: NativeInstallProgressEvent }) => void) => {
      listeners.push(handler);
      return new Promise<() => void>((resolve) => {
        resolveListen = resolve;
      });
    }) as typeof import('@tauri-apps/api/event').listen,
  });

  await bridge.scanInstalledTools?.(['vscode', 'bad;id']);
  await bridge.installTool?.(' git ');
  await bridge.installBatch?.(['vscode', 'vscode', '../secret']);
  await bridge.cancelInstall?.();

  assert.deepEqual(calls, [
    { cmd: 'mit_scan_installed_tools', args: { toolIds: ['vscode'] } },
    { cmd: 'mit_install_tool', args: { toolId: 'git' } },
    { cmd: 'mit_install_batch', args: { toolIds: ['vscode'] } },
    { cmd: 'mit_cancel_install', args: undefined },
  ]);

  // Verify unsubscribe called BEFORE listen promise resolves immediately unregisters once resolved
  const unsub = bridge.onInstallProgress?.((ev) => received.push(ev));
  unsub?.();
  resolveListen(() => {
    unlistenCalled += 1;
  });
  await Promise.resolve();
  assert.equal(unlistenCalled, 1);

  for (const listener of listeners) {
    listener({
      payload: { toolId: 'vscode', status: 'success', message: 'done' },
    });
  }
  assert.equal(received.length, 0);
});

test('tauri.conf.json and capabilities/default.json enforce least-privilege security and strict CSP', () => {
  const confRaw = fs.readFileSync(path.join(repoRoot, 'src-tauri/tauri.conf.json'), 'utf8');
  const conf = JSON.parse(confRaw) as {
    app: {
      withGlobalTauri: boolean;
      windows: Array<{ dragDropEnabled?: boolean }>;
      security: { csp: Record<string, string | string[]> };
    };
  };

  assert.equal(conf.app.withGlobalTauri, false);
  assert.equal(conf.app.windows[0]?.dragDropEnabled, false);

  const csp = conf.app.security.csp;
  assert.equal(csp['script-src'], "'self'");
  assert.equal(csp['object-src'], "'none'");
  assert.equal(csp['frame-ancestors'], "'none'");
  assert.ok(String(csp['connect-src']).includes('ipc:'));
  assert.ok(String(csp['connect-src']).includes('http://ipc.localhost'));

  const capRaw = fs.readFileSync(
    path.join(repoRoot, 'src-tauri/capabilities/default.json'),
    'utf8'
  );
  const cap = JSON.parse(capRaw) as { windows: string[]; permissions: string[] };
  assert.deepEqual(cap.windows, ['main']);
  assert.deepEqual(cap.permissions, ['core:default']);
});

test('compliance helpers detect cybersecurity and privileged install tools accurately', () => {
  const vscode = IT_TOOLS.find((t) => t.id === 'vscode')!;
  const nmap = IT_TOOLS.find((t) => t.id === 'nmap')!;
  const kali = IT_TOOLS.find((t) => t.id === 'kali-linux')!;

  assert.equal(isCybersecurityTool(vscode), false);
  assert.equal(isCybersecurityTool(nmap), true);
  assert.equal(isCybersecurityTool(kali), true);
  assert.equal(requiresElevatedInstall('docker', 'windows'), true);
  assert.equal(requiresElevatedInstall('vscode', 'macos'), false);

  const summary = analyzeInstallConsent([vscode, nmap, kali], 'windows');
  assert.equal(summary.totalCount, 3);
  assert.equal(summary.hasSecurityTools, true);
  assert.equal(summary.requiresAdminPrompt, true);
  assert.deepEqual(summary.securityToolNames, [nmap.name, kali.name]);
});

test('all 63 catalog tools use safe HTTPS external download and docs URLs', () => {
  assert.equal(IT_TOOLS.length, 63);
  for (const tool of IT_TOOLS) {
    assert.equal(isSafeExternalHttpsUrl(tool.docsUrl), true, `docsUrl for ${tool.id}`);
    assert.equal(isSafeExternalHttpsUrl(tool.downloads.windows.url), true, `win url for ${tool.id}`);
    assert.equal(isSafeExternalHttpsUrl(tool.downloads.macos.url), true, `mac url for ${tool.id}`);
  }
});
