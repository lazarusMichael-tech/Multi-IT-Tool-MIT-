import {
  AlertTriangle,
  BarChart3,
  Bookmark,
  CloudDownload,
  Code2,
  Database,
  Disc3,
  Globe,
  HardDrive,
  Layers,
  Loader2,
  MonitorCheck,
  Palette,
  RefreshCw,
  Shield,
  ShieldCheck,
  TerminalSquare,
  X,
} from 'lucide-react';
import type {
  CategoryMeta,
  DetectedHostOS,
  InstallJobState,
  PlatformOS,
  ToolCategoryId,
} from '../types/toolkit';
import { getOSDisplayName, isOSMismatched } from '../utils/installProgress';
import { MitBrandMark, PlatformIcon } from './ToolEmblem';

interface SidebarProps {
  categories: CategoryMeta[];
  activeCategory: ToolCategoryId;
  activeView: 'catalog' | 'downloads';
  categoryCounts: Record<ToolCategoryId, number>;
  selectedOS: PlatformOS;
  hostOS: DetectedHostOS;
  installedCount: number;
  totalToolsCount: number;
  queueCount: number;
  installJob: InstallJobState;
  downloadHistoryCount: number;
  availableUpdatesCount?: number;
  isCheckingUpdates?: boolean;
  isAutoScanning?: boolean;
  isOpenMobile: boolean;
  onSelectCategory: (category: ToolCategoryId) => void;
  onSelectOS: (os: PlatformOS) => void;
  onSwitchToHostOS: () => void;
  onOpenDownloads: () => void;
  onOpenScriptBuilder: () => void;
  onOpenSystemCheck: () => void;
  onOpenCompliance: () => void;
  onCloseMobile: () => void;
  onResetHome: () => void;
}

const CATEGORY_ICONS: Record<ToolCategoryId, typeof Layers> = {
  all: Layers,
  'code-ide': Code2,
  'web-runtime': Globe,
  'database-devops': Database,
  'network-security': Shield,
  'virtualization-linux': HardDrive,
  'os-boot': Disc3,
  'data-ai': BarChart3,
  'design-docs': Palette,
  favorites: Bookmark,
};

export function Sidebar({
  categories,
  activeCategory,
  activeView,
  categoryCounts,
  selectedOS,
  hostOS,
  installedCount,
  totalToolsCount,
  queueCount,
  installJob,
  downloadHistoryCount,
  availableUpdatesCount = 0,
  isCheckingUpdates = false,
  isAutoScanning = false,
  isOpenMobile,
  onSelectCategory,
  onSelectOS,
  onSwitchToHostOS,
  onOpenDownloads,
  onOpenScriptBuilder,
  onOpenSystemCheck,
  onOpenCompliance,
  onCloseMobile,
  onResetHome,
}: SidebarProps) {
  const osMismatch = isOSMismatched(selectedOS, hostOS);
  const hostLabel = getOSDisplayName(hostOS);
  const canSwitchHost = hostOS === 'windows' || hostOS === 'macos';
  const downloadsBadgeCount =
    installJob.isRunning
      ? installJob.targetToolIds.length
      : queueCount > 0
        ? queueCount
        : downloadHistoryCount;

  const sidebarBody = (
    <div className="flex flex-col h-full bg-white dark:bg-[#111827] border-r border-slate-200 dark:border-slate-800">
      {/* App Brand */}
      <div className="h-14 px-5 flex items-center justify-between border-b border-slate-200/80 dark:border-slate-800 shrink-0">
        <button
          type="button"
          onClick={() => {
            onResetHome();
            onCloseMobile();
          }}
          className="flex items-center gap-2.5 text-left cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600 rounded-lg"
        >
          <MitBrandMark className="w-8 h-8 shrink-0" />
          <span className="text-[15px] font-bold tracking-tight text-slate-900 dark:text-white whitespace-nowrap">
            Multi IT Tool
          </span>
        </button>

        <button
          type="button"
          onClick={onCloseMobile}
          aria-label="ปิดเมนูด้านข้าง"
          className="lg:hidden p-2 -mr-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg cursor-pointer"
        >
          <X className="w-5 h-5" />
        </button>
      </div>

      {/* Platform Switcher */}
      <div className="px-4 py-3 border-b border-slate-200/80 dark:border-slate-800">
        <p className="text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">
          ระบบปฏิบัติการที่ใช้งาน
        </p>
        <div
          role="group"
          aria-label="เลือกระบบปฏิบัติการ"
          className="grid grid-cols-2 gap-1 p-1 bg-slate-100 dark:bg-slate-800/90 rounded-lg"
        >
          <button
            type="button"
            onClick={() => onSelectOS('windows')}
            aria-pressed={selectedOS === 'windows'}
            className={`flex items-center justify-center gap-1.5 py-1.5 px-2.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 ${
              selectedOS === 'windows'
                ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100'
            }`}
          >
            <PlatformIcon os="windows" className="w-3.5 h-3.5 shrink-0" />
            <span>Windows</span>
          </button>
          <button
            type="button"
            onClick={() => onSelectOS('macos')}
            aria-pressed={selectedOS === 'macos'}
            className={`flex items-center justify-center gap-1.5 py-1.5 px-2.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 ${
              selectedOS === 'macos'
                ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100'
            }`}
          >
            <PlatformIcon os="macos" className="w-3.5 h-3.5 shrink-0" />
            <span>macOS</span>
          </button>
        </div>
        {osMismatch && (
          <div
            data-testid="sidebar-os-mismatch-banner"
            className="mt-2.5 px-2.5 py-1.5 rounded-lg bg-amber-50 dark:bg-amber-950/40 border border-amber-200 dark:border-amber-900/70 flex items-center justify-between gap-2 text-[11px] text-amber-900 dark:text-amber-200"
          >
            <span className="flex items-center gap-1.5 min-w-0 truncate">
              <AlertTriangle className="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0" />
              <span className="truncate">เครื่องนี้คือ {hostLabel}</span>
            </span>
            {canSwitchHost && (
              <button
                type="button"
                onClick={onSwitchToHostOS}
                className="font-semibold text-amber-800 dark:text-amber-300 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
              >
                สลับกลับ
              </button>
            )}
          </div>
        )}
      </div>

      {/* Category Navigation */}
      <nav aria-label="หมวดหมู่เครื่องมือ" className="flex-1 overflow-y-auto px-3 py-3 space-y-0.5">
        <p className="px-2.5 pb-1 text-xs font-medium text-slate-500 dark:text-slate-400">
          คลังโปรแกรม
        </p>
        {categories.map((cat) => {
          const Icon = CATEGORY_ICONS[cat.id];
          const isActive = activeView === 'catalog' && activeCategory === cat.id;
          return (
            <button
              key={cat.id}
              type="button"
              onClick={() => {
                onSelectCategory(cat.id);
                onCloseMobile();
              }}
              aria-current={isActive ? 'page' : undefined}
              className={`w-full flex items-center justify-between gap-2 px-2.5 py-2 text-sm font-medium rounded-lg transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 ${
                isActive
                  ? 'bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300'
                  : 'text-slate-700 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-300 dark:hover:bg-slate-800/70 dark:hover:text-white'
              }`}
            >
              <span className="flex items-center gap-2.5 min-w-0">
                <Icon
                  className={`w-4 h-4 shrink-0 ${
                    isActive
                      ? 'text-blue-600 dark:text-blue-400'
                      : 'text-slate-400 dark:text-slate-500'
                  }`}
                />
                <span className="truncate">{cat.label}</span>
              </span>
              <span
                className={`text-xs font-mono tabular-nums shrink-0 ${
                  isActive
                    ? 'text-blue-700 dark:text-blue-300 font-semibold'
                    : 'text-slate-400 dark:text-slate-500'
                }`}
              >
                {categoryCounts[cat.id]}
              </span>
            </button>
          );
        })}
      </nav>

      {/* Bottom Workspace Utilities */}
      <div className="px-4 py-3 border-t border-slate-200/80 dark:border-slate-800 space-y-2 shrink-0">
        <button
          type="button"
          data-testid="sidebar-downloads-btn"
          onClick={() => {
            onOpenDownloads();
            onCloseMobile();
          }}
          aria-current={activeView === 'downloads' ? 'page' : undefined}
          className={`relative w-full overflow-hidden flex items-center justify-between gap-2 px-3 py-2.5 text-xs font-semibold rounded-lg border transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600 ${
            activeView === 'downloads'
              ? 'bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800'
              : 'bg-slate-50 hover:bg-slate-100 dark:bg-slate-800/70 dark:hover:bg-slate-800 border-slate-200 dark:border-slate-700/80 text-slate-800 dark:text-slate-100'
          }`}
        >
          <span className="flex items-center gap-2 whitespace-nowrap min-w-0">
            {installJob.isRunning ? (
              <Loader2 className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 animate-spin" />
            ) : (
              <CloudDownload
                className={`w-4 h-4 shrink-0 ${
                  activeView === 'downloads'
                    ? 'text-blue-600 dark:text-blue-400'
                    : 'text-slate-600 dark:text-slate-300'
                }`}
              />
            )}
            <span className="truncate">การดาวน์โหลด</span>
          </span>
          {installJob.isRunning ? (
            <span className="font-mono tabular-nums font-bold text-blue-700 dark:text-blue-300 shrink-0">
              {installJob.overallProgress}%
            </span>
          ) : availableUpdatesCount > 0 ? (
            <span className="font-mono tabular-nums text-[11px] font-semibold px-1.5 py-0.5 rounded bg-blue-600 text-white shrink-0">
              อัปเดต {availableUpdatesCount}
            </span>
          ) : isCheckingUpdates ? (
            <RefreshCw className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0 animate-spin" />
          ) : downloadsBadgeCount > 0 ? (
            <span className="font-mono tabular-nums text-[11px] font-semibold px-1.5 py-0.5 rounded bg-slate-200/80 dark:bg-slate-700 text-slate-700 dark:text-slate-200 shrink-0">
              {downloadsBadgeCount}
            </span>
          ) : null}
          {installJob.isRunning && (
            <span
              className="absolute bottom-0 left-0 h-1 bg-blue-600 dark:bg-blue-400 transition-all duration-300 ease-out"
              style={{ width: `${Math.max(4, Math.min(100, installJob.overallProgress))}%` }}
              aria-hidden="true"
            />
          )}
        </button>

        <button
          type="button"
          onClick={() => {
            onOpenSystemCheck();
            onCloseMobile();
          }}
          className="w-full flex items-center justify-between gap-2 px-3 py-2 text-xs font-medium rounded-lg bg-slate-50 hover:bg-slate-100 dark:bg-slate-800/70 dark:hover:bg-slate-800 border border-slate-200 dark:border-slate-700/80 text-slate-700 dark:text-slate-200 transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
        >
          <span className="flex items-center gap-2 whitespace-nowrap min-w-0">
            {isAutoScanning ? (
              <RefreshCw className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0 animate-spin" />
            ) : (
              <MonitorCheck className="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400 shrink-0" />
            )}
            <span className="truncate">
              {isAutoScanning ? 'กำลังสแกนเครื่อง...' : 'สแกนเช็กเครื่อง'}
            </span>
          </span>
          <span
            data-testid="sidebar-installed-count"
            className="font-mono tabular-nums font-semibold text-slate-900 dark:text-slate-100 shrink-0"
          >
            {installedCount}/{totalToolsCount}
          </span>
        </button>

        <button
          type="button"
          onClick={() => {
            onOpenScriptBuilder();
            onCloseMobile();
          }}
          className="w-full flex items-center justify-between gap-2 px-3.5 py-2.5 text-xs font-semibold rounded-lg bg-slate-900 text-white hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-500 transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
        >
          <span className="flex items-center gap-2 whitespace-nowrap">
            <TerminalSquare className="w-4 h-4 shrink-0" />
            <span>สร้างสคริปต์ติดตั้ง</span>
          </span>
          <span className="font-mono tabular-nums text-slate-300 dark:text-blue-100">
            {queueCount}
          </span>
        </button>

        <button
          type="button"
          data-testid="sidebar-compliance-btn"
          onClick={() => {
            onOpenCompliance();
            onCloseMobile();
          }}
          className="w-full flex items-center justify-center gap-1.5 py-1.5 text-[11px] font-medium text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100 transition-colors cursor-pointer rounded-md focus-visible:outline-2 focus-visible:outline-blue-600"
        >
          <ShieldCheck className="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400 shrink-0" />
          <span>ความปลอดภัย & ข้อตกลง (PDPA)</span>
        </button>
      </div>
    </div>
  );

  return (
    <>
      {/* Desktop Fixed Sidebar */}
      <aside className="hidden lg:block w-[264px] shrink-0 h-screen sticky top-0">
        {sidebarBody}
      </aside>

      {/* Mobile Drawer */}
      {isOpenMobile && (
        <div className="fixed inset-0 z-50 lg:hidden flex">
          <div
            className="fixed inset-0 bg-slate-950/45 backdrop-blur-[1px]"
            onClick={onCloseMobile}
            aria-hidden="true"
          />
          <div className="relative w-[280px] max-w-[85vw] h-full shadow-xl z-10">
            {sidebarBody}
          </div>
        </div>
      )}
    </>
  );
}
