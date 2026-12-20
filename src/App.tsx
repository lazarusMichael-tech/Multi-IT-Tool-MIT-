import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ChevronRight, Menu, Moon, Search, Sun, TerminalSquare } from 'lucide-react';
import { CATEGORIES, IT_TOOLS, STARTER_PACKS } from './data/tools';
import type {
  InstallComplexity,
  InstallJobState,
  PlatformOS,
  StarterPack,
  ToolCategoryId,
} from './types/toolkit';
import {
  createIdleInstallJob,
  hasNativeDesktopInstaller,
  hasNativeDesktopScanner,
  reduceInstallProgressEvent,
  runNativeDesktopAutoScan,
  shouldTriggerFocusRescan,
} from './utils/systemCheck';
import { filterTools, getCategoryCounts, toggleIdInList } from './utils/toolkitLogic';
import { CatalogView } from './components/CatalogView';
import { ComplianceModal } from './components/ComplianceModal';
import { InstallConsentModal } from './components/InstallConsentModal';
import { ScriptBuilderModal } from './components/ScriptBuilderModal';
import { Sidebar } from './components/Sidebar';
import { SystemCheckModal } from './components/SystemCheckModal';
import { ToolDetailView } from './components/ToolDetailView';

const STORAGE_KEYS = {
  os: 'mit_platform_os',
  theme: 'mit_theme',
  favorites: 'mit_favorites',
  installed: 'mit_installed',
  installedVersions: 'mit_installed_versions',
  lastScanAt: 'mit_last_scan_at',
  queue: 'mit_install_queue',
};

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

function detectInitialOS(): PlatformOS {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEYS.os);
    if (saved === 'windows' || saved === 'macos') return saved;
  } catch {
    // ignore storage access issues
  }
  if (typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform || navigator.userAgent)) {
    return 'macos';
  }
  return 'windows';
}

function detectInitialTheme(): 'light' | 'dark' {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEYS.theme);
    if (saved === 'dark' || saved === 'light') return saved;
  } catch {
    // ignore storage access issues
  }
  return 'light';
}

export default function App() {
  const [selectedOS, setSelectedOS] = useState<PlatformOS>(detectInitialOS);
  const [theme, setTheme] = useState<'light' | 'dark'>(detectInitialTheme);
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
  const [isMobileSidebarOpen, setIsMobileSidebarOpen] = useState(false);
  const [isScriptModalOpen, setIsScriptModalOpen] = useState(false);
  const [isSystemCheckOpen, setIsSystemCheckOpen] = useState(false);
  const [isComplianceModalOpen, setIsComplianceModalOpen] = useState(false);
  const [pendingInstallToolIds, setPendingInstallToolIds] = useState<string[] | null>(null);
  const [isAutoScanning, setIsAutoScanning] = useState(false);
  const [installJob, setInstallJob] = useState<InstallJobState>(createIdleInstallJob);

  const searchInputRef = useRef<HTMLInputElement>(null);
  const lastAutoScanMsRef = useRef<number | null>(null);
  const isScanningRef = useRef(false);

  const allToolIds = useMemo(() => IT_TOOLS.map((tool) => tool.id), []);
  const canNativeInstall = hasNativeDesktopInstaller();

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
          setSelectedOS(outcome.result.detectedOS);
        }
        return { ok: true, count: outcome.result.installedIds.length };
      }
      return { ok: false, error: outcome.error };
    } finally {
      isScanningRef.current = false;
      setIsAutoScanning(false);
    }
  }, [allToolIds]);

  // Subscribe to native Desktop install progress stream
  useEffect(() => {
    if (!window.mitDesktop?.onInstallProgress) return;
    const unsubscribe = window.mitDesktop.onInstallProgress((event) => {
      setInstallJob((prev) => reduceInstallProgressEvent(prev, event));
    });
    return () => {
      unsubscribe?.();
    };
  }, []);

  const runNativeInstall = useCallback(
    async (toolIds: string[]) => {
      if (!hasNativeDesktopInstaller() || toolIds.length === 0) return;
      const uniqueIds = Array.from(new Set(toolIds));

      setInstallJob({
        isRunning: true,
        targetToolIds: uniqueIds,
        currentToolId: uniqueIds[0],
        currentIndex: 1,
        total: uniqueIds.length,
        completedIds: [],
        failed: [],
        statusMessage: `กำลังเตรียมติดตั้ง ${uniqueIds.length} โปรแกรม...`,
        logs: [],
        finished: false,
        cancelled: false,
      });

      try {
        const result =
          uniqueIds.length === 1 && window.mitDesktop?.installTool
            ? await window.mitDesktop.installTool(uniqueIds[0])
            : await window.mitDesktop!.installBatch!(uniqueIds);

        setInstallJob((prev) => ({
          ...prev,
          isRunning: false,
          finished: true,
          cancelled: Boolean(result.cancelled),
          completedIds: Array.from(new Set([...prev.completedIds, ...(result.installed ?? [])])),
          failed: result.failed?.length ? result.failed : prev.failed,
          statusMessage: result.cancelled
            ? 'ยกเลิกการติดตั้งแล้ว'
            : result.ok
              ? `ติดตั้งสำเร็จ ${result.installed.length}/${uniqueIds.length} โปรแกรม — กำลังอัปเดตสถานะเครื่อง...`
              : result.error || `ติดตั้งเสร็จสิ้น (สำเร็จ ${result.installed.length}, ไม่สำเร็จ ${result.failed.length})`,
        }));
      } catch {
        setInstallJob((prev) => ({
          ...prev,
          isRunning: false,
          finished: true,
          statusMessage: 'เกิดข้อผิดพลาดระหว่างสั่งติดตั้งผ่าน Desktop Bridge',
        }));
      }

      // Immediately refresh installed status & versions after native install finishes
      await triggerNativeScan();
    },
    [triggerNativeScan]
  );

  const handleCancelNativeInstall = useCallback(() => {
    void window.mitDesktop?.cancelInstall?.();
  }, []);

  const requestNativeInstall = useCallback((toolIds: string[]) => {
    if (!hasNativeDesktopInstaller() || toolIds.length === 0) return;
    const uniqueValidIds = Array.from(new Set(toolIds)).filter((id) =>
      IT_TOOLS.some((tool) => tool.id === id)
    );
    if (uniqueValidIds.length === 0) return;
    setPendingInstallToolIds(uniqueValidIds);
  }, []);

  const handleConfirmNativeInstall = useCallback(
    (confirmedIds: string[]) => {
      setPendingInstallToolIds(null);
      void runNativeInstall(confirmedIds);
    },
    [runNativeInstall]
  );

  // Desktop Auto-Scan: automatically scan on launch and re-scan on window focus (with cooldown)
  useEffect(() => {
    if (!hasNativeDesktopScanner()) return;

    void triggerNativeScan();

    const handleWindowFocus = () => {
      if (shouldTriggerFocusRescan(lastAutoScanMsRef.current, Date.now())) {
        void triggerNativeScan();
      }
    };

    window.addEventListener('focus', handleWindowFocus);
    return () => window.removeEventListener('focus', handleWindowFocus);
  }, [triggerNativeScan]);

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
        if (isComplianceModalOpen) {
          setIsComplianceModalOpen(false);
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
  }, [isScriptModalOpen, isSystemCheckOpen, isComplianceModalOpen, pendingInstallToolIds]);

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

  const currentCategoryLabel =
    CATEGORIES.find((c) => c.id === activeCategory)?.label ?? 'โปรแกรมทั้งหมด';

  const handleSelectCategory = (category: ToolCategoryId) => {
    setActiveCategory(category);
    setSelectedToolId(null);
  };

  const handleSelectTool = (toolId: string) => {
    setSelectedToolId(toolId);
    window.scrollTo({ top: 0, behavior: 'smooth' });
  };

  const handleSearchChange = (value: string) => {
    setSearchQuery(value);
    if (value.trim()) {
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
        categoryCounts={categoryCounts}
        selectedOS={selectedOS}
        installedCount={installedIds.length}
        totalToolsCount={IT_TOOLS.length}
        queueCount={queueIds.length}
        isAutoScanning={isAutoScanning}
        isOpenMobile={isMobileSidebarOpen}
        onSelectCategory={handleSelectCategory}
        onSelectOS={setSelectedOS}
        onOpenScriptBuilder={() => setIsScriptModalOpen(true)}
        onOpenSystemCheck={() => setIsSystemCheckOpen(true)}
        onOpenCompliance={() => setIsComplianceModalOpen(true)}
        onCloseMobile={() => setIsMobileSidebarOpen(false)}
        onResetHome={() => {
          setActiveCategory('all');
          setComplexityFilter('all');
          setSelectedToolId(null);
          setSearchQuery('');
        }}
      />

      {/* Main Content Shell */}
      <div className="flex-1 min-w-0 flex flex-col">
        {/* Top Workspace Bar */}
        <header className="h-16 sticky top-0 z-30 bg-white/95 dark:bg-[#111827]/95 backdrop-blur-xs border-b border-slate-200 dark:border-slate-800 px-4 sm:px-6 flex items-center justify-between gap-4">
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
                    {selectedTool.categoryLabel}
                  </button>
                  <ChevronRight
                    className="hidden sm:inline w-4 h-4 text-slate-400 shrink-0"
                    aria-hidden="true"
                  />
                  <span className="font-medium text-slate-900 dark:text-white truncate">
                    {selectedTool.name}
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

          {/* Right: Global Search + Theme + Batch Script Action */}
          <div className="flex items-center gap-2 sm:gap-2.5 flex-1 sm:flex-initial justify-end min-w-0">
            <div className="relative flex-1 max-w-[215px] sm:flex-initial sm:w-64 md:w-72">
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
              onClick={() => setTheme((prev) => (prev === 'light' ? 'dark' : 'light'))}
              aria-label={theme === 'light' ? 'เปลี่ยนเป็นโหมดมืด' : 'เปลี่ยนเป็นโหมดสว่าง'}
              className="p-2 rounded-lg text-slate-600 hover:text-slate-900 hover:bg-slate-100 dark:text-slate-300 dark:hover:text-white dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
            >
              {theme === 'light' ? <Moon className="w-4 h-4" /> : <Sun className="w-4 h-4" />}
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
              isInQueue={queueIds.includes(selectedTool.id)}
              canNativeInstall={canNativeInstall}
              installJob={installJob}
              onBack={() => setSelectedToolId(null)}
              onSelectOS={setSelectedOS}
              onToggleFavorite={(id) => setFavorites((prev) => toggleIdInList(prev, id))}
              onToggleInstalled={(id) => setInstalledIds((prev) => toggleIdInList(prev, id))}
              onToggleQueue={(id) => setQueueIds((prev) => toggleIdInList(prev, id))}
              onNativeInstallTool={(id) => requestNativeInstall([id])}
              onCancelInstall={handleCancelNativeInstall}
              onOpenCompliance={() => setIsComplianceModalOpen(true)}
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
        queuedTools={queuedTools}
        starterPacks={STARTER_PACKS}
        canNativeInstall={canNativeInstall}
        installJob={installJob}
        onClose={() => setIsScriptModalOpen(false)}
        onSelectOS={setSelectedOS}
        onRemoveFromQueue={(id) => setQueueIds((prev) => prev.filter((item) => item !== id))}
        onClearQueue={() => setQueueIds([])}
        onApplyStarterPack={(pack) => setQueueIds(pack.toolIds)}
        onNativeInstallBatch={(ids) => requestNativeInstall(ids)}
        onCancelInstall={handleCancelNativeInstall}
      />

      <SystemCheckModal
        isOpen={isSystemCheckOpen}
        selectedOS={selectedOS}
        tools={IT_TOOLS}
        installedIds={installedIds}
        installedVersions={installedVersions}
        lastScannedAt={lastScannedAt}
        isAutoScanning={isAutoScanning}
        onClose={() => setIsSystemCheckOpen(false)}
        onSelectOS={setSelectedOS}
        onRunNativeScan={triggerNativeScan}
        onApplyScanResult={({ installedIds: nextIds, versions, scannedAt, detectedOS }) => {
          setInstalledIds(nextIds);
          setInstalledVersions(versions);
          setLastScannedAt(scannedAt);
          if (detectedOS) {
            setSelectedOS(detectedOS);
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
        selectedOS={selectedOS}
        onCancel={() => setPendingInstallToolIds(null)}
        onConfirm={handleConfirmNativeInstall}
        onOpenCompliance={() => setIsComplianceModalOpen(true)}
      />

      <ComplianceModal
        isOpen={isComplianceModalOpen}
        onClose={() => setIsComplianceModalOpen(false)}
      />
    </div>
  );
}
