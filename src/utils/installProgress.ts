import type {
  DetectedHostOS,
  DownloadHistoryEntry,
  InstallAction,
  InstallJobState,
  InstallPhase,
  PlatformOS,
  ToolInstallProgress,
} from '../types/toolkit';

const BYTE_UNITS: Record<string, number> = {
  b: 1,
  kb: 1000,
  kib: 1024,
  mb: 1000 ** 2,
  mib: 1024 ** 2,
  gb: 1000 ** 3,
  gib: 1024 ** 3,
};

const ANSI_OSC_RE = /\x1B\][^\x07]*\x07/g;
const ANSI_CSI_RE = /\x1B\[[0-9;?]*[ -/]*[@-~]/g;
const NULL_BYTES_RE = /\0/g;
const BYTE_RATIO_RE =
  /(\d+(?:\.\d+)?)\s*(B|KB|KiB|MB|MiB|GB|GiB)\s*\/\s*(\d+(?:\.\d+)?)\s*(B|KB|KiB|MB|MiB|GB|GiB)/i;
const PERCENT_RE = /(\d{1,3}(?:\.\d+)?)\s*%/;
const PROGRESS_BAR_ONLY_RE = /^[\s#█░▒▓■□▪▫▬=><\-_|\\/\[\]().,:%0-9]+$/;

export interface HostOSDetectInput {
  nativePlatform?: PlatformOS;
  userAgentDataPlatform?: string;
  platform?: string;
  userAgent?: string;
}

export interface ParsedLineProgress {
  progress: number;
  phase: InstallPhase;
  transferredText?: string;
  isProgressOnlyLine: boolean;
  cleanLine: string | null;
}

/**
 * Detects the user's real host operating system with safe priority order.
 */
export function detectHostOS(input?: HostOSDetectInput): DetectedHostOS {
  if (input?.nativePlatform === 'windows' || input?.nativePlatform === 'macos') {
    return input.nativePlatform;
  }

  const nav =
    typeof navigator !== 'undefined'
      ? (navigator as Navigator & { userAgentData?: { platform?: string } })
      : undefined;

  const candidates = [
    input?.userAgentDataPlatform ?? nav?.userAgentData?.platform,
    input?.platform ?? nav?.platform,
    input?.userAgent ?? nav?.userAgent,
  ].filter((value): value is string => typeof value === 'string' && value.trim().length > 0);

  const combined = candidates.join(' ');
  const isIOS = /iPhone|iPad|iPod/i.test(combined);
  const isAndroid = /Android/i.test(combined);

  for (const sample of candidates) {
    if (/Win/i.test(sample)) {
      return 'windows';
    }
    if (/Mac/i.test(sample) && !isIOS) {
      return 'macos';
    }
    if (/Linux|X11/i.test(sample) && !isAndroid) {
      return 'linux';
    }
  }

  return 'unknown';
}

export function getOSDisplayName(os: DetectedHostOS): string {
  switch (os) {
    case 'windows':
      return 'Windows';
    case 'macos':
      return 'macOS';
    case 'linux':
      return 'Linux';
    default:
      return 'ไม่ทราบระบบปฏิบัติการ';
  }
}

/**
 * Returns true when the selected UI mode differs from a known host OS.
 * Never warns when host OS cannot be determined.
 */
export function isOSMismatched(selectedOS: PlatformOS, hostOS: DetectedHostOS): boolean {
  if (hostOS === 'unknown') return false;
  return selectedOS !== hostOS;
}

/**
 * Strips ANSI escape codes and null bytes (e.g. UTF-16LE output from WSL).
 */
export function stripAnsiAndControl(raw: string): string {
  return raw
    .replace(NULL_BYTES_RE, '')
    .replace(ANSI_OSC_RE, '')
    .replace(ANSI_CSI_RE, '')
    .trim();
}

function clampActiveProgress(prevProgress: number, candidate: number, max = 99): number {
  const safePrev = Number.isFinite(prevProgress) ? Math.max(0, Math.min(max, Math.round(prevProgress))) : 0;
  const safeCandidate = Number.isFinite(candidate) ? Math.max(0, Math.min(max, Math.round(candidate))) : 0;
  return Math.max(safePrev, safeCandidate);
}

/**
 * Extracts monotonic download/install progress, phase, and byte transfer text
 * from winget, Homebrew, curl, and WSL stdout/stderr lines.
 */
export function parseProgressFromOutputLine(
  rawLine: string,
  prevProgress: number,
  prevPhase: InstallPhase
): ParsedLineProgress {
  const cleanLine = stripAnsiAndControl(rawLine);
  if (!cleanLine || cleanLine === '-' || cleanLine === '\\' || cleanLine === '|' || cleanLine === '/') {
    return {
      progress: Math.max(0, Math.min(99, Math.round(prevProgress))),
      phase: prevPhase,
      isProgressOnlyLine: true,
      cleanLine: null,
    };
  }

  let nextPhase: InstallPhase = prevPhase;
  let candidateProgress = prevProgress;
  let transferredText: string | undefined;
  let isProgressOnlyLine = false;

  const byteMatch = cleanLine.match(BYTE_RATIO_RE);
  if (byteMatch) {
    const curVal = Number.parseFloat(byteMatch[1]);
    const curUnit = byteMatch[2];
    const totVal = Number.parseFloat(byteMatch[3]);
    const totUnit = byteMatch[4];
    const curFactor = BYTE_UNITS[curUnit.toLowerCase()] ?? 1;
    const totFactor = BYTE_UNITS[totUnit.toLowerCase()] ?? 1;
    const totalBytes = totVal * totFactor;

    if (totalBytes > 0 && Number.isFinite(curVal)) {
      const ratio = Math.max(0, Math.min(1, (curVal * curFactor) / totalBytes));
      candidateProgress = 10 + ratio * 62;
      nextPhase = prevPhase === 'installing' || prevPhase === 'verifying' ? prevPhase : 'downloading';
      transferredText = `${byteMatch[1]} ${curUnit} / ${byteMatch[3]} ${totUnit}`;
      isProgressOnlyLine = true;
    }
  } else {
    const pctMatch = cleanLine.match(PERCENT_RE);
    if (pctMatch) {
      const rawPct = Number.parseFloat(pctMatch[1]);
      if (Number.isFinite(rawPct) && rawPct >= 0 && rawPct <= 100) {
        const ratio = rawPct / 100;
        if (prevPhase === 'installing') {
          candidateProgress = 75 + ratio * 21;
          nextPhase = 'installing';
        } else {
          candidateProgress = 10 + ratio * 62;
          nextPhase = prevPhase === 'verifying' ? 'verifying' : 'downloading';
        }
        isProgressOnlyLine =
          PROGRESS_BAR_ONLY_RE.test(cleanLine) ||
          /\b(downloading|progress|o|#)\b/i.test(cleanLine) && cleanLine.replace(PERCENT_RE, '').trim().length <= 16;
      }
    }
  }

  const lower = cleanLine.toLowerCase();
  if (
    lower.includes('successfully installed') ||
    lower.includes('already installed') ||
    lower.includes('was successfully installed')
  ) {
    candidateProgress = Math.max(candidateProgress, 98);
    nextPhase = 'completed';
  } else if (
    lower.includes('starting package install') ||
    lower.includes('installing') ||
    lower.includes('pouring') ||
    lower.includes('moving app') ||
    lower.includes('linking') ||
    lower.includes('running installer')
  ) {
    candidateProgress = Math.max(candidateProgress, 82);
    nextPhase = 'installing';
  } else if (
    lower.includes('verified installer hash') ||
    lower.includes('verifying') ||
    lower.includes('checksum')
  ) {
    candidateProgress = Math.max(candidateProgress, 74);
    nextPhase = 'verifying';
  } else if (lower.includes('downloading ') || lower.includes('retrieving ')) {
    candidateProgress = Math.max(candidateProgress, 12);
    if (nextPhase === 'queued' || nextPhase === 'preparing') {
      nextPhase = 'downloading';
    }
  } else if (
    lower.includes('found ') ||
    lower.includes('fetching ') ||
    lower.includes('checking ')
  ) {
    candidateProgress = Math.max(candidateProgress, 8);
    if (nextPhase === 'queued') {
      nextPhase = 'preparing';
    }
  }

  // While output is still streaming, cap at 99% until the installer process exits with success.
  const finalProgress = clampActiveProgress(prevProgress, candidateProgress, 99);

  return {
    progress: finalProgress,
    phase: nextPhase,
    transferredText,
    isProgressOnlyLine,
    cleanLine,
  };
}

export function createInitialJobItems(
  toolIds: string[],
  startedAtIso: string,
  updateToolIds?: string[],
  uninstallToolIds?: string[]
): Record<string, ToolInstallProgress> {
  const updateSet = new Set(updateToolIds ?? []);
  const uninstallSet = new Set(uninstallToolIds ?? []);
  const items: Record<string, ToolInstallProgress> = {};
  toolIds.forEach((toolId, index) => {
    const action: InstallAction = uninstallSet.has(toolId)
      ? 'uninstall'
      : updateSet.has(toolId)
        ? 'update'
        : 'install';
    const startMsg =
      action === 'uninstall'
        ? 'กำลังเตรียมถอนการติดตั้ง...'
        : action === 'update'
          ? 'กำลังเตรียมการอัปเดต...'
          : 'กำลังเตรียมการติดตั้ง...';
    const queuedMsg =
      action === 'uninstall'
        ? 'รอคิวถอนการติดตั้ง...'
        : action === 'update'
          ? 'รอคิวอัปเดต...'
          : 'รอคิวติดตั้ง...';
    if (index === 0) {
      items[toolId] = {
        toolId,
        action,
        status: 'starting',
        phase: 'preparing',
        progress: 2,
        message: startMsg,
        startedAt: startedAtIso,
        logs: [],
      };
    } else {
      items[toolId] = {
        toolId,
        action,
        status: 'queued',
        phase: 'queued',
        progress: 0,
        message: queuedMsg,
        logs: [],
      };
    }
  });
  return items;
}

export function calculateOverallInstallProgress(
  targetToolIds: string[],
  itemsByToolId: Record<string, ToolInstallProgress>
): number {
  const ids = targetToolIds.length > 0 ? targetToolIds : Object.keys(itemsByToolId);
  if (ids.length === 0) return 0;

  let total = 0;
  for (const id of ids) {
    const raw = itemsByToolId[id]?.progress ?? 0;
    total += Math.max(0, Math.min(100, raw));
  }

  return Math.max(0, Math.min(100, Math.round(total / ids.length)));
}

export function getInstallPhaseLabel(
  phase: InstallPhase,
  action: InstallAction = 'install'
): string {
  if (action === 'uninstall') {
    switch (phase) {
      case 'queued':
        return 'รอคิวถอนการติดตั้ง';
      case 'preparing':
        return 'กำลังเตรียมถอนการติดตั้ง...';
      case 'uninstalling':
        return 'กำลังถอนการติดตั้ง';
      case 'cleaning':
        return 'กำลังล้างไฟล์ตกค้าง';
      case 'completed':
        return 'ถอนการติดตั้งสำเร็จ';
      case 'failed':
        return 'ถอนการติดตั้งไม่สำเร็จ';
      case 'cancelled':
        return 'ยกเลิกแล้ว';
      default:
        return 'กำลังถอนการติดตั้ง';
    }
  }
  if (action === 'update') {
    switch (phase) {
      case 'queued':
        return 'รอคิวอัปเดต';
      case 'preparing':
        return 'กำลังตรวจสอบอัปเดต...';
      case 'downloading':
        return 'กำลังดาวน์โหลดอัปเดต';
      case 'verifying':
        return 'กำลังตรวจสอบไฟล์';
      case 'installing':
        return 'กำลังอัปเดตลงเครื่อง';
      case 'completed':
        return 'อัปเดตสำเร็จ';
      case 'failed':
        return 'อัปเดตไม่สำเร็จ';
      case 'cancelled':
        return 'ยกเลิกแล้ว';
      default:
        return 'กำลังดำเนินการ';
    }
  }
  switch (phase) {
    case 'queued':
      return 'รอคิวติดตั้ง';
    case 'preparing':
      return 'กำลังเตรียมการ...';
    case 'downloading':
      return 'กำลังดาวน์โหลด';
    case 'verifying':
      return 'กำลังตรวจสอบไฟล์';
    case 'installing':
      return 'กำลังติดตั้งลงเครื่อง';
    case 'completed':
      return 'ติดตั้งสำเร็จ';
    case 'failed':
      return 'ติดตั้งไม่สำเร็จ';
    case 'cancelled':
      return 'ยกเลิกแล้ว';
    default:
      return 'กำลังดำเนินการ';
  }
}

export function formatRelativeTimeThai(isoTimestamp: string, nowMs: number = Date.now()): string {
  const date = new Date(isoTimestamp);
  const ts = date.getTime();
  if (Number.isNaN(ts)) return 'เมื่อสักครู่';

  const diffSec = Math.max(0, Math.floor((nowMs - ts) / 1000));
  if (diffSec < 45) return 'เมื่อสักครู่';
  if (diffSec < 3600) {
    const minutes = Math.max(1, Math.floor(diffSec / 60));
    return `${minutes} นาทีที่แล้ว`;
  }
  if (diffSec < 86400) {
    const hours = Math.max(1, Math.floor(diffSec / 3600));
    return `${hours} ชั่วโมงที่แล้ว`;
  }
  if (diffSec < 172800) {
    return 'เมื่อวาน';
  }

  return date.toLocaleDateString('th-TH', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  });
}

export function buildHistoryEntryForTool(
  job: InstallJobState,
  toolId: string,
  os: PlatformOS,
  finishedAtIso: string
): DownloadHistoryEntry | null {
  const item = job.itemsByToolId[toolId];
  const action: InstallAction = item?.action ?? 'install';
  const isCompleted = job.completedIds.includes(toolId) || item?.status === 'success';
  const failure = job.failed.find((f) => f.toolId === toolId);
  const isFailed = Boolean(failure) || item?.status === 'error';
  const isCancelled = item?.status === 'cancelled' || (job.cancelled && !isCompleted && !isFailed);

  let status: DownloadHistoryEntry['status'];
  let phase: InstallPhase;
  let progress: number;
  let message: string;

  if (isCompleted) {
    status = 'completed';
    phase = 'completed';
    progress = 100;
    message =
      action === 'uninstall'
        ? item?.message?.includes('ล้างไฟล์ตกค้าง')
          ? item.message
          : 'ถอนการติดตั้งสำเร็จ'
        : item?.message === 'เป็นเวอร์ชันล่าสุดอยู่แล้ว'
          ? 'เป็นเวอร์ชันล่าสุดอยู่แล้ว'
          : action === 'update'
            ? 'อัปเดตสำเร็จ'
            : 'ติดตั้งสำเร็จ';
  } else if (isFailed) {
    status = 'failed';
    phase = 'failed';
    progress = item?.progress ?? 0;
    message =
      failure?.error ??
      item?.error ??
      (action === 'uninstall'
        ? 'ถอนการติดตั้งไม่สำเร็จ'
        : action === 'update'
          ? 'อัปเดตไม่สำเร็จ'
          : 'ติดตั้งไม่สำเร็จ');
  } else if (isCancelled) {
    status = 'cancelled';
    phase = 'cancelled';
    progress = item?.progress ?? 0;
    message =
      action === 'uninstall'
        ? 'ยกเลิกการถอนการติดตั้งแล้ว'
        : action === 'update'
          ? 'ยกเลิกการอัปเดตแล้ว'
          : 'ยกเลิกการติดตั้งแล้ว';
  } else {
    return null;
  }

  return {
    id: `${job.jobId ?? 'job'}-${toolId}-${Date.parse(finishedAtIso) || Date.now()}`,
    toolId,
    action,
    os,
    method: 'native-install',
    status,
    progress,
    phase,
    message,
    transferredText: item?.transferredText,
    timestamp: item?.finishedAt ?? finishedAtIso,
    logs: item?.logs?.length ? item.logs.slice(-20) : undefined,
  };
}

export function buildHistoryEntriesFromJob(
  job: InstallJobState,
  os: PlatformOS,
  finishedAtIso: string
): DownloadHistoryEntry[] {
  const entries: DownloadHistoryEntry[] = [];
  const ids =
    job.targetToolIds.length > 0 ? job.targetToolIds : Object.keys(job.itemsByToolId);

  for (const toolId of ids) {
    const entry = buildHistoryEntryForTool(job, toolId, os, finishedAtIso);
    if (entry) entries.push(entry);
  }

  return entries;
}
