import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Download,
  Loader2,
  RefreshCw,
  Square,
  Trash2,
  X,
  Zap,
} from 'lucide-react';
import type {
  DetectedHostOS,
  InstallJobState,
  ITTool,
  PlatformOS,
  StarterPack,
} from '../types/toolkit';
import {
  getInstallPhaseLabel,
  getOSDisplayName,
  isOSMismatched,
} from '../utils/installProgress';
import { isToolActiveOrQueuedInJob } from '../utils/installQueue';
import { canAutoInstallToolOnOS, generateInstallScript } from '../utils/toolkitLogic';
import { CopyButton } from './CopyButton';
import { PlatformIcon, ToolEmblem } from './ToolEmblem';

interface ScriptBuilderModalProps {
  isOpen: boolean;
  selectedOS: PlatformOS;
  hostOS?: DetectedHostOS;
  queuedTools: ITTool[];
  installedIds?: string[];
  availableUpdateIds?: string[];
  starterPacks: StarterPack[];
  canNativeInstall?: boolean;
  installJob?: InstallJobState;
  onClose: () => void;
  onSelectOS: (os: PlatformOS) => void;
  onSwitchToHostOS?: () => void;
  onRemoveFromQueue: (toolId: string) => void;
  onClearQueue: () => void;
  onApplyStarterPack: (pack: StarterPack) => void;
  onNativeInstallBatch?: (toolIds: string[]) => void;
  onRequestScriptDownload?: (
    script: { filename: string; shellLabel: string; content: string },
    os: PlatformOS,
    toolCount: number
  ) => void;
  onOpenDownloads?: () => void;
  onCancelInstall?: () => void;
}

export function ScriptBuilderModal({
  isOpen,
  selectedOS,
  hostOS,
  queuedTools,
  installedIds = [],
  availableUpdateIds,
  starterPacks,
  canNativeInstall = false,
  installJob,
  onClose,
  onSelectOS,
  onSwitchToHostOS,
  onRemoveFromQueue,
  onClearQueue,
  onApplyStarterPack,
  onNativeInstallBatch,
  onRequestScriptDownload,
  onOpenDownloads,
  onCancelInstall,
}: ScriptBuilderModalProps) {
  if (!isOpen) return null;

  const script = generateInstallScript(queuedTools, selectedOS, installedIds, availableUpdateIds);
  const autoInstallableTools = queuedTools.filter((tool) =>
    canAutoInstallToolOnOS(tool, selectedOS)
  );
  const installedSet = new Set(installedIds);
  const updateSet = availableUpdateIds ? new Set(availableUpdateIds) : null;
  const actionableTools = autoInstallableTools.filter(
    (tool) => !installedSet.has(tool.id) || (updateSet ? updateSet.has(tool.id) : true)
  );
  const enqueueableTools = actionableTools.filter(
    (tool) => !(installJob && isToolActiveOrQueuedInJob(installJob, tool.id))
  );
  const installedAutoCount = actionableTools.filter((tool) =>
    installedSet.has(tool.id)
  ).length;
  const allAutoUpdates =
    actionableTools.length > 0 && installedAutoCount === actionableTools.length;
  const hasAutoUpdates = installedAutoCount > 0;
  const osMismatch = Boolean(hostOS && isOSMismatched(selectedOS, hostOS));
  const hostLabel = hostOS ? getOSDisplayName(hostOS) : '';
  const canSwitchHost = hostOS === 'windows' || hostOS === 'macos';
  const currentToolProgress =
    installJob?.currentToolId ? installJob.itemsByToolId?.[installJob.currentToolId] : undefined;
  const currentToolName =
    installJob?.currentToolId
      ? queuedTools.find((t) => t.id === installJob.currentToolId)?.name ?? installJob.currentToolId
      : null;

  const handleDownloadFile = () => {
    if (onRequestScriptDownload) {
      onRequestScriptDownload(script, selectedOS, queuedTools.length);
      return;
    }
    const blob = new Blob([script.content], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = script.filename;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-6 bg-slate-950/55 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="script-modal-title"
    >
      <div className="w-full max-w-5xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
        {/* Modal Header */}
        <div className="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
          <div>
            <h2
              id="script-modal-title"
              className="text-lg font-bold text-slate-900 dark:text-white"
            >
              ตัวสร้างสคริปต์ติดตั้งอัตโนมัติ (Batch Script)
            </h2>
            <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
              ติดตั้งโปรแกรมที่เลือกหลายตัวพร้อมกันในครั้งเดียวด้วย {script.shellLabel}
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="ปิดหน้าต่างตัวสร้างสคริปต์"
            className="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Modal Body */}
        <div className="flex-1 overflow-y-auto p-6 space-y-6">
          {osMismatch && hostOS && (
            <div className="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 text-xs text-amber-950 dark:text-amber-200">
              <span className="flex items-start sm:items-center gap-2">
                <AlertTriangle className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                <span>
                  สคริปต์นี้กำลังสร้างสำหรับ <strong>{getOSDisplayName(selectedOS)}</strong>{' '}
                  ซึ่งไม่ตรงกับเครื่องปัจจุบันของคุณ (<strong>{hostLabel}</strong>)
                </span>
              </span>
              {canSwitchHost && onSwitchToHostOS && (
                <button
                  type="button"
                  onClick={onSwitchToHostOS}
                  className="font-semibold text-amber-900 dark:text-amber-300 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
                >
                  สลับเป็นโหมด {hostLabel}
                </button>
              )}
            </div>
          )}

          {/* Controls Row: OS Switcher & Quick Starter Packs */}
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div
              role="group"
              aria-label="เลือกระบบสำหรับสคริปต์"
              className="inline-flex items-center gap-1 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg self-start"
            >
              <button
                type="button"
                onClick={() => onSelectOS('windows')}
                aria-pressed={selectedOS === 'windows'}
                className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer ${
                  selectedOS === 'windows'
                    ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                    : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                }`}
              >
                <PlatformIcon os="windows" className="w-3.5 h-3.5" />
                <span>Windows (.ps1)</span>
              </button>
              <button
                type="button"
                onClick={() => onSelectOS('macos')}
                aria-pressed={selectedOS === 'macos'}
                className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer ${
                  selectedOS === 'macos'
                    ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                    : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                }`}
              >
                <PlatformIcon os="macos" className="w-3.5 h-3.5" />
                <span>macOS (.sh)</span>
              </button>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <span className="text-xs text-slate-500 dark:text-slate-400">โหลดชุดแนะนำ:</span>
              {starterPacks.map((pack) => (
                <button
                  key={pack.id}
                  type="button"
                  onClick={() => onApplyStarterPack(pack)}
                  className="px-2.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                >
                  {pack.name}
                </button>
              ))}
            </div>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-5 gap-6">
            {/* Selected Queue List */}
            <div className="lg:col-span-2 space-y-3">
              <div className="flex items-center justify-between">
                <h3 className="text-xs font-semibold text-slate-700 dark:text-slate-300">
                  โปรแกรมในคิว (<span className="font-mono tabular-nums">{queuedTools.length}</span>)
                </h3>
                {queuedTools.length > 0 && (
                  <button
                    type="button"
                    onClick={onClearQueue}
                    className="text-xs text-rose-600 dark:text-rose-400 hover:underline cursor-pointer"
                  >
                    ล้างคิวทั้งหมด
                  </button>
                )}
              </div>

              {queuedTools.length === 0 ? (
                <div className="p-5 rounded-xl border border-dashed border-slate-300 dark:border-slate-700 text-center space-y-2">
                  <p className="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                    ยังไม่ได้เลือกโปรแกรมเข้าคิว สามารถกดเลือกชุดแนะนำด้านบน หรือกด "เพิ่มลงสคริปต์" จากหน้าโปรแกรมได้เลย
                  </p>
                </div>
              ) : (
                <ul className="divide-y divide-slate-100 dark:divide-slate-800 border border-slate-200 dark:border-slate-800 rounded-xl overflow-hidden bg-slate-50/50 dark:bg-slate-900/40">
                  {queuedTools.map((tool) => {
                    const isInstalled = installedSet.has(tool.id);
                    const hasUpdate = isInstalled && (!updateSet || updateSet.has(tool.id));
                    const isUpToDate = isInstalled && Boolean(updateSet) && !hasUpdate;
                    const inActiveJob = Boolean(
                      installJob && isToolActiveOrQueuedInJob(installJob, tool.id)
                    );
                    const activeJobStatus = installJob?.itemsByToolId[tool.id]?.status;
                    return (
                      <li
                        key={tool.id}
                        className="px-3.5 py-2.5 flex items-center justify-between gap-2.5"
                      >
                        <div className="flex items-center gap-2.5 min-w-0">
                          <ToolEmblem
                            iconKey={tool.iconKey}
                            accentColor={tool.accentColor}
                            size="sm"
                          />
                          <div className="min-w-0">
                            <div className="flex items-center gap-1.5 min-w-0">
                              <p className="text-xs font-semibold text-slate-900 dark:text-white truncate">
                                {tool.name}
                              </p>
                              {inActiveJob ? (
                                <span className="px-1.5 py-0.5 rounded bg-amber-50 text-amber-700 dark:bg-amber-950/60 dark:text-amber-300 text-[10px] font-semibold shrink-0">
                                  {activeJobStatus === 'queued' ? 'รอคิว' : 'กำลังทำ'}
                                </span>
                              ) : hasUpdate ? (
                                <span className="px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold shrink-0">
                                  อัปเดต
                                </span>
                              ) : isUpToDate ? (
                                <span className="px-1.5 py-0.5 rounded bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-300 text-[10px] font-semibold shrink-0">
                                  ล่าสุดแล้ว
                                </span>
                              ) : null}
                            </div>
                            <p className="text-[11px] font-mono text-slate-500 dark:text-slate-400 truncate">
                              {isUpToDate
                                ? 'เป็นเวอร์ชันล่าสุดแล้ว'
                                : `${tool.downloads[selectedOS].packageManager}${hasUpdate ? ' upgrade' : ''}`}
                            </p>
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={() => onRemoveFromQueue(tool.id)}
                          aria-label={`นำ ${tool.name} ออกจากคิว`}
                          className="p-1.5 text-slate-400 hover:text-rose-600 dark:hover:text-rose-400 rounded-md cursor-pointer"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </li>
                    );
                  })}
                </ul>
              )}
            </div>

            {/* Generated Script Preview */}
            <div className="lg:col-span-3 flex flex-col space-y-2.5">
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-mono text-slate-600 dark:text-slate-400">
                  {script.filename}
                </span>
                <CopyButton
                  text={script.content}
                  label="คัดลอกสคริปต์"
                  ariaLabel="คัดลอกสคริปต์ทั้งหมด"
                />
              </div>
              <pre
                data-testid="generated-script-preview"
                className="flex-1 min-h-[260px] max-h-[360px] p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 font-mono text-xs leading-relaxed overflow-auto whitespace-pre"
              >
                <code>{script.content}</code>
              </pre>
            </div>
          </div>

          {/* Live Batch Native Install Progress (Desktop mode only) */}
          {canNativeInstall && installJob && (installJob.isRunning || installJob.finished) && (
            <div
              data-testid="batch-install-progress"
              className="p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 space-y-3"
            >
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-2 text-xs font-medium min-w-0">
                  {installJob.isRunning ? (
                    <Loader2 className="w-4 h-4 text-blue-400 animate-spin shrink-0" />
                  ) : installJob.failed.length > 0 ? (
                    <AlertTriangle className="w-4 h-4 text-amber-400 shrink-0" />
                  ) : (
                    <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
                  )}
                  <span className="truncate">
                    {installJob.statusMessage ||
                      (installJob.isRunning ? 'กำลังติดตั้งชุดโปรแกรม...' : 'ติดตั้งชุดโปรแกรมเสร็จสิ้น')}
                  </span>
                  {installJob.total > 0 && (
                    <span className="font-mono tabular-nums text-slate-400 shrink-0">
                      ({installJob.completedIds.length}/{installJob.total})
                    </span>
                  )}
                </div>
                <div className="flex items-center gap-2.5 shrink-0">
                  <span className="font-mono tabular-nums text-sm font-bold text-white">
                    {installJob.overallProgress}%
                  </span>
                  {installJob.isRunning && onCancelInstall && (
                    <button
                      type="button"
                      onClick={onCancelInstall}
                      className="inline-flex items-center gap-1 px-2.5 py-1 text-xs font-medium rounded-md bg-rose-600/20 text-rose-300 hover:bg-rose-600/30 border border-rose-500/40 whitespace-nowrap shrink-0 cursor-pointer"
                    >
                      <Square className="w-3 h-3" />
                      <span>ยกเลิก</span>
                    </button>
                  )}
                </div>
              </div>

              <div className="w-full h-2 rounded-full bg-slate-800 overflow-hidden">
                <div
                  className={`h-full rounded-full transition-all duration-300 ease-out ${
                    !installJob.isRunning && installJob.failed.length === 0
                      ? 'bg-emerald-500'
                      : !installJob.isRunning && installJob.failed.length > 0
                        ? 'bg-amber-500'
                        : 'bg-blue-500'
                  }`}
                  style={{ width: `${Math.max(0, Math.min(100, installJob.overallProgress))}%` }}
                />
              </div>

              {currentToolName && currentToolProgress && (
                <div className="flex items-center justify-between gap-2 text-[11px] text-slate-300">
                  <span className="truncate">
                    {currentToolName} ·{' '}
                    {getInstallPhaseLabel(currentToolProgress.phase, currentToolProgress.action)}
                    {currentToolProgress.transferredText
                      ? ` (${currentToolProgress.transferredText})`
                      : ''}
                  </span>
                  <span className="font-mono tabular-nums shrink-0">
                    {currentToolProgress.progress}%
                  </span>
                </div>
              )}

              {installJob.logs.length > 0 && (
                <pre className="max-h-32 overflow-auto font-mono text-[11px] text-slate-300 leading-relaxed whitespace-pre-wrap">
                  {installJob.logs.slice(-10).join('\n')}
                </pre>
              )}

              {onOpenDownloads && (
                <div className="pt-1 flex justify-end">
                  <button
                    type="button"
                    onClick={() => {
                      onClose();
                      onOpenDownloads();
                    }}
                    className="inline-flex items-center gap-1 text-[11px] font-semibold text-blue-400 hover:text-blue-300 hover:underline cursor-pointer"
                  >
                    <span>เปิดหน้าการดาวน์โหลด</span>
                    <ArrowRight className="w-3 h-3" />
                  </button>
                </div>
              )}
            </div>
          )}
        </div>

        {/* Modal Footer */}
        <div className="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
          <p className="text-xs text-slate-500 dark:text-slate-400">
            {canNativeInstall
              ? 'โหมด Desktop: กดติดตั้งทั้งหมดได้ทันที หรือดาวน์โหลดสคริปต์เก็บไว้ใช้ภายหลัง'
              : selectedOS === 'windows'
                ? 'รองรับ Windows 10/11 ที่มี App Installer (winget) ในตัว'
                : 'หากเครื่องยังไม่มี Homebrew สคริปต์จะติดตั้งให้อัตโนมัติ'}
          </p>
          <div className="flex items-center gap-2.5">
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
            >
              ปิดหน้าต่าง
            </button>
            <button
              type="button"
              onClick={handleDownloadFile}
              disabled={queuedTools.length === 0}
              className={`inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg transition-colors whitespace-nowrap cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed ${
                canNativeInstall
                  ? 'border border-slate-300 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-100 dark:hover:bg-slate-800'
                  : 'bg-blue-600 text-white hover:bg-blue-700'
              }`}
            >
              <Download className="w-3.5 h-3.5" />
              <span>ดาวน์โหลดไฟล์ {script.filename}</span>
            </button>
            {canNativeInstall && onNativeInstallBatch && (
              <button
                type="button"
                data-testid="native-batch-install-btn"
                onClick={() => onNativeInstallBatch(enqueueableTools.map((t) => t.id))}
                disabled={enqueueableTools.length === 0}
                className="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
              >
                {allAutoUpdates ? (
                  <RefreshCw className="w-3.5 h-3.5" />
                ) : (
                  <Zap className="w-3.5 h-3.5" />
                )}
                <span>
                  {actionableTools.length === 0
                    ? 'ทุกโปรแกรมเป็นเวอร์ชันล่าสุดแล้ว'
                    : enqueueableTools.length === 0
                      ? 'ทุกรายการอยู่ในคิวแล้ว'
                      : installJob?.isRunning
                        ? `เพิ่มเข้าคิวทันที (${enqueueableTools.length})`
                        : allAutoUpdates
                          ? `อัปเดตทั้งหมดทันที (${enqueueableTools.length})`
                          : hasAutoUpdates
                            ? `ติดตั้ง / อัปเดตทั้งหมด (${enqueueableTools.length})`
                            : `ติดตั้งทั้งหมดทันที (${enqueueableTools.length})`}
                </span>
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
