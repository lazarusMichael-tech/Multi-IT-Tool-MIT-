import { useEffect, useState } from 'react';
import {
  AlertTriangle,
  ArrowLeft,
  ArrowRight,
  Bookmark,
  BookOpen,
  Check,
  CheckCircle2,
  Clock,
  Download,
  ExternalLink,
  Info,
  ListChecks,
  Loader2,
  Lock,
  MoreHorizontal,
  Plus,
  RefreshCw,
  Search,
  ShieldAlert,
  Square,
  Terminal,
  Trash2,
  Wrench,
  Zap,
} from 'lucide-react';
import { COMPLEXITY_META } from '../data/categories';
import type {
  InstallJobState,
  ITTool,
  PlatformOS,
  ToolCommand,
  ToolUpdateInfo,
} from '../types/toolkit';
import { isCybersecurityTool } from '../utils/compliance';
import { getInstallPhaseLabel } from '../utils/installProgress';
import { getWaitingQueuePosition } from '../utils/installQueue';
import { getToolUninstallPolicy } from '../utils/uninstallPolicy';
import {
  canAutoInstallToolOnOS,
  filterCommands,
  getPlatformDownload,
  isToolSupportedOnOS,
} from '../utils/toolkitLogic';
import { CopyButton } from './CopyButton';
import { PlatformIcon, ToolEmblem } from './ToolEmblem';

type DetailTab = 'overview' | 'install' | 'guide' | 'commands';

interface ToolDetailViewProps {
  tool: ITTool;
  selectedOS: PlatformOS;
  isFavorite: boolean;
  isInstalled: boolean;
  installedVersion?: string;
  availableUpdate?: ToolUpdateInfo;
  isCheckingUpdates?: boolean;
  isInQueue: boolean;
  canNativeInstall?: boolean;
  installJob?: InstallJobState;
  onBack: () => void;
  onSelectOS: (os: PlatformOS) => void;
  onToggleFavorite: (toolId: string) => void;
  onToggleInstalled: (toolId: string) => void;
  onToggleQueue: (toolId: string) => void;
  onNativeInstallTool?: (toolId: string) => void;
  onRequestUninstallTool?: (toolId: string) => void;
  onCancelInstall?: () => void;
  onCancelTool?: (toolId: string) => void;
  onOpenCompliance?: () => void;
  onRequestDownloadLink?: (tool: ITTool, os: PlatformOS) => void;
  onOpenDownloads?: () => void;
}

const GROUP_LABELS: Record<'all' | ToolCommand['group'], string> = {
  all: 'ทั้งหมด',
  cli: 'คำสั่ง CLI',
  shortcut: 'คีย์ลัด',
  config: 'ตั้งค่า & ฟิลเตอร์',
};

export function ToolDetailView({
  tool,
  selectedOS,
  isFavorite,
  isInstalled,
  installedVersion,
  availableUpdate,
  isCheckingUpdates = false,
  isInQueue,
  canNativeInstall = false,
  installJob,
  onBack,
  onSelectOS,
  onToggleFavorite,
  onToggleInstalled,
  onToggleQueue,
  onNativeInstallTool,
  onRequestUninstallTool,
  onCancelInstall,
  onCancelTool,
  onOpenCompliance,
  onRequestDownloadLink,
  onOpenDownloads,
}: ToolDetailViewProps) {
  const [activeTab, setActiveTab] = useState<DetailTab>('overview');
  const [commandQuery, setCommandQuery] = useState('');
  const [commandGroup, setCommandGroup] = useState<'all' | ToolCommand['group']>('all');
  const [isMoreMenuOpen, setIsMoreMenuOpen] = useState(false);

  useEffect(() => {
    if (!isMoreMenuOpen) return;
    const close = () => setIsMoreMenuOpen(false);
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setIsMoreMenuOpen(false);
    };
    window.addEventListener('click', close);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('click', close);
      window.removeEventListener('keydown', onKey);
    };
  }, [isMoreMenuOpen]);

  const platform = getPlatformDownload(tool, selectedOS);
  const installGuide = tool.detailedInstall[selectedOS];
  const complexityInfo = COMPLEXITY_META[tool.installComplexity];
  const filteredCommands = filterCommands(tool.commands, commandQuery, commandGroup, selectedOS);
  const isSupportedOnSelectedOS = isToolSupportedOnOS(tool, selectedOS);
  const canAutoInstallCurrentOS = canAutoInstallToolOnOS(tool, selectedOS);
  const toolProgress = installJob?.itemsByToolId?.[tool.id];
  const isThisToolRunning =
    Boolean(installJob?.isRunning) &&
    (installJob?.currentToolId === tool.id ||
      toolProgress?.status === 'starting' ||
      toolProgress?.status === 'running');
  const isThisToolQueued =
    Boolean(installJob?.isRunning) && toolProgress?.status === 'queued';
  const thisToolQueuePos = installJob ? getWaitingQueuePosition(installJob, tool.id) : null;
  const isAnotherToolRunning =
    Boolean(installJob?.isRunning) && !isThisToolRunning && !isThisToolQueued;
  const isThisToolUninstalling = toolProgress?.action === 'uninstall';
  const uninstallPolicy = getToolUninstallPolicy(tool, selectedOS);
  const displayProgress =
    toolProgress?.progress ??
    (installJob?.completedIds.includes(tool.id) ? 100 : installJob?.overallProgress ?? 0);
  const displayPhaseLabel = toolProgress
    ? getInstallPhaseLabel(toolProgress.phase, toolProgress.action ?? (isInstalled ? 'update' : 'install'))
    : installJob?.isRunning
      ? isInstalled
        ? 'กำลังดำเนินการอัปเดต...'
        : 'กำลังดำเนินการติดตั้ง...'
      : 'ดำเนินการเสร็จสิ้น';
  const hasToolFailed = Boolean(
    installJob?.failed.some((f) => f.toolId === tool.id) || toolProgress?.status === 'error'
  );
  const isToolCancelled = toolProgress?.status === 'cancelled';

  const handleDownloadLinkClick = (event: React.MouseEvent<HTMLAnchorElement>) => {
    if (!onRequestDownloadLink) return;
    event.preventDefault();
    onRequestDownloadLink(tool, selectedOS);
  };

  const availableGroups: ('all' | ToolCommand['group'])[] = ['all'];
  if (tool.commands.some((c) => c.group === 'cli')) availableGroups.push('cli');
  if (tool.commands.some((c) => c.group === 'shortcut')) availableGroups.push('shortcut');
  if (tool.commands.some((c) => c.group === 'config')) availableGroups.push('config');

  return (
    <div className="max-w-5xl mx-auto px-5 sm:px-8 py-6 space-y-6">
      {/* Back Row & Inline OS Switch */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <button
          type="button"
          onClick={onBack}
          className="inline-flex items-center gap-2 text-sm font-medium text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 rounded-md"
        >
          <ArrowLeft className="w-4 h-4" />
          <span>กลับไปหน้ารวมโปรแกรม</span>
        </button>

        <div
          role="group"
          aria-label="สลับแพลตฟอร์มของหน้านี้"
          className="inline-flex items-center gap-1 p-1 bg-slate-200/70 dark:bg-slate-800 rounded-lg"
        >
          <button
            type="button"
            onClick={() => onSelectOS('windows')}
            aria-pressed={selectedOS === 'windows'}
            className={`inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer ${
              selectedOS === 'windows'
                ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
            }`}
          >
            <PlatformIcon os="windows" className="w-3.5 h-3.5" />
            <span>Windows</span>
          </button>
          <button
            type="button"
            onClick={() => onSelectOS('macos')}
            aria-pressed={selectedOS === 'macos'}
            className={`inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer ${
              selectedOS === 'macos'
                ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
            }`}
          >
            <PlatformIcon os="macos" className="w-3.5 h-3.5" />
            <span>macOS</span>
          </button>
        </div>
      </div>

      {/* Main Tool Hero Panel */}
      <section className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-5">
        <div className="flex flex-col lg:flex-row lg:items-start justify-between gap-6">
          <div className="flex items-start gap-4 min-w-0">
            <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="lg" />
            <div className="min-w-0 space-y-1.5">
              <h1 className="text-2xl sm:text-3xl font-bold tracking-tight text-slate-900 dark:text-white">
                {tool.name}
              </h1>
              <div className="flex items-center flex-wrap gap-x-2 gap-y-1 text-xs sm:text-sm text-slate-500 dark:text-slate-400">
                <span>โดย {tool.developer}</span>
                <span aria-hidden="true">·</span>
                <span>{tool.categoryLabel}</span>
                <span aria-hidden="true">·</span>
                <span>{tool.license}</span>
                <span aria-hidden="true">·</span>
                <span
                  className={
                    tool.installComplexity === 'complex'
                      ? 'text-amber-700 dark:text-amber-400 font-medium'
                      : ''
                  }
                >
                  {complexityInfo.shortLabel}
                </span>
              </div>
              <p className="text-sm text-slate-600 dark:text-slate-300 leading-relaxed max-w-2xl pt-1">
                {tool.shortDesc}
              </p>
            </div>
          </div>

          {/* Primary Download / Native One-Click Install CTA */}
          <div className="flex flex-col sm:flex-row lg:flex-col items-stretch sm:items-center lg:items-end gap-2 shrink-0">
            {!isSupportedOnSelectedOS ? (
              <>
                <span className="inline-flex items-center justify-center gap-2 px-4 py-2 text-xs font-semibold rounded-xl bg-amber-50 text-amber-800 border border-amber-200 dark:bg-amber-950/40 dark:text-amber-300 dark:border-amber-900/60 whitespace-nowrap shrink-0">
                  <Info className="w-4 h-4 shrink-0" />
                  <span>
                    รองรับเฉพาะ {tool.supportedOS?.[0] === 'macos' ? 'macOS' : 'Windows'}
                  </span>
                </span>
                <a
                  href={platform.url}
                  target="_blank"
                  rel="noopener noreferrer"
                  onClick={handleDownloadLinkClick}
                  className="text-xs font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap lg:text-right"
                >
                  เปิดเว็บไซต์ทางการ
                </a>
              </>
            ) : canNativeInstall && onNativeInstallTool && canAutoInstallCurrentOS ? (
              <>
                {isInstalled && !availableUpdate && !isThisToolRunning && !isThisToolQueued ? (
                  <span
                    data-testid="native-up-to-date-badge"
                    className="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/45 dark:text-emerald-300 dark:border-emerald-800/80 whitespace-nowrap shrink-0"
                  >
                    {isCheckingUpdates ? (
                      <>
                        <Loader2 className="w-4 h-4 shrink-0 animate-spin" />
                        <span>ติดตั้งแล้ว · กำลังเช็กอัปเดต...</span>
                      </>
                    ) : (
                      <>
                        <CheckCircle2 className="w-4 h-4 shrink-0" />
                        <span>ติดตั้งแล้ว · เวอร์ชันล่าสุด</span>
                      </>
                    )}
                  </span>
                ) : (
                  <button
                    type="button"
                    data-testid="native-one-click-install"
                    disabled={isThisToolRunning || isThisToolQueued}
                    onClick={() => onNativeInstallTool(tool.id)}
                    className="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-55 disabled:cursor-not-allowed transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                  >
                    {isThisToolRunning ? (
                      <Loader2 className="w-4 h-4 shrink-0 animate-spin" />
                    ) : isThisToolQueued ? (
                      <Clock className="w-4 h-4 shrink-0" />
                    ) : isInstalled && availableUpdate ? (
                      <RefreshCw className="w-4 h-4 shrink-0" />
                    ) : (
                      <Zap className="w-4 h-4 shrink-0" />
                    )}
                    <span className={isThisToolRunning ? 'font-mono tabular-nums' : ''}>
                      {isThisToolRunning
                        ? `${isThisToolUninstalling ? 'กำลังถอนการติดตั้ง...' : isInstalled ? 'กำลังอัปเดต...' : 'กำลังติดตั้ง...'} ${displayProgress}%`
                        : isThisToolQueued
                          ? `${isThisToolUninstalling ? 'รอคิวถอนการติดตั้ง' : isInstalled ? 'รอคิวอัปเดต' : 'รอคิวติดตั้ง'} (#${thisToolQueuePos ?? 1})`
                          : isAnotherToolRunning
                            ? isInstalled && availableUpdate
                              ? `เพิ่มเข้าคิวอัปเดต (${availableUpdate.availableVersion})`
                              : `เพิ่มเข้าคิวติดตั้ง (${selectedOS === 'windows' ? 'winget' : 'Homebrew'})`
                            : isInstalled && availableUpdate
                              ? `อัปเดตทันที (${availableUpdate.availableVersion})`
                              : `ติดตั้งทันที (${selectedOS === 'windows' ? 'winget' : 'Homebrew'})`}
                    </span>
                  </button>
                )}
                <div className="flex items-center flex-wrap justify-end gap-x-2 gap-y-1 text-xs text-slate-500 dark:text-slate-400">
                  {isInstalled && availableUpdate && !isThisToolRunning && !isThisToolQueued && (
                    <>
                      <span className="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium whitespace-nowrap">
                        <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                        <span>
                          ติดตั้งแล้ว
                          {installedVersion ? ` (${installedVersion})` : ''}
                        </span>
                      </span>
                      <span aria-hidden="true">·</span>
                    </>
                  )}
                  {isInstalled && !availableUpdate && installedVersion && (
                    <>
                      <span className="font-mono tabular-nums text-slate-600 dark:text-slate-300 whitespace-nowrap">
                        {installedVersion}
                      </span>
                      <span aria-hidden="true">·</span>
                    </>
                  )}
                  <a
                    href={platform.url}
                    target="_blank"
                    rel="noopener noreferrer"
                    onClick={handleDownloadLinkClick}
                    className="font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap"
                  >
                    {isInstalled ? 'ดาวน์โหลดตัวติดตั้งอีกครั้ง' : 'ดาวน์โหลดตัวติดตั้งเอง'}
                  </a>
                  <span aria-hidden="true">·</span>
                  <span className="font-mono tabular-nums">{platform.fileSize}</span>
                </div>
              </>
            ) : isInstalled ? (
              <>
                <span
                  data-testid="installed-status-badge"
                  className="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/45 dark:text-emerald-300 dark:border-emerald-800/80 whitespace-nowrap shrink-0"
                >
                  <CheckCircle2 className="w-4 h-4 shrink-0" />
                  <span>
                    {installedVersion ? `ติดตั้งแล้ว (${installedVersion})` : 'ติดตั้งแล้วในเครื่อง'}
                  </span>
                </span>
                <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                  <a
                    href={platform.url}
                    target="_blank"
                    rel="noopener noreferrer"
                    onClick={handleDownloadLinkClick}
                    className="font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap"
                  >
                    ดาวน์โหลดตัวติดตั้งอีกครั้ง
                  </a>
                  <span aria-hidden="true">·</span>
                  <span className="font-mono tabular-nums">{platform.fileSize}</span>
                </div>
              </>
            ) : (
              <>
                <a
                  href={platform.url}
                  target="_blank"
                  rel="noopener noreferrer"
                  onClick={handleDownloadLinkClick}
                  className="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                >
                  <Download className="w-4 h-4 shrink-0" />
                  <span>ดาวน์โหลดสำหรับ {selectedOS === 'windows' ? 'Windows' : 'macOS'}</span>
                </a>
                <span className="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums lg:text-right">
                  {platform.installerLabel} · {platform.fileSize}
                </span>
              </>
            )}
          </div>
        </div>

        {/* Live Native Install Progress Panel (Only visible when this tool is targeted in Desktop mode) */}
        {canNativeInstall &&
          installJob &&
          installJob.targetToolIds.includes(tool.id) &&
          (installJob.isRunning || installJob.finished) && (
            <div
              data-testid="native-install-progress"
              className="p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 space-y-3"
            >
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-2 text-xs font-medium min-w-0">
                  {isThisToolRunning ? (
                    <Loader2 className="w-3.5 h-3.5 text-blue-400 animate-spin shrink-0" />
                  ) : isThisToolQueued || isToolCancelled ? (
                    <Clock className="w-3.5 h-3.5 text-slate-300 shrink-0" />
                  ) : hasToolFailed ? (
                    <AlertTriangle className="w-3.5 h-3.5 text-rose-400 shrink-0" />
                  ) : (
                    <CheckCircle2 className="w-3.5 h-3.5 text-emerald-400 shrink-0" />
                  )}
                  <span className="truncate">
                    {displayPhaseLabel}
                    {isThisToolQueued ? ` (#${thisToolQueuePos ?? 1})` : ''}
                    {toolProgress?.transferredText ? (
                      <span className="font-mono tabular-nums text-slate-300">
                        {' '}
                        · {toolProgress.transferredText}
                      </span>
                    ) : null}
                  </span>
                </div>

                <div className="flex items-center gap-2.5 shrink-0">
                  <span className="font-mono tabular-nums text-sm font-bold text-white">
                    {displayProgress}%
                  </span>
                  {(isThisToolRunning || isThisToolQueued) && (onCancelTool || onCancelInstall) && (
                    <button
                      type="button"
                      onClick={() =>
                        onCancelTool ? onCancelTool(tool.id) : onCancelInstall?.()
                      }
                      className="inline-flex items-center gap-1 px-2.5 py-1 text-[11px] font-medium rounded-md bg-rose-600/20 text-rose-300 hover:bg-rose-600/30 border border-rose-500/40 whitespace-nowrap shrink-0 cursor-pointer"
                    >
                      <Square className="w-3 h-3" />
                      <span>{isThisToolQueued ? 'นำออกจากคิว' : 'ยกเลิก'}</span>
                    </button>
                  )}
                </div>
              </div>

              <div className="w-full h-2 rounded-full bg-slate-800 overflow-hidden">
                <div
                  className={`h-full rounded-full transition-all duration-300 ease-out ${
                    !isThisToolRunning && !isThisToolQueued && !isToolCancelled && !hasToolFailed
                      ? 'bg-emerald-500'
                      : hasToolFailed
                        ? 'bg-rose-500'
                        : isToolCancelled
                          ? 'bg-slate-500'
                          : 'bg-blue-500'
                  }`}
                  style={{ width: `${Math.max(0, Math.min(100, displayProgress))}%` }}
                />
              </div>

              {(isThisToolQueued || toolProgress?.message || installJob.statusMessage) && (
                <p className="text-[11px] text-slate-400 truncate">
                  {isThisToolQueued
                    ? 'รอโปรแกรมก่อนหน้าเสร็จสิ้น จะเริ่มอัตโนมัติทันทีเพื่อป้องกันไฟล์ขัดกัน'
                    : (toolProgress?.error ?? toolProgress?.message ?? installJob.statusMessage)}
                </p>
              )}

              {(toolProgress?.logs?.length ?? installJob.logs.length) > 0 && (
                <pre className="max-h-28 overflow-auto font-mono text-[11px] text-slate-300 leading-relaxed whitespace-pre-wrap">
                  {(toolProgress?.logs?.length ? toolProgress.logs : installJob.logs)
                    .slice(-8)
                    .join('\n')}
                </pre>
              )}

              {onOpenDownloads && (
                <div className="pt-1 flex justify-end">
                  <button
                    type="button"
                    onClick={onOpenDownloads}
                    className="inline-flex items-center gap-1 text-[11px] font-semibold text-blue-400 hover:text-blue-300 hover:underline cursor-pointer"
                  >
                    <span>ดูทั้งหมดในหน้าการดาวน์โหลด</span>
                    <ArrowRight className="w-3 h-3" />
                  </button>
                </div>
              )}
            </div>
          )}

        {/* Complex Installation Callout Strip (Clean all-around border, no thick left stripe) */}
        {tool.installComplexity === 'complex' && activeTab !== 'install' && (
          <div className="px-4 py-3 rounded-xl bg-amber-50/80 dark:bg-amber-950/30 border border-amber-200/80 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div className="flex items-start sm:items-center gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200">
              <Wrench className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
              <span>
                โปรแกรมนี้ต้องตั้งค่าระบบเพิ่มเติม ({installGuide.steps.length} ขั้นตอน · ใช้เวลา{' '}
                {installGuide.estimatedTime})
              </span>
            </div>
            <button
              type="button"
              onClick={() => setActiveTab('install')}
              className="inline-flex items-center gap-1.5 text-xs font-semibold text-amber-900 dark:text-amber-300 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
            >
              <span>ดูวิธีติดตั้งแบบละเอียด</span>
              <ArrowRight className="w-3.5 h-3.5" />
            </button>
          </div>
        )}

        {/* Ethical & Authorized Use Reminder for Network / Cybersecurity Tools */}
        {isCybersecurityTool(tool) && (
          <div
            data-testid="cybersecurity-legal-notice"
            className="px-4 py-3 rounded-xl bg-slate-50 dark:bg-slate-900/80 border border-slate-200/90 dark:border-slate-700/80 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5"
          >
            <div className="flex items-start sm:items-center gap-2.5 text-xs text-slate-700 dark:text-slate-300">
              <ShieldAlert className="w-4 h-4 text-amber-600 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
              <span>
                เพื่อการศึกษาเท่านั้น: ใช้เครื่องมือนี้ทดสอบเฉพาะเครื่องของตนเองหรือระบบที่ได้รับอนุญาตตาม พ.ร.บ. คอมพิวเตอร์ฯ
              </span>
            </div>
            {onOpenCompliance && (
              <button
                type="button"
                onClick={onOpenCompliance}
                className="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap shrink-0 cursor-pointer text-left sm:text-right"
              >
                อ่านข้อตกลง & ความปลอดภัย
              </button>
            )}
          </div>
        )}

        {/* One-Click CLI Install Strip */}
        <div className="p-4 rounded-xl bg-slate-50 dark:bg-slate-900/90 border border-slate-200/80 dark:border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div className="min-w-0 space-y-1">
            <p className="text-xs font-medium text-slate-500 dark:text-slate-400">
              ติดตั้งผ่าน Terminal (
              {selectedOS === 'windows' ? 'Windows PowerShell' : 'macOS Terminal · Homebrew'})
            </p>
            <code
              data-testid="quick-install-cli"
              className="block font-mono text-xs sm:text-[13px] text-slate-900 dark:text-slate-100 overflow-x-auto whitespace-nowrap"
            >
              {platform.cliCommand}
            </code>
          </div>
          <CopyButton
            text={platform.cliCommand}
            label="คัดลอกคำสั่ง"
            ariaLabel={`คัดลอกคำสั่งติดตั้ง ${tool.name}`}
            variant="solid"
          />
        </div>

        {/* Utility Action Strip */}
        <div className="flex flex-wrap items-center justify-between gap-3 pt-1 border-t border-slate-100 dark:border-slate-800/80">
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => onToggleInstalled(tool.id)}
              aria-pressed={isInstalled}
              className={`inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer ${
                isInstalled
                  ? 'bg-emerald-50 text-emerald-800 border-emerald-200 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-800'
                  : 'bg-white text-slate-700 border-slate-200 hover:bg-slate-50 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-700 dark:hover:bg-slate-800'
              }`}
            >
              <CheckCircle2 className="w-3.5 h-3.5" />
              <span>
                {isInstalled
                  ? installedVersion
                    ? `ติดตั้งแล้ว (${installedVersion})`
                    : 'ติดตั้งแล้วในเครื่อง'
                  : 'ทำเครื่องหมายว่าติดตั้งแล้ว'}
              </span>
            </button>

            <button
              type="button"
              onClick={() => onToggleFavorite(tool.id)}
              aria-pressed={isFavorite}
              className={`inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer ${
                isFavorite
                  ? 'bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/50 dark:text-blue-300 dark:border-blue-800'
                  : 'bg-white text-slate-700 border-slate-200 hover:bg-slate-50 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-700 dark:hover:bg-slate-800'
              }`}
            >
              <Bookmark className={`w-3.5 h-3.5 ${isFavorite ? 'fill-current' : ''}`} />
              <span>{isFavorite ? 'บันทึกไว้แล้ว' : 'บันทึกไว้'}</span>
            </button>

            <button
              type="button"
              onClick={() => onToggleQueue(tool.id)}
              aria-pressed={isInQueue}
              className={`inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer ${
                isInQueue
                  ? 'bg-slate-900 text-white border-slate-900 dark:bg-slate-100 dark:text-slate-900 dark:border-slate-100'
                  : 'bg-white text-slate-700 border-slate-200 hover:bg-slate-50 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-700 dark:hover:bg-slate-800'
              }`}
            >
              {isInQueue ? <Check className="w-3.5 h-3.5" /> : <Plus className="w-3.5 h-3.5" />}
              <span>{isInQueue ? 'อยู่ในสคริปต์ติดตั้งแล้ว' : 'เพิ่มลงสคริปต์ติดตั้ง'}</span>
            </button>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            <a
              href={tool.docsUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1.5 text-xs font-medium text-slate-600 hover:text-blue-600 dark:text-slate-400 dark:hover:text-blue-400 transition-colors whitespace-nowrap"
            >
              <span>เอกสารทางการ (Official Docs)</span>
              <ExternalLink className="w-3.5 h-3.5" />
            </a>

            {canNativeInstall && isInstalled && onRequestUninstallTool && (
              <div className="relative">
                <button
                  type="button"
                  data-testid="tool-detail-more-btn"
                  onClick={(e) => {
                    e.stopPropagation();
                    setIsMoreMenuOpen((prev) => !prev);
                  }}
                  aria-label={`ตัวเลือกเพิ่มเติมสำหรับ ${tool.name}`}
                  className="p-2 rounded-lg border border-slate-200 dark:border-slate-700 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                >
                  <MoreHorizontal className="w-4 h-4" />
                </button>
                {isMoreMenuOpen && (
                  <div
                    onClick={(e) => e.stopPropagation()}
                    className="absolute right-0 top-full mt-1.5 z-30 w-56 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                  >
                    {uninstallPolicy.canAutoUninstall ? (
                      <button
                        type="button"
                        data-testid="tool-detail-uninstall-action"
                        disabled={isThisToolRunning || isThisToolQueued}
                        onClick={() => {
                          setIsMoreMenuOpen(false);
                          onRequestUninstallTool(tool.id);
                        }}
                        className="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                      >
                        <Trash2 className="w-3.5 h-3.5 shrink-0" />
                        <span>ถอนการติดตั้ง</span>
                      </button>
                    ) : (
                      <div
                        title={uninstallPolicy.protectedReason}
                        className="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                      >
                        <Lock className="w-3.5 h-3.5 shrink-0" />
                        <span>ปกป้องไว้ (ยกเว้นการลบ)</span>
                      </div>
                    )}
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      </section>

      {/* 4-Tab Navigation */}
      <div
        role="tablist"
        aria-label="รายละเอียดโปรแกรม"
        className="flex items-center gap-1 border-b border-slate-200 dark:border-slate-800 overflow-x-auto"
      >
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'overview'}
          onClick={() => setActiveTab('overview')}
          className={`inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
            activeTab === 'overview'
              ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
              : 'border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200'
          }`}
        >
          <Info className="w-4 h-4" />
          <span>ภาพรวม & ดาวน์โหลด</span>
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'install'}
          onClick={() => setActiveTab('install')}
          className={`inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
            activeTab === 'install'
              ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
              : 'border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200'
          }`}
        >
          <Wrench className="w-4 h-4" />
          <span>วิธีติดตั้งแบบละเอียด</span>
          <span className="text-xs font-mono tabular-nums opacity-75">
            ({installGuide.steps.length})
          </span>
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'guide'}
          onClick={() => setActiveTab('guide')}
          className={`inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
            activeTab === 'guide'
              ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
              : 'border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200'
          }`}
        >
          <BookOpen className="w-4 h-4" />
          <span>วิธีการใช้งาน</span>
          <span className="text-xs font-mono tabular-nums opacity-75">
            ({tool.guideSteps.length})
          </span>
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'commands'}
          onClick={() => setActiveTab('commands')}
          className={`inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
            activeTab === 'commands'
              ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
              : 'border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200'
          }`}
        >
          <Terminal className="w-4 h-4" />
          <span>คำสั่ง & คีย์ลัด</span>
          <span className="text-xs font-mono tabular-nums opacity-75">
            ({tool.commands.length})
          </span>
        </button>
      </div>

      {/* Tab Panel 1: Overview & Download Details */}
      {activeTab === 'overview' && (
        <div role="tabpanel" className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          <div className="lg:col-span-2 space-y-6">
            <section className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3">
              <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                ทำไมนักเรียน IT ควรมี {tool.name}
              </h2>
              <p className="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                {tool.overview}
              </p>

              <div className="pt-3 space-y-2.5">
                <h3 className="text-xs font-semibold text-slate-500 dark:text-slate-400">
                  การใช้งานจริงในห้องเรียนและโปรเจกต์
                </h3>
                <ul className="space-y-2">
                  {tool.studentUseCases.map((useCase, index) => (
                    <li
                      key={useCase}
                      className="flex items-start gap-3 text-sm text-slate-700 dark:text-slate-200"
                    >
                      <span className="font-mono tabular-nums text-xs font-semibold text-blue-600 dark:text-blue-400 mt-0.5 shrink-0">
                        0{index + 1}.
                      </span>
                      <span>{useCase}</span>
                    </li>
                  ))}
                </ul>
              </div>
            </section>

            {tool.recommendedAddons.length > 0 && (
              <section className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4">
                <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                  ส่วนเสริมและเครื่องมือคู่กันที่แนะนำ
                </h2>
                <div className="divide-y divide-slate-100 dark:divide-slate-800">
                  {tool.recommendedAddons.map((addon) => (
                    <div key={addon.name} className="py-3 first:pt-0 last:pb-0 space-y-0.5">
                      <p className="text-sm font-semibold text-slate-900 dark:text-slate-100">
                        {addon.name}
                      </p>
                      <p className="text-xs sm:text-sm text-slate-600 dark:text-slate-400">
                        {addon.detail}
                      </p>
                    </div>
                  ))}
                </div>
              </section>
            )}
          </div>

          {/* Right Column: OS System Spec */}
          <aside className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-5 h-fit">
            <div className="flex items-center gap-2 text-slate-900 dark:text-white">
              <PlatformIcon os={selectedOS} className="w-4 h-4 text-blue-600 dark:text-blue-400" />
              <h2 className="text-sm font-semibold">
                ข้อมูลการติดตั้ง ({selectedOS === 'windows' ? 'Windows' : 'macOS'})
              </h2>
            </div>

            <dl className="space-y-4 text-sm divide-y divide-slate-100 dark:divide-slate-800">
              <div className="pt-0">
                <dt className="text-xs text-slate-500 dark:text-slate-400">ระดับความยากในการติดตั้ง</dt>
                <dd className="font-medium text-slate-900 dark:text-slate-100 mt-1">
                  {complexityInfo.label} ({installGuide.estimatedTime})
                </dd>
              </div>
              <div className="pt-3.5">
                <dt className="text-xs text-slate-500 dark:text-slate-400">รูปแบบตัวติดตั้ง</dt>
                <dd className="font-medium text-slate-900 dark:text-slate-100 mt-1">
                  {platform.installerLabel}
                </dd>
              </div>
              <div className="pt-3.5">
                <dt className="text-xs text-slate-500 dark:text-slate-400">ขนาดไฟล์โดยประมาณ</dt>
                <dd className="font-mono tabular-nums font-medium text-slate-900 dark:text-slate-100 mt-1">
                  {platform.fileSize}
                </dd>
              </div>
              <div className="pt-3.5">
                <dt className="text-xs text-slate-500 dark:text-slate-400">ความต้องการระบบ</dt>
                <dd className="text-slate-700 dark:text-slate-300 mt-1 leading-relaxed">
                  {platform.requirements}
                </dd>
              </div>
              <div className="pt-3.5">
                <dt className="text-xs text-slate-500 dark:text-slate-400">ข้อแนะนำเพิ่มเติม</dt>
                <dd className="text-slate-700 dark:text-slate-300 mt-1 leading-relaxed">
                  {platform.architectureNote}
                </dd>
              </div>
            </dl>
          </aside>
        </div>
      )}

      {/* Tab Panel 2: Detailed OS-Specific Installation Guide */}
      {activeTab === 'install' && (
        <div role="tabpanel" data-testid="detailed-install-panel" className="space-y-5">
          {/* Summary & Prerequisites Card */}
          <section className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-3 pb-4 border-b border-slate-100 dark:border-slate-800">
              <div className="flex items-center gap-2.5">
                <PlatformIcon os={selectedOS} className="w-4 h-4 text-blue-600 dark:text-blue-400" />
                <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                  คู่มือติดตั้ง {tool.name} สำหรับ {selectedOS === 'windows' ? 'Windows' : 'macOS'}
                </h2>
              </div>
              <div className="flex items-center gap-3 text-xs text-slate-500 dark:text-slate-400">
                <span className="inline-flex items-center gap-1">
                  <Clock className="w-3.5 h-3.5" />
                  <span>เวลาโดยประมาณ {installGuide.estimatedTime}</span>
                </span>
                <span aria-hidden="true">·</span>
                <span>{complexityInfo.label}</span>
              </div>
            </div>

            <div className="space-y-2.5">
              <h3 className="flex items-center gap-2 text-xs font-semibold text-slate-700 dark:text-slate-300">
                <ListChecks className="w-4 h-4 text-blue-600 dark:text-blue-400" />
                <span>สิ่งที่ต้องเตรียมก่อนเริ่มติดตั้ง (Prerequisites)</span>
              </h3>
              <ul className="space-y-2 pl-1">
                {installGuide.prerequisites.map((req) => (
                  <li
                    key={req}
                    className="flex items-start gap-2.5 text-sm text-slate-700 dark:text-slate-300"
                  >
                    <Check className="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0 mt-0.5" />
                    <span>{req}</span>
                  </li>
                ))}
              </ul>
            </div>
          </section>

          {/* Numbered Installation Steps */}
          <div className="space-y-4">
            {installGuide.steps.map((step, index) => (
              <section
                key={step.title}
                className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3.5"
              >
                <div className="flex items-start gap-3.5">
                  <span className="w-7 h-7 rounded-lg bg-blue-50 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 font-mono tabular-nums text-xs font-bold flex items-center justify-center shrink-0 mt-0.5">
                    {index + 1}
                  </span>
                  <div className="space-y-1.5 min-w-0 flex-1">
                    <h3 className="text-base font-semibold text-slate-900 dark:text-white">
                      {step.title}
                    </h3>
                    <p className="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                      {step.detail}
                    </p>
                  </div>
                </div>

                {step.command && (
                  <div className="sm:ml-10 p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <pre className="font-mono text-xs sm:text-[13px] leading-relaxed overflow-x-auto whitespace-pre-wrap break-all">
                      <code>{step.command}</code>
                    </pre>
                    <CopyButton
                      text={step.command}
                      label="คัดลอก"
                      ariaLabel={`คัดลอกคำสั่งติดตั้งขั้นที่ ${index + 1}`}
                    />
                  </div>
                )}

                {step.warning && (
                  <div className="sm:ml-10 flex items-start gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200 bg-amber-50/80 dark:bg-amber-950/35 px-4 py-3 rounded-xl border border-amber-200/80 dark:border-amber-900/70">
                    <AlertTriangle className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5" />
                    <span>
                      <strong className="font-semibold">ข้อควรระวัง: </strong>
                      {step.warning}
                    </span>
                  </div>
                )}
              </section>
            ))}
          </div>

          {/* Verify Installation Section */}
          {installGuide.verifyCommand && (
            <section className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-emerald-200 dark:border-emerald-900/70 space-y-3">
              <div className="flex items-center gap-2 text-emerald-800 dark:text-emerald-300">
                <CheckCircle2 className="w-4 h-4 shrink-0" />
                <h3 className="text-sm font-semibold">ตรวจสอบว่าการติดตั้งสำเร็จแล้ว</h3>
              </div>
              <div className="p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <pre className="font-mono text-xs sm:text-[13px] overflow-x-auto whitespace-pre-wrap break-all">
                  <code>{installGuide.verifyCommand}</code>
                </pre>
                <CopyButton
                  text={installGuide.verifyCommand}
                  label="คัดลอก"
                  ariaLabel="คัดลอกคำสั่งตรวจสอบการติดตั้ง"
                />
              </div>
              {installGuide.verifyExpected && (
                <p className="text-xs sm:text-sm text-slate-600 dark:text-slate-300">
                  <span className="font-semibold text-slate-900 dark:text-slate-100">
                    ผลลัพธ์ที่ถูกต้อง:{' '}
                  </span>
                  {installGuide.verifyExpected}
                </p>
              )}
            </section>
          )}

          {/* Troubleshooting Section */}
          {installGuide.troubleshooting && installGuide.troubleshooting.length > 0 && (
            <section className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4">
              <h3 className="text-base font-semibold text-slate-900 dark:text-white">
                ปัญหาที่พบบ่อยและวิธีแก้ไข (Troubleshooting)
              </h3>
              <div className="divide-y divide-slate-100 dark:divide-slate-800">
                {installGuide.troubleshooting.map((item) => (
                  <div key={item.problem} className="py-4 first:pt-0 last:pb-0 space-y-2.5">
                    <p className="text-sm font-semibold text-rose-700 dark:text-rose-400">
                      ปัญหา: {item.problem}
                    </p>
                    <p className="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                      <span className="font-semibold text-slate-900 dark:text-slate-100">
                        วิธีแก้:{' '}
                      </span>
                      {item.solution}
                    </p>
                    {item.command && (
                      <div className="p-3.5 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <pre className="font-mono text-xs overflow-x-auto whitespace-pre-wrap break-all">
                          <code>{item.command}</code>
                        </pre>
                        <CopyButton
                          text={item.command}
                          label="คัดลอก"
                          ariaLabel={`คัดลอกคำสั่งแก้ปัญหา ${item.problem}`}
                        />
                      </div>
                    )}
                  </div>
                ))}
              </div>
            </section>
          )}
        </div>
      )}

      {/* Tab Panel 3: Usage Guide */}
      {activeTab === 'guide' && (
        <div role="tabpanel" className="space-y-4">
          {tool.guideSteps.map((step, index) => (
            <section
              key={step.title}
              className="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3.5"
            >
              <div className="flex items-start gap-3.5">
                <span className="w-7 h-7 rounded-lg bg-blue-50 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 font-mono tabular-nums text-xs font-bold flex items-center justify-center shrink-0 mt-0.5">
                  {index + 1}
                </span>
                <div className="space-y-1.5 min-w-0 flex-1">
                  <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                    {step.title}
                  </h2>
                  <p className="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                    {step.description}
                  </p>
                </div>
              </div>

              {step.codeSnippet && (
                <div className="sm:ml-10 p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                  <pre className="font-mono text-xs sm:text-[13px] leading-relaxed overflow-x-auto whitespace-pre-wrap break-all">
                    <code>{step.codeSnippet[selectedOS]}</code>
                  </pre>
                  <CopyButton
                    text={step.codeSnippet[selectedOS]}
                    label="คัดลอก"
                    ariaLabel={`คัดลอกโค้ดขั้นตอนที่ ${index + 1}`}
                  />
                </div>
              )}

              {step.tip && (
                <p className="sm:ml-10 text-xs sm:text-sm text-slate-600 dark:text-slate-400 bg-slate-50 dark:bg-slate-900/70 px-4 py-3 rounded-xl border border-slate-200/80 dark:border-slate-800">
                  <span className="font-semibold text-slate-900 dark:text-slate-200">
                    เคล็ดลับ:{' '}
                  </span>
                  {step.tip}
                </p>
              )}
            </section>
          ))}
        </div>
      )}

      {/* Tab Panel 4: Commands & Shortcuts */}
      {activeTab === 'commands' && (
        <div role="tabpanel" className="space-y-4">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div className="relative flex-1 max-w-md">
              <Search className="w-4 h-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" />
              <label htmlFor="command-search" className="sr-only">
                ค้นหาคำสั่งใน {tool.name}
              </label>
              <input
                id="command-search"
                type="search"
                value={commandQuery}
                onChange={(e) => setCommandQuery(e.target.value)}
                placeholder={`ค้นหาคำสั่งหรือคีย์ลัดของ ${tool.name}...`}
                className="w-full pl-10 pr-4 py-2 text-sm rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 text-slate-900 dark:text-white placeholder:text-slate-400 focus:outline-none focus:border-blue-500"
              />
            </div>

            {availableGroups.length > 2 && (
              <div
                role="group"
                aria-label="กรองประเภทคำสั่ง"
                className="flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg overflow-x-auto"
              >
                {availableGroups.map((group) => (
                  <button
                    key={group}
                    type="button"
                    onClick={() => setCommandGroup(group)}
                    aria-pressed={commandGroup === group}
                    className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                      commandGroup === group
                        ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                        : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                    }`}
                  >
                    {GROUP_LABELS[group]}
                  </button>
                ))}
              </div>
            )}
          </div>

          {filteredCommands.length === 0 ? (
            <div className="p-10 text-center rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-2">
              <p className="text-sm font-medium text-slate-900 dark:text-white">
                ไม่พบคำสั่งที่ตรงกับ "{commandQuery}"
              </p>
              <button
                type="button"
                onClick={() => {
                  setCommandQuery('');
                  setCommandGroup('all');
                }}
                className="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline cursor-pointer"
              >
                ล้างตัวกรองคำสั่ง
              </button>
            </div>
          ) : (
            <div className="rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 divide-y divide-slate-200/80 dark:divide-slate-800 overflow-hidden">
              {filteredCommands.map((cmd) => (
                <div
                  key={cmd.id}
                  data-testid={`command-row-${cmd.id}`}
                  className="p-5 flex flex-col md:flex-row md:items-center justify-between gap-4 hover:bg-slate-50/70 dark:hover:bg-slate-900/40 transition-colors"
                >
                  <div className="space-y-1 min-w-0">
                    <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                      <span className="font-medium text-slate-900 dark:text-white text-sm">
                        {cmd.label}
                      </span>
                      <span aria-hidden="true">·</span>
                      <span>{GROUP_LABELS[cmd.group]}</span>
                    </div>
                    <p className="text-xs sm:text-sm text-slate-600 dark:text-slate-400">
                      {cmd.description}
                    </p>
                  </div>

                  <div className="flex items-center gap-2.5 shrink-0 max-w-full">
                    <pre className="px-3.5 py-2 rounded-lg bg-slate-100 dark:bg-slate-900 border border-slate-200/80 dark:border-slate-800 font-mono text-xs text-slate-900 dark:text-slate-100 overflow-x-auto max-w-[75vw] md:max-w-[360px]">
                      <code>{cmd.command[selectedOS]}</code>
                    </pre>
                    <CopyButton
                      text={cmd.command[selectedOS]}
                      ariaLabel={`คัดลอกคำสั่ง ${cmd.label}`}
                    />
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
