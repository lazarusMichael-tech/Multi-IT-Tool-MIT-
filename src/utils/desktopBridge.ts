import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  NativeDesktopBridge,
  NativeInstallBatchResult,
  NativeInstallProgressEvent,
  PlatformOS,
  SystemCheckPayload,
  UpdateCheckPayload,
} from '../types/toolkit';

export const TOOL_ID_PATTERN = /^[a-z0-9][a-z0-9-]{0,63}$/;

const INSTALL_PROGRESS_EVENT = 'mit:install-progress';

let externalLinkListenerAttached = false;

/**
 * Validates, trims, deduplicates, and caps tool IDs before invoking Tauri IPC commands.
 */
export function sanitizeToolIds(input: unknown, maxBatch = 128): string[] {
  if (!Array.isArray(input)) return [];
  const valid: string[] = [];
  const seen = new Set<string>();

  for (const item of input) {
    if (typeof item !== 'string') continue;
    const trimmed = item.trim();
    if (!TOOL_ID_PATTERN.test(trimmed)) continue;
    if (seen.has(trimmed)) continue;
    seen.add(trimmed);
    valid.push(trimmed);
    if (valid.length >= maxBatch) break;
  }

  return valid;
}

/**
 * Allows only clean HTTPS external URLs without embedded credentials.
 * Blocks http:, javascript:, file:, data:, etc.
 */
export function isAllowedExternalHttpsUrl(rawUrl: string): boolean {
  if (typeof rawUrl !== 'string' || !rawUrl.trim()) return false;
  try {
    const parsed = new URL(rawUrl.trim());
    if (parsed.protocol !== 'https:') return false;
    if (parsed.username || parsed.password) return false;
    return Boolean(parsed.hostname);
  } catch {
    return false;
  }
}

/**
 * Detects the host OS for the desktop bridge.
 */
export function detectDesktopPlatform(userAgentOrPlatform?: string): PlatformOS {
  const sample =
    userAgentOrPlatform ??
    (typeof navigator !== 'undefined' ? navigator.platform || navigator.userAgent : '');
  return /Mac/i.test(sample) ? 'macos' : 'windows';
}

/**
 * Returns true only when executing inside a Tauri v2 WebView runtime.
 */
export function isTauriRuntime(win?: unknown): boolean {
  const target = win ?? (typeof window !== 'undefined' ? window : undefined);
  return typeof target === 'object' && target !== null && '__TAURI_INTERNALS__' in target;
}

export interface TauriBridgeDeps {
  invokeFn: typeof invoke;
  listenFn: typeof listen;
  platform: PlatformOS;
}

/**
 * Builds the `NativeDesktopBridge` adapter backed by Tauri v2 IPC commands and events.
 */
export function createTauriDesktopBridge(deps: TauriBridgeDeps): NativeDesktopBridge {
  return {
    isDesktopApp: true,
    platform: deps.platform,
    scanInstalledTools: (toolIds?: string[]) =>
      deps.invokeFn<SystemCheckPayload>('mit_scan_installed_tools', {
        toolIds: Array.isArray(toolIds) ? sanitizeToolIds(toolIds, 128) : undefined,
      }),
    checkAvailableUpdates: (toolIds?: string[]) =>
      deps.invokeFn<UpdateCheckPayload>('mit_check_available_updates', {
        toolIds: Array.isArray(toolIds) ? sanitizeToolIds(toolIds, 128) : undefined,
      }),
    installTool: (toolId: string, options?: { update?: boolean }) =>
      deps.invokeFn<NativeInstallBatchResult>('mit_install_tool', {
        toolId: typeof toolId === 'string' ? toolId.trim() : '',
        ...(options?.update ? { update: true } : {}),
      }),
    installBatch: (toolIds: string[], options?: { updateToolIds?: string[] }) => {
      const updateIds = options?.updateToolIds?.length
        ? sanitizeToolIds(options.updateToolIds, 128)
        : [];
      return deps.invokeFn<NativeInstallBatchResult>('mit_install_batch', {
        toolIds: sanitizeToolIds(toolIds, 128),
        ...(updateIds.length > 0 ? { updateToolIds: updateIds } : {}),
      });
    },
    uninstallTool: (toolId: string, options?: { deepClean?: boolean }) =>
      deps.invokeFn<NativeInstallBatchResult>('mit_uninstall_tool', {
        toolId: typeof toolId === 'string' ? toolId.trim() : '',
        deepClean: options?.deepClean !== false,
      }),
    cancelInstall: () => deps.invokeFn<{ cancelled: boolean }>('mit_cancel_install'),
    onInstallProgress: (callback: (event: NativeInstallProgressEvent) => void) => {
      if (typeof callback !== 'function') return () => {};
      let disposed = false;
      let unlisten: (() => void) | null = null;

      void deps
        .listenFn<NativeInstallProgressEvent>(INSTALL_PROGRESS_EVENT, (event) => {
          if (!disposed) {
            callback(event.payload);
          }
        })
        .then((fn) => {
          if (disposed) {
            fn();
          } else {
            unlisten = fn;
          }
        });

      return () => {
        disposed = true;
        if (unlisten) {
          unlisten();
          unlisten = null;
        }
      };
    },
  };
}

/**
 * Synchronously attaches `window.mitDesktop` when running inside Tauri v2.
 * Strict no-op in regular web browsers so web mode stays completely unchanged.
 */
export function initTauriDesktopBridge(): void {
  if (typeof window === 'undefined') return;
  if (window.mitDesktop || !isTauriRuntime(window)) return;

  window.mitDesktop = createTauriDesktopBridge({
    invokeFn: invoke,
    listenFn: listen,
    platform: detectDesktopPlatform(),
  });

  if (!externalLinkListenerAttached && typeof document !== 'undefined') {
    externalLinkListenerAttached = true;
    document.addEventListener(
      'click',
      (event: MouseEvent) => {
        if (event.defaultPrevented) return;
        const target = event.target;
        if (!(target instanceof Element)) return;
        const anchor = target.closest('a[href]');
        if (!(anchor instanceof HTMLAnchorElement) || !anchor.href) return;

        const isExternal =
          anchor.target === '_blank' || anchor.origin !== window.location.origin;
        if (!isExternal) return;

        event.preventDefault();
        if (isAllowedExternalHttpsUrl(anchor.href)) {
          void invoke('mit_open_external_url', { url: anchor.href });
        }
      },
      true
    );
  }
}
