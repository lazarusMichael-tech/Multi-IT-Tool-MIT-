import { useEffect, useState } from 'react';
import {
  AlertTriangle,
  Clock,
  ShieldCheck,
  Terminal,
  Trash2,
  X,
} from 'lucide-react';
import type { DetectedHostOS, ITTool, PlatformOS } from '../types/toolkit';
import { getOSDisplayName } from '../utils/installProgress';
import {
  getToolUninstallPolicy,
  getUninstallCliPreview,
} from '../utils/uninstallPolicy';
import { ToolEmblem } from './ToolEmblem';

interface UninstallConfirmModalProps {
  isOpen: boolean;
  tool: ITTool | null;
  installedVersion?: string;
  selectedOS: PlatformOS;
  hostOS?: DetectedHostOS;
  isAppendingToQueue?: boolean;
  onCancel: () => void;
  onConfirm: (toolId: string, options: { deepClean: boolean }) => void;
}

export function UninstallConfirmModal({
  isOpen,
  tool,
  installedVersion,
  selectedOS,
  hostOS,
  isAppendingToQueue = false,
  onCancel,
  onConfirm,
}: UninstallConfirmModalProps) {
  const [deepClean, setDeepClean] = useState(true);
  const [confirmedUninstall, setConfirmedUninstall] = useState(false);

  useEffect(() => {
    setDeepClean(true);
    setConfirmedUninstall(false);
  }, [isOpen, tool?.id]);

  if (!isOpen || !tool) return null;

  const policy = getToolUninstallPolicy(tool, selectedOS);
  const cliPreview = getUninstallCliPreview(tool, selectedOS);

  return (
    <div
      data-testid="uninstall-confirm-modal"
      className="fixed inset-0 z-[60] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="uninstall-confirm-title"
    >
      <div className="w-full max-w-2xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-9 h-9 rounded-xl bg-rose-50 dark:bg-rose-950/60 text-rose-600 dark:text-rose-400 flex items-center justify-center shrink-0">
              <Trash2 className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2
                id="uninstall-confirm-title"
                className="text-base sm:text-lg font-bold text-slate-900 dark:text-white truncate"
              >
                ยืนยันถอนการติดตั้งโปรแกรม
              </h2>
              <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                ตรวจสอบรายการที่จะถูกลบและข้อมูลที่ระบบยกเว้นเก็บไว้ก่อนดำเนินการ
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onCancel}
            aria-label="ปิดหน้าต่างยืนยันการถอนการติดตั้ง"
            className="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Body */}
        <div className="flex-1 overflow-y-auto p-6 space-y-4">
          {/* App Summary */}
          <div className="p-3.5 rounded-xl bg-slate-50/70 dark:bg-slate-900/50 border border-slate-200 dark:border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div className="flex items-center gap-3 min-w-0">
              <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
              <div className="min-w-0">
                <p className="text-sm font-semibold text-slate-900 dark:text-white truncate">
                  {tool.name}
                </p>
                <p className="text-xs text-slate-500 dark:text-slate-400 truncate">
                  โดย {tool.developer}
                  {installedVersion ? ` · เวอร์ชัน ${installedVersion}` : ''}
                </p>
              </div>
            </div>
            {hostOS && hostOS !== 'unknown' && (
              <span className="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-medium bg-slate-200/70 text-slate-700 dark:bg-slate-800 dark:text-slate-300 shrink-0 self-start sm:self-center">
                เครื่อง: {getOSDisplayName(hostOS)}
              </span>
            )}
          </div>

          {/* Command preview */}
          <div className="px-3.5 py-2.5 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex items-center gap-2 text-[11px] font-mono overflow-x-auto">
            <Terminal className="w-3.5 h-3.5 text-slate-400 shrink-0" />
            <code className="whitespace-nowrap">{cliPreview}</code>
          </div>

          {/* Queue notice */}
          {isAppendingToQueue && (
            <div className="p-3.5 rounded-xl bg-blue-50/90 dark:bg-blue-950/40 border border-blue-200 dark:border-blue-900/70 flex items-start gap-2.5 text-xs text-blue-950 dark:text-blue-200 leading-relaxed">
              <Clock className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
              <span>
                ขณะนี้มีโปรแกรมอื่นกำลังทำงานอยู่ คำสั่งถอนการติดตั้งจะถูก{' '}
                <strong>ต่อท้ายคิวตามลำดับ</strong>{' '}
                และเริ่มทำงานเมื่อโปรแกรมก่อนหน้าเสร็จสิ้น เพื่อป้องกันไฟล์ขัดกัน
              </span>
            </div>
          )}

          {/* Deep Clean Toggle */}
          <label className="p-3.5 rounded-xl bg-rose-50/50 dark:bg-rose-950/20 border border-rose-200/80 dark:border-rose-900/60 flex items-start gap-2.5 cursor-pointer select-none">
            <input
              type="checkbox"
              data-testid="deep-clean-checkbox"
              checked={deepClean}
              onChange={(e) => setDeepClean(e.target.checked)}
              className="mt-0.5 h-4 w-4 rounded border-rose-400 text-rose-600 focus:ring-rose-600 cursor-pointer shrink-0"
            />
            <span className="text-xs text-slate-800 dark:text-slate-100 leading-relaxed">
              <strong className="font-semibold">
                ลบไฟล์ตกค้าง แคช และการตั้งค่าของโปรแกรมออกด้วย
              </strong>
              <span className="block text-[11px] text-slate-600 dark:text-slate-400 mt-0.5">
                จะดำเนินการเฉพาะเมื่อตัวจัดการแพ็กเกจถอนการติดตั้งตัวโปรแกรมหลักสำเร็จแล้วเท่านั้น
              </span>
            </span>
          </label>

          {/* Two clear summary cards */}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
            <div className="p-4 rounded-xl bg-rose-50/60 dark:bg-rose-950/25 border border-rose-200 dark:border-rose-900/60 space-y-2">
              <div className="flex items-center gap-2 text-xs font-semibold text-rose-900 dark:text-rose-200">
                <AlertTriangle className="w-4 h-4 text-rose-600 dark:text-rose-400 shrink-0" />
                <span>สิ่งที่จะถูกลบออก</span>
              </div>
              <ul className="space-y-1.5 text-[11px] text-rose-950/90 dark:text-rose-200/90 leading-relaxed list-disc pl-4">
                <li>ตัวโปรแกรมหลัก {tool.name} ผ่านตัวจัดการแพ็กเกจทางการ</li>
                {deepClean ? (
                  policy.deepCleanItems.map((item) => <li key={item}>{item}</li>)
                ) : (
                  <li className="text-slate-600 dark:text-slate-400">
                    ไม่ล้างไฟล์แคช/การตั้งค่าตกค้าง (เก็บไว้ตามค่าที่เลือก)
                  </li>
                )}
              </ul>
            </div>

            <div className="p-4 rounded-xl bg-emerald-50/70 dark:bg-emerald-950/25 border border-emerald-200 dark:border-emerald-900/60 space-y-2">
              <div className="flex items-center gap-2 text-xs font-semibold text-emerald-900 dark:text-emerald-200">
                <ShieldCheck className="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" />
                <span>สิ่งที่ระบบยกเว้นและเก็บไว้ให้ปลอดภัย</span>
              </div>
              <ul className="space-y-1.5 text-[11px] text-emerald-950/90 dark:text-emerald-200/90 leading-relaxed list-disc pl-4">
                {policy.preservedItems.map((item) => (
                  <li key={item}>{item}</li>
                ))}
              </ul>
            </div>
          </div>

          {/* Mandatory Confirmation Checkbox */}
          <label className="pt-1 flex items-start gap-2.5 cursor-pointer select-none">
            <input
              type="checkbox"
              data-testid="confirm-uninstall-checkbox"
              checked={confirmedUninstall}
              onChange={(e) => setConfirmedUninstall(e.target.checked)}
              className="mt-0.5 h-4 w-4 rounded border-slate-400 text-rose-600 focus:ring-rose-600 cursor-pointer shrink-0"
            />
            <span className="text-xs font-medium text-slate-800 dark:text-slate-200 leading-relaxed">
              ยืนยันว่าต้องการถอนการติดตั้ง <strong>{tool.name}</strong> ออกจากเครื่องนี้
              (การลบไฟล์ตกค้างไม่สามารถย้อนกลับได้)
            </span>
          </label>
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-end gap-2.5 shrink-0">
          <button
            type="button"
            onClick={onCancel}
            className="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
          >
            ยกเลิก
          </button>
          <button
            type="button"
            data-testid="confirm-uninstall-btn"
            disabled={!confirmedUninstall}
            onClick={() => onConfirm(tool.id, { deepClean })}
            className="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-rose-600 text-white hover:bg-rose-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
          >
            <Trash2 className="w-3.5 h-3.5" />
            <span>
              {isAppendingToQueue
                ? 'ยืนยันและเพิ่มเข้าคิวถอนการติดตั้ง'
                : 'ยืนยันถอนการติดตั้ง'}
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}
