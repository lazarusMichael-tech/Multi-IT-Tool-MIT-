import {
  ArrowRight,
  Bookmark,
  Check,
  CheckCircle2,
  Layers,
  Plus,
  SearchX,
  TerminalSquare,
  Wrench,
} from 'lucide-react';
import { COMPLEXITY_META } from '../data/categories';
import type {
  InstallComplexity,
  ITTool,
  PlatformOS,
  StarterPack,
  ToolUpdateInfo,
} from '../types/toolkit';
import { getPlatformDownload } from '../utils/toolkitLogic';
import { PlatformIcon, ToolEmblem } from './ToolEmblem';

interface CatalogViewProps {
  categoryLabel: string;
  tools: ITTool[];
  starterPacks: StarterPack[];
  selectedOS: PlatformOS;
  searchQuery: string;
  complexityFilter: 'all' | InstallComplexity;
  favorites: string[];
  installedIds: string[];
  installedVersions: Record<string, string>;
  availableUpdates?: Record<string, ToolUpdateInfo>;
  queueIds: string[];
  onSelectTool: (toolId: string) => void;
  onSelectComplexity: (value: 'all' | InstallComplexity) => void;
  onToggleFavorite: (toolId: string) => void;
  onToggleQueue: (toolId: string) => void;
  onApplyStarterPack: (pack: StarterPack) => void;
  onOpenScriptBuilder: () => void;
  onClearSearch: () => void;
}

const COMPLEXITY_FILTERS: { id: 'all' | InstallComplexity; label: string }[] = [
  { id: 'all', label: 'ทุกระดับการติดตั้ง' },
  { id: 'easy', label: 'ติดตั้งง่าย' },
  { id: 'moderate', label: 'ตั้งค่าเพิ่มเล็กน้อย' },
  { id: 'complex', label: 'ติดตั้งซับซ้อน (มีคู่มือละเอียด)' },
];

export function CatalogView({
  categoryLabel,
  tools,
  starterPacks,
  selectedOS,
  searchQuery,
  complexityFilter,
  favorites,
  installedIds,
  installedVersions,
  availableUpdates = {},
  queueIds,
  onSelectTool,
  onSelectComplexity,
  onToggleFavorite,
  onToggleQueue,
  onApplyStarterPack,
  onOpenScriptBuilder,
  onClearSearch,
}: CatalogViewProps) {
  const showStarterPacks =
    !searchQuery.trim() && categoryLabel === 'โปรแกรมทั้งหมด' && complexityFilter === 'all';
  const featuredPacks = starterPacks.slice(0, 3);

  return (
    <div className="max-w-6xl mx-auto px-5 sm:px-8 py-7 space-y-7">
      {/* Section Header */}
      <div className="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-5 border-b border-slate-200 dark:border-slate-800">
        <div className="space-y-1.5">
          <h1 className="text-2xl sm:text-[28px] font-bold tracking-tight text-slate-900 dark:text-white">
            {searchQuery.trim() ? `ผลการค้นหา "${searchQuery.trim()}"` : categoryLabel}
          </h1>
          <p className="text-sm text-slate-600 dark:text-slate-400">
            รวมโปรแกรมจำเป็นสำหรับนักเรียน IT พร้อมคู่มือติดตั้งละเอียด วิธีใช้งาน และคำสั่งสำหรับ{' '}
            <span className="font-semibold text-slate-900 dark:text-slate-200">
              {selectedOS === 'windows' ? 'Windows (winget / .exe)' : 'macOS (Homebrew / .dmg)'}
            </span>
          </p>
        </div>

        <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 shrink-0">
          <PlatformIcon os={selectedOS} className="w-3.5 h-3.5 text-slate-700 dark:text-slate-300" />
          <span>{selectedOS === 'windows' ? 'โหมด Windows' : 'โหมด macOS'}</span>
          <span aria-hidden="true">·</span>
          <span className="font-mono tabular-nums">{tools.length} โปรแกรม</span>
        </div>
      </div>

      {/* Starter Packs Strip */}
      {showStarterPacks && (
        <section aria-labelledby="starter-packs-heading" className="space-y-3">
          <div className="flex items-center justify-between gap-4">
            <h2
              id="starter-packs-heading"
              className="text-sm font-semibold text-slate-900 dark:text-slate-100"
            >
              ชุดติดตั้งด่วนตามสายการเรียน (Starter Packs)
            </h2>
            <button
              type="button"
              onClick={onOpenScriptBuilder}
              className="text-xs font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap cursor-pointer"
            >
              ดูทั้งหมด {starterPacks.length} ชุด →
            </button>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
            {featuredPacks.map((pack) => (
              <button
                key={pack.id}
                type="button"
                onClick={() => onApplyStarterPack(pack)}
                className="group text-left p-4 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 hover:border-blue-400 dark:hover:border-blue-500 transition-colors duration-150 cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 flex flex-col justify-between gap-3"
              >
                <div className="space-y-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-sm font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors">
                      {pack.name}
                    </span>
                    <TerminalSquare className="w-4 h-4 text-slate-400 group-hover:text-blue-600 dark:group-hover:text-blue-400 shrink-0 transition-colors" />
                  </div>
                  <p className="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                    {pack.subtitle}
                  </p>
                </div>
                <div className="flex items-center justify-between text-xs text-slate-500 dark:text-slate-400 pt-2 border-t border-slate-100 dark:border-slate-800/80">
                  <span className="font-mono tabular-nums">{pack.toolIds.length} โปรแกรม</span>
                  <span className="font-medium text-blue-600 dark:text-blue-400 flex items-center gap-1">
                    เปิดสคริปต์ติดตั้ง
                    <ArrowRight className="w-3.5 h-3.5 transition-transform group-hover:translate-x-0.5" />
                  </span>
                </div>
              </button>
            ))}
          </div>
        </section>
      )}

      {/* Install Complexity Segmented Filter */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div
          role="group"
          aria-label="กรองตามระดับความซับซ้อนในการติดตั้ง"
          className="inline-flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg overflow-x-auto max-w-full"
        >
          {COMPLEXITY_FILTERS.map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => onSelectComplexity(item.id)}
              aria-pressed={complexityFilter === item.id}
              className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                complexityFilter === item.id
                  ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                  : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
              }`}
            >
              {item.label}
            </button>
          ))}
        </div>

        <span className="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums">
          แสดง {tools.length} รายการ
        </span>
      </div>

      {/* Tool Grid or Empty State */}
      {tools.length === 0 ? (
        <div
          data-testid="empty-catalog-state"
          className="py-16 px-6 text-center rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4"
        >
          <div className="w-12 h-12 mx-auto rounded-xl bg-slate-100 dark:bg-slate-800 flex items-center justify-center text-slate-500 dark:text-slate-400">
            {categoryLabel === 'รายการที่บันทึกไว้' && !searchQuery.trim() ? (
              <Layers className="w-6 h-6" />
            ) : (
              <SearchX className="w-6 h-6" />
            )}
          </div>
          <div className="space-y-1 max-w-md mx-auto">
            <h2 className="text-base font-semibold text-slate-900 dark:text-white">
              {categoryLabel === 'รายการที่บันทึกไว้' && !searchQuery.trim()
                ? 'ยังไม่มีโปรแกรมที่บันทึกไว้'
                : 'ไม่พบโปรแกรมหรือคำสั่งที่ตรงกับเงื่อนไข'}
            </h2>
            <p className="text-sm text-slate-600 dark:text-slate-400">
              {categoryLabel === 'รายการที่บันทึกไว้' && !searchQuery.trim()
                ? 'กดไอคอนบุ๊กมาร์กบนโปรแกรมที่ใช้บ่อย เพื่อกลับมาเปิดดูคำสั่งและดาวน์โหลดได้เร็วขึ้น'
                : 'ลองล้างตัวกรองหรือค้นหาด้วยชื่อโปรแกรม เช่น Docker, Flutter, Burp Suite, XAMPP'}
            </p>
          </div>
          <button
            type="button"
            onClick={onClearSearch}
            className="inline-flex items-center justify-center px-4 py-2 text-sm font-medium rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer"
          >
            แสดงโปรแกรมทั้งหมด
          </button>
        </div>
      ) : (
        <section aria-label="รายการโปรแกรม">
          <div
            data-testid="tool-grid"
            className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4"
          >
            {tools.map((tool) => {
              const platform = getPlatformDownload(tool, selectedOS);
              const isFavorite = favorites.includes(tool.id);
              const isInstalled = installedIds.includes(tool.id);
              const isInQueue = queueIds.includes(tool.id);
              const installStepsCount = tool.detailedInstall[selectedOS].steps.length;
              const complexityInfo = COMPLEXITY_META[tool.installComplexity];

              return (
                <article
                  key={tool.id}
                  data-testid={`tool-card-${tool.id}`}
                  className="group relative flex flex-col justify-between p-5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 hover:border-slate-300 dark:hover:border-slate-700 transition-colors duration-150"
                >
                  <div className="space-y-3.5">
                    {/* Top Row: Real Official App Logo + Title + Bookmark */}
                    <div className="flex items-start justify-between gap-3">
                      <button
                        type="button"
                        onClick={() => onSelectTool(tool.id)}
                        className="flex items-center gap-3.5 text-left min-w-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 rounded-lg"
                      >
                        <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} />
                        <div className="min-w-0">
                          <h3 className="text-[15px] font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors truncate">
                            {tool.name}
                          </h3>
                          <p className="text-xs text-slate-500 dark:text-slate-400 truncate mt-0.5">
                            {tool.categoryLabel} · {platform.fileSize}
                          </p>
                        </div>
                      </button>

                      <button
                        type="button"
                        onClick={() => onToggleFavorite(tool.id)}
                        aria-label={
                          isFavorite
                            ? `นำ ${tool.name} ออกจากรายการที่บันทึกไว้`
                            : `บันทึก ${tool.name} ไว้ในรายการโปรด`
                        }
                        aria-pressed={isFavorite}
                        className={`p-2 -mr-1.5 -mt-1 rounded-lg transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 ${
                          isFavorite
                            ? 'text-blue-600 dark:text-blue-400 bg-blue-50 dark:bg-blue-950/50'
                            : 'text-slate-400 hover:text-slate-700 dark:hover:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800'
                        }`}
                      >
                        <Bookmark className={`w-4 h-4 ${isFavorite ? 'fill-current' : ''}`} />
                      </button>
                    </div>

                    {/* Description */}
                    <p className="text-[13px] text-slate-600 dark:text-slate-300 leading-relaxed line-clamp-2">
                      {tool.shortDesc}
                    </p>

                    {/* Clean Unboxed Metadata Line */}
                    <div className="flex items-center flex-wrap gap-x-2 gap-y-1 text-xs text-slate-500 dark:text-slate-400">
                      {tool.installComplexity === 'complex' ? (
                        <span className="inline-flex items-center gap-1 text-amber-700 dark:text-amber-400 font-medium">
                          <Wrench className="w-3.5 h-3.5 shrink-0" />
                          <span>{complexityInfo.shortLabel}</span>
                          <span className="font-mono tabular-nums">({installStepsCount} ขั้น)</span>
                        </span>
                      ) : (
                        <span>{complexityInfo.shortLabel}</span>
                      )}
                      <span aria-hidden="true">·</span>
                      <span className="font-mono tabular-nums">{tool.commands.length} คำสั่ง</span>
                      {tool.supportedOS && tool.supportedOS.length === 1 && (
                        <>
                          <span aria-hidden="true">·</span>
                          <span className="text-slate-600 dark:text-slate-300 font-medium">
                            เฉพาะ {tool.supportedOS[0] === 'macos' ? 'macOS' : 'Windows'}
                          </span>
                        </>
                      )}
                      {isInstalled && (
                        <>
                          <span aria-hidden="true">·</span>
                          <span className="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium">
                            <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                            <span>
                              ติดตั้งแล้ว
                              {installedVersions[tool.id] ? (
                                <span className="font-mono tabular-nums ml-1">
                                  {installedVersions[tool.id]}
                                </span>
                              ) : null}
                            </span>
                          </span>
                          {availableUpdates[tool.id] && (
                            <span className="inline-flex items-center px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold">
                              มีอัปเดต
                            </span>
                          )}
                        </>
                      )}
                    </div>
                  </div>

                  {/* Card Footer Actions */}
                  <div className="mt-5 pt-3.5 border-t border-slate-100 dark:border-slate-800/90 flex items-center justify-between gap-2">
                    <button
                      type="button"
                      onClick={() => onToggleQueue(tool.id)}
                      aria-label={
                        isInQueue
                          ? `นำ ${tool.name} ออกจากคิวสคริปต์ติดตั้ง`
                          : `เพิ่ม ${tool.name} เข้าคิวสคริปต์ติดตั้ง`
                      }
                      aria-pressed={isInQueue}
                      className={`inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 ${
                        isInQueue
                          ? 'bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300'
                          : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-slate-100'
                      }`}
                    >
                      {isInQueue ? <Check className="w-3.5 h-3.5" /> : <Plus className="w-3.5 h-3.5" />}
                      <span>{isInQueue ? 'อยู่ในคิวแล้ว' : 'เพิ่มลงสคริปต์'}</span>
                    </button>

                    <button
                      type="button"
                      onClick={() => onSelectTool(tool.id)}
                      aria-label={`เปิดดู ${tool.name} — ดาวน์โหลด วิธีติดตั้ง และคำสั่ง`}
                      className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold text-blue-600 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-950/50 rounded-lg transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600"
                    >
                      <span>โหลด & คู่มือ</span>
                      <ArrowRight className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </article>
              );
            })}
          </div>
        </section>
      )}
    </div>
  );
}
