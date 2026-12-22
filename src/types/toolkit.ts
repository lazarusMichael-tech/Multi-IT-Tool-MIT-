export type PlatformOS = 'windows' | 'macos';

export type DetectedHostOS = PlatformOS | 'linux' | 'unknown';

export type InstallAction = 'install' | 'update' | 'uninstall';

export type InstallPhase =
  | 'queued'
  | 'preparing'
  | 'downloading'
  | 'verifying'
  | 'installing'
  | 'uninstalling'
  | 'cleaning'
  | 'completed'
  | 'failed'
  | 'cancelled';

export interface ToolInstallProgress {
  toolId: string;
  action?: InstallAction;
  status: 'queued' | 'starting' | 'running' | 'success' | 'error' | 'cancelled';
  phase: InstallPhase;
  progress: number;
  transferredText?: string;
  message?: string;
  error?: string;
  startedAt?: string;
  finishedAt?: string;
  logs: string[];
}

export interface DownloadHistoryEntry {
  id: string;
  toolId: string;
  action?: InstallAction;
  title?: string;
  subtitle?: string;
  os: PlatformOS;
  method: 'native-install' | 'manual-download' | 'script-download';
  status: 'completed' | 'failed' | 'cancelled' | 'opened';
  progress: number;
  phase: InstallPhase;
  message: string;
  transferredText?: string;
  timestamp: string;
  logs?: string[];
}

export type InstallComplexity = 'easy' | 'moderate' | 'complex';

export type ToolCategoryId =
  | 'all'
  | 'code-ide'
  | 'web-runtime'
  | 'database-devops'
  | 'network-security'
  | 'virtualization-linux'
  | 'os-boot'
  | 'data-ai'
  | 'design-docs'
  | 'favorites';

export interface PlatformDownload {
  url: string;
  installerLabel: string;
  fileSize: string;
  packageManager: 'winget' | 'brew';
  cliCommand: string;
  requirements: string;
  architectureNote: string;
}

export interface InstallStep {
  title: string;
  detail: string;
  command?: string;
  warning?: string;
}

export interface TroubleshootingItem {
  problem: string;
  solution: string;
  command?: string;
}

export interface DetailedInstallGuide {
  estimatedTime: string;
  prerequisites: string[];
  steps: InstallStep[];
  verifyCommand?: string;
  verifyExpected?: string;
  troubleshooting?: TroubleshootingItem[];
}

export interface GuideStep {
  title: string;
  description: string;
  codeSnippet?: {
    windows: string;
    macos: string;
  };
  tip?: string;
}

export interface ToolCommand {
  id: string;
  label: string;
  description: string;
  group: 'cli' | 'shortcut' | 'config';
  command: {
    windows: string;
    macos: string;
  };
}

export type ToolIconKey =
  | 'vscode'
  | 'git'
  | 'github'
  | 'intellij'
  | 'pycharm'
  | 'androidstudio'
  | 'neovim'
  | 'nodejs'
  | 'python'
  | 'java'
  | 'flutter'
  | 'go'
  | 'postman'
  | 'docker'
  | 'dbeaver'
  | 'mysql'
  | 'postgresql'
  | 'mongodb'
  | 'xampp'
  | 'redis'
  | 'wireshark'
  | 'nmap'
  | 'burpsuite'
  | 'termius'
  | 'filezilla'
  | 'putty'
  | 'ubuntu'
  | 'virtualbox'
  | 'kalilinux'
  | 'anaconda'
  | 'jupyter'
  | 'ollama'
  | 'figma'
  | 'obsidian'
  | 'notion'
  | 'blender'
  | 'sqlite'
  | 'laragon'
  | 'cplusplus'
  | 'dotnet'
  | 'visualstudio'
  | 'cisco'
  | 'drawio'
  | 'terminal'
  | 'cursor'
  | 'bruno'
  | 'windows11'
  | 'windows10'
  | 'windowsserver'
  | 'linux'
  | 'linuxmint'
  | 'fedora'
  | 'archlinux'
  | 'rufus'
  | 'balenaetcher'
  | 'iterm2'
  | 'multipass'
  | 'miniconda'
  | 'pgadmin'
  | 'laravel'
  | 'rider'
  | 'arduino'
  | 'mariadb'
  | 'vmware'
  | 'rust'
  | 'r'
  | 'rstudio'
  | 'php'
  | 'bun';

export interface ITTool {
  id: string;
  name: string;
  developer: string;
  category: Exclude<ToolCategoryId, 'all' | 'favorites'>;
  categoryLabel: string;
  license: string;
  installComplexity: InstallComplexity;
  shortDesc: string;
  overview: string;
  studentUseCases: string[];
  recommendedAddons: {
    name: string;
    detail: string;
  }[];
  accentColor: string;
  iconKey: ToolIconKey;
  docsUrl: string;
  manualDownloadOnly?: boolean;
  supportedOS?: PlatformOS[];
  downloads: Record<PlatformOS, PlatformDownload>;
  detailedInstall: Record<PlatformOS, DetailedInstallGuide>;
  guideSteps: GuideStep[];
  commands: ToolCommand[];
}

export interface StarterPack {
  id: string;
  name: string;
  subtitle: string;
  toolIds: string[];
}

export interface CategoryMeta {
  id: ToolCategoryId;
  label: string;
}

export interface SystemCheckPayload {
  mitSystemCheck: number;
  os?: PlatformOS;
  scannedAt?: string;
  installed: string[];
  versions?: Record<string, string>;
}

export interface ToolUpdateInfo {
  currentVersion?: string;
  availableVersion: string;
}

export interface UpdateCheckPayload {
  os?: PlatformOS;
  checkedAt?: string;
  updates: Record<string, ToolUpdateInfo>;
}

export interface ParsedSystemCheckResult {
  ok: boolean;
  installedIds: string[];
  versions: Record<string, string>;
  ignoredIds: string[];
  detectedOS?: PlatformOS;
  scannedAt?: string;
  error?: string;
}

export interface NativeInstallProgressEvent {
  jobId?: string;
  toolId: string;
  action?: InstallAction;
  index?: number;
  total?: number;
  status: 'starting' | 'running' | 'success' | 'error' | 'cancelled';
  message?: string;
  logLine?: string;
  progress?: number;
  phase?: InstallPhase;
  transferredText?: string;
}

export interface NativeInstallBatchResult {
  ok: boolean;
  cancelled?: boolean;
  installed: string[];
  failed: { toolId: string; error: string }[];
  error?: string;
}

export interface InstallJobState {
  jobId: string | null;
  isRunning: boolean;
  targetToolIds: string[];
  currentToolId: string | null;
  currentIndex: number;
  total: number;
  completedIds: string[];
  failed: { toolId: string; error: string }[];
  itemsByToolId: Record<string, ToolInstallProgress>;
  overallProgress: number;
  statusMessage: string | null;
  logs: string[];
  startedAt: string | null;
  finishedAt: string | null;
  finished: boolean;
  cancelled: boolean;
}

export interface NativeDesktopBridge {
  isDesktopApp?: boolean;
  platform?: PlatformOS;
  scanInstalledTools?: (toolIds: string[]) => Promise<SystemCheckPayload>;
  checkAvailableUpdates?: (toolIds?: string[]) => Promise<UpdateCheckPayload>;
  installTool?: (
    toolId: string,
    options?: { update?: boolean }
  ) => Promise<NativeInstallBatchResult>;
  installBatch?: (
    toolIds: string[],
    options?: { updateToolIds?: string[] }
  ) => Promise<NativeInstallBatchResult>;
  uninstallTool?: (
    toolId: string,
    options?: { deepClean?: boolean }
  ) => Promise<NativeInstallBatchResult>;
  cancelInstall?: () => Promise<{ cancelled: boolean }>;
  onInstallProgress?: (callback: (event: NativeInstallProgressEvent) => void) => () => void;
}

declare global {
  interface Window {
    mitDesktop?: NativeDesktopBridge;
  }
}

