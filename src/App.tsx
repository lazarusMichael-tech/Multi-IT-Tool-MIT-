import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  AlertTriangle,
  ChevronRight,
  Loader2,
  Menu,
  Moon,
  Search,
  Sun,
  TerminalSquare,
} from 'lucide-react';
import { CATEGORIES, IT_TOOLS, STARTER_PACKS } from './data/tools';
import type {
  DetectedHostOS,
  DownloadHistoryEntry,
  InstallComplexity,
  InstallJobState,
  ITTool,
  PlatformOS,
  StarterPack,
  ToolCategoryId,
  ToolUpdateInfo,
} from './types/toolkit';
import {
  buildHistoryEntryForTool,
  detectHostOS,
  getOSDisplayName,
  isOSMismatched,
} from './utils/installProgress';
import {
  appendTasksToInstallJob,
  cancelAllPendingInJob,
  cancelQueuedToolInJob,
  createQueuedInstallJob,
  filterEnqueueableToolIds,
  finalizeInstallJobSession,
  getWaitingQueueCount,
  isToolActiveOrQueuedInJob,
  markToolOutcomeInJob,
  markToolStartingInJob,
  type QueuedInstallTask,
} from './utils/installQueue';
import { getToolUninstallPolicy } from './utils/uninstallPolicy';
import {
  createIdleInstallJob,
  hasNativeDesktopInstaller,
  hasNativeDesktopScanner,
  reduceInstallProgressEvent,
  runNativeDesktopAutoScan,
  shouldTriggerFocusRescan,
} from './utils/systemCheck';
import {
  canAutoInstallToolOnOS,
  filterTools,
  getCategoryCounts,
  toggleIdInList,
} from './utils/toolkitLogic';
import { CatalogView } from './components/CatalogView';
import { ComplianceModal } from './components/ComplianceModal';
import { DownloadsView } from './components/DownloadsView';
import { InstallConsentModal } from './components/InstallConsentModal';
import {
  OSMismatchConfirmModal,
  type OSMismatchRequest,
} from './components/OSMismatchConfirmModal';
import { ScriptBuilderModal } from './components/ScriptBuilderModal';
import { Sidebar } from './components/Sidebar';
import { SystemCheckModal } from './components/SystemCheckModal';
import { ToolDetailView } from './components/ToolDetailView';
import { UninstallConfirmModal } from './components/UninstallConfirmModal';

const STORAGE_KEYS = {
  os: 'mit_platform_os',
  theme: 'mit_theme',
  favorites: 'mit_favorites',
  installed: 'mit_installed',
  installedVersions: 'mit_installed_versions',
  lastScanAt: 'mit_last_scan_at',
  queue: 'mit_install_queue',
  downloadHistory: 'mit_download_history',
};

const MAX_HISTORY_ENTRIES = 50;

function loadJsonArray(key: string, fallback: string[]): string[] {
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((v) => typeof v === 'string') : fallback;
  } catch {
    return fallback;
  }
}

function loadStringRecord(key: string): Record<string, string> {
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return {};
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return {};
    const result: Record<string, string> = {};
    for (const [k, v] of Object.entries(parsed)) {
      if (typeof v === 'string') result[k] = v;
    }
    return result;
  } catch {
    return {};
  }
}

function loadOptionalString(key: string): string | null {
  try {
    const raw = window.localStorage.getItem(key);
    return raw && raw.trim() ? raw : null;
  } catch {
    return null;
  }
}

function loadDownloadHistory(key: string): DownloadHistoryEntry[] {
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(
        (entry): entry is DownloadHistoryEntry =>
          Boolean(entry) &&
          typeof entry === 'object' &&
          typeof entry.id === 'string' &&
          typeof entry.toolId === 'string' &&
          (entry.os === 'windows' || entry.os === 'macos') &&
          typeof entry.timestamp === 'string'
      )
      .slice(0, MAX_HISTORY_ENTRIES);
  } catch {
    return [];
  }
}

function hasSavedOSPreference(): boolean {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEYS.os);
    return saved === 'windows' || saved === 'macos';
  } catch {
    return false;
  }
}

function triggerTextDownload(filename: string, content: string): void {
  const blob = new Blob([content], { type: 'text/plain;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(url);
}

function detectInitialOS(): PlatformOS {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEYS.os);
    if (saved === 'windows' || saved === 'macos') return saved;
  } catch {
    // ignore storage access issues
  }
  const detected = detectHostOS({
    nativePlatform: typeof window !== 'undefined' ? window.mitDesktop?.platform : undefined,
  });
  return detected === 'macos' ? 'macos' : 'windows';
}

function detectInitialTheme(): 'light' | 'dark' {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEYS.theme);
    if (saved === 'dark' || saved === 'light') return saved;
  } catch {
    // ignore storage access issues
  }
  return 'dark';
}

export default function App() {
  const [hostOS, setHostOS] = useState<DetectedHostOS>(() =>
    detectHostOS({
      nativePlatform: typeof window !== 'undefined' ? window.mitDesktop?.platform : undefined,
    })
  );
  const [selectedOS, setSelectedOS] = useState<PlatformOS>(detectInitialOS);
  const [theme, setTheme] = useState<'light' | 'dark'>(detectInitialTheme);
  const [activeView, setActiveView] = useState<'catalog' | 'downloads'>('catalog');
  const [activeCategory, setActiveCategory] = useState<ToolCategoryId>('all');
  const [complexityFilter, setComplexityFilter] = useState<'all' | InstallComplexity>('all');
  const [selectedToolId, setSelectedToolId] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState('');
  const [favorites, setFavorites] = useState<string[]>(() =>
    loadJsonArray(STORAGE_KEYS.favorites, ['vscode', 'git'])
  );
  const [installedIds, setInstalledIds] = useState<string[]>(() =>
    loadJsonArray(STORAGE_KEYS.installed, [])
  );
  const [installedVersions, setInstalledVersions] = useState<Record<string, string>>(() =>
    loadStringRecord(STORAGE_KEYS.installedVersions)
  );
  const [lastScannedAt, setLastScannedAt] = useState<string | null>(() =>
    loadOptionalString(STORAGE_KEYS.lastScanAt)
  );
  const [queueIds, setQueueIds] = useState<string[]>(() =>
    loadJsonArray(STORAGE_KEYS.queue, ['vscode', 'git', 'nodejs'])
  );
  const [downloadHistory, setDownloadHistory] = useState<DownloadHistoryEntry[]>(() =>
    loadDownloadHistory(STORAGE_KEYS.downloadHistory)
  );
  const [isMobileSidebarOpen, setIsMobileSidebarOpen] = useState(false);
  const [isScriptModalOpen, setIsScriptModalOpen] = useState(false);
  const [isSystemCheckOpen, setIsSystemCheckOpen] = useState(false);
  const [isComplianceModalOpen, setIsComplianceModalOpen] = useState(false);
  const [pendingInstallToolIds, setPendingInstallToolIds] = useState<string[] | null>(null);
  const [pendingUninstallToolId, setPendingUninstallToolId] = useState<string | null>(null);
  const [osMismatchRequest, setOsMismatchRequest] = useState<OSMismatchRequest | null>(null);
  const [isAutoScanning, setIsAutoScanning] = useState(false);
  const [availableUpdates, setAvailableUpdates] = useState<Record<string, ToolUpdateInfo>>({});
  const [isCheckingUpdates, setIsCheckingUpdates] = useState(false);
  const [hasCheckedUpdates, setHasCheckedUpdates] = useState(false);
  const [installJob, setInstallJob] = useState<InstallJobState>(createIdleInstallJob);

  const searchInputRef = useRef<HTMLInputElement>(null);
  const lastAutoScanMsRef = useRef<number | null>(null);
  const isScanningRef = useRef(false);
  const isCheckingUpdatesRef = useRef(false);
  const hasSavedOSPreferenceRef = useRef<boolean>(hasSavedOSPreference());
  const pendingOpenDownloadsRef = useRef<boolean>(false);
  const installJobRef = useRef<InstallJobState>(installJob);
  installJobRef.current = installJob;
  const pendingQueueRef = useRef<QueuedInstallTask[]>([]);
  const isWorkerRunningRef = useRef(false);
  const activeWorkerToolIdRef = useRef<string | null>(null);
  const cancelAllRequestedRef = useRef(false);
  const hostOSRef = useRef<DetectedHostOS>(hostOS);
  hostOSRef.current = hostOS;
  const selectedOSRef = useRef<PlatformOS>(selectedOS);
  selectedOSRef.current = selectedOS;

  const allToolIds = useMemo(() => IT_TOOLS.map((tool) => tool.id), []);
  const availableUpdateIds = useMemo(
    () => Object.keys(availableUpdates).filter((id) => installedIds.includes(id)),
    [availableUpdates, installedIds]
  );
  const canNativeInstall = hasNativeDesktopInstaller();
  const osMismatch = isOSMismatched(selectedOS, hostOS);
  const hostLabel = getOSDisplayName(hostOS);
  const canSwitchHost = hostOS === 'windows' || hostOS === 'macos';

  const appendDownloadHistory = useCallback((entries: DownloadHistoryEntry[]) => {
    if (entries.length === 0) return;
    setDownloadHistory((prev) => [...entries, ...prev].slice(0, MAX_HISTORY_ENTRIES));
  }, []);

  const handleSwitchToHostOS = useCallback(() => {
    if (hostOS === 'windows' || hostOS === 'macos') {
      hasSavedOSPreferenceRef.current = true;
      setSelectedOS(hostOS);
    }
  }, [hostOS]);

  const handleRequestSelectOS = useCallback(
    (nextOS: PlatformOS) => {
      if (nextOS === selectedOS) return;
      if (isOSMismatched(nextOS, hostOS)) {
        setOsMismatchRequest({
          mode: 'switch',
          targetOS: nextOS,
          onConfirmProceed: () => {
            hasSavedOSPreferenceRef.current = true;
            setSelectedOS(nextOS);
          },
          onSwitchToHostOS: () => {
            if (hostOS === 'windows' || hostOS === 'macos') {
              hasSavedOSPreferenceRef.current = true;
              setSelectedOS(hostOS);
            }
          },
        });
        return;
      }
      hasSavedOSPreferenceRef.current = true;
      setSelectedOS(nextOS);
    },
    [selectedOS, hostOS]
  );

  const handleRequestToolDownload = useCallback(
    (tool: ITTool, os: PlatformOS) => {
      const performDownload = () => {
        const targetUrl = tool.downloads[os].url;
        window.open(targetUrl, '_blank', 'noopener,noreferrer');
        appendDownloadHistory([
          {
            id: `dl-${tool.id}-${Date.now()}`,
            toolId: tool.id,
            os,
            method: 'manual-download',
            status: 'opened',
            progress: 100,
            phase: 'completed',
            message: 'เปิดลิงก์ดาวน์โหลดทางการแล้ว',
            timestamp: new Date().toISOString(),
          },
        ]);
      };

      if (isOSMismatched(os, hostOS)) {
        setOsMismatchRequest({
          mode: 'action',
          targetOS: os,
          actionLabel: `ดาวน์โหลดตัวติดตั้ง ${tool.name}`,
          onConfirmProceed: performDownload,
          onSwitchToHostOS: () => {
            if (hostOS === 'windows' || hostOS === 'macos') {
              hasSavedOSPreferenceRef.current = true;
              setSelectedOS(hostOS);
            }
          },
        });
        return;
      }

      performDownload();
    },
    [hostOS, appendDownloadHistory]
  );

  const handleRequestScriptDownload = useCallback(
    (
      script: { filename: string; shellLabel: string; content: string },
      os: PlatformOS,
      toolCount: number
    ) => {
      const performDownload = () => {
        triggerTextDownload(script.filename, script.content);
        appendDownloadHistory([
          {
            id: `script-${os}-${Date.now()}`,
            toolId: 'mit-batch-script',
            title: `สคริปต์ติดตั้ง ${script.filename}`,
            subtitle: `${toolCount} โปรแกรม · ${script.shellLabel}`,
            os,
            method: 'script-download',
            status: 'opened',
            progress: 100,
            phase: 'completed',
            message: `ดาวน์โหลดไฟล์ ${script.filename} แล้ว`,
            timestamp: new Date().toISOString(),
          },
        ]);
      };

      if (isOSMismatched(os, hostOS)) {
        setOsMismatchRequest({
          mode: 'action',
          targetOS: os,
          actionLabel: `ดาวน์โหลดสคริปต์ ${script.filename}`,
          onConfirmProceed: performDownload,
          onSwitchToHostOS: () => {
            if (hostOS === 'windows' || hostOS === 'macos') {
              hasSavedOSPreferenceRef.current = true;
              setSelectedOS(hostOS);
            }
          },
        });
        return;
      }

      performDownload();
    },
    [hostOS, appendDownloadHistory]
  );

  const handleRequestSystemCheckScriptDownload = useCallback(
    (script: { filename: string; shellLabel: string; content: string }, os: PlatformOS) => {
      const performDownload = () => {
        triggerTextDownload(script.filename, script.content);
      };

      if (isOSMismatched(os, hostOS)) {
        setOsMismatchRequest({
          mode: 'action',
          targetOS: os,
          actionLabel: `ดาวน์โหลดสคริปต์สแกนเครื่อง ${script.filename}`,
          onConfirmProceed: performDownload,
          onSwitchToHostOS: () => {
            if (hostOS === 'windows' || hostOS === 'macos') {
              hasSavedOSPreferenceRef.current = true;
              setSelectedOS(hostOS);
            }
          },
        });
        return;
      }

      performDownload();
    },
    [hostOS]
  );

  const triggerNativeScan = useCallback(async () => {
    if (!hasNativeDesktopScanner() || isScanningRef.current) {
      return { ok: false };
    }
    isScanningRef.current = true;
    setIsAutoScanning(true);
    try {
      const outcome = await runNativeDesktopAutoScan(allToolIds);
      if (outcome.result?.ok) {
        lastAutoScanMsRef.current = Date.now();
        setInstalledIds(outcome.result.installedIds);
        setInstalledVersions(outcome.result.versions);
        setLastScannedAt(outcome.result.scannedAt ?? new Date().toISOString());
        if (outcome.result.detectedOS) {
          setHostOS(outcome.result.detectedOS);
          if (!hasSavedOSPreferenceRef.current) {
            setSelectedOS(outcome.result.detectedOS);
          }
        }
        return { ok: true, count: outcome.result.installedIds.length };
      }
      return { ok: false, error: outcome.error };
    } finally {
      isScanningRef.current = false;
      setIsAutoScanning(false);
    }
  }, [allToolIds]);

  const triggerUpdateCheck = useCallback(async () => {
    if (
      typeof window === 'undefined' ||
      typeof window.mitDesktop?.checkAvailableUpdates !== 'function' ||
      isCheckingUpdatesRef.current ||
      isWorkerRunningRef.current
    ) {
      return { ok: false };
    }

    isCheckingUpdatesRef.current = true;
    setIsCheckingUpdates(true);
    try {
      const payload = await window.mitDesktop.checkAvailableUpdates(allToolIds);
      const validSet = new Set(allToolIds);
      const cleanUpdates: Record<string, ToolUpdateInfo> = {};
      if (payload && payload.updates && typeof payload.updates === 'object') {
        for (const [id, info] of Object.entries(payload.updates)) {
          if (
            validSet.has(id) &&
            info &&
            typeof info.availableVersion === 'string' &&
            info.availableVersion.trim()
          ) {
            cleanUpdates[id] = {
              currentVersion:
                typeof info.currentVersion === 'string' ? info.currentVersion : undefined,
              availableVersion: info.availableVersion.trim(),
            };
          }
        }
      }
      setAvailableUpdates(cleanUpdates);
      setHasCheckedUpdates(true);
      return { ok: true, count: Object.keys(cleanUpdates).length };
    } catch {
      return { ok: false };
    } finally {
      isCheckingUpdatesRef.current = false;
      setIsCheckingUpdates(false);
    }
  }, [allToolIds]);

  // Subscribe to native Desktop install progress stream
  useEffect(() => {
    if (!window.mitDesktop?.onInstallProgress) return;
    const unsubscribe = window.mitDesktop.onInstallProgress((event) => {
      setInstallJob((prev) => {
        const next = reduceInstallProgressEvent(prev, event);
        installJobRef.current = next;
        return next;
      });
    });
    return () => {
      unsubscribe?.();
    };
  }, []);

  const drainInstallQueue = useCallback(async () => {
    if (isWorkerRunningRef.current) return;
    isWorkerRunningRef.current = true;
    cancelAllRequestedRef.current = false;

    try {
      while (pendingQueueRef.current.length > 0 && !cancelAllRequestedRef.current) {
        const task = pendingQueueRef.current.shift()!;
        activeWorkerToolIdRef.current = task.toolId;

        const targetOSForHistory: PlatformOS =
          hostOSRef.current === 'windows' || hostOSRef.current === 'macos'
            ? hostOSRef.current
            : selectedOSRef.current;

        const actionVerb =
          task.action === 'uninstall'
            ? 'ถอนการติดตั้ง'
            : task.action === 'update'
              ? 'อัปเดต'
              : 'ติดตั้ง';
        const startedAtIso = new Date().toISOString();
        const startingJob = markToolStartingInJob(installJobRef.current, task, startedAtIso);
        installJobRef.current = startingJob;
        setInstallJob(startingJob);

        let wasCancelledThisItem = false;

        try {
          const result =
            task.action === 'uninstall'
              ? await window.mitDesktop!.uninstallTool!(task.toolId, {
                  deepClean: task.deepClean !== false,
                })
              : window.mitDesktop?.installTool
                ? await window.mitDesktop.installTool(task.toolId, {
                    update: task.action === 'update',
                  })
                : await window.mitDesktop!.installBatch!([task.toolId], {
                    updateToolIds: task.action === 'update' ? [task.toolId] : [],
                  });

          const finishedAtIso = new Date().toISOString();
          const succeeded =
            (result.installed ?? []).includes(task.toolId) ||
            (Boolean(result.ok) && !result.cancelled);
          const failure = (result.failed ?? []).find((f) => f.toolId === task.toolId);
          wasCancelledThisItem = Boolean(result.cancelled);

          const outcomeStatus = succeeded
            ? 'success'
            : wasCancelledThisItem
              ? 'cancelled'
              : 'error';
          const outcomeMessage = succeeded
            ? installJobRef.current.itemsByToolId[task.toolId]?.message
            : wasCancelledThisItem
              ? `ยกเลิกการ${actionVerb}แล้ว`
              : failure?.error || result.error || `${actionVerb}ไม่สำเร็จ`;
          const outcomeError =
            outcomeStatus === 'error'
              ? failure?.error || result.error || `${actionVerb}ไม่สำเร็จ`
              : undefined;

          const updatedJob = markToolOutcomeInJob(
            installJobRef.current,
            task.toolId,
            {
              status: outcomeStatus,
              message: outcomeMessage,
              error: outcomeError,
            },
            finishedAtIso
          );
          installJobRef.current = updatedJob;
          setInstallJob(updatedJob);

          const historyEntry = buildHistoryEntryForTool(
            updatedJob,
            task.toolId,
            targetOSForHistory,
            finishedAtIso
          );
          if (historyEntry) appendDownloadHistory([historyEntry]);

          if (succeeded) {
            if (task.action === 'uninstall') {
              setInstalledIds((prev) => prev.filter((id) => id !== task.toolId));
              setInstalledVersions((prev) => {
                if (!(task.toolId in prev)) return prev;
                const next = { ...prev };
                delete next[task.toolId];
                return next;
              });
              setAvailableUpdates((prev) => {
                if (!(task.toolId in prev)) return prev;
                const next = { ...prev };
                delete next[task.toolId];
                return next;
              });
            } else {
              setInstalledIds((prev) =>
                prev.includes(task.toolId) ? prev : [...prev, task.toolId]
              );
              if (task.action === 'update') {
                setAvailableUpdates((prev) => {
                  if (!(task.toolId in prev)) return prev;
                  const next = { ...prev };
                  delete next[task.toolId];
                  return next;
                });
              }
            }
          }
        } catch {
          const finishedAtIso = new Date().toISOString();
          const updatedJob = markToolOutcomeInJob(
            installJobRef.current,
            task.toolId,
            {
              status: 'error',
              error: `เกิดข้อผิดพลาดระหว่างสั่ง${actionVerb}ผ่าน Desktop Bridge`,
            },
            finishedAtIso
          );
          installJobRef.current = updatedJob;
          setInstallJob(updatedJob);

          const historyEntry = buildHistoryEntryForTool(
            updatedJob,
            task.toolId,
            targetOSForHistory,
            finishedAtIso
          );
          if (historyEntry) appendDownloadHistory([historyEntry]);
        } finally {
          activeWorkerToolIdRef.current = null;
        }

        if (
          wasCancelledThisItem &&
          !cancelAllRequestedRef.current &&
          pendingQueueRef.current.length > 0
        ) {
          await new Promise<void>((resolve) => {
            window.setTimeout(resolve, 350);
          });
        }
      }

      const finalAtIso = new Date().toISOString();
      const finalJob = finalizeInstallJobSession(
        installJobRef.current,
        finalAtIso,
        cancelAllRequestedRef.current
      );
      installJobRef.current = finalJob;
      setInstallJob(finalJob);
    } finally {
      activeWorkerToolIdRef.current = null;
      isWorkerRunningRef.current = false;
      cancelAllRequestedRef.current = false;
    }

    // Immediately refresh installed status, versions, and update availability after the queue drains
    await Promise.all([triggerNativeScan(), triggerUpdateCheck()]);
  }, [appendDownloadHistory, triggerNativeScan, triggerUpdateCheck]);

  const enqueueNativeTasks = useCallback(
    (tasks: QueuedInstallTask[], options?: { openDownloadsOnStart?: boolean }) => {
      if (!hasNativeDesktopInstaller() || tasks.length === 0) return;

      if (isWorkerRunningRef.current) {
        const { nextJob, addedTasks } = appendTasksToInstallJob(installJobRef.current, tasks);
        if (addedTasks.length === 0) return;
        pendingQueueRef.current.push(...addedTasks);
        installJobRef.current = nextJob;
        setInstallJob(nextJob);
      } else {
        const startedAtIso = new Date().toISOString();
        const initialJob = createQueuedInstallJob(tasks, startedAtIso);
        pendingQueueRef.current = [...tasks];
        installJobRef.current = initialJob;
        setInstallJob(initialJob);
        void drainInstallQueue();
      }

      if (options?.openDownloadsOnStart || tasks.length > 1) {
        setIsScriptModalOpen(false);
        setSelectedToolId(null);
        setActiveView('downloads');
      }
    },
    [drainInstallQueue]
  );

  const enqueueNativeInstall = useCallback(
    (toolIds: string[], options?: { openDownloadsOnStart?: boolean }) => {
      if (toolIds.length === 0) return;
      const uniqueIds = Array.from(new Set(toolIds));
      const installedSet = new Set(installedIds);
      const tasks: QueuedInstallTask[] = uniqueIds.map((toolId) => ({
        toolId,
        action: installedSet.has(toolId) ? 'update' : 'install',
      }));
      enqueueNativeTasks(tasks, options);
    },
    [enqueueNativeTasks, installedIds]
  );

  const requestNativeUninstall = useCallback(
    (toolId: string) => {
      if (!hasNativeDesktopInstaller() || typeof window.mitDesktop?.uninstallTool !== 'function') {
        return;
      }
      if (isToolActiveOrQueuedInJob(installJobRef.current, toolId)) return;
      const tool = IT_TOOLS.find((t) => t.id === toolId);
      if (!tool) return;

      if (isOSMismatched(selectedOS, hostOS)) {
        setOsMismatchRequest({
          mode: 'native-install',
          targetOS: selectedOS,
          onSwitchToHostOS: () => {
            if (hostOS === 'windows' || hostOS === 'macos') {
              hasSavedOSPreferenceRef.current = true;
              setSelectedOS(hostOS);
              if (getToolUninstallPolicy(tool, hostOS).canAutoUninstall) {
                setPendingUninstallToolId(toolId);
              }
            }
          },
        });
        return;
      }

      if (!getToolUninstallPolicy(tool, selectedOS).canAutoUninstall) return;
      setPendingUninstallToolId(toolId);
    },
    [selectedOS, hostOS]
  );

  const handleConfirmNativeUninstall = useCallback(
    (toolId: string, options: { deepClean: boolean }) => {
      setPendingUninstallToolId(null);
      enqueueNativeTasks(
        [{ toolId, action: 'uninstall', deepClean: options.deepClean }],
        { openDownloadsOnStart: true }
      );
    },
    [enqueueNativeTasks]
  );

  const handleCancelAllInstalls = useCallback(() => {
    cancelAllRequestedRef.current = true;
    const removedTasks = pendingQueueRef.current.splice(0, pendingQueueRef.current.length);
    const nowIso = new Date().toISOString();
    const { nextJob, cancelledQueuedIds } = cancelAllPendingInJob(installJobRef.current, nowIso);
    installJobRef.current = nextJob;
    setInstallJob(nextJob);

    if (cancelledQueuedIds.length > 0 || removedTasks.length > 0) {
      const targetOSForHistory: PlatformOS =
        hostOSRef.current === 'windows' || hostOSRef.current === 'macos'
          ? hostOSRef.current
          : selectedOSRef.current;
      const entries = cancelledQueuedIds
        .map((id) => buildHistoryEntryForTool(nextJob, id, targetOSForHistory, nowIso))
        .filter((entry): entry is DownloadHistoryEntry => Boolean(entry));
      appendDownloadHistory(entries);
    }

    if (activeWorkerToolIdRef.current) {
      void window.mitDesktop?.cancelInstall?.();
    }
  }, [appendDownloadHistory]);

  const handleCancelToolInstall = useCallback(
    (toolId: string) => {
      if (activeWorkerToolIdRef.current === toolId) {
        // Cancel only the active tool; worker will advance to any remaining queued tools
        void window.mitDesktop?.cancelInstall?.();
        return;
      }

      const idx = pendingQueueRef.current.findIndex((t) => t.toolId === toolId);
      if (idx !== -1) {
        pendingQueueRef.current.splice(idx, 1);
      }

      const nowIso = new Date().toISOString();
      const { nextJob, removed } = cancelQueuedToolInJob(installJobRef.current, toolId, nowIso);
      if (removed) {
        installJobRef.current = nextJob;
        setInstallJob(nextJob);
        const targetOSForHistory: PlatformOS =
          hostOSRef.current === 'windows' || hostOSRef.current === 'macos'
            ? hostOSRef.current
            : selectedOSRef.current;
        const entry = buildHistoryEntryForTool(nextJob, toolId, targetOSForHistory, nowIso);
        if (entry) appendDownloadHistory([entry]);
      }
    },
    [appendDownloadHistory]
  );

  const requestNativeInstall = useCallback(
    (toolIds: string[], options?: { openDownloadsOnStart?: boolean }) => {
      if (!hasNativeDesktopInstaller() || toolIds.length === 0) return;
      const uniqueValidIds = filterEnqueueableToolIds(
        toolIds.filter((id) => IT_TOOLS.some((tool) => tool.id === id)),
        installJobRef.current
      );
      if (uniqueValidIds.length === 0) return;

      if (isOSMismatched(selectedOS, hostOS)) {
        setOsMismatchRequest({
          mode: 'native-install',
          targetOS: selectedOS,
          onSwitchToHostOS: () => {
            if (hostOS === 'windows' || hostOS === 'macos') {
              hasSavedOSPreferenceRef.current = true;
              setSelectedOS(hostOS);
              const compatibleIds = filterEnqueueableToolIds(
                uniqueValidIds.filter((id) => {
                  const tool = IT_TOOLS.find((t) => t.id === id);
                  return tool ? canAutoInstallToolOnOS(tool, hostOS) : false;
                }),
                installJobRef.current
              );
              if (compatibleIds.length > 0) {
                pendingOpenDownloadsRef.current = Boolean(options?.openDownloadsOnStart);
                setPendingInstallToolIds(compatibleIds);
              }
            }
          },
        });
        return;
      }

      pendingOpenDownloadsRef.current = Boolean(options?.openDownloadsOnStart);
      setPendingInstallToolIds(uniqueValidIds);
    },
    [selectedOS, hostOS]
  );

  const handleConfirmNativeInstall = useCallback(
    (confirmedIds: string[]) => {
      const openDownloadsOnStart = pendingOpenDownloadsRef.current || confirmedIds.length > 1;
      pendingOpenDownloadsRef.current = false;
      setPendingInstallToolIds(null);
      enqueueNativeInstall(confirmedIds, { openDownloadsOnStart });
    },
    [enqueueNativeInstall]
  );

  // Desktop Auto-Scan & Update Check: run read-only checks on every launch and on window focus (with cooldown)
  useEffect(() => {
    if (!hasNativeDesktopScanner()) return;

    void triggerNativeScan();
    void triggerUpdateCheck();

    const handleWindowFocus = () => {
      if (isWorkerRunningRef.current) return;
      if (shouldTriggerFocusRescan(lastAutoScanMsRef.current, Date.now())) {
        void triggerNativeScan();
        void triggerUpdateCheck();
      }
    };

    window.addEventListener('focus', handleWindowFocus);
    return () => window.removeEventListener('focus', handleWindowFocus);
  }, [triggerNativeScan, triggerUpdateCheck]);

  useEffect(() => {
    const root = document.documentElement;
    if (theme === 'dark') {
      root.classList.add('dark');
    } else {
      root.classList.remove('dark');
    }
    try {
      window.localStorage.setItem(STORAGE_KEYS.theme, theme);
    } catch {
      // ignore
    }
  }, [theme]);

  useEffect(() => {
    try {
      window.localStorage.setItem(STORAGE_KEYS.os, selectedOS);
    } catch {
      // ignore
    }
  }, [selectedOS]);

  useEffect(() => {
    try {
      window.localStorage.setItem(STORAGE_KEYS.favorites, JSON.stringify(favorites));
    } catch {
      // ignore
    }
  }, [favorites]);

  useEffect(() => {
    try {
      window.localStorage.setItem(STORAGE_KEYS.installed, JSON.stringify(installedIds));
    } catch {
      // ignore
    }
  }, [installedIds]);

  useEffect(() => {
    try {
      window.localStorage.setItem(
        STORAGE_KEYS.installedVersions,
        JSON.stringify(installedVersions)
      );
    } catch {
      // ignore
    }
  }, [installedVersions]);

  useEffect(() => {
    try {
      if (lastScannedAt) {
        window.localStorage.setItem(STORAGE_KEYS.lastScanAt, lastScannedAt);
      } else {
        window.localStorage.removeItem(STORAGE_KEYS.lastScanAt);
      }
    } catch {
      // ignore
    }
  }, [lastScannedAt]);

  useEffect(() => {
    try {
      window.localStorage.setItem(STORAGE_KEYS.queue, JSON.stringify(queueIds));
    } catch {
      // ignore
    }
  }, [queueIds]);

  useEffect(() => {
    try {
      window.localStorage.setItem(STORAGE_KEYS.downloadHistory, JSON.stringify(downloadHistory));
    } catch {
      // ignore
    }
  }, [downloadHistory]);

  // Global "/" shortcut to focus search and Escape to close modals
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (
        event.key === '/' &&
        document.activeElement?.tagName !== 'INPUT' &&
        document.activeElement?.tagName !== 'TEXTAREA'
      ) {
        event.preventDefault();
        searchInputRef.current?.focus();
      } else if (event.key === 'Escape') {
        if (osMismatchRequest) {
          setOsMismatchRequest(null);
        } else if (isComplianceModalOpen) {
          setIsComplianceModalOpen(false);
        } else if (pendingUninstallToolId) {
          setPendingUninstallToolId(null);
        } else if (pendingInstallToolIds) {
          setPendingInstallToolIds(null);
        } else {
          if (isScriptModalOpen) setIsScriptModalOpen(false);
          if (isSystemCheckOpen) setIsSystemCheckOpen(false);
        }
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [
    osMismatchRequest,
    isScriptModalOpen,
    isSystemCheckOpen,
    isComplianceModalOpen,
    pendingUninstallToolId,
    pendingInstallToolIds,
  ]);

  const categoryCounts = useMemo(
    () => getCategoryCounts(IT_TOOLS, favorites),
    [favorites]
  );

  const filteredTools = useMemo(
    () =>
      filterTools(IT_TOOLS, {
        category: activeCategory,
        query: searchQuery,
        favorites,
        complexity: complexityFilter,
      }),
    [activeCategory, searchQuery, favorites, complexityFilter]
  );

  const selectedTool = useMemo(
    () => IT_TOOLS.find((tool) => tool.id === selectedToolId) ?? null,
    [selectedToolId]
  );

  const queuedTools = useMemo(
    () => IT_TOOLS.filter((tool) => queueIds.includes(tool.id)),
    [queueIds]
  );

  const pendingInstallTools = useMemo(
    () =>
      pendingInstallToolIds
        ? IT_TOOLS.filter((tool) => pendingInstallToolIds.includes(tool.id))
        : [],
    [pendingInstallToolIds]
  );

  const pendingUninstallTool = useMemo(
    () =>
      pendingUninstallToolId
        ? IT_TOOLS.find((tool) => tool.id === pendingUninstallToolId) ?? null
        : null,
    [pendingUninstallToolId]
  );

  const activeInstallToolName = useMemo(() => {
    if (!installJob.currentToolId) return null;
    return IT_TOOLS.find((t) => t.id === installJob.currentToolId)?.name ?? installJob.currentToolId;
  }, [installJob.currentToolId]);

  const waitingQueueCount = getWaitingQueueCount(installJob);

  const currentCategoryLabel =
    CATEGORIES.find((c) => c.id === activeCategory)?.label ?? 'โปรแกรมทั้งหมด';

  const handleSelectCategory = (category: ToolCategoryId) => {
    setActiveView('catalog');
    setActiveCategory(category);
    setSelectedToolId(null);
  };

  const handleOpenDownloads = () => {
    setActiveView('downloads');
    setSelectedToolId(null);
    window.scrollTo({ top: 0, behavior: 'smooth' });
  };

  const handleSelectTool = (toolId: string) => {
    setSelectedToolId(toolId);
    window.scrollTo({ top: 0, behavior: 'smooth' });
  };

  const handleSearchChange = (value: string) => {
    setSearchQuery(value);
    if (value.trim()) {
      setActiveView('catalog');
      if (selectedToolId) setSelectedToolId(null);
      if (activeCategory !== 'all') setActiveCategory('all');
    }
  };

  const handleApplyStarterPack = (pack: StarterPack) => {
    setQueueIds(pack.toolIds);
    setIsScriptModalOpen(true);
  };

  return (
    <div className="min-h-screen flex bg-[#F7F8FA] text-[#0F172A] dark:bg-[#0B0F17] dark:text-[#F8FAFC]">
      <Sidebar
        categories={CATEGORIES}
        activeCategory={activeCategory}
        activeView={activeView}
        categoryCounts={categoryCounts}
        selectedOS={selectedOS}
        hostOS={hostOS}
        installedCount={installedIds.length}
        totalToolsCount={IT_TOOLS.length}
        queueCount={queueIds.length}
        installJob={installJob}
        downloadHistoryCount={downloadHistory.length}
        availableUpdatesCount={availableUpdateIds.length}
        isCheckingUpdates={isCheckingUpdates}
        isAutoScanning={isAutoScanning}
        isOpenMobile={isMobileSidebarOpen}
        onSelectCategory={handleSelectCategory}
        onSelectOS={handleRequestSelectOS}
        onSwitchToHostOS={handleSwitchToHostOS}
        onOpenDownloads={handleOpenDownloads}
        onOpenScriptBuilder={() => setIsScriptModalOpen(true)}
        onOpenSystemCheck={() => setIsSystemCheckOpen(true)}
        onOpenCompliance={() => setIsComplianceModalOpen(true)}
        onCloseMobile={() => setIsMobileSidebarOpen(false)}
        onResetHome={() => {
          setActiveView('catalog');
          setActiveCategory('all');
          setComplexityFilter('all');
          setSelectedToolId(null);
          setSearchQuery('');
        }}
      />

      {/* Main Content Shell */}
      <div className="flex-1 min-w-0 flex flex-col">
        {/* Top Workspace Bar */}
        <header className="h-14 sticky top-0 z-30 bg-white/95 dark:bg-[#111827]/95 backdrop-blur-xs border-b border-slate-200 dark:border-slate-800 px-4 sm:px-6 flex items-center justify-between gap-4">
          {/* Left: Mobile menu + Breadcrumb */}
          <div className="flex items-center gap-2.5 min-w-0">
            <button
              type="button"
              onClick={() => setIsMobileSidebarOpen(true)}
              aria-label="เปิดเมนูหมวดหมู่"
              className="lg:hidden p-2 -ml-2 text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white rounded-lg cursor-pointer"
            >
              <Menu className="w-5 h-5" />
            </button>

            <nav aria-label="ตำแหน่งหน้าปัจจุบัน" className="flex items-center gap-1.5 text-sm min-w-0">
              <button
                type="button"
                onClick={() => {
                  setActiveView('catalog');
                  setSelectedToolId(null);
                  setActiveCategory('all');
                  setComplexityFilter('all');
                  setSearchQuery('');
                }}
                className="font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 whitespace-nowrap shrink-0 cursor-pointer"
              >
                MIT
              </button>
              {selectedTool ? (
                <>
                  <ChevronRight className="w-4 h-4 text-slate-400 shrink-0" aria-hidden="true" />
                  <button
                    type="button"
                    onClick={() => setSelectedToolId(null)}
                    className="hidden sm:inline text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-white whitespace-nowrap shrink-0 cursor-pointer"
                  >
                    {activeView === 'downloads'
                      ? 'การดาวน์โหลดและการติดตั้ง'
                      : selectedTool.categoryLabel}
                  </button>
                  <ChevronRight
                    className="hidden sm:inline w-4 h-4 text-slate-400 shrink-0"
                    aria-hidden="true"
                  />
                  <span className="font-medium text-slate-900 dark:text-white truncate">
                    {selectedTool.name}
                  </span>
                </>
              ) : activeView === 'downloads' ? (
                <>
                  <ChevronRight
                    className="hidden sm:inline w-4 h-4 text-slate-400 shrink-0"
                    aria-hidden="true"
                  />
                  <span className="hidden sm:inline text-slate-600 dark:text-slate-300 truncate">
                    การดาวน์โหลดและการติดตั้ง
                  </span>
                </>
              ) : (
                <>
                  <ChevronRight
                    className="hidden sm:inline w-4 h-4 text-slate-400 shrink-0"
                    aria-hidden="true"
                  />
                  <span className="hidden sm:inline text-slate-600 dark:text-slate-300 truncate">
                    {currentCategoryLabel}
                  </span>
                </>
              )}
            </nav>
          </div>

          {/* Right: Status Pills + Global Search + Theme + Batch Script Action */}
          <div className="flex items-center gap-2 sm:gap-2.5 flex-1 sm:flex-initial justify-end min-w-0">
            {installJob.isRunning && (
              <button
                type="button"
                data-testid="header-install-progress-pill"
                onClick={handleOpenDownloads}
                className="hidden md:inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-semibold rounded-lg bg-blue-50 text-blue-700 border border-blue-200 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800 hover:bg-blue-100 dark:hover:bg-blue-900/50 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
              >
                <Loader2 className="w-3.5 h-3.5 animate-spin shrink-0" />
                <span className="max-w-[160px] truncate">
                  {activeInstallToolName ?? 'กำลังติดตั้ง'}
                  {waitingQueueCount > 0 ? ` (+${waitingQueueCount} คิว)` : ''}
                </span>
                <span className="font-mono tabular-nums">· {installJob.overallProgress}%</span>
              </button>
            )}

            {osMismatch && canSwitchHost && (
              <button
                type="button"
                data-testid="header-os-mismatch-pill"
                onClick={handleSwitchToHostOS}
                title={`คลิกเพื่อสลับกลับเป็นโหมด ${hostLabel}`}
                className="hidden xl:inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-semibold rounded-lg bg-amber-50 text-amber-900 border border-amber-200 dark:bg-amber-950/45 dark:text-amber-200 dark:border-amber-900/70 hover:bg-amber-100 dark:hover:bg-amber-900/50 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
              >
                <AlertTriangle className="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0" />
                <span>
                  โหมด {getOSDisplayName(selectedOS)} ≠ เครื่อง {hostLabel}
                </span>
              </button>
            )}

            <div className="relative flex-1 max-w-[215px] sm:flex-initial sm:w-56 md:w-64">
              <Search className="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
              <label htmlFor="global-tool-search" className="sr-only">
                ค้นหาโปรแกรมหรือคำสั่ง
              </label>
              <input
                ref={searchInputRef}
                id="global-tool-search"
                type="search"
                value={searchQuery}
                onChange={(e) => handleSearchChange(e.target.value)}
                placeholder="ค้นหาโปรแกรม หรือคำสั่ง... (/)"
                className="w-full pl-9 pr-3 py-1.5 text-sm rounded-lg bg-slate-100/90 dark:bg-slate-800/90 border border-transparent focus:border-blue-500 focus:bg-white dark:focus:bg-slate-900 text-slate-900 dark:text-white placeholder:text-slate-400 focus:outline-none transition-colors"
              />
            </div>

            <button
              type="button"
              data-testid="theme-toggle-btn"
              onClick={() => setTheme((prev) => (prev === 'light' ? 'dark' : 'light'))}
              aria-label={theme === 'light' ? 'เปลี่ยนเป็นโหมดมืด' : 'เปลี่ยนเป็นโหมดสว่าง'}
              title={theme === 'light' ? 'สลับเป็นโหมดมืด (Dark Mode)' : 'สลับเป็นโหมดสว่าง (Light Mode)'}
              className={`inline-flex items-center justify-center p-2 rounded-lg border transition-colors cursor-pointer shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600 ${
                theme === 'dark'
                  ? 'bg-slate-800/95 border-slate-600 text-slate-100 hover:bg-slate-700 hover:border-amber-400/70'
                  : 'bg-white border-slate-300 text-slate-800 hover:bg-slate-100 hover:border-slate-400'
              }`}
            >
              {theme === 'light' ? (
                <Moon className="w-4 h-4 text-slate-700 shrink-0" />
              ) : (
                <Sun className="w-4 h-4 text-amber-400 shrink-0" />
              )}
            </button>

            <button
              type="button"
              onClick={() => setIsScriptModalOpen(true)}
              className="hidden sm:inline-flex items-center gap-1.5 px-3.5 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
            >
              <TerminalSquare className="w-3.5 h-3.5" />
              <span>สคริปต์ติดตั้ง</span>
              <span className="font-mono tabular-nums text-blue-100">({queueIds.length})</span>
            </button>
          </div>
        </header>

        {/* Main Viewport */}
        <main className="flex-1">
          {selectedTool ? (
            <ToolDetailView
              key={selectedTool.id}
              tool={selectedTool}
              selectedOS={selectedOS}
              isFavorite={favorites.includes(selectedTool.id)}
              isInstalled={installedIds.includes(selectedTool.id)}
              installedVersion={installedVersions[selectedTool.id]}
              availableUpdate={availableUpdates[selectedTool.id]}
              isCheckingUpdates={isCheckingUpdates}
              isInQueue={queueIds.includes(selectedTool.id)}
              canNativeInstall={canNativeInstall}
              installJob={installJob}
              onBack={() => setSelectedToolId(null)}
              onSelectOS={handleRequestSelectOS}
              onToggleFavorite={(id) => setFavorites((prev) => toggleIdInList(prev, id))}
              onToggleInstalled={(id) => setInstalledIds((prev) => toggleIdInList(prev, id))}
              onToggleQueue={(id) => setQueueIds((prev) => toggleIdInList(prev, id))}
              onNativeInstallTool={(id) => requestNativeInstall([id])}
              onRequestUninstallTool={requestNativeUninstall}
              onCancelInstall={handleCancelAllInstalls}
              onCancelTool={handleCancelToolInstall}
              onOpenCompliance={() => setIsComplianceModalOpen(true)}
              onRequestDownloadLink={handleRequestToolDownload}
              onOpenDownloads={handleOpenDownloads}
            />
          ) : activeView === 'downloads' ? (
            <DownloadsView
              tools={IT_TOOLS}
              selectedOS={selectedOS}
              hostOS={hostOS}
              canNativeInstall={canNativeInstall}
              isAutoScanning={isAutoScanning}
              installedIds={installedIds}
              installedVersions={installedVersions}
              availableUpdates={availableUpdates}
              isCheckingUpdates={isCheckingUpdates}
              hasCheckedUpdates={hasCheckedUpdates}
              queueIds={queueIds}
              installJob={installJob}
              history={downloadHistory}
              onRunScan={() => {
                if (hasNativeDesktopScanner()) {
                  void triggerNativeScan();
                  void triggerUpdateCheck();
                } else {
                  setIsSystemCheckOpen(true);
                }
              }}
              onOpenTool={handleSelectTool}
              onNativeInstallTools={(ids) =>
                requestNativeInstall(ids, { openDownloadsOnStart: true })
              }
              onRequestUninstallTool={requestNativeUninstall}
              onRequestManualDownload={handleRequestToolDownload}
              onCancelInstall={handleCancelAllInstalls}
              onCancelTool={handleCancelToolInstall}
              onRemoveFromQueue={(id) => setQueueIds((prev) => prev.filter((item) => item !== id))}
              onClearQueue={() => setQueueIds([])}
              onOpenScriptBuilder={() => setIsScriptModalOpen(true)}
              onRemoveHistoryEntry={(entryId) =>
                setDownloadHistory((prev) => prev.filter((entry) => entry.id !== entryId))
              }
              onClearHistory={() => setDownloadHistory([])}
              onSwitchToHostOS={handleSwitchToHostOS}
              onBrowseCatalog={() => {
                setActiveView('catalog');
                setActiveCategory('all');
                setComplexityFilter('all');
                setSearchQuery('');
              }}
            />
          ) : (
            <CatalogView
              categoryLabel={currentCategoryLabel}
              tools={filteredTools}
              starterPacks={STARTER_PACKS}
              selectedOS={selectedOS}
              searchQuery={searchQuery}
              complexityFilter={complexityFilter}
              favorites={favorites}
              installedIds={installedIds}
              installedVersions={installedVersions}
              availableUpdates={availableUpdates}
              queueIds={queueIds}
              onSelectTool={handleSelectTool}
              onSelectComplexity={setComplexityFilter}
              onToggleFavorite={(id) => setFavorites((prev) => toggleIdInList(prev, id))}
              onToggleQueue={(id) => setQueueIds((prev) => toggleIdInList(prev, id))}
              onApplyStarterPack={handleApplyStarterPack}
              onOpenScriptBuilder={() => setIsScriptModalOpen(true)}
              onClearSearch={() => {
                setSearchQuery('');
                setActiveCategory('all');
                setComplexityFilter('all');
              }}
            />
          )}
        </main>
      </div>

      <ScriptBuilderModal
        isOpen={isScriptModalOpen}
        selectedOS={selectedOS}
        hostOS={hostOS}
        queuedTools={queuedTools}
        installedIds={installedIds}
        availableUpdateIds={hasCheckedUpdates ? availableUpdateIds : undefined}
        starterPacks={STARTER_PACKS}
        canNativeInstall={canNativeInstall}
        installJob={installJob}
        onClose={() => setIsScriptModalOpen(false)}
        onSelectOS={handleRequestSelectOS}
        onSwitchToHostOS={handleSwitchToHostOS}
        onRemoveFromQueue={(id) => setQueueIds((prev) => prev.filter((item) => item !== id))}
        onClearQueue={() => setQueueIds([])}
        onApplyStarterPack={(pack) => setQueueIds(pack.toolIds)}
        onNativeInstallBatch={(ids) =>
          requestNativeInstall(ids, { openDownloadsOnStart: ids.length > 1 })
        }
        onRequestScriptDownload={handleRequestScriptDownload}
        onOpenDownloads={handleOpenDownloads}
        onCancelInstall={handleCancelAllInstalls}
      />

      <SystemCheckModal
        isOpen={isSystemCheckOpen}
        selectedOS={selectedOS}
        hostOS={hostOS}
        tools={IT_TOOLS}
        installedIds={installedIds}
        installedVersions={installedVersions}
        lastScannedAt={lastScannedAt}
        isAutoScanning={isAutoScanning}
        onClose={() => setIsSystemCheckOpen(false)}
        onSelectOS={handleRequestSelectOS}
        onSwitchToHostOS={handleSwitchToHostOS}
        onRequestScriptDownload={handleRequestSystemCheckScriptDownload}
        onRunNativeScan={triggerNativeScan}
        onApplyScanResult={({ installedIds: nextIds, versions, scannedAt, detectedOS }) => {
          setInstalledIds(nextIds);
          setInstalledVersions(versions);
          setLastScannedAt(scannedAt);
          if (detectedOS) {
            setHostOS(detectedOS);
            if (!hasSavedOSPreferenceRef.current) {
              setSelectedOS(detectedOS);
            }
          }
        }}
        onToggleInstalled={(id) => setInstalledIds((prev) => toggleIdInList(prev, id))}
        onClearInstalled={() => {
          setInstalledIds([]);
          setInstalledVersions({});
          setLastScannedAt(null);
        }}
        onAddMissingToQueue={(missingIds) => {
          setQueueIds((prev) => Array.from(new Set([...prev, ...missingIds])));
          setIsScriptModalOpen(true);
        }}
        onOpenTool={handleSelectTool}
      />

      <InstallConsentModal
        isOpen={Boolean(pendingInstallToolIds && pendingInstallTools.length > 0)}
        tools={pendingInstallTools}
        installedIds={installedIds}
        selectedOS={selectedOS}
        hostOS={hostOS}
        isAppendingToQueue={installJob.isRunning}
        onCancel={() => {
          pendingOpenDownloadsRef.current = false;
          setPendingInstallToolIds(null);
        }}
        onConfirm={handleConfirmNativeInstall}
        onOpenCompliance={() => setIsComplianceModalOpen(true)}
      />

      <UninstallConfirmModal
        isOpen={Boolean(pendingUninstallTool)}
        tool={pendingUninstallTool}
        installedVersion={
          pendingUninstallTool ? installedVersions[pendingUninstallTool.id] : undefined
        }
        selectedOS={selectedOS}
        hostOS={hostOS}
        isAppendingToQueue={installJob.isRunning}
        onCancel={() => setPendingUninstallToolId(null)}
        onConfirm={handleConfirmNativeUninstall}
      />

      <OSMismatchConfirmModal
        request={osMismatchRequest}
        hostOS={hostOS}
        onClose={() => setOsMismatchRequest(null)}
      />

      <ComplianceModal
        isOpen={isComplianceModalOpen}
        onClose={() => setIsComplianceModalOpen(false)}
      />
    </div>
  );
}
