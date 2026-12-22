import { useEffect, useState } from 'react';
import { AlertTriangle, Clock, RefreshCw, ShieldCheck, Terminal, X, Zap } from 'lucide-react';
import type { DetectedHostOS, ITTool, PlatformOS } from '../types/toolkit';
import { analyzeInstallConsent } from '../utils/compliance';
import { getOSDisplayName } from '../utils/installProgress';
import { ToolEmblem } from './ToolEmblem';

interface InstallConsentModalProps {
  isOpen: boolean;
  tools: ITTool[];
  installedIds?: string[];
  selectedOS: PlatformOS;
  hostOS?: DetectedHostOS;
  isAppendingToQueue?: boolean;
  onCancel: () => void;
  onConfirm: (toolIds: string[]) => void;
  onOpenCompliance: () => void;
}

export function InstallConsentModal({
  isOpen,
  tools,
  installedIds = [],
  selectedOS,
  hostOS,
  isAppendingToQueue = false,
  onCancel,
  onConfirm,
  onOpenCompliance,
}: InstallConsentModalProps) {
  const [acceptedSecurityTerms, setAcceptedSecurityTerms] = useState(false);

  const toolKey = tools.map((t) => t.id).join(',');

  useEffect(() => {
    setAcceptedSecurityTerms(false);
  }, [isOpen, toolKey]);

  if (!isOpen || tools.length === 0) return null;

  const summary = analyzeInstallConsent(tools, selectedOS);
  const canProceed = !summary.hasSecurityTools || acceptedSecurityTerms;
  const installedSet = new Set(installedIds);
  const updateCount = tools.filter((tool) => installedSet.has(tool.id)).length;
  const allUpdates = updateCount === tools.length;
  const isMixed = updateCount > 0 && updateCount < tools.length;

  return (
    <div
      data-testid="install-consent-modal"
      className="fixed inset-0 z-[60] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="install-consent-title"
    >
      <div className="w-full max-w-2xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-9 h-9 rounded-xl bg-blue-50 dark:bg-blue-950/60 text-blue-600 dark:text-blue-400 flex items-center justify-center shrink-0">
              <ShieldCheck className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2
                id="install-consent-title"
                className="text-base sm:text-lg font-bold text-slate-900 dark:text-white truncate"
              >
                {allUpdates
                  ? 'ยืนยันก่อนอัปเดตโปรแกรมในเครื่อง'
                  : isMixed
                    ? 'ยืนยันก่อนติดตั้งและอัปเดตโปรแกรม'
                    : 'ยืนยันก่อนติดตั้งโปรแกรมลงในเครื่อง'}
              </h2>
              <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                ตรวจสอบรายการและสิทธิ์ระบบก่อนรันผ่าน {summary.packageManagerLabel}
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onCancel}
            aria-label="ปิดหน้าต่างยืนยันการติดตั้ง"
            className="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Body */}
        <div className="flex-1 overflow-y-auto p-6 space-y-5">
          {/* Program list */}
          <div className="space-y-2.5">
            <div className="flex items-center justify-between text-xs">
              <span className="font-semibold text-slate-700 dark:text-slate-300">
                {allUpdates
                  ? `โปรแกรมที่จะอัปเดต (${summary.totalCount} รายการ)`
                  : isMixed
                    ? `รายการที่จะดำเนินการ (${summary.totalCount} รายการ · อัปเดต ${updateCount}, ติดตั้งใหม่ ${summary.totalCount - updateCount})`
                    : `โปรแกรมที่จะติดตั้ง (${summary.totalCount} รายการ)`}
              </span>
              <span className="text-slate-500 dark:text-slate-400">
                ดาวน์โหลดตรงจากคลังทางการ
              </span>
            </div>

            <ul className="divide-y divide-slate-100 dark:divide-slate-800 border border-slate-200 dark:border-slate-800 rounded-xl overflow-hidden bg-slate-50/50 dark:bg-slate-900/40 max-h-52 overflow-y-auto">
              {tools.map((tool) => {
                const isUpdate = installedSet.has(tool.id);
                return (
                  <li key={tool.id} className="px-3.5 py-2.5 flex items-center justify-between gap-3">
                    <div className="flex items-center gap-2.5 min-w-0">
                      <ToolEmblem iconKey={tool.iconKey} accentColor={tool.accentColor} size="sm" />
                      <div className="min-w-0">
                        <div className="flex items-center gap-1.5 min-w-0">
                          <p className="text-xs font-semibold text-slate-900 dark:text-white truncate">
                            {tool.name}
                          </p>
                          {isUpdate ? (
                            <span className="px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold shrink-0">
                              อัปเดต
                            </span>
                          ) : isMixed ? (
                            <span className="px-1.5 py-0.5 rounded bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-300 text-[10px] font-semibold shrink-0">
                              ติดตั้งใหม่
                            </span>
                          ) : null}
                        </div>
                        <p className="text-[11px] text-slate-500 dark:text-slate-400 truncate">
                          โดย {tool.developer} · {tool.license}
                        </p>
                      </div>
                    </div>
                    <code className="hidden sm:inline-block max-w-[240px] truncate px-2 py-1 rounded bg-slate-100 dark:bg-slate-800 font-mono text-[11px] text-slate-600 dark:text-slate-300 shrink-0">
                      {tool.downloads[selectedOS].packageManager}
                      {isUpdate ? ' upgrade' : ''}
                    </code>
                  </li>
                );
              })}
            </ul>
          </div>

          {/* Sequential Queue Notice when appending while another job is running */}
          {isAppendingToQueue && (
            <div
              data-testid="install-consent-queue-notice"
              className="p-3.5 rounded-xl bg-blue-50/90 dark:bg-blue-950/40 border border-blue-200 dark:border-blue-900/70 flex items-start gap-2.5 text-xs text-blue-950 dark:text-blue-200 leading-relaxed"
            >
              <Clock className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
              <span>
                ขณะนี้มีโปรแกรมอื่นกำลังทำงานอยู่ รายการเหล่านี้จะถูก{' '}
                <strong>เพิ่มเข้าคิวต่อท้ายตามลำดับ</strong>{' '}
                และเริ่มทำงานอัตโนมัติเมื่อโปรแกรมก่อนหน้าเสร็จสิ้น เพื่อป้องกันไฟล์และการติดตั้งขัดกัน
              </span>
            </div>
          )}

          {/* OS Permission Transparency Notice */}
          <div className="p-4 rounded-xl bg-slate-50 dark:bg-slate-900/80 border border-slate-200/90 dark:border-slate-800 space-y-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2 text-xs font-semibold text-slate-900 dark:text-white">
                <Terminal className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0" />
                <span>สิทธิ์ระบบปฏิบัติการและแหล่งที่มาของไฟล์</span>
              </div>
              {hostOS && hostOS !== 'unknown' && (
                <span className="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-medium bg-emerald-50 text-emerald-800 border border-emerald-200/80 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-900/70">
                  ติดตั้งลงบนเครื่อง: {getOSDisplayName(hostOS)}
                </span>
              )}
            </div>
            <ul className="space-y-1.5 text-xs text-slate-600 dark:text-slate-300 leading-relaxed list-disc pl-4">
              <li>
                แอปจะเรียกใช้คำสั่งทางการที่กำหนดตายตัวผ่าน{' '}
                <span className="font-semibold text-slate-900 dark:text-slate-100">
                  {summary.packageManagerLabel}
                </span>{' '}
                โดยดาวน์โหลดตรงจากผู้พัฒนาต้นทาง
              </li>
              {summary.requiresAdminPrompt && (
                <li>
                  {selectedOS === 'windows'
                    ? 'บางโปรแกรมจำเป็นต้องใช้สิทธิ์ผู้ดูแลระบบ (Windows UAC) ระบบปฏิบัติการอาจแสดงหน้าต่างให้คุณกดยืนยัน (Yes) ระหว่างติดตั้ง'
                    : 'บางโปรแกรมอาจขอรหัสผ่านเครื่อง macOS (Administrator Password) เพื่อติดตั้งลงโฟลเดอร์ระบบ'}
                </li>
              )}
              <li>
                การใช้งานแต่ละโปรแกรมอยู่ภายใต้ข้อตกลงสิทธิ์การใช้งาน (License / EULA) ของผู้พัฒนาโปรแกรมนั้นๆ
              </li>
            </ul>
          </div>

          {/* Cybersecurity / Computer Crime Act Notice (Required checkbox when applicable) */}
          {summary.hasSecurityTools && (
            <div
              data-testid="security-tools-consent-box"
              className="p-4 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 space-y-3"
            >
              <div className="flex items-start gap-2.5">
                <AlertTriangle className="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5" />
                <div className="space-y-1 text-xs text-amber-950 dark:text-amber-200 leading-relaxed">
                  <p className="font-semibold">
                    ข้อกำหนดสำหรับเครื่องมือสาย Network & Cybersecurity (
                    {summary.securityToolNames.join(', ')})
                  </p>
                  <p>
                    เครื่องมือกลุ่มนี้ใช้สำหรับการศึกษา การทำแล็บ และการทดสอบระบบที่เป็นของตนเองหรือได้รับอนุญาตเป็นลายลักษณ์อักษรเท่านั้น ห้ามนำไปใช้สแกน ดักจับข้อมูล หรือเข้าถึงระบบผู้อื่นโดยไม่ได้รับอนุญาตตาม พ.ร.บ. คอมพิวเตอร์ฯ
                  </p>
                </div>
              </div>

              <label className="flex items-start gap-2.5 pt-1 cursor-pointer select-none">
                <input
                  type="checkbox"
                  data-testid="security-consent-checkbox"
                  checked={acceptedSecurityTerms}
                  onChange={(e) => setAcceptedSecurityTerms(e.target.checked)}
                  className="mt-0.5 h-4 w-4 rounded border-amber-400 text-blue-600 focus:ring-blue-600 cursor-pointer shrink-0"
                />
                <span className="text-xs font-medium text-amber-950 dark:text-amber-100 leading-relaxed">
                  รับทราบและยืนยันว่าจะใช้งานเครื่องมือดังกล่าวเพื่อการศึกษา หรือทดสอบเฉพาะในระบบที่ได้รับอนุญาตเท่านั้น
                </span>
              </label>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
          <button
            type="button"
            onClick={onOpenCompliance}
            className="text-xs font-medium text-slate-600 hover:text-blue-600 dark:text-slate-400 dark:hover:text-blue-400 hover:underline cursor-pointer"
          >
            อ่านนโยบายความปลอดภัย & ข้อตกลงฉบับเต็ม
          </button>

          <div className="flex items-center gap-2.5">
            <button
              type="button"
              onClick={onCancel}
              className="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
            >
              ยกเลิก
            </button>
            <button
              type="button"
              data-testid="confirm-native-install-btn"
              disabled={!canProceed}
              onClick={() => onConfirm(tools.map((t) => t.id))}
              className="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
            >
              {allUpdates ? <RefreshCw className="w-3.5 h-3.5" /> : <Zap className="w-3.5 h-3.5" />}
              <span>
                {isAppendingToQueue
                  ? allUpdates
                    ? `ยืนยันและเพิ่มเข้าคิวอัปเดต (${summary.totalCount})`
                    : isMixed
                      ? `ยืนยันและเพิ่มเข้าคิว (${summary.totalCount})`
                      : `ยืนยันและเพิ่มเข้าคิวติดตั้ง (${summary.totalCount})`
                  : allUpdates
                    ? `ยืนยันและเริ่มอัปเดต (${summary.totalCount})`
                    : isMixed
                      ? `ยืนยันติดตั้ง / อัปเดต (${summary.totalCount})`
                      : `ยืนยันและเริ่มติดตั้ง (${summary.totalCount})`}
              </span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
