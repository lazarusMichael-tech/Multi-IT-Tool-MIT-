import { AlertTriangle, CheckCircle2, Info, Monitor, X } from 'lucide-react';
import type { DetectedHostOS, PlatformOS } from '../types/toolkit';
import { getOSDisplayName } from '../utils/installProgress';
import { PlatformIcon } from './ToolEmblem';

export interface OSMismatchRequest {
  mode: 'switch' | 'action' | 'native-install';
  targetOS: PlatformOS;
  actionLabel?: string;
  onConfirmProceed?: () => void;
  onSwitchToHostOS?: () => void;
}

interface OSMismatchConfirmModalProps {
  request: OSMismatchRequest | null;
  hostOS: DetectedHostOS;
  onClose: () => void;
}

export function OSMismatchConfirmModal({
  request,
  hostOS,
  onClose,
}: OSMismatchConfirmModalProps) {
  if (!request) return null;

  const hostLabel = getOSDisplayName(hostOS);
  const targetLabel = getOSDisplayName(request.targetOS);
  const hasSupportedHostOS = hostOS === 'windows' || hostOS === 'macos';

  const handlePrimaryRecommended = () => {
    request.onSwitchToHostOS?.();
    onClose();
  };

  const handleProceed = () => {
    request.onConfirmProceed?.();
    onClose();
  };

  return (
    <div
      data-testid="os-mismatch-modal"
      className="fixed inset-0 z-[70] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="os-mismatch-title"
    >
      <div className="w-full max-w-lg flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-9 h-9 rounded-full bg-amber-100 dark:bg-amber-950/70 text-amber-700 dark:text-amber-400 flex items-center justify-center shrink-0">
              <AlertTriangle className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2
                id="os-mismatch-title"
                className="text-base font-bold text-slate-900 dark:text-white leading-snug"
              >
                ตรวจพบความไม่สอดคล้องของระบบปฏิบัติการ
              </h2>
              <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                กรุณาตรวจสอบแพลตฟอร์มก่อนดำเนินการเพื่อป้องกันข้อผิดพลาด
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            aria-label="ปิดหน้าต่างแจ้งเตือนระบบปฏิบัติการ"
            className="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Body */}
        <div className="p-6 space-y-5">
          {/* OS Comparison Strip */}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div className="p-3.5 rounded-xl bg-emerald-50/80 dark:bg-emerald-950/30 border border-emerald-200/80 dark:border-emerald-900/70 space-y-1.5">
              <div className="flex items-center gap-1.5 text-[11px] font-medium text-emerald-800 dark:text-emerald-300">
                <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                <span>ระบบของเครื่องปัจจุบัน</span>
              </div>
              <div className="flex items-center gap-2 text-sm font-bold text-slate-900 dark:text-white">
                {hasSupportedHostOS ? (
                  <PlatformIcon
                    os={hostOS}
                    className="w-4 h-4 text-emerald-700 dark:text-emerald-400 shrink-0"
                  />
                ) : (
                  <Monitor className="w-4 h-4 text-emerald-700 dark:text-emerald-400 shrink-0" />
                )}
                <span>{hostLabel}</span>
              </div>
            </div>

            <div className="p-3.5 rounded-xl bg-amber-50/80 dark:bg-amber-950/30 border border-amber-200/80 dark:border-amber-900/70 space-y-1.5">
              <div className="flex items-center gap-1.5 text-[11px] font-medium text-amber-800 dark:text-amber-300">
                <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
                <span>โหมดที่เลือก</span>
              </div>
              <div className="flex items-center gap-2 text-sm font-bold text-slate-900 dark:text-white">
                <PlatformIcon
                  os={request.targetOS}
                  className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0"
                />
                <span>{targetLabel}</span>
              </div>
            </div>
          </div>

          {/* Copy by mode */}
          <div className="space-y-3 text-sm text-slate-700 dark:text-slate-300 leading-relaxed">
            {request.mode === 'switch' && (
              <>
                <p>
                  อุปกรณ์ปัจจุบันของคุณทำงานบนระบบ{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    {hostLabel}
                  </strong>{' '}
                  ซึ่งไม่ตรงกับโหมด{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    {targetLabel}
                  </strong>{' '}
                  ที่คุณกำลังจะเลือก
                </p>
                <p>
                  ตัวติดตั้ง คำสั่ง Terminal และสคริปต์ในโหมด {targetLabel}{' '}
                  อาจไม่สามารถใช้งานหรือติดตั้งบนเครื่องนี้ได้
                </p>
                <div className="flex items-start gap-2.5 p-3.5 rounded-xl bg-slate-50 dark:bg-slate-900/70 border border-slate-200/80 dark:border-slate-800 text-xs text-slate-600 dark:text-slate-300">
                  <Info className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
                  <span>
                    หากต้องการดูคู่มือหรือเตรียมสคริปต์สำหรับนำไปใช้งานกับเครื่อง {targetLabel}{' '}
                    เครื่องอื่น สามารถยืนยันเพื่อดำเนินการต่อได้
                  </span>
                </div>
              </>
            )}

            {request.mode === 'action' && (
              <>
                <p>
                  คุณกำลังจะดำเนินการ{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    &ldquo;{request.actionLabel || 'ดาวน์โหลดไฟล์'}&rdquo;
                  </strong>{' '}
                  สำหรับระบบ{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    {targetLabel}
                  </strong>{' '}
                  ในขณะที่อุปกรณ์ของคุณทำงานบน{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    {hostLabel}
                  </strong>
                </p>
                <p>
                  ไฟล์ตัวติดตั้งหรือสคริปต์ที่ได้รับอาจไม่รองรับการทำงานบนเครื่องปัจจุบันของคุณ
                  กรุณาตรวจสอบให้แน่ใจก่อนดำเนินการต่อ
                </p>
              </>
            )}

            {request.mode === 'native-install' && (
              <>
                <p>
                  โหมดที่เลือกอยู่คือ{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    {targetLabel}
                  </strong>{' '}
                  ซึ่งไม่ตรงกับระบบปฏิบัติการของเครื่องนี้ ({hostLabel})
                </p>
                <p>
                  การติดตั้งโปรแกรมอัตโนมัติลงในเครื่องจำเป็นต้องใช้ชุดคำสั่งที่ตรงกับระบบ{' '}
                  <strong className="font-semibold text-slate-900 dark:text-white">
                    {hostLabel}
                  </strong>{' '}
                  เท่านั้นเพื่อความปลอดภัยและความเข้ากันได้ของระบบ
                </p>
              </>
            )}
          </div>
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-end gap-2.5">
          <button
            type="button"
            onClick={onClose}
            className="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
          >
            ยกเลิก
          </button>

          {request.mode !== 'native-install' && (
            <button
              type="button"
              data-testid="os-mismatch-confirm-btn"
              onClick={handleProceed}
              className="px-4 py-2 text-xs font-semibold rounded-lg border border-amber-300 dark:border-amber-700/80 bg-amber-50 dark:bg-amber-950/50 text-amber-900 dark:text-amber-200 hover:bg-amber-100 dark:hover:bg-amber-900/60 transition-colors whitespace-nowrap cursor-pointer"
            >
              {request.mode === 'switch'
                ? `ยืนยันเปลี่ยนเป็นโหมด ${targetLabel}`
                : 'ยืนยันดำเนินการต่อ'}
            </button>
          )}

          {hasSupportedHostOS && (
            <button
              type="button"
              data-testid="os-mismatch-switch-host-btn"
              onClick={handlePrimaryRecommended}
              className="px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap cursor-pointer"
            >
              {request.mode === 'switch'
                ? `คงใช้โหมด ${hostLabel} (แนะนำ)`
                : request.mode === 'action'
                  ? `สลับเป็นโหมด ${hostLabel} (แนะนำ)`
                  : `สลับเป็นโหมด ${hostLabel} และดำเนินการต่อ (แนะนำ)`}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
