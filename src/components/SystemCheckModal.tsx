import { useMemo, useRef, useState } from 'react';
import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  Circle,
  Download,
  MonitorCheck,
  RefreshCw,
  Terminal,
  Trash2,
  Upload,
  X,
} from 'lucide-react';
import type { DetectedHostOS, ITTool, PlatformOS } from '../types/toolkit';
import { getOSDisplayName, isOSMismatched } from '../utils/installProgress';
import {
  generateSystemCheckScript,
  hasNativeDesktopScanner,
  mergeInstalledState,
  parseSystemCheckResult,
} from '../utils/systemCheck';
import { CopyButton } from './CopyButton';
import { PlatformIcon, ToolEmblem } from './ToolEmblem';

interface SystemCheckModalProps {
  isOpen: boolean;
  selectedOS: PlatformOS;
  hostOS?: DetectedHostOS;
  tools: ITTool[];
  installedIds: string[];
  installedVersions: Record<string, string>;
  lastScannedAt: string | null;
  isAutoScanning?: boolean;
  onClose: () => void;
  onSelectOS: (os: PlatformOS) => void;
  onSwitchToHostOS?: () => void;
  onRequestScriptDownload?: (
    script: { filename: string; shellLabel: string; content: string },
    os: PlatformOS
  ) => void;
  onRunNativeScan?: () => Promise<{ ok: boolean; count?: number; error?: string }>;
  onApplyScanResult: (payload: {
    installedIds: string[];
    versions: Record<string, string>;
    scannedAt: string;
    detectedOS?: PlatformOS;
  }) => void;
  onToggleInstalled: (toolId: string) => void;
  onClearInstalled: () => void;
  onAddMissingToQueue: (toolIds: string[]) => void;
  onOpenTool: (toolId: string) => void;
}

type ModalTab = 'scan' | 'summary';
type StatusFilter = 'all' | 'installed' | 'missing';

function formatScanTimestamp(iso: string | null): string | null {
  if (!iso) return null;
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return null;
  return date.toLocaleString('th-TH', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function SystemCheckModal({
  isOpen,
  selectedOS,
  hostOS,
  tools,
  installedIds,
  installedVersions,
  lastScannedAt,
  isAutoScanning = false,
  onClose,
  onSelectOS,
  onSwitchToHostOS,
  onRequestScriptDownload,
  onRunNativeScan,
  onApplyScanResult,
  onToggleInstalled,
  onClearInstalled,
  onAddMissingToQueue,
  onOpenTool,
}: SystemCheckModalProps) {
  const isNativeBridgeAvailable = hasNativeDesktopScanner();
  const [activeTab, setActiveTab] = useState<ModalTab>(() =>
    isNativeBridgeAvailable ? 'summary' : 'scan'
  );
  const [rawInput, setRawInput] = useState('');
  const [syncMode, setSyncMode] = useState<'replace' | 'merge'>('replace');
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [statusNotice, setStatusNotice] = useState<string | null>(null);
  const [statusFilter, setStatusFilter] = useState<StatusFilter>('all');
  const [isScanningLocal, setIsScanningLocal] = useState(false);

  const fileInputRef = useRef<HTMLInputElement>(null);

  const validToolIds = useMemo(() => tools.map((t) => t.id), [tools]);
  const script = useMemo(
    () => generateSystemCheckScript(tools, selectedOS),
    [tools, selectedOS]
  );

  const installedSet = useMemo(() => new Set(installedIds), [installedIds]);
  const missingTools = useMemo(
    () => tools.filter((t) => !installedSet.has(t.id)),
    [tools, installedSet]
  );

  const visibleTools = useMemo(() => {
    if (statusFilter === 'installed') return tools.filter((t) => installedSet.has(t.id));
    if (statusFilter === 'missing') return missingTools;
    return tools;
  }, [tools, statusFilter, installedSet, missingTools]);

  if (!isOpen) return null;

  const isScanningNative = isAutoScanning || isScanningLocal;
  const formattedLastScan = formatScanTimestamp(lastScannedAt);
  const osMismatch = Boolean(hostOS && isOSMismatched(selectedOS, hostOS));
  const hostLabel = hostOS ? getOSDisplayName(hostOS) : '';
  const canSwitchHost = hostOS === 'windows' || hostOS === 'macos';

  const handleDownloadScript = () => {
    if (onRequestScriptDownload) {
      onRequestScriptDownload(script, selectedOS);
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

  const applyParsedInput = (inputText: string) => {
    const parsed = parseSystemCheckResult(inputText, validToolIds);
    if (!parsed.ok) {
      setErrorMessage(parsed.error ?? 'ไม่สามารถอ่านผลสแกนได้');
      setStatusNotice(null);
      return;
    }

    const nextIds = mergeInstalledState(installedIds, parsed.installedIds, syncMode);
    const nextVersions =
      syncMode === 'replace'
        ? parsed.versions
        : { ...installedVersions, ...parsed.versions };

    onApplyScanResult({
      installedIds: nextIds,
      versions: nextVersions,
      scannedAt: parsed.scannedAt ?? new Date().toISOString(),
      detectedOS: parsed.detectedOS,
    });

    setErrorMessage(null);
    setRawInput('');
    setStatusNotice(
      `ซิงก์ผลสแกนเรียบร้อยแล้ว พบโปรแกรมที่ติดตั้งแล้ว ${parsed.installedIds.length} รายการ${
        parsed.ignoredIds.length > 0
          ? ` (ข้ามรหัสที่ไม่อยู่ในคลัง ${parsed.ignoredIds.length} รายการ)`
          : ''
      }`
    );
    setStatusFilter('installed');
    setActiveTab('summary');
  };

  const handleNativeScan = async () => {
    setErrorMessage(null);
    if (onRunNativeScan) {
      const res = await onRunNativeScan();
      if (res.ok) {
        setStatusNotice(`สแกนอัตโนมัติเรียบร้อยแล้ว พบโปรแกรมที่ติดตั้งแล้ว ${res.count ?? 0} รายการ`);
        setStatusFilter('installed');
        setActiveTab('summary');
      } else if (res.error) {
        setErrorMessage(res.error);
      }
      return;
    }

    if (!window.mitDesktop?.scanInstalledTools) return;
    setIsScanningLocal(true);
    try {
      const payload = await window.mitDesktop.scanInstalledTools(validToolIds);
      applyParsedInput(JSON.stringify(payload));
    } catch {
      setErrorMessage('เกิดข้อผิดพลาดระหว่างสแกนเครื่องผ่าน Desktop Bridge');
    } finally {
      setIsScanningLocal(false);
    }
  };

  const handleFileUpload = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const text = typeof reader.result === 'string' ? reader.result : '';
      setRawInput(text);
      setErrorMessage(null);
    };
    reader.readAsText(file);
    event.target.value = '';
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-6 bg-slate-950/55 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="system-check-modal-title"
    >
      <div className="w-full max-w-5xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
          <div className="min-w-0">
            <h2
              id="system-check-modal-title"
              className="text-lg font-bold text-slate-900 dark:text-white flex items-center gap-2"
            >
              <MonitorCheck className="w-5 h-5 text-blue-600 dark:text-blue-400 shrink-0" />
              <span>System Check — ตรวจเช็กโปรแกรมในเครื่อง</span>
            </h2>
            <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
              ตรวจสอบทั้ง {tools.length} โปรแกรมในเครื่องแบบอ่านอย่างเดียว (Read-Only) และซิงก์สถานะติดตั้งเข้าแอปทันที
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="ปิดหน้าต่าง System Check"
            className="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Modal Tabs + Live Counter */}
        <div className="px-6 pt-3 border-b border-slate-200 dark:border-slate-800 flex flex-wrap items-center justify-between gap-3 shrink-0 bg-slate-50/50 dark:bg-slate-900/30">
          <div role="tablist" aria-label="โหมดของ System Check" className="flex items-center gap-1">
            <button
              type="button"
              role="tab"
              aria-selected={activeTab === 'scan'}
              onClick={() => setActiveTab('scan')}
              className={`px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                activeTab === 'scan'
                  ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
                  : 'border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
              }`}
            >
              สแกนเครื่อง &amp; นำเข้าผลลัพธ์
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={activeTab === 'summary'}
              onClick={() => setActiveTab('summary')}
              className={`px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                activeTab === 'summary'
                  ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
                  : 'border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
              }`}
            >
              สรุปสถานะในเครื่อง ({installedIds.length}/{tools.length})
            </button>
          </div>

          <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 pb-2.5">
            <span>
              พบแล้ว{' '}
              <strong className="font-mono tabular-nums text-emerald-700 dark:text-emerald-400">
                {installedIds.length}
              </strong>
              /{tools.length}
            </span>
            {formattedLastScan && (
              <>
                <span aria-hidden="true">·</span>
                <span>สแกนล่าสุด {formattedLastScan}</span>
              </>
            )}
          </div>
        </div>

        {/* Body */}
        <div className="flex-1 overflow-y-auto p-6 space-y-5">
          {statusNotice && (
            <div
              role="status"
              className="p-3.5 rounded-xl bg-emerald-50 dark:bg-emerald-950/40 border border-emerald-200 dark:border-emerald-900/60 flex items-center justify-between gap-3 text-xs text-emerald-800 dark:text-emerald-300"
            >
              <span className="flex items-center gap-2 font-medium">
                <CheckCircle2 className="w-4 h-4 shrink-0" />
                <span>{statusNotice}</span>
              </span>
              <button
                type="button"
                onClick={() => setStatusNotice(null)}
                aria-label="ปิดข้อความแจ้งเตือน"
                className="text-emerald-700 dark:text-emerald-400 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
              >
                ปิด
              </button>
            </div>
          )}

          {activeTab === 'scan' ? (
            <div className="space-y-5">
              {osMismatch && hostOS && (
                <div className="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 text-xs text-amber-950 dark:text-amber-200">
                  <span className="flex items-start sm:items-center gap-2">
                    <AlertTriangle className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                    <span>
                      สคริปต์สแกนถูกเลือกเป็น <strong>{getOSDisplayName(selectedOS)}</strong>{' '}
                      ซึ่งไม่ตรงกับเครื่องปัจจุบัน (<strong>{hostLabel}</strong>)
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

              {/* Top Controls: OS Switcher + Native Desktop Scan Action */}
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div
                  role="group"
                  aria-label="เลือกระบบสำหรับสคริปต์สแกน"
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
                    <span>Windows (PowerShell)</span>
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
                    <span>macOS (Terminal)</span>
                  </button>
                </div>

                {isNativeBridgeAvailable ? (
                  <button
                    type="button"
                    onClick={handleNativeScan}
                    disabled={isScanningNative}
                    className="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg bg-emerald-600 text-white hover:bg-emerald-700 disabled:opacity-50 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
                  >
                    <RefreshCw className={`w-3.5 h-3.5 ${isScanningNative ? 'animate-spin' : ''}`} />
                    <span>{isScanningNative ? 'กำลังสแกนเครื่อง...' : 'สแกนเครื่องอัตโนมัติ (Desktop)'}</span>
                  </button>
                ) : (
                  <span className="text-xs text-slate-500 dark:text-slate-400">
                    รองรับ Desktop Bridge (Electron / Tauri) อัตโนมัติเมื่อแพ็กเป็นแอปเดสก์ท็อป
                  </span>
                )}
              </div>

              {/* Two-Column Scan & Import Workflow */}
              <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                {/* Step 1: Copy / Download Read-Only Scan Script */}
                <section className="lg:col-span-7 space-y-3">
                  <div className="flex items-center justify-between gap-2">
                    <div>
                      <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                        1. รันสคริปต์สแกนใน {script.shellLabel}
                      </h3>
                      <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                        อ่านตรวจเฉพาะโปรแกรมที่ติดตั้งไว้ (ไม่แก้ระบบ) และคัดลอกผลลงคลิปบอร์ดให้อัตโนมัติ
                      </p>
                    </div>
                  </div>

                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="inline-flex items-center gap-1.5 text-xs font-mono text-slate-600 dark:text-slate-400">
                      <Terminal className="w-3.5 h-3.5" />
                      {script.filename}
                    </span>
                    <div className="flex items-center gap-2">
                      <button
                        type="button"
                        onClick={handleDownloadScript}
                        className="inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                      >
                        <Download className="w-3.5 h-3.5" />
                        <span>ดาวน์โหลดไฟล์</span>
                      </button>
                      <CopyButton
                        text={script.content}
                        label="คัดลอกสคริปต์"
                        ariaLabel="คัดลอกสคริปต์ System Check"
                      />
                    </div>
                  </div>

                  <pre
                    data-testid="system-check-script-preview"
                    className="h-[290px] p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 font-mono text-xs leading-relaxed overflow-auto whitespace-pre"
                  >
                    <code>{script.content}</code>
                  </pre>
                </section>

                {/* Step 2: Paste Result JSON & Apply */}
                <section className="lg:col-span-5 space-y-3">
                  <div>
                    <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                      2. วางผลลัพธ์ที่ได้จาก Terminal
                    </h3>
                    <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                      กด {selectedOS === 'windows' ? 'Ctrl+V' : 'Cmd+V'} ในช่องด้านล่าง หรืออัปโหลดไฟล์ผลลัพธ์เพื่อซิงก์ทันที
                    </p>
                  </div>

                  <div>
                    <label htmlFor="system-check-result-input" className="sr-only">
                      ผลลัพธ์ JSON จาก System Check
                    </label>
                    <textarea
                      id="system-check-result-input"
                      data-testid="system-check-input"
                      rows={8}
                      value={rawInput}
                      onChange={(e) => {
                        setRawInput(e.target.value);
                        if (errorMessage) setErrorMessage(null);
                      }}
                      placeholder={'วางผลลัพธ์ที่นี่ เช่น\n{"mitSystemCheck":1,"os":"windows","installed":["vscode","git","nodejs"],"versions":{"nodejs":"v22.12.0"}}'}
                      className="w-full p-3.5 rounded-xl bg-slate-50 dark:bg-slate-900 border border-slate-200 dark:border-slate-700 focus:border-blue-500 focus:bg-white dark:focus:bg-slate-950 font-mono text-xs text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none resize-none leading-relaxed"
                    />
                  </div>

                  {/* Sync Mode Selector */}
                  <div className="flex items-center gap-4 text-xs text-slate-600 dark:text-slate-400">
                    <label className="inline-flex items-center gap-1.5 cursor-pointer">
                      <input
                        type="radio"
                        name="sync-mode"
                        checked={syncMode === 'replace'}
                        onChange={() => setSyncMode('replace')}
                        className="accent-blue-600"
                      />
                      <span>แทนที่เช็กลิสต์เดิม</span>
                    </label>
                    <label className="inline-flex items-center gap-1.5 cursor-pointer">
                      <input
                        type="radio"
                        name="sync-mode"
                        checked={syncMode === 'merge'}
                        onChange={() => setSyncMode('merge')}
                        className="accent-blue-600"
                      />
                      <span>รวมเพิ่มกับของเดิม</span>
                    </label>
                  </div>

                  {errorMessage && (
                    <div
                      role="alert"
                      data-testid="system-check-error"
                      className="p-3 rounded-lg bg-rose-50 dark:bg-rose-950/40 border border-rose-200 dark:border-rose-900/60 flex items-start gap-2 text-xs text-rose-700 dark:text-rose-300"
                    >
                      <AlertCircle className="w-4 h-4 shrink-0 mt-0.5" />
                      <span>{errorMessage}</span>
                    </div>
                  )}

                  <div className="flex flex-wrap items-center gap-2.5 pt-1">
                    <button
                      type="button"
                      onClick={() => applyParsedInput(rawInput)}
                      className="flex-1 inline-flex items-center justify-center gap-2 px-4 py-2.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                    >
                      <MonitorCheck className="w-4 h-4" />
                      <span>นำเข้าผลสแกน</span>
                    </button>

                    <input
                      ref={fileInputRef}
                      type="file"
                      accept=".json,.txt"
                      onChange={handleFileUpload}
                      className="hidden"
                    />
                    <button
                      type="button"
                      onClick={() => fileInputRef.current?.click()}
                      className="inline-flex items-center gap-1.5 px-3.5 py-2.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                    >
                      <Upload className="w-3.5 h-3.5" />
                      <span>อัปโหลด .json</span>
                    </button>
                  </div>
                </section>
              </div>
            </div>
          ) : (
            /* Tab 2: Installed vs Missing Summary */
            <div className="space-y-4">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div
                  role="group"
                  aria-label="กรองสถานะโปรแกรมในเครื่อง"
                  className="inline-flex items-center gap-1 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg"
                >
                  <button
                    type="button"
                    onClick={() => setStatusFilter('all')}
                    aria-pressed={statusFilter === 'all'}
                    className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer ${
                      statusFilter === 'all'
                        ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                        : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                    }`}
                  >
                    ทั้งหมด ({tools.length})
                  </button>
                  <button
                    type="button"
                    onClick={() => setStatusFilter('installed')}
                    aria-pressed={statusFilter === 'installed'}
                    className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer ${
                      statusFilter === 'installed'
                        ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                        : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                    }`}
                  >
                    ติดตั้งแล้ว ({installedIds.length})
                  </button>
                  <button
                    type="button"
                    onClick={() => setStatusFilter('missing')}
                    aria-pressed={statusFilter === 'missing'}
                    className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer ${
                      statusFilter === 'missing'
                        ? 'bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white'
                        : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                    }`}
                  >
                    ยังไม่ติดตั้ง ({missingTools.length})
                  </button>
                </div>

                <div className="flex items-center gap-2">
                  {isNativeBridgeAvailable && (
                    <button
                      type="button"
                      onClick={handleNativeScan}
                      disabled={isScanningNative}
                      className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-emerald-600 text-white hover:bg-emerald-700 disabled:opacity-50 transition-colors whitespace-nowrap cursor-pointer"
                    >
                      <RefreshCw
                        className={`w-3.5 h-3.5 ${isScanningNative ? 'animate-spin' : ''}`}
                      />
                      <span>{isScanningNative ? 'กำลังสแกน...' : 'สแกนอัตโนมัติซ้ำ'}</span>
                    </button>
                  )}
                  {installedIds.length > 0 && (
                    <button
                      type="button"
                      onClick={() => {
                        onClearInstalled();
                        setStatusNotice(null);
                      }}
                      className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 rounded-lg transition-colors whitespace-nowrap cursor-pointer"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                      <span>ล้างสถานะทั้งหมด</span>
                    </button>
                  )}
                </div>
              </div>

              {visibleTools.length === 0 ? (
                <div className="py-12 px-6 text-center rounded-xl border border-dashed border-slate-300 dark:border-slate-700 space-y-2">
                  <p className="text-sm font-medium text-slate-900 dark:text-white">
                    {statusFilter === 'installed'
                      ? 'ยังไม่มีรายการที่ตรวจพบว่าติดตั้งแล้ว'
                      : 'ติดตั้งครบทุกโปรแกรมในคลังแล้ว!'}
                  </p>
                  <p className="text-xs text-slate-500 dark:text-slate-400">
                    {statusFilter === 'installed'
                      ? 'กลับไปที่แท็บ "สแกนเครื่อง & นำเข้าผลลัพธ์" เพื่อรันสคริปต์ตรวจเช็ก หรือกดติ๊กเองจากรายการทั้งหมด'
                      : 'เครื่องของคุณมีครบทั้ง 36 โปรแกรมในคลัง MIT'}
                  </p>
                </div>
              ) : (
                <div
                  data-testid="system-check-summary-list"
                  className="grid grid-cols-1 md:grid-cols-2 gap-2.5"
                >
                  {visibleTools.map((tool) => {
                    const isInstalled = installedSet.has(tool.id);
                    const detectedVersion = installedVersions[tool.id];
                    return (
                      <div
                        key={tool.id}
                        className="px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/50 flex items-center justify-between gap-3"
                      >
                        <div className="flex items-center gap-3 min-w-0">
                          <ToolEmblem
                            iconKey={tool.iconKey}
                            accentColor={tool.accentColor}
                            size="sm"
                          />
                          <div className="min-w-0">
                            <button
                              type="button"
                              onClick={() => {
                                onClose();
                                onOpenTool(tool.id);
                              }}
                              className="text-xs font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                            >
                              {tool.name}
                            </button>
                            <p className="text-[11px] text-slate-500 dark:text-slate-400 truncate">
                              {tool.categoryLabel}
                              {detectedVersion && (
                                <span className="font-mono text-emerald-700 dark:text-emerald-400">
                                  {' '}
                                  · {detectedVersion}
                                </span>
                              )}
                            </p>
                          </div>
                        </div>

                        <button
                          type="button"
                          onClick={() => onToggleInstalled(tool.id)}
                          aria-pressed={isInstalled}
                          aria-label={
                            isInstalled
                              ? `ยกเลิกสถานะติดตั้งแล้วของ ${tool.name}`
                              : `ทำเครื่องหมายว่าติดตั้ง ${tool.name} แล้ว`
                          }
                          className={`inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                            isInstalled
                              ? 'text-emerald-700 bg-emerald-50 hover:bg-emerald-100 dark:text-emerald-300 dark:bg-emerald-950/60 dark:hover:bg-emerald-950'
                              : 'text-slate-600 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800'
                          }`}
                        >
                          {isInstalled ? (
                            <CheckCircle2 className="w-3.5 h-3.5" />
                          ) : (
                            <Circle className="w-3.5 h-3.5" />
                          )}
                          <span>{isInstalled ? 'ติดตั้งแล้ว' : 'ยังไม่ติดตั้ง'}</span>
                        </button>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
          <p className="text-xs text-slate-500 dark:text-slate-400">
            สถานะการติดตั้งจะถูกบันทึกไว้ในเครื่องนี้โดยอัตโนมัติ และเปิดดูได้ตลอดเวลา
          </p>
          <div className="flex items-center gap-2.5">
            {activeTab === 'summary' && missingTools.length > 0 && missingTools.length < tools.length && (
              <button
                type="button"
                onClick={() => {
                  onAddMissingToQueue(missingTools.slice(0, 8).map((t) => t.id));
                  onClose();
                }}
                className="px-3.5 py-2 text-xs font-semibold rounded-lg border border-blue-200 dark:border-blue-800 text-blue-700 dark:text-blue-300 hover:bg-blue-50 dark:hover:bg-blue-950/50 transition-colors whitespace-nowrap cursor-pointer"
              >
                เพิ่มโปรแกรมที่ยังไม่มีเข้าสคริปต์
              </button>
            )}
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
            >
              ปิดหน้าต่าง
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
