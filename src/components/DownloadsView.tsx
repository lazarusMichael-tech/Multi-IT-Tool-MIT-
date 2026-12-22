import { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Clock,
  CloudDownload,
  Copy,
  Download,
  ExternalLink,
  Lock,
  MoreHorizontal,
  Play,
  RefreshCw,
  RotateCcw,
  Square,
  Terminal,
  TerminalSquare,
  Trash2,
  XCircle,
  Zap,
} from 'lucide-react';
import type {
  DetectedHostOS,
  DownloadHistoryEntry,
  InstallJobState,
  ITTool,
  PlatformOS,
  ToolInstallProgress,
  ToolUpdateInfo,
} from '../types/toolkit';
import {
  formatRelativeTimeThai,
  getInstallPhaseLabel,
  getOSDisplayName,
  isOSMismatched,
} from '../utils/installProgress';
import {
  getWaitingQueueCount,
  getWaitingQueuePosition,
  isToolActiveOrQueuedInJob,
} from '../utils/installQueue';
import { getToolUninstallPolicy } from '../utils/uninstallPolicy';
import { canAutoInstallToolOnOS } from '../utils/toolkitLogic';
import { PlatformIcon, ToolEmblem } from './ToolEmblem';

interface DownloadsViewProps {
  tools: ITTool[];
  selectedOS: PlatformOS;
  hostOS: DetectedHostOS;
  canNativeInstall: boolean;
  isAutoScanning: boolean;
  installedIds: string[];
  installedVersions: Record<string, string>;
  availableUpdates?: Record<string, ToolUpdateInfo>;
  isCheckingUpdates?: boolean;
  hasCheckedUpdates?: boolean;
  queueIds: string[];
  installJob: InstallJobState;
  history: DownloadHistoryEntry[];
  onRunScan: () => void;
  onOpenTool: (toolId: string) => void;
  onNativeInstallTools: (toolIds: string[]) => void;
  onRequestUninstallTool?: (toolId: string) => void;
  onRequestManualDownload: (tool: ITTool, os: PlatformOS) => void;
  onCancelInstall: () => void;
  onCancelTool?: (toolId: string) => void;
  onRemoveFromQueue: (toolId: string) => void;
  onClearQueue: () => void;
  onOpenScriptBuilder: () => void;
  onRemoveHistoryEntry: (entryId: string) => void;
  onClearHistory: () => void;
  onSwitchToHostOS: () => void;
  onBrowseCatalog: () => void;
}

type HistoryFilter = 'all' | 'completed' | 'failed';

export function DownloadsView({
  tools,
  selectedOS,
  hostOS,
  canNativeInstall,
  isAutoScanning,
  installedIds,
  installedVersions,
  availableUpdates = {},
  isCheckingUpdates = false,
  hasCheckedUpdates = false,
  queueIds,
  installJob,
  history,
  onRunScan,
  onOpenTool,
  onNativeInstallTools,
  onRequestUninstallTool,
  onRequestManualDownload,
  onCancelInstall,
  onCancelTool,
  onRemoveFromQueue,
  onClearQueue,
  onOpenScriptBuilder,
  onRemoveHistoryEntry,
  onClearHistory,
  onSwitchToHostOS,
  onBrowseCatalog,
}: DownloadsViewProps) {
  const [historyFilter, setHistoryFilter] = useState<HistoryFilter>('all');
  const [openMenuKey, setOpenMenuKey] = useState<string | null>(null);
  const [expandedLogKeys, setExpandedLogKeys] = useState<Record<string, boolean>>({});
  const [isInstalledExpanded, setIsInstalledExpanded] = useState(true);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  useEffect(() => {
    const closeMenu = () => setOpenMenuKey(null);
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setOpenMenuKey(null);
    };
    window.addEventListener('click', closeMenu);
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('click', closeMenu);
      window.removeEventListener('keydown', onKeyDown);
    };
  }, []);

  const toolMap = useMemo(() => {
    const map = new Map<string, ITTool>();
    for (const tool of tools) {
      map.set(tool.id, tool);
    }
    return map;
  }, [tools]);

  const activeTargetIds =
    installJob.targetToolIds.length > 0 && (installJob.isRunning || installJob.finished)
      ? installJob.targetToolIds
      : [];

  const inFlightIdSet = useMemo(() => {
    const set = new Set<string>();
    if (installJob.isRunning) {
      for (const id of installJob.targetToolIds) {
        if (isToolActiveOrQueuedInJob(installJob, id)) set.add(id);
      }
    }
    return set;
  }, [installJob]);
  const waitingCount = getWaitingQueueCount(installJob);
  const installedSet = useMemo(() => new Set(installedIds), [installedIds]);

  const pendingQueueTools = useMemo(
    () =>
      queueIds
        .filter((id) => !inFlightIdSet.has(id))
        .map((id) => toolMap.get(id))
        .filter((tool): tool is ITTool => Boolean(tool)),
    [queueIds, inFlightIdSet, toolMap]
  );

  const autoInstallableQueueTools = useMemo(
    () => pendingQueueTools.filter((tool) => canAutoInstallToolOnOS(tool, selectedOS)),
    [pendingQueueTools, selectedOS]
  );

  const actionableQueueTools = useMemo(
    () =>
      autoInstallableQueueTools.filter(
        (tool) => !installedSet.has(tool.id) || Boolean(availableUpdates[tool.id])
      ),
    [autoInstallableQueueTools, installedSet, availableUpdates]
  );

  const installedAutoQueueCount = useMemo(
    () => actionableQueueTools.filter((tool) => installedSet.has(tool.id)).length,
    [actionableQueueTools, installedSet]
  );

  const filteredHistory = useMemo(() => {
    if (historyFilter === 'completed') {
      return history.filter((item) => item.status === 'completed' || item.status === 'opened');
    }
    if (historyFilter === 'failed') {
      return history.filter((item) => item.status === 'failed' || item.status === 'cancelled');
    }
    return history;
  }, [history, historyFilter]);

  const installedTools = useMemo(() => {
    const list = installedIds
      .map((id) => toolMap.get(id))
      .filter((tool): tool is ITTool => Boolean(tool));

    // Keep tools that have available updates at the top (preserving relative order)
    return list.sort((a, b) => {
      const aHasUpdate = Boolean(availableUpdates[a.id]);
      const bHasUpdate = Boolean(availableUpdates[b.id]);
      if (aHasUpdate === bHasUpdate) return 0;
      return aHasUpdate ? -1 : 1;
    });
  }, [installedIds, toolMap, availableUpdates]);

  const updatableInstalledTools = useMemo(
    () =>
      installedTools.filter(
        (tool) => canAutoInstallToolOnOS(tool, selectedOS) && Boolean(availableUpdates[tool.id])
      ),
    [installedTools, selectedOS, availableUpdates]
  );

  const updatableInstalledIdSet = useMemo(
    () => new Set(updatableInstalledTools.map((tool) => tool.id)),
    [updatableInstalledTools]
  );

  const remainingInstalledTools = useMemo(
    () => installedTools.filter((tool) => !updatableInstalledIdSet.has(tool.id)),
    [installedTools, updatableInstalledIdSet]
  );

  const enqueueableUpdatableTools = useMemo(
    () => updatableInstalledTools.filter((tool) => !inFlightIdSet.has(tool.id)),
    [updatableInstalledTools, inFlightIdSet]
  );

  const osMismatch = isOSMismatched(selectedOS, hostOS);
  const hostLabel = getOSDisplayName(hostOS);
  const selectedLabel = getOSDisplayName(selectedOS);
  const canSwitchHost = hostOS === 'windows' || hostOS === 'macos';

  const overallHasFailures = installJob.failed.length > 0 || installJob.cancelled;

  const toggleMenu = (key: string, event: React.MouseEvent) => {
    event.stopPropagation();
    setOpenMenuKey((prev) => (prev === key ? null : key));
  };

  const toggleLog = (key: string) => {
    setExpandedLogKeys((prev) => ({ ...prev, [key]: !prev[key] }));
    setOpenMenuKey(null);
  };

  const copyCli = async (tool: ITTool) => {
    const cmd = tool.downloads[selectedOS].cliCommand;
    try {
      await navigator.clipboard.writeText(cmd);
      setCopiedId(tool.id);
      window.setTimeout(() => setCopiedId((prev) => (prev === tool.id ? null : prev)), 1800);
    } catch {
      // ignore clipboard errors
    }
    setOpenMenuKey(null);
  };

  const getFallbackItem = (toolId: string): ToolInstallProgress => ({
    toolId,
    status: installJob.completedIds.includes(toolId)
      ? 'success'
      : installJob.failed.some((f) => f.toolId === toolId)
        ? 'error'
        : installJob.cancelled
          ? 'cancelled'
          : installJob.currentToolId === toolId
            ? 'running'
            : 'queued',
    phase: installJob.completedIds.includes(toolId)
      ? 'completed'
      : installJob.failed.some((f) => f.toolId === toolId)
        ? 'failed'
        : installJob.cancelled
          ? 'cancelled'
          : installJob.currentToolId === toolId
            ? 'preparing'
            : 'queued',
    progress: installJob.completedIds.includes(toolId) ? 100 : 0,
    logs: [],
  });

  return (
    <div
      data-testid="downloads-view"
      className="max-w-6xl mx-auto px-5 sm:px-8 py-7 space-y-8"
    >
      {/* Microsoft Store–Style Page Header */}
      <div className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div className="space-y-1">
            <h1 className="text-2xl sm:text-[28px] font-bold tracking-tight text-slate-900 dark:text-white">
              การดาวน์โหลดและการติดตั้ง
            </h1>
            <p className="text-sm text-slate-600 dark:text-slate-400">
              {installJob.isRunning
                ? waitingCount > 0
                  ? `กำลังดำเนินการ 1 รายการ · รอคิวทำต่อ ${waitingCount} รายการ (${installJob.overallProgress}%)`
                  : `กำลังดำเนินการ 1 รายการ (${installJob.overallProgress}%)`
                : 'ไม่มีรายการกำลังดาวน์โหลด'}
              <span className="mx-1.5" aria-hidden="true">·</span>
              รอคิว <span className="font-mono tabular-nums">{pendingQueueTools.length}</span> รายการ
              <span className="mx-1.5" aria-hidden="true">·</span>
              ติดตั้งแล้ว <span className="font-mono tabular-nums">{installedIds.length}/{tools.length}</span> โปรแกรม
              {isCheckingUpdates ? (
                <>
                  <span className="mx-1.5" aria-hidden="true">·</span>
                  <span className="text-blue-600 dark:text-blue-400 font-medium">
                    กำลังตรวจสอบอัปเดต...
                  </span>
                </>
              ) : updatableInstalledTools.length > 0 ? (
                <>
                  <span className="mx-1.5" aria-hidden="true">·</span>
                  <span className="text-blue-600 dark:text-blue-400 font-semibold">
                    มีอัปเดต <span className="font-mono tabular-nums">{updatableInstalledTools.length}</span> โปรแกรม
                  </span>
                </>
              ) : hasCheckedUpdates && installedIds.length > 0 ? (
                <>
                  <span className="mx-1.5" aria-hidden="true">·</span>
                  <span className="text-emerald-700 dark:text-emerald-400 font-medium">
                    ทุกโปรแกรมเป็นเวอร์ชันล่าสุดแล้ว
                  </span>
                </>
              ) : null}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2 shrink-0">
            <button
              type="button"
              data-testid="downloads-scan-btn"
              onClick={onRunScan}
              disabled={isAutoScanning || isCheckingUpdates}
              className="inline-flex items-center justify-center gap-2 px-4 py-2 text-xs sm:text-sm font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-60 transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
            >
              <RefreshCw
                className={`w-4 h-4 shrink-0 ${isAutoScanning || isCheckingUpdates ? 'animate-spin' : ''}`}
              />
              <span>
                {isAutoScanning || isCheckingUpdates
                  ? 'กำลังตรวจสอบ...'
                  : 'ตรวจสอบโปรแกรมในเครื่อง'}
              </span>
            </button>
          </div>
        </div>

        {/* Inline OS Mismatch Alert Bar */}
        {osMismatch && (
          <div
            data-testid="downloads-os-mismatch-banner"
            className="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
          >
            <div className="flex items-start sm:items-center gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200">
              <AlertTriangle className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
              <span>
                โหมดที่เลือกอยู่คือ <strong>{selectedLabel}</strong> ซึ่งไม่ตรงกับระบบของเครื่องนี้ (
                <strong>{hostLabel}</strong>)
              </span>
            </div>
            {canSwitchHost && (
              <button
                type="button"
                onClick={onSwitchToHostOS}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-white dark:bg-slate-900 border border-amber-300 dark:border-amber-800 text-amber-900 dark:text-amber-200 hover:bg-amber-100/70 dark:hover:bg-amber-900/40 whitespace-nowrap shrink-0 cursor-pointer"
              >
                <PlatformIcon os={hostOS} className="w-3.5 h-3.5" />
                <span>สลับเป็นโหมด {hostLabel}</span>
              </button>
            )}
          </div>
        )}
      </div>

      {/* Section 1: Active Job & Per-Tool Live Progress */}
      {activeTargetIds.length > 0 && (
        <section aria-labelledby="active-downloads-heading" className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5">
              <h2
                id="active-downloads-heading"
                className="text-base font-semibold text-slate-900 dark:text-white"
              >
                กำลังดำเนินการ
              </h2>
              {installJob.isRunning && waitingCount > 0 && (
                <span className="text-xs text-slate-500 dark:text-slate-400">
                  ทำทีละโปรแกรมตามลำดับคิวเพื่อป้องกันไฟล์ขัดกัน
                </span>
              )}
            </div>
            {installJob.isRunning && (
              <button
                type="button"
                onClick={onCancelInstall}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg border border-rose-200 dark:border-rose-900/80 text-rose-700 dark:text-rose-300 bg-rose-50/70 dark:bg-rose-950/35 hover:bg-rose-100 dark:hover:bg-rose-900/50 transition-colors cursor-pointer whitespace-nowrap"
              >
                <Square className="w-3 h-3" />
                <span>ยกเลิกทั้งหมด</span>
              </button>
            )}
          </div>

          {/* Overall Progress Summary Card */}
          <div className="p-4 sm:p-5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2.5 min-w-0 text-sm">
                {installJob.isRunning ? (
                  <RefreshCw className="w-4 h-4 text-blue-600 dark:text-blue-400 animate-spin shrink-0" />
                ) : overallHasFailures ? (
                  <AlertTriangle className="w-4 h-4 text-amber-600 dark:text-amber-400 shrink-0" />
                ) : (
                  <CheckCircle2 className="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" />
                )}
                <span className="font-medium text-slate-900 dark:text-white truncate">
                  {installJob.statusMessage ||
                    (installJob.isRunning ? 'กำลังติดตั้งโปรแกรม...' : 'ดำเนินการเสร็จสิ้น')}
                </span>
              </div>

              <div className="flex items-center gap-3 shrink-0">
                <span className="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums">
                  {installJob.completedIds.length}/{activeTargetIds.length} สำเร็จ
                </span>
                <span
                  data-testid="downloads-overall-percent"
                  className="text-base font-bold font-mono tabular-nums text-slate-900 dark:text-white"
                >
                  {installJob.overallProgress}%
                </span>
              </div>
            </div>

            <div className="w-full h-2.5 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
              <div
                className={`h-full rounded-full transition-all duration-300 ease-out ${
                  !installJob.isRunning && !overallHasFailures
                    ? 'bg-emerald-600 dark:bg-emerald-500'
                    : !installJob.isRunning && overallHasFailures
                      ? 'bg-amber-500'
                      : 'bg-blue-600 dark:bg-blue-500'
                }`}
                style={{ width: `${Math.max(0, Math.min(100, installJob.overallProgress))}%` }}
              />
            </div>
          </div>

          {/* Per-Tool Microsoft Store–Style Rows */}
          <div className="space-y-2.5">
            {activeTargetIds.map((toolId) => {
              const tool = toolMap.get(toolId);
              if (!tool) return null;
              const item = installJob.itemsByToolId[toolId] ?? getFallbackItem(toolId);
              const isRowRunning =
                installJob.isRunning &&
                (item.status === 'starting' || item.status === 'running');
              const isRowQueued = installJob.isRunning && item.status === 'queued';
              const queuePos = isRowQueued ? getWaitingQueuePosition(installJob, toolId) : null;
              const isDone = item.status === 'success' || item.phase === 'completed';
              const isFailed = item.status === 'error' || item.phase === 'failed';
              const isCancelled = item.status === 'cancelled' || item.phase === 'cancelled';
              const menuKey = `active-${toolId}`;
              const logKey = `active-${toolId}`;
              const hasLogs = item.logs.length > 0;

              return (
                <div
                  key={toolId}
                  data-testid={`download-active-row-${toolId}`}
                  className="rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 overflow-visible"
                >
                  <div className="px-4 sm:px-5 py-3.5 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                    {/* Col 1: Icon + Name + Developer */}
                    <div className="flex items-center gap-3.5 min-w-0">
                      <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
                      <div className="min-w-0">
                        <button
                          type="button"
                          onClick={() => onOpenTool(tool.id)}
                          className="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                        >
                          {tool.name}
                        </button>
                        <p className="text-xs text-slate-500 dark:text-slate-400 truncate">
                          {tool.developer}
                        </p>
                      </div>
                    </div>

                    {/* Col 2: Phase Status Pill */}
                    <div>
                      <span
                        className={`inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11px] font-semibold whitespace-nowrap ${
                          isDone
                            ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950/50 dark:text-emerald-300'
                            : isFailed
                              ? 'bg-rose-50 text-rose-700 dark:bg-rose-950/50 dark:text-rose-300'
                              : isCancelled
                                ? 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300'
                                : isRowRunning
                                  ? 'bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300'
                                  : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-400'
                        }`}
                      >
                        {isDone ? (
                          <CheckCircle2 className="w-3 h-3 shrink-0" />
                        ) : isFailed ? (
                          <XCircle className="w-3 h-3 shrink-0" />
                        ) : isRowRunning ? (
                          <RefreshCw className="w-3 h-3 shrink-0 animate-spin" />
                        ) : (
                          <Clock className="w-3 h-3 shrink-0" />
                        )}
                        <span>
                          {getInstallPhaseLabel(item.phase, item.action)}
                          {queuePos ? ` (#${queuePos})` : ''}
                        </span>
                      </span>
                    </div>

                    {/* Col 3: Progress Bar + % + Size / Message */}
                    <div className="space-y-1.5 min-w-0">
                      <div className="flex items-center gap-2.5">
                        <div className="flex-1 h-2 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
                          <div
                            className={`h-full rounded-full transition-all duration-300 ease-out ${
                              isDone
                                ? 'bg-emerald-600 dark:bg-emerald-500'
                                : isFailed
                                  ? 'bg-rose-500'
                                  : isCancelled
                                    ? 'bg-slate-400'
                                    : 'bg-blue-600 dark:bg-blue-500'
                            }`}
                            style={{ width: `${Math.max(0, Math.min(100, item.progress))}%` }}
                          />
                        </div>
                        <span className="text-xs font-bold font-mono tabular-nums text-slate-900 dark:text-white w-10 text-right shrink-0">
                          {item.progress}%
                        </span>
                      </div>
                      <p className="text-[11px] text-slate-500 dark:text-slate-400 truncate">
                        {item.transferredText
                          ? item.transferredText
                          : item.error
                            ? item.error
                            : item.message || getInstallPhaseLabel(item.phase, item.action)}
                      </p>
                    </div>

                    {/* Col 4: Action Button + Overflow Menu */}
                    <div className="flex items-center justify-end gap-1.5 relative">
                      {isRowRunning ? (
                        <button
                          type="button"
                          onClick={() =>
                            onCancelTool ? onCancelTool(tool.id) : onCancelInstall()
                          }
                          className="min-w-[84px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          ยกเลิก
                        </button>
                      ) : isRowQueued ? (
                        <button
                          type="button"
                          data-testid={`download-remove-queued-${toolId}`}
                          onClick={() =>
                            onCancelTool ? onCancelTool(tool.id) : onCancelInstall()
                          }
                          className="min-w-[96px] px-3 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-rose-50 hover:text-rose-700 hover:border-rose-200 dark:hover:bg-rose-950/40 dark:hover:text-rose-300 dark:hover:border-rose-900/70 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          นำออกจากคิว
                        </button>
                      ) : isFailed || isCancelled ? (
                        <button
                          type="button"
                          onClick={() =>
                            canNativeInstall
                              ? onNativeInstallTools([tool.id])
                              : onRequestManualDownload(tool, selectedOS)
                          }
                          className="min-w-[84px] inline-flex items-center justify-center gap-1 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          <RotateCcw className="w-3 h-3" />
                          <span>{installJob.isRunning ? 'ต่อคิวใหม่' : 'ลองใหม่'}</span>
                        </button>
                      ) : (
                        <button
                          type="button"
                          onClick={() => onOpenTool(tool.id)}
                          className="min-w-[84px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          เปิดดูคู่มือ
                        </button>
                      )}

                      <button
                        type="button"
                        onClick={(e) => toggleMenu(menuKey, e)}
                        aria-label={`ตัวเลือกเพิ่มเติมสำหรับ ${tool.name}`}
                        className="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                      >
                        <MoreHorizontal className="w-4 h-4" />
                      </button>

                      {openMenuKey === menuKey && (
                        <div
                          onClick={(e) => e.stopPropagation()}
                          className="absolute right-0 top-full mt-1.5 z-30 w-48 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                        >
                          <button
                            type="button"
                            onClick={() => toggleLog(logKey)}
                            disabled={!hasLogs}
                            className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                          >
                            <Terminal className="w-3.5 h-3.5" />
                            <span>{expandedLogKeys[logKey] ? 'ซ่อนบันทึก Log' : 'ดูบันทึก Log'}</span>
                          </button>
                          <button
                            type="button"
                            onClick={() => void copyCli(tool)}
                            className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                          >
                            <Copy className="w-3.5 h-3.5" />
                            <span>{copiedId === tool.id ? 'คัดลอกแล้ว' : 'คัดลอกคำสั่ง CLI'}</span>
                          </button>
                          <button
                            type="button"
                            onClick={() => {
                              setOpenMenuKey(null);
                              onOpenTool(tool.id);
                            }}
                            className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                          >
                            <ExternalLink className="w-3.5 h-3.5" />
                            <span>เปิดหน้ารายละเอียด</span>
                          </button>
                          {canNativeInstall && onRequestUninstallTool && installedSet.has(tool.id) && (() => {
                            const policy = getToolUninstallPolicy(tool, selectedOS);
                            return (
                              <>
                                <div className="my-1 border-t border-slate-100 dark:border-slate-800" />
                                {policy.canAutoUninstall ? (
                                  <button
                                    type="button"
                                    disabled={inFlightIdSet.has(tool.id)}
                                    onClick={() => {
                                      setOpenMenuKey(null);
                                      onRequestUninstallTool(tool.id);
                                    }}
                                    className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                                  >
                                    <Trash2 className="w-3.5 h-3.5 shrink-0" />
                                    <span>ถอนการติดตั้ง</span>
                                  </button>
                                ) : (
                                  <div
                                    title={policy.protectedReason}
                                    className="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                                  >
                                    <Lock className="w-3.5 h-3.5 shrink-0" />
                                    <span>ปกป้องไว้ (ยกเว้นการลบ)</span>
                                  </div>
                                )}
                              </>
                            );
                          })()}
                        </div>
                      )}
                    </div>
                  </div>

                  {expandedLogKeys[logKey] && hasLogs && (
                    <div className="px-4 sm:px-5 pb-4">
                      <pre className="p-3.5 rounded-xl bg-slate-950 text-slate-200 border border-slate-800 font-mono text-[11px] leading-relaxed max-h-44 overflow-auto whitespace-pre-wrap">
                        {item.logs.join('\n')}
                      </pre>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        </section>
      )}

      {/* Section 2: Pending Queue */}
      {pendingQueueTools.length > 0 && (
        <section aria-labelledby="pending-queue-heading" className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <h2
              id="pending-queue-heading"
              className="text-base font-semibold text-slate-900 dark:text-white"
            >
              คิวรอติดตั้ง ({pendingQueueTools.length})
            </h2>
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={onOpenScriptBuilder}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
              >
                <TerminalSquare className="w-3.5 h-3.5" />
                <span>สร้างสคริปต์ติดตั้ง</span>
              </button>
              {canNativeInstall && actionableQueueTools.length > 0 && (
                <button
                  type="button"
                  onClick={() => onNativeInstallTools(actionableQueueTools.map((t) => t.id))}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer whitespace-nowrap"
                >
                  {installedAutoQueueCount === actionableQueueTools.length ? (
                    <RefreshCw className="w-3.5 h-3.5" />
                  ) : (
                    <Zap className="w-3.5 h-3.5" />
                  )}
                  <span>
                    {installJob.isRunning
                      ? installedAutoQueueCount === actionableQueueTools.length
                        ? `เพิ่มเข้าคิวอัปเดต (${actionableQueueTools.length})`
                        : installedAutoQueueCount > 0
                          ? `เพิ่มเข้าคิวทั้งหมด (${actionableQueueTools.length})`
                          : `เพิ่มเข้าคิวติดตั้ง (${actionableQueueTools.length})`
                      : installedAutoQueueCount === actionableQueueTools.length
                        ? `อัปเดตทั้งหมด (${actionableQueueTools.length})`
                        : installedAutoQueueCount > 0
                          ? `ติดตั้ง / อัปเดตทั้งหมด (${actionableQueueTools.length})`
                          : `ติดตั้งทั้งหมด (${actionableQueueTools.length})`}
                  </span>
                </button>
              )}
              <button
                type="button"
                onClick={onClearQueue}
                className="px-2.5 py-1.5 text-xs font-medium text-rose-600 dark:text-rose-400 hover:underline cursor-pointer whitespace-nowrap"
              >
                ล้างคิว
              </button>
            </div>
          </div>

          <div className="space-y-2.5">
            {pendingQueueTools.map((tool) => {
              const dl = tool.downloads[selectedOS];
              const isInstalled = installedSet.has(tool.id);
              const updateInfo = isInstalled ? availableUpdates[tool.id] : undefined;
              const hasUpdate = Boolean(updateInfo);
              const canAuto = canNativeInstall && canAutoInstallToolOnOS(tool, selectedOS);
              const menuKey = `queue-${tool.id}`;

              return (
                <div
                  key={tool.id}
                  data-testid={`download-queue-row-${tool.id}`}
                  className="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4"
                >
                  <div className="flex items-center gap-3.5 min-w-0">
                    <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
                    <div className="min-w-0">
                      <button
                        type="button"
                        onClick={() => onOpenTool(tool.id)}
                        className="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                      >
                        {tool.name}
                      </button>
                      <p className="text-xs text-slate-500 dark:text-slate-400 truncate">
                        {tool.developer}
                      </p>
                    </div>
                  </div>

                  <p className="text-xs text-slate-600 dark:text-slate-400 truncate">
                    {tool.categoryLabel}
                  </p>

                  <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 min-w-0">
                    {isInstalled && hasUpdate && updateInfo ? (
                      <span className="inline-flex items-center gap-1 text-blue-700 dark:text-blue-400 font-medium truncate">
                        <RefreshCw className="w-3.5 h-3.5 shrink-0" />
                        <span className="truncate">
                          {installedVersions[tool.id] || updateInfo.currentVersion
                            ? `${installedVersions[tool.id] || updateInfo.currentVersion} → ${updateInfo.availableVersion}`
                            : `มีอัปเดต ${updateInfo.availableVersion}`}
                        </span>
                      </span>
                    ) : isInstalled ? (
                      <span className="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium truncate">
                        <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                        <span className="truncate">
                          ติดตั้งแล้ว
                          {installedVersions[tool.id] ? ` (${installedVersions[tool.id]})` : ''}
                        </span>
                      </span>
                    ) : (
                      <span className="font-mono tabular-nums truncate">
                        {dl.packageManager} · {dl.fileSize}
                      </span>
                    )}
                  </div>

                  <div className="flex items-center justify-end gap-1.5 relative">
                    {isInstalled && !hasUpdate ? (
                      <span className="min-w-[88px] inline-flex items-center justify-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg bg-emerald-50/70 text-emerald-700 border border-emerald-200/80 dark:bg-emerald-950/35 dark:text-emerald-300 dark:border-emerald-900/60 whitespace-nowrap">
                        {isCheckingUpdates ? (
                          <>
                            <RefreshCw className="w-3 h-3 animate-spin shrink-0" />
                            <span>กำลังเช็ก...</span>
                          </>
                        ) : (
                          <>
                            <CheckCircle2 className="w-3 h-3 shrink-0" />
                            <span>เวอร์ชันล่าสุด</span>
                          </>
                        )}
                      </span>
                    ) : (
                      <button
                        type="button"
                        onClick={() =>
                          canAuto
                            ? onNativeInstallTools([tool.id])
                            : onRequestManualDownload(tool, selectedOS)
                        }
                        className={`min-w-[88px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border transition-colors cursor-pointer whitespace-nowrap ${
                          canAuto && isInstalled && hasUpdate
                            ? 'border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/70 dark:bg-blue-950/40 hover:bg-blue-100/70 dark:hover:bg-blue-900/50'
                            : 'border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800'
                        }`}
                      >
                        {canAuto ? (
                          isInstalled && hasUpdate ? (
                            <RefreshCw className="w-3 h-3" />
                          ) : (
                            <Play className="w-3 h-3" />
                          )
                        ) : (
                          <Download className="w-3 h-3" />
                        )}
                        <span>
                          {canAuto
                            ? installJob.isRunning
                              ? isInstalled && hasUpdate
                                ? 'ต่อคิวอัปเดต'
                                : 'ต่อคิวติดตั้ง'
                              : isInstalled && hasUpdate
                                ? 'อัปเดต'
                                : 'ติดตั้ง'
                            : 'ดาวน์โหลด'}
                        </span>
                      </button>
                    )}

                    <button
                      type="button"
                      onClick={(e) => toggleMenu(menuKey, e)}
                      aria-label={`ตัวเลือกเพิ่มเติมสำหรับ ${tool.name}`}
                      className="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                    >
                      <MoreHorizontal className="w-4 h-4" />
                    </button>

                    {openMenuKey === menuKey && (
                      <div
                        onClick={(e) => e.stopPropagation()}
                        className="absolute right-0 top-full mt-1.5 z-30 w-44 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                      >
                        <button
                          type="button"
                          onClick={() => {
                            setOpenMenuKey(null);
                            onOpenTool(tool.id);
                          }}
                          className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                        >
                          <ExternalLink className="w-3.5 h-3.5" />
                          <span>ดูรายละเอียด</span>
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            setOpenMenuKey(null);
                            onRemoveFromQueue(tool.id);
                          }}
                          className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                          <span>นำออกจากคิว</span>
                        </button>
                        {canNativeInstall && onRequestUninstallTool && isInstalled && (() => {
                          const policy = getToolUninstallPolicy(tool, selectedOS);
                          return (
                            <>
                              <div className="my-1 border-t border-slate-100 dark:border-slate-800" />
                              {policy.canAutoUninstall ? (
                                <button
                                  type="button"
                                  disabled={inFlightIdSet.has(tool.id)}
                                  onClick={() => {
                                    setOpenMenuKey(null);
                                    onRequestUninstallTool(tool.id);
                                  }}
                                  className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                                >
                                  <Trash2 className="w-3.5 h-3.5 shrink-0" />
                                  <span>ถอนการติดตั้ง</span>
                                </button>
                              ) : (
                                <div
                                  title={policy.protectedReason}
                                  className="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                                >
                                  <Lock className="w-3.5 h-3.5 shrink-0" />
                                  <span>ปกป้องไว้ (ยกเว้นการลบ)</span>
                                </div>
                              )}
                            </>
                          );
                        })()}
                      </div>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </section>
      )}

      {/* Section 2.5: Pending Updates (promoted above Recent History) */}
      {canNativeInstall && updatableInstalledTools.length > 0 && (
        <section
          aria-labelledby="pending-updates-heading"
          data-testid="pending-updates-section"
          className="space-y-3"
        >
          <div className="flex flex-wrap items-center justify-between gap-3">
            <h2
              id="pending-updates-heading"
              className="text-base font-semibold text-slate-900 dark:text-white"
            >
              รอการอัปเดต ({updatableInstalledTools.length})
            </h2>
            <button
              type="button"
              disabled={enqueueableUpdatableTools.length === 0}
              onClick={() =>
                onNativeInstallTools(enqueueableUpdatableTools.map((tool) => tool.id))
              }
              className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-50 transition-colors cursor-pointer whitespace-nowrap"
            >
              <RefreshCw className="w-3.5 h-3.5" />
              <span>
                {enqueueableUpdatableTools.length === 0
                  ? 'อยู่ในคิวทั้งหมดแล้ว'
                  : installJob.isRunning
                    ? `เพิ่มเข้าคิวอัปเดต (${enqueueableUpdatableTools.length})`
                    : `อัปเดตทั้งหมด (${enqueueableUpdatableTools.length})`}
              </span>
            </button>
          </div>

          <div className="space-y-2.5">
            {updatableInstalledTools.map((tool) => {
              const updateInfo = availableUpdates[tool.id];
              const isToolInFlight = inFlightIdSet.has(tool.id);
              const toolJobStatus = installJob.itemsByToolId[tool.id]?.status;
              const toolQueuePos = getWaitingQueuePosition(installJob, tool.id);
              const menuKey = `update-${tool.id}`;
              const policy = getToolUninstallPolicy(tool, selectedOS);

              return (
                <div
                  key={tool.id}
                  data-testid={`pending-update-row-${tool.id}`}
                  className="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-blue-200/80 dark:border-blue-900/70 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4"
                >
                  <div className="flex items-center gap-3.5 min-w-0">
                    <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
                    <div className="min-w-0">
                      <button
                        type="button"
                        onClick={() => onOpenTool(tool.id)}
                        className="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                      >
                        {tool.name}
                      </button>
                      <p className="text-xs text-slate-500 dark:text-slate-400 truncate">
                        {tool.developer}
                      </p>
                    </div>
                  </div>

                  <p className="text-xs text-slate-600 dark:text-slate-400 truncate">
                    {tool.categoryLabel}
                  </p>

                  <div className="flex items-center gap-1.5 text-xs font-medium min-w-0">
                    {updateInfo && (
                      <span className="inline-flex items-center gap-1.5 text-blue-700 dark:text-blue-400 truncate">
                        <RefreshCw className="w-3.5 h-3.5 shrink-0" />
                        <span className="truncate">
                          {installedVersions[tool.id] || updateInfo.currentVersion
                            ? `เวอร์ชัน ${installedVersions[tool.id] || updateInfo.currentVersion} → มีอัปเดต ${updateInfo.availableVersion}`
                            : `มีอัปเดต ${updateInfo.availableVersion}`}
                        </span>
                      </span>
                    )}
                  </div>

                  <div className="flex items-center justify-end gap-1.5 relative">
                    <button
                      type="button"
                      disabled={isToolInFlight}
                      onClick={() => onNativeInstallTools([tool.id])}
                      className="min-w-[84px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/60 dark:bg-blue-950/35 hover:bg-blue-100/70 dark:hover:bg-blue-900/50 disabled:opacity-60 disabled:cursor-not-allowed transition-colors cursor-pointer whitespace-nowrap"
                    >
                      {isToolInFlight && toolJobStatus !== 'queued' ? (
                        <RefreshCw className="w-3 h-3 animate-spin" />
                      ) : isToolInFlight ? (
                        <Clock className="w-3 h-3" />
                      ) : (
                        <RefreshCw className="w-3 h-3" />
                      )}
                      <span>
                        {isToolInFlight
                          ? toolJobStatus === 'queued'
                            ? `รอคิว${toolQueuePos ? ` (#${toolQueuePos})` : ''}`
                            : 'กำลังอัปเดต...'
                          : installJob.isRunning
                            ? 'ต่อคิวอัปเดต'
                            : 'อัปเดต'}
                      </span>
                    </button>
                    <button
                      type="button"
                      onClick={() => onOpenTool(tool.id)}
                      className="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                    >
                      เปิดดูคู่มือ
                    </button>
                    <button
                      type="button"
                      data-testid={`installed-more-btn-${tool.id}`}
                      onClick={(e) => toggleMenu(menuKey, e)}
                      aria-label={`ตัวเลือกเพิ่มเติมสำหรับ ${tool.name}`}
                      className="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                    >
                      <MoreHorizontal className="w-4 h-4" />
                    </button>
                    {openMenuKey === menuKey && (
                      <div
                        onClick={(e) => e.stopPropagation()}
                        className="absolute right-0 top-full mt-1.5 z-30 w-52 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                      >
                        <button
                          type="button"
                          onClick={() => {
                            setOpenMenuKey(null);
                            onOpenTool(tool.id);
                          }}
                          className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                        >
                          <ExternalLink className="w-3.5 h-3.5" />
                          <span>ดูรายละเอียด</span>
                        </button>
                        <button
                          type="button"
                          onClick={() => void copyCli(tool)}
                          className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                        >
                          <Copy className="w-3.5 h-3.5" />
                          <span>{copiedId === tool.id ? 'คัดลอกแล้ว' : 'คัดลอกคำสั่ง CLI'}</span>
                        </button>
                        {onRequestUninstallTool && (
                          <>
                            <div className="my-1 border-t border-slate-100 dark:border-slate-800" />
                            {policy.canAutoUninstall ? (
                              <button
                                type="button"
                                data-testid={`installed-uninstall-action-${tool.id}`}
                                disabled={isToolInFlight}
                                onClick={() => {
                                  setOpenMenuKey(null);
                                  onRequestUninstallTool(tool.id);
                                }}
                                className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                              >
                                <Trash2 className="w-3.5 h-3.5 shrink-0" />
                                <span>ถอนการติดตั้ง</span>
                              </button>
                            ) : (
                              <div
                                title={policy.protectedReason}
                                className="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                              >
                                <Lock className="w-3.5 h-3.5 shrink-0" />
                                <span>ปกป้องไว้ (ยกเว้นการลบ)</span>
                              </div>
                            )}
                          </>
                        )}
                      </div>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </section>
      )}

      {/* Section 3: Recent Updates / Downloads History (Microsoft Store–style) */}
      <section aria-labelledby="recent-downloads-heading" className="space-y-3">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <h2
            id="recent-downloads-heading"
            className="text-base font-semibold text-slate-900 dark:text-white"
          >
            รายการล่าสุด
          </h2>

          <div className="flex flex-wrap items-center gap-2.5">
            {history.length > 0 && (
              <>
                <div
                  role="group"
                  aria-label="กรองประวัติการดาวน์โหลด"
                  className="inline-flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg"
                >
                  {(
                    [
                      { id: 'all', label: 'ทั้งหมด' },
                      { id: 'completed', label: 'สำเร็จ' },
                      { id: 'failed', label: 'ไม่สำเร็จ' },
                    ] as const
                  ).map((pill) => (
                    <button
                      key={pill.id}
                      type="button"
                      onClick={() => setHistoryFilter(pill.id)}
                      aria-pressed={historyFilter === pill.id}
                      className={`px-2.5 py-1 text-xs font-medium rounded-md transition-colors cursor-pointer whitespace-nowrap ${
                        historyFilter === pill.id
                          ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                          : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                      }`}
                    >
                      {pill.label}
                    </button>
                  ))}
                </div>
                <button
                  type="button"
                  onClick={onClearHistory}
                  className="text-xs font-medium text-slate-500 hover:text-rose-600 dark:text-slate-400 dark:hover:text-rose-400 cursor-pointer whitespace-nowrap"
                >
                  ล้างประวัติ
                </button>
              </>
            )}
          </div>
        </div>

        {filteredHistory.length === 0 ? (
          <div className="p-8 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 text-center space-y-3">
            <div className="w-11 h-11 mx-auto rounded-xl bg-slate-100 dark:bg-slate-800 text-slate-500 dark:text-slate-400 flex items-center justify-center">
              <CloudDownload className="w-5 h-5" />
            </div>
            <div className="space-y-1 max-w-md mx-auto">
              <p className="text-sm font-semibold text-slate-900 dark:text-white">
                {history.length === 0
                  ? 'ยังไม่มีประวัติการดาวน์โหลดหรือการติดตั้ง'
                  : 'ไม่พบรายการที่ตรงกับตัวกรอง'}
              </p>
              <p className="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                {history.length === 0
                  ? 'เมื่อเริ่มติดตั้งหรือดาวน์โหลดโปรแกรมผ่าน MIT รายการจะแสดงความคืบหน้าและสถานะล่าสุดที่นี่'
                  : 'ลองเปลี่ยนตัวกรองเป็น "ทั้งหมด" เพื่อดูรายการทั้งหมด'}
              </p>
            </div>
            {history.length === 0 && (
              <button
                type="button"
                onClick={onBrowseCatalog}
                className="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer"
              >
                <span>ไปเลือกโปรแกรม</span>
                <ArrowRight className="w-3.5 h-3.5" />
              </button>
            )}
          </div>
        ) : (
          <div className="space-y-2.5">
            {filteredHistory.map((entry) => {
              const tool = toolMap.get(entry.toolId);
              const menuKey = `hist-${entry.id}`;
              const logKey = `hist-${entry.id}`;
              const hasLogs = Boolean(entry.logs && entry.logs.length > 0);
              const isSuccess = entry.status === 'completed';
              const isOpened = entry.status === 'opened';
              const isFailed = entry.status === 'failed';
              const displayTitle = entry.title ?? tool?.name ?? entry.toolId;
              const displaySubtitle =
                entry.subtitle ??
                tool?.developer ??
                (entry.method === 'script-download' ? 'Batch Installer Script' : 'Multi IT Tool');
              const categoryText =
                tool?.categoryLabel ??
                (entry.method === 'script-download' ? 'สคริปต์อัตโนมัติ' : 'โปรแกรม');
              const statusText = isSuccess
                ? entry.action === 'uninstall'
                  ? 'ถอนการติดตั้งสำเร็จ'
                  : entry.action === 'update'
                    ? entry.message === 'เป็นเวอร์ชันล่าสุดอยู่แล้ว'
                      ? 'เวอร์ชันล่าสุดแล้ว'
                      : 'อัปเดตสำเร็จ'
                    : 'ติดตั้งสำเร็จ'
                : isOpened
                  ? entry.method === 'script-download'
                    ? 'ดาวน์โหลดสคริปต์แล้ว'
                    : 'เปิดลิงก์ดาวน์โหลดแล้ว'
                  : isFailed
                    ? entry.action === 'uninstall'
                      ? 'ถอนการติดตั้งไม่สำเร็จ'
                      : entry.action === 'update'
                        ? 'อัปเดตไม่สำเร็จ'
                        : 'ติดตั้งไม่สำเร็จ'
                    : entry.action === 'uninstall'
                      ? 'ยกเลิกการถอนการติดตั้งแล้ว'
                      : 'ยกเลิกแล้ว';

              return (
                <div
                  key={entry.id}
                  data-testid={`download-history-row-${entry.id}`}
                  className="rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800"
                >
                  <div className="px-4 sm:px-5 py-3.5 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                    {/* Col 1: Icon + Name + Developer */}
                    <div className="flex items-center gap-3.5 min-w-0">
                      {tool ? (
                        <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
                      ) : (
                        <div className="w-9 h-9 rounded-xl bg-slate-100 dark:bg-slate-800 text-slate-600 dark:text-slate-300 flex items-center justify-center shrink-0">
                          <TerminalSquare className="w-4 h-4" />
                        </div>
                      )}
                      <div className="min-w-0">
                        {tool ? (
                          <button
                            type="button"
                            onClick={() => onOpenTool(tool.id)}
                            className="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                          >
                            {displayTitle}
                          </button>
                        ) : (
                          <p className="text-sm font-semibold text-slate-900 dark:text-white truncate">
                            {displayTitle}
                          </p>
                        )}
                        <p className="text-xs text-slate-500 dark:text-slate-400 truncate">
                          {displaySubtitle}
                        </p>
                      </div>
                    </div>

                    {/* Col 2: Category */}
                    <p className="text-xs text-slate-600 dark:text-slate-400 truncate">
                      {categoryText}
                    </p>

                    {/* Col 3: Status + Relative time + OS tag */}
                    <div className="flex items-center flex-wrap gap-x-2 gap-y-1 text-xs">
                      <span
                        className={`inline-flex items-center gap-1 font-medium ${
                          isSuccess
                            ? 'text-emerald-700 dark:text-emerald-400'
                            : isOpened
                              ? 'text-blue-700 dark:text-blue-400'
                              : isFailed
                                ? 'text-rose-700 dark:text-rose-400'
                                : 'text-slate-600 dark:text-slate-400'
                        }`}
                      >
                        {isSuccess ? (
                          <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                        ) : isOpened ? (
                          <Download className="w-3.5 h-3.5 shrink-0" />
                        ) : isFailed ? (
                          <XCircle className="w-3.5 h-3.5 shrink-0" />
                        ) : (
                          <Clock className="w-3.5 h-3.5 shrink-0" />
                        )}
                        <span>{statusText}</span>
                      </span>
                      <span className="text-slate-300 dark:text-slate-700" aria-hidden="true">·</span>
                      <span className="text-slate-500 dark:text-slate-400">
                        {formatRelativeTimeThai(entry.timestamp)}
                      </span>
                      <span className="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800 text-[10px] font-medium text-slate-600 dark:text-slate-300">
                        {getOSDisplayName(entry.os)}
                      </span>
                    </div>

                    {/* Col 4: Bordered action button + overflow menu */}
                    <div className="flex items-center justify-end gap-1.5 relative">
                      {tool && (isFailed || entry.status === 'cancelled') ? (
                        <button
                          type="button"
                          disabled={canNativeInstall && inFlightIdSet.has(tool.id)}
                          onClick={() =>
                            canNativeInstall
                              ? onNativeInstallTools([tool.id])
                              : onRequestManualDownload(tool, entry.os)
                          }
                          className="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          {canNativeInstall && inFlightIdSet.has(tool.id)
                            ? 'อยู่ในคิวแล้ว'
                            : installJob.isRunning && canNativeInstall
                              ? 'ต่อคิวใหม่'
                              : 'ลองอีกครั้ง'}
                        </button>
                      ) : tool ? (
                        <button
                          type="button"
                          onClick={() => onOpenTool(tool.id)}
                          className="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          เปิดดูคู่มือ
                        </button>
                      ) : (
                        <button
                          type="button"
                          onClick={onOpenScriptBuilder}
                          className="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                        >
                          เปิดสคริปต์
                        </button>
                      )}

                      <button
                        type="button"
                        onClick={(e) => toggleMenu(menuKey, e)}
                        aria-label={`ตัวเลือกเพิ่มเติมสำหรับ ${displayTitle}`}
                        className="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                      >
                        <MoreHorizontal className="w-4 h-4" />
                      </button>

                      {openMenuKey === menuKey && (
                        <div
                          onClick={(e) => e.stopPropagation()}
                          className="absolute right-0 top-full mt-1.5 z-30 w-48 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                        >
                          {tool && (
                            <button
                              type="button"
                              onClick={() => {
                                setOpenMenuKey(null);
                                onOpenTool(tool.id);
                              }}
                              className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                            >
                              <ExternalLink className="w-3.5 h-3.5" />
                              <span>ดูรายละเอียด</span>
                            </button>
                          )}
                          {hasLogs && (
                            <button
                              type="button"
                              onClick={() => toggleLog(logKey)}
                              className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                            >
                              <Terminal className="w-3.5 h-3.5" />
                              <span>{expandedLogKeys[logKey] ? 'ซ่อนบันทึก Log' : 'ดูบันทึก Log'}</span>
                            </button>
                          )}
                          {tool &&
                            canNativeInstall &&
                            canAutoInstallToolOnOS(tool, selectedOS) &&
                            (!installedSet.has(tool.id) || Boolean(availableUpdates[tool.id])) && (
                              <button
                                type="button"
                                disabled={inFlightIdSet.has(tool.id)}
                                onClick={() => {
                                  setOpenMenuKey(null);
                                  onNativeInstallTools([tool.id]);
                                }}
                                className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                              >
                                {installedSet.has(tool.id) ? (
                                  <RefreshCw className="w-3.5 h-3.5" />
                                ) : (
                                  <RotateCcw className="w-3.5 h-3.5" />
                                )}
                                <span>
                                  {inFlightIdSet.has(tool.id)
                                    ? 'อยู่ในคิวแล้ว'
                                    : installedSet.has(tool.id)
                                      ? installJob.isRunning
                                        ? 'ต่อคิวอัปเดต'
                                        : 'อัปเดต'
                                      : installJob.isRunning
                                        ? 'ต่อคิวติดตั้ง'
                                        : 'ติดตั้งอีกครั้ง'}
                                </span>
                              </button>
                            )}
                          <button
                            type="button"
                            onClick={() => {
                              setOpenMenuKey(null);
                              onRemoveHistoryEntry(entry.id);
                            }}
                            className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer"
                          >
                            <Trash2 className="w-3.5 h-3.5" />
                            <span>ลบออกจากรายการ</span>
                          </button>
                          {tool && canNativeInstall && onRequestUninstallTool && installedSet.has(tool.id) && (() => {
                            const policy = getToolUninstallPolicy(tool, selectedOS);
                            return (
                              <>
                                <div className="my-1 border-t border-slate-100 dark:border-slate-800" />
                                {policy.canAutoUninstall ? (
                                  <button
                                    type="button"
                                    disabled={inFlightIdSet.has(tool.id)}
                                    onClick={() => {
                                      setOpenMenuKey(null);
                                      onRequestUninstallTool(tool.id);
                                    }}
                                    className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                                  >
                                    <Trash2 className="w-3.5 h-3.5 shrink-0" />
                                    <span>ถอนการติดตั้ง</span>
                                  </button>
                                ) : (
                                  <div
                                    title={policy.protectedReason}
                                    className="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                                  >
                                    <Lock className="w-3.5 h-3.5 shrink-0" />
                                    <span>ปกป้องไว้ (ยกเว้นการลบ)</span>
                                  </div>
                                )}
                              </>
                            );
                          })()}
                        </div>
                      )}
                    </div>
                  </div>

                  {expandedLogKeys[logKey] && hasLogs && entry.logs && (
                    <div className="px-4 sm:px-5 pb-4">
                      <pre className="p-3.5 rounded-xl bg-slate-950 text-slate-200 border border-slate-800 font-mono text-[11px] leading-relaxed max-h-44 overflow-auto whitespace-pre-wrap">
                        {entry.logs.join('\n')}
                      </pre>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </section>

      {/* Section 4: Detected Installed Apps */}
      {(canNativeInstall ? remainingInstalledTools.length > 0 : installedTools.length > 0) && (
        <section aria-labelledby="installed-apps-heading" className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <button
              type="button"
              onClick={() => setIsInstalledExpanded((prev) => !prev)}
              className="flex items-center gap-2 text-left cursor-pointer group"
            >
              <h2
                id="installed-apps-heading"
                className="text-base font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors"
              >
                โปรแกรมที่ติดตั้งแล้วในเครื่อง (
                {canNativeInstall ? remainingInstalledTools.length : installedTools.length})
              </h2>
              {isInstalledExpanded ? (
                <ChevronUp className="w-4 h-4 text-slate-400" />
              ) : (
                <ChevronDown className="w-4 h-4 text-slate-400" />
              )}
            </button>
          </div>

          {isInstalledExpanded && (
            <div className="space-y-2.5">
              {(canNativeInstall ? remainingInstalledTools : installedTools).map((tool) => {
                const updateInfo = availableUpdates[tool.id];
                const canAutoUpdate =
                  canNativeInstall &&
                  canAutoInstallToolOnOS(tool, selectedOS) &&
                  Boolean(updateInfo);

                return (
                  <div
                    key={tool.id}
                    className="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4"
                  >
                    <div className="flex items-center gap-3.5 min-w-0">
                      <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
                      <div className="min-w-0">
                        <button
                          type="button"
                          onClick={() => onOpenTool(tool.id)}
                          className="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                        >
                          {tool.name}
                        </button>
                        <p className="text-xs text-slate-500 dark:text-slate-400 truncate">
                          {tool.developer}
                        </p>
                      </div>
                    </div>

                    <p className="text-xs text-slate-600 dark:text-slate-400 truncate">
                      {tool.categoryLabel}
                    </p>

                    <div className="flex items-center gap-1.5 text-xs font-medium min-w-0">
                      {updateInfo ? (
                        <span className="inline-flex items-center gap-1.5 text-blue-700 dark:text-blue-400 truncate">
                          <RefreshCw className="w-3.5 h-3.5 shrink-0" />
                          <span className="truncate">
                            {installedVersions[tool.id] || updateInfo.currentVersion
                              ? `เวอร์ชัน ${installedVersions[tool.id] || updateInfo.currentVersion} → มีอัปเดต ${updateInfo.availableVersion}`
                              : `มีอัปเดต ${updateInfo.availableVersion}`}
                          </span>
                        </span>
                      ) : (
                        <span className="inline-flex items-center gap-1.5 text-emerald-700 dark:text-emerald-400 truncate">
                          <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                          <span className="truncate">
                            {installedVersions[tool.id]
                              ? `เวอร์ชัน ${installedVersions[tool.id]}`
                              : 'ติดตั้งแล้ว'}
                            {hasCheckedUpdates ? ' · ล่าสุดแล้ว' : ''}
                          </span>
                        </span>
                      )}
                    </div>

                    <div className="flex items-center justify-end gap-1.5 relative">
                      {canAutoUpdate &&
                        (() => {
                          const isToolInFlight = inFlightIdSet.has(tool.id);
                          const toolJobStatus = installJob.itemsByToolId[tool.id]?.status;
                          const toolQueuePos = getWaitingQueuePosition(installJob, tool.id);
                          return (
                            <button
                              type="button"
                              disabled={isToolInFlight}
                              onClick={() => onNativeInstallTools([tool.id])}
                              className="min-w-[84px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/60 dark:bg-blue-950/35 hover:bg-blue-100/70 dark:hover:bg-blue-900/50 disabled:opacity-60 disabled:cursor-not-allowed transition-colors cursor-pointer whitespace-nowrap"
                            >
                              {isToolInFlight && toolJobStatus !== 'queued' ? (
                                <RefreshCw className="w-3 h-3 animate-spin" />
                              ) : isToolInFlight ? (
                                <Clock className="w-3 h-3" />
                              ) : (
                                <RefreshCw className="w-3 h-3" />
                              )}
                              <span>
                                {isToolInFlight
                                  ? toolJobStatus === 'queued'
                                    ? `รอคิว${toolQueuePos ? ` (#${toolQueuePos})` : ''}`
                                    : 'กำลังอัปเดต...'
                                  : installJob.isRunning
                                    ? 'ต่อคิวอัปเดต'
                                    : 'อัปเดต'}
                              </span>
                            </button>
                          );
                        })()}
                      <button
                        type="button"
                        onClick={() => onOpenTool(tool.id)}
                        className="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                      >
                        เปิดดูคู่มือ
                      </button>
                      {(() => {
                        const menuKey = `installed-${tool.id}`;
                        const policy = getToolUninstallPolicy(tool, selectedOS);
                        return (
                          <>
                            <button
                              type="button"
                              data-testid={`installed-more-btn-${tool.id}`}
                              onClick={(e) => toggleMenu(menuKey, e)}
                              aria-label={`ตัวเลือกเพิ่มเติมสำหรับ ${tool.name}`}
                              className="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                            >
                              <MoreHorizontal className="w-4 h-4" />
                            </button>
                            {openMenuKey === menuKey && (
                              <div
                                onClick={(e) => e.stopPropagation()}
                                className="absolute right-0 top-full mt-1.5 z-30 w-52 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                              >
                                <button
                                  type="button"
                                  onClick={() => {
                                    setOpenMenuKey(null);
                                    onOpenTool(tool.id);
                                  }}
                                  className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                                >
                                  <ExternalLink className="w-3.5 h-3.5" />
                                  <span>ดูรายละเอียด</span>
                                </button>
                                <button
                                  type="button"
                                  onClick={() => void copyCli(tool)}
                                  className="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer"
                                >
                                  <Copy className="w-3.5 h-3.5" />
                                  <span>{copiedId === tool.id ? 'คัดลอกแล้ว' : 'คัดลอกคำสั่ง CLI'}</span>
                                </button>
                                {canNativeInstall && onRequestUninstallTool && (
                                  <>
                                    <div className="my-1 border-t border-slate-100 dark:border-slate-800" />
                                    {policy.canAutoUninstall ? (
                                      <button
                                        type="button"
                                        data-testid={`installed-uninstall-action-${tool.id}`}
                                        disabled={inFlightIdSet.has(tool.id)}
                                        onClick={() => {
                                          setOpenMenuKey(null);
                                          onRequestUninstallTool(tool.id);
                                        }}
                                        className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                                      >
                                        <Trash2 className="w-3.5 h-3.5 shrink-0" />
                                        <span>ถอนการติดตั้ง</span>
                                      </button>
                                    ) : (
                                      <div
                                        title={policy.protectedReason}
                                        className="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                                      >
                                        <Lock className="w-3.5 h-3.5 shrink-0" />
                                        <span>ปกป้องไว้ (ยกเว้นการลบ)</span>
                                      </div>
                                    )}
                                  </>
                                )}
                              </div>
                            )}
                          </>
                        );
                      })()}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}
    </div>
  );
}
