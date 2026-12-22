import type {
  InstallComplexity,
  ITTool,
  PlatformDownload,
  PlatformOS,
  ToolCategoryId,
  ToolCommand,
} from '../types/toolkit';

export interface FilterToolsOptions {
  category: ToolCategoryId;
  query: string;
  favorites: string[];
  complexity?: 'all' | InstallComplexity;
}

export function filterTools(tools: ITTool[], options: FilterToolsOptions): ITTool[] {
  const { category, query, favorites, complexity = 'all' } = options;
  const normalizedQuery = query.trim().toLowerCase();

  return tools.filter((tool) => {
    if (category === 'favorites') {
      if (!favorites.includes(tool.id)) return false;
    } else if (category !== 'all' && tool.category !== category) {
      return false;
    }

    if (complexity !== 'all' && tool.installComplexity !== complexity) {
      return false;
    }

    if (!normalizedQuery) return true;

    const haystack = [
      tool.name,
      tool.developer,
      tool.categoryLabel,
      tool.shortDesc,
      tool.overview,
      tool.downloads.windows.cliCommand,
      tool.downloads.macos.cliCommand,
      ...tool.detailedInstall.windows.steps.map((s) => `${s.title} ${s.detail}`),
      ...tool.detailedInstall.macos.steps.map((s) => `${s.title} ${s.detail}`),
      ...tool.commands.flatMap((c) => [c.label, c.description, c.command.windows, c.command.macos]),
    ]
      .join(' ')
      .toLowerCase();

    return haystack.includes(normalizedQuery);
  });
}

export function getCategoryCounts(
  tools: ITTool[],
  favorites: string[]
): Record<ToolCategoryId, number> {
  const counts: Record<ToolCategoryId, number> = {
    all: tools.length,
    'code-ide': 0,
    'web-runtime': 0,
    'database-devops': 0,
    'network-security': 0,
    'virtualization-linux': 0,
    'os-boot': 0,
    'data-ai': 0,
    'design-docs': 0,
    favorites: favorites.filter((id) => tools.some((t) => t.id === id)).length,
  };

  for (const tool of tools) {
    counts[tool.category] += 1;
  }

  return counts;
}

export function isToolSupportedOnOS(
  tool: Pick<ITTool, 'supportedOS'>,
  os: PlatformOS
): boolean {
  return !tool.supportedOS || tool.supportedOS.includes(os);
}

export function canAutoInstallToolOnOS(
  tool: Pick<ITTool, 'manualDownloadOnly' | 'supportedOS' | 'downloads'>,
  os: PlatformOS
): boolean {
  if (tool.manualDownloadOnly || !isToolSupportedOnOS(tool, os)) return false;
  const cmd = tool.downloads[os].cliCommand.trim();
  if (os === 'windows') {
    return cmd.startsWith('winget ') || cmd.startsWith('wsl ');
  }
  return cmd.startsWith('brew ');
}

export function getPlatformDownload(tool: ITTool, os: PlatformOS): PlatformDownload {
  return tool.downloads[os];
}

export function filterCommands(
  commands: ToolCommand[],
  query: string,
  group: 'all' | ToolCommand['group'],
  os: PlatformOS
): ToolCommand[] {
  const normalizedQuery = query.trim().toLowerCase();

  return commands.filter((cmd) => {
    if (group !== 'all' && cmd.group !== group) return false;
    if (!normalizedQuery) return true;

    const haystack = `${cmd.label} ${cmd.description} ${cmd.command[os]}`.toLowerCase();
    return haystack.includes(normalizedQuery);
  });
}

export function getUpgradeCliCommand(cliCommand: string): string {
  const trimmed = cliCommand.trim();
  if (trimmed.startsWith('winget install ')) {
    return `winget upgrade ${trimmed.slice('winget install '.length)}`;
  }
  if (trimmed.startsWith('brew install ')) {
    return `brew upgrade ${trimmed.slice('brew install '.length)}`;
  }
  if (trimmed.startsWith('wsl --install')) {
    return 'wsl --update';
  }
  return trimmed;
}

export function generateInstallScript(
  tools: ITTool[],
  os: PlatformOS,
  installedIds: string[] = [],
  availableUpdateIds?: string[]
): {
  filename: string;
  shellLabel: string;
  content: string;
} {
  const installedSet = new Set(installedIds);
  const updateSet = availableUpdateIds ? new Set(availableUpdateIds) : null;

  if (os === 'windows') {
    const header = [
      '# Multi IT Tool (MIT) — Windows Batch Installer (PowerShell + winget)',
      '# วิธีใช้: คลิกขวาแล้วเลือก Run with PowerShell หรือวางคำสั่งใน PowerShell',
      '',
    ];

    if (tools.length === 0) {
      return {
        filename: 'mit-setup-windows.ps1',
        shellLabel: 'PowerShell (winget)',
        content: `${header.join('\n')}# ยังไม่มีโปรแกรมในคิวติดตั้ง — กรุณาเลือกโปรแกรมอย่างน้อย 1 รายการ\n`,
      };
    }

    const lines = tools.flatMap((tool) => {
      if (!isToolSupportedOnOS(tool, 'windows')) {
        return [
          `# ข้าม ${tool.name} (รองรับเฉพาะ macOS)`,
          '',
        ];
      }
      if (tool.manualDownloadOnly || !canAutoInstallToolOnOS(tool, 'windows')) {
        return [
          `Write-Host "เปิดหน้าดาวน์โหลดทางการของ ${tool.name}..." -ForegroundColor Yellow`,
          `Start-Process "${tool.downloads.windows.url}"`,
          '',
        ];
      }
      const isInstalled = installedSet.has(tool.id);
      if (isInstalled && updateSet && !updateSet.has(tool.id)) {
        return [
          `# ข้าม ${tool.name} (เป็นเวอร์ชันล่าสุดอยู่แล้ว)`,
          '',
        ];
      }
      const isUpdate = isInstalled && (!updateSet || updateSet.has(tool.id));
      const rawCmd = tool.downloads.windows.cliCommand;
      const cmd = isUpdate ? getUpgradeCliCommand(rawCmd) : rawCmd;
      const isWinget = cmd.startsWith('winget ');
      return [
        `Write-Host "${isUpdate ? 'กำลังอัปเดต' : 'กำลังติดตั้ง'} ${tool.name}..." -ForegroundColor Cyan`,
        isWinget ? `${cmd} --accept-package-agreements --accept-source-agreements` : cmd,
        '',
      ];
    });

    lines.push('Write-Host "ติดตั้งเครื่องมือทั้งหมดเรียบร้อยแล้ว!" -ForegroundColor Green');

    return {
      filename: 'mit-setup-windows.ps1',
      shellLabel: 'PowerShell (winget)',
      content: [...header, ...lines].join('\n'),
    };
  }

  const header = [
    '#!/usr/bin/env bash',
    '# Multi IT Tool (MIT) — macOS Batch Installer (Homebrew)',
    '# วิธีใช้: chmod +x mit-setup-macos.sh && ./mit-setup-macos.sh',
    '',
  ];

  if (tools.length === 0) {
    return {
      filename: 'mit-setup-macos.sh',
      shellLabel: 'Terminal / zsh (Homebrew)',
      content: `${header.join('\n')}# ยังไม่มีโปรแกรมในคิวติดตั้ง — กรุณาเลือกโปรแกรมอย่างน้อย 1 รายการ\n`,
    };
  }

  const brewCheck = [
    'if ! command -v brew >/dev/null 2>&1; then',
    '  echo "ไม่พบ Homebrew กำลังติดตั้ง Homebrew..."',
    '  /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"',
    'fi',
    '',
  ];

  const lines = tools.flatMap((tool) => {
    if (!isToolSupportedOnOS(tool, 'macos')) {
      return [
        `# ข้าม ${tool.name} (รองรับเฉพาะ Windows)`,
        '',
      ];
    }
    if (tool.manualDownloadOnly || !canAutoInstallToolOnOS(tool, 'macos')) {
      return [
        `echo "เปิดหน้าดาวน์โหลดทางการของ ${tool.name}..."`,
        `open "${tool.downloads.macos.url}"`,
        '',
      ];
    }
    const isInstalled = installedSet.has(tool.id);
    if (isInstalled && updateSet && !updateSet.has(tool.id)) {
      return [
        `# ข้าม ${tool.name} (เป็นเวอร์ชันล่าสุดอยู่แล้ว)`,
        '',
      ];
    }
    const isUpdate = isInstalled && (!updateSet || updateSet.has(tool.id));
    const rawCmd = tool.downloads.macos.cliCommand;
    const cmd = isUpdate ? getUpgradeCliCommand(rawCmd) : rawCmd;
    return [
      `echo "${isUpdate ? 'กำลังอัปเดต' : 'กำลังติดตั้ง'} ${tool.name}..."`,
      cmd,
      '',
    ];
  });

  lines.push('echo "ติดตั้งเครื่องมือทั้งหมดเรียบร้อยแล้ว!"');

  return {
    filename: 'mit-setup-macos.sh',
    shellLabel: 'Terminal / zsh (Homebrew)',
    content: [...header, ...brewCheck, ...lines].join('\n'),
  };
}

export function toggleIdInList(list: string[], id: string): string[] {
  return list.includes(id) ? list.filter((item) => item !== id) : [...list, id];
}
