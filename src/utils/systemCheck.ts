import type {
  InstallJobState,
  InstallPhase,
  ITTool,
  NativeInstallProgressEvent,
  ParsedSystemCheckResult,
  PlatformOS,
  SystemCheckPayload,
  ToolInstallProgress,
} from '../types/toolkit';
import {
  calculateOverallInstallProgress,
  parseProgressFromOutputLine,
} from './installProgress';

export interface ToolDetectionProbe {
  windows: {
    commands?: string[];
    paths?: string[];
    wslDistro?: string;
    vboxMatch?: string;
    versionCmd?: string;
  };
  macos: {
    commands?: string[];
    apps?: string[];
    vboxMatch?: string;
    versionCmd?: string;
  };
}

/**
 * Real-world detection probes for all 36 MIT tools across Windows and macOS.
 * Used both by the generated PowerShell/Bash System Check script and as a
 * reference spec when wrapping MIT into a native Desktop app (Electron / Tauri).
 */
export const SYSTEM_CHECK_PROBES: Record<string, ToolDetectionProbe> = {
  vscode: {
    windows: {
      commands: ['code'],
      paths: [
        '$env:LOCALAPPDATA\\Programs\\Microsoft VS Code\\Code.exe',
        'C:\\Program Files\\Microsoft VS Code\\Code.exe',
      ],
      versionCmd: '(code --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['code'],
      apps: ['Visual Studio Code.app'],
      versionCmd: 'code --version 2>/dev/null | head -n 1',
    },
  },
  git: {
    windows: {
      commands: ['git'],
      paths: ['C:\\Program Files\\Git\\cmd\\git.exe'],
      versionCmd: '(git --version 2>$null)',
    },
    macos: {
      commands: ['git'],
      versionCmd: 'git --version 2>/dev/null',
    },
  },
  'github-desktop': {
    windows: {
      commands: ['github'],
      paths: ['$env:LOCALAPPDATA\\GitHubDesktop\\GitHubDesktop.exe'],
    },
    macos: {
      apps: ['GitHub Desktop.app'],
    },
  },
  intellij: {
    windows: {
      commands: ['idea64', 'idea'],
      paths: [
        'C:\\Program Files\\JetBrains\\IntelliJ IDEA*\\bin\\idea64.exe',
        '$env:LOCALAPPDATA\\Programs\\IntelliJ IDEA*\\bin\\idea64.exe',
      ],
    },
    macos: {
      apps: ['IntelliJ IDEA CE.app', 'IntelliJ IDEA.app'],
    },
  },
  pycharm: {
    windows: {
      commands: ['pycharm64', 'pycharm'],
      paths: [
        'C:\\Program Files\\JetBrains\\PyCharm*\\bin\\pycharm64.exe',
        '$env:LOCALAPPDATA\\Programs\\PyCharm*\\bin\\pycharm64.exe',
      ],
    },
    macos: {
      apps: ['PyCharm CE.app', 'PyCharm.app'],
    },
  },
  'android-studio': {
    windows: {
      paths: [
        'C:\\Program Files\\Android\\Android Studio\\bin\\studio64.exe',
        '$env:LOCALAPPDATA\\Programs\\Android Studio\\bin\\studio64.exe',
      ],
    },
    macos: {
      apps: ['Android Studio.app'],
    },
  },
  neovim: {
    windows: {
      commands: ['nvim'],
      versionCmd: '(nvim --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['nvim'],
      versionCmd: 'nvim --version 2>/dev/null | head -n 1',
    },
  },
  nodejs: {
    windows: {
      commands: ['node'],
      paths: ['C:\\Program Files\\nodejs\\node.exe'],
      versionCmd: '(node -v 2>$null)',
    },
    macos: {
      commands: ['node'],
      versionCmd: 'node -v 2>/dev/null',
    },
  },
  python: {
    windows: {
      commands: ['python', 'py'],
      versionCmd: '(python --version 2>$null)',
    },
    macos: {
      commands: ['python3'],
      versionCmd: 'python3 --version 2>/dev/null',
    },
  },
  java: {
    windows: {
      commands: ['javac', 'java'],
      versionCmd: '(java -version 2>&1 | Select-Object -First 1)',
    },
    macos: {
      commands: ['javac', 'java'],
      versionCmd: 'java -version 2>&1 | head -n 1',
    },
  },
  flutter: {
    windows: {
      commands: ['flutter'],
      paths: ['C:\\src\\flutter\\bin\\flutter.bat', 'C:\\flutter\\bin\\flutter.bat'],
      versionCmd: '(flutter --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['flutter'],
      versionCmd: 'flutter --version 2>/dev/null | head -n 1',
    },
  },
  go: {
    windows: {
      commands: ['go'],
      paths: ['C:\\Program Files\\Go\\bin\\go.exe'],
      versionCmd: '(go version 2>$null)',
    },
    macos: {
      commands: ['go'],
      versionCmd: 'go version 2>/dev/null',
    },
  },
  postman: {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\Postman\\Postman.exe',
        'C:\\Program Files\\Postman\\Postman.exe',
      ],
    },
    macos: {
      apps: ['Postman.app'],
    },
  },
  docker: {
    windows: {
      commands: ['docker'],
      paths: ['C:\\Program Files\\Docker\\Docker\\Docker Desktop.exe'],
      versionCmd: '(docker --version 2>$null)',
    },
    macos: {
      commands: ['docker'],
      apps: ['Docker.app'],
      versionCmd: 'docker --version 2>/dev/null',
    },
  },
  dbeaver: {
    windows: {
      paths: [
        'C:\\Program Files\\DBeaver\\dbeaver.exe',
        '$env:LOCALAPPDATA\\DBeaver\\dbeaver.exe',
      ],
    },
    macos: {
      apps: ['DBeaver.app'],
    },
  },
  'mysql-workbench': {
    windows: {
      paths: ['C:\\Program Files\\MySQL\\MySQL Workbench*\\MySQLWorkbench.exe'],
    },
    macos: {
      apps: ['MySQLWorkbench.app'],
    },
  },
  postgresql: {
    windows: {
      commands: ['psql'],
      paths: ['C:\\Program Files\\PostgreSQL\\*\\bin\\psql.exe'],
      versionCmd: '(psql --version 2>$null)',
    },
    macos: {
      commands: ['psql'],
      apps: ['Postgres.app'],
      versionCmd: 'psql --version 2>/dev/null',
    },
  },
  pgadmin: {
    windows: {
      paths: [
        'C:\\Program Files\\pgAdmin 4\\runtime\\pgAdmin4.exe',
        '$env:LOCALAPPDATA\\Programs\\pgAdmin 4\\runtime\\pgAdmin4.exe',
      ],
    },
    macos: {
      apps: ['pgAdmin 4.app'],
    },
  },
  mongodb: {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\MongoDBCompass\\MongoDBCompass.exe',
        'C:\\Program Files\\MongoDB Compass\\MongoDBCompass.exe',
      ],
    },
    macos: {
      apps: ['MongoDB Compass.app'],
    },
  },
  xampp: {
    windows: {
      paths: ['C:\\xampp\\xampp-control.exe', 'D:\\xampp\\xampp-control.exe'],
    },
    macos: {
      apps: ['XAMPP'],
    },
  },
  redis: {
    windows: {
      commands: ['redis-cli'],
      paths: [
        '$env:LOCALAPPDATA\\Programs\\Redis Insight\\Redis Insight.exe',
        'C:\\Program Files\\Redis Insight\\Redis Insight.exe',
      ],
    },
    macos: {
      commands: ['redis-cli'],
      apps: ['Redis Insight.app', 'RedisInsight.app'],
    },
  },
  wireshark: {
    windows: {
      commands: ['tshark'],
      paths: ['C:\\Program Files\\Wireshark\\Wireshark.exe'],
    },
    macos: {
      commands: ['tshark'],
      apps: ['Wireshark.app'],
    },
  },
  nmap: {
    windows: {
      commands: ['nmap'],
      paths: ['C:\\Program Files (x86)\\Nmap\\nmap.exe', 'C:\\Program Files\\Nmap\\nmap.exe'],
      versionCmd: '(nmap --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['nmap'],
      versionCmd: 'nmap --version 2>/dev/null | head -n 1',
    },
  },
  burpsuite: {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\Programs\\BurpSuiteCommunity\\BurpSuiteCommunity.exe',
        'C:\\Program Files\\BurpSuiteCommunity\\BurpSuiteCommunity.exe',
      ],
    },
    macos: {
      apps: ['Burp Suite Community Edition.app'],
    },
  },
  termius: {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\Programs\\Termius\\Termius.exe',
        'C:\\Program Files\\Termius\\Termius.exe',
      ],
    },
    macos: {
      apps: ['Termius.app'],
    },
  },
  filezilla: {
    windows: {
      paths: ['C:\\Program Files\\FileZilla FTP Client\\filezilla.exe'],
    },
    macos: {
      apps: ['FileZilla.app'],
    },
  },
  putty: {
    windows: {
      commands: ['putty'],
      paths: ['C:\\Program Files\\PuTTY\\putty.exe', 'C:\\Program Files (x86)\\PuTTY\\putty.exe'],
    },
    macos: {
      commands: ['putty'],
    },
  },
  'wsl-ubuntu': {
    windows: {
      wslDistro: 'Ubuntu',
    },
    macos: {},
  },
  multipass: {
    windows: {
      commands: ['multipass'],
      paths: ['C:\\Program Files\\Multipass\\bin\\multipass.exe'],
      versionCmd: '(multipass version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['multipass'],
      versionCmd: 'multipass version 2>/dev/null | head -n 1',
    },
  },
  virtualbox: {
    windows: {
      commands: ['VBoxManage'],
      paths: ['C:\\Program Files\\Oracle\\VirtualBox\\VirtualBox.exe'],
      versionCmd: '(VBoxManage --version 2>$null)',
    },
    macos: {
      commands: ['VBoxManage'],
      apps: ['VirtualBox.app'],
      versionCmd: 'VBoxManage --version 2>/dev/null',
    },
  },
  'kali-linux': {
    windows: {
      wslDistro: 'kali',
      vboxMatch: 'kali',
    },
    macos: {
      vboxMatch: 'kali',
    },
  },
  anaconda: {
    windows: {
      paths: [
        '$env:USERPROFILE\\anaconda3\\Scripts\\conda.exe',
        'C:\\ProgramData\\anaconda3\\Scripts\\conda.exe',
      ],
      versionCmd: '(conda --version 2>$null)',
    },
    macos: {
      apps: ['Anaconda-Navigator.app'],
      versionCmd: 'conda --version 2>/dev/null',
    },
  },
  miniconda: {
    windows: {
      commands: ['conda'],
      paths: ['$env:USERPROFILE\\miniconda3\\Scripts\\conda.exe'],
      versionCmd: '(conda --version 2>$null)',
    },
    macos: {
      commands: ['conda'],
      versionCmd: 'conda --version 2>/dev/null',
    },
  },
  jupyter: {
    windows: {
      commands: ['jupyter'],
      versionCmd: '(jupyter --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['jupyter'],
      versionCmd: 'jupyter --version 2>/dev/null | head -n 1',
    },
  },
  ollama: {
    windows: {
      commands: ['ollama'],
      paths: ['$env:LOCALAPPDATA\\Programs\\Ollama\\ollama app.exe'],
      versionCmd: '(ollama --version 2>$null)',
    },
    macos: {
      commands: ['ollama'],
      apps: ['Ollama.app'],
      versionCmd: 'ollama --version 2>/dev/null',
    },
  },
  figma: {
    windows: {
      paths: ['$env:LOCALAPPDATA\\Figma\\Figma.exe'],
    },
    macos: {
      apps: ['Figma.app'],
    },
  },
  obsidian: {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\Obsidian\\Obsidian.exe',
        '$env:LOCALAPPDATA\\Programs\\obsidian\\Obsidian.exe',
      ],
    },
    macos: {
      apps: ['Obsidian.app'],
    },
  },
  notion: {
    windows: {
      paths: ['$env:LOCALAPPDATA\\Programs\\Notion\\Notion.exe'],
    },
    macos: {
      apps: ['Notion.app'],
    },
  },
  blender: {
    windows: {
      commands: ['blender'],
      paths: ['C:\\Program Files\\Blender Foundation\\Blender*\\blender.exe'],
      versionCmd: '(blender --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['blender'],
      apps: ['Blender.app'],
      versionCmd: 'blender --version 2>/dev/null | head -n 1',
    },
  },
  'mysql-server': {
    windows: {
      commands: ['mysqld', 'mysql'],
      paths: ['C:\\Program Files\\MySQL\\MySQL Server*\\bin\\mysqld.exe'],
      versionCmd: '(mysql --version 2>$null)',
    },
    macos: {
      commands: ['mysqld', 'mysql'],
      versionCmd: 'mysql --version 2>/dev/null',
    },
  },
  'sqlite-browser': {
    windows: {
      paths: [
        'C:\\Program Files\\DB Browser for SQLite\\DB Browser for SQLite.exe',
        'C:\\Program Files (x86)\\DB Browser for SQLite\\DB Browser for SQLite.exe',
      ],
    },
    macos: {
      apps: ['DB Browser for SQLite.app'],
    },
  },
  laragon: {
    windows: {
      paths: ['C:\\laragon\\laragon.exe', 'D:\\laragon\\laragon.exe'],
    },
    macos: {},
  },
  'laravel-herd': {
    windows: {
      commands: ['herd'],
      paths: ['$env:LOCALAPPDATA\\Programs\\Herd\\Herd.exe'],
    },
    macos: {
      commands: ['herd'],
      apps: ['Herd.app'],
    },
  },
  'cpp-gcc': {
    windows: {
      commands: ['g++', 'gcc'],
      paths: ['C:\\msys64\\ucrt64\\bin\\g++.exe', 'C:\\MinGW\\bin\\g++.exe'],
      versionCmd: '(g++ --version 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['clang++', 'g++'],
      versionCmd: 'clang++ --version 2>/dev/null | head -n 1',
    },
  },
  'dotnet-sdk': {
    windows: {
      commands: ['dotnet'],
      paths: ['C:\\Program Files\\dotnet\\dotnet.exe'],
      versionCmd: '(dotnet --version 2>$null)',
    },
    macos: {
      commands: ['dotnet'],
      versionCmd: 'dotnet --version 2>/dev/null',
    },
  },
  'visual-studio': {
    windows: {
      paths: [
        'C:\\Program Files\\Microsoft Visual Studio\\2022\\Community\\Common7\\IDE\\devenv.exe',
        'C:\\Program Files\\Microsoft Visual Studio\\*\\Community\\Common7\\IDE\\devenv.exe',
      ],
    },
    macos: {},
  },
  rider: {
    windows: {
      commands: ['rider64', 'rider'],
      paths: [
        'C:\\Program Files\\JetBrains\\JetBrains Rider*\\bin\\rider64.exe',
        '$env:LOCALAPPDATA\\Programs\\Rider*\\bin\\rider64.exe',
      ],
    },
    macos: {
      apps: ['Rider.app'],
    },
  },
  'cisco-packet-tracer': {
    windows: {
      paths: ['C:\\Program Files\\Cisco Packet Tracer*\\bin\\PacketTracer.exe'],
    },
    macos: {
      apps: ['Cisco Packet Tracer 8.2.2', 'Cisco Packet Tracer'],
    },
  },
  drawio: {
    windows: {
      paths: [
        'C:\\Program Files\\draw.io\\draw.io.exe',
        '$env:LOCALAPPDATA\\Programs\\draw.io\\draw.io.exe',
      ],
    },
    macos: {
      apps: ['draw.io.app'],
    },
  },
  'windows-terminal': {
    windows: {
      commands: ['wt'],
    },
    macos: {},
  },
  iterm2: {
    windows: {},
    macos: {
      apps: ['iTerm.app'],
    },
  },
  cursor: {
    windows: {
      commands: ['cursor'],
      paths: ['$env:LOCALAPPDATA\\Programs\\cursor\\Cursor.exe'],
    },
    macos: {
      commands: ['cursor'],
      apps: ['Cursor.app'],
    },
  },
  bruno: {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\Programs\\bruno\\Bruno.exe',
        'C:\\Program Files\\Bruno\\Bruno.exe',
      ],
    },
    macos: {
      apps: ['Bruno.app'],
    },
  },
  rufus: {
    windows: {
      commands: ['rufus'],
      paths: [
        '$env:LOCALAPPDATA\\Microsoft\\WinGet\\Links\\rufus.exe',
        'C:\\Program Files\\Rufus\\rufus.exe',
      ],
    },
    macos: {},
  },
  'balena-etcher': {
    windows: {
      paths: [
        '$env:LOCALAPPDATA\\Programs\\balena-etcher\\balenaEtcher.exe',
        'C:\\Program Files\\balenaEtcher\\balenaEtcher.exe',
      ],
    },
    macos: {
      apps: ['balenaEtcher.app'],
    },
  },
  'windows-11': {
    windows: {
      paths: ['C:\\Windows\\System32\\winver.exe'],
      vboxMatch: 'win11',
    },
    macos: {
      vboxMatch: 'win11',
    },
  },
  'windows-10': {
    windows: {
      vboxMatch: 'win10',
    },
    macos: {
      vboxMatch: 'win10',
    },
  },
  'windows-server-2022': {
    windows: {
      paths: ['C:\\Windows\\System32\\ServerManager.exe'],
      vboxMatch: '2022',
    },
    macos: {
      vboxMatch: '2022',
    },
  },
  'windows-server-2025': {
    windows: {
      paths: ['C:\\Windows\\System32\\ServerManager.exe'],
      vboxMatch: '2025',
    },
    macos: {
      vboxMatch: '2025',
    },
  },
  'ubuntu-desktop': {
    windows: {
      wslDistro: 'Ubuntu',
      vboxMatch: 'ubuntu',
    },
    macos: {
      vboxMatch: 'ubuntu',
    },
  },
  'linux-mint': {
    windows: {
      vboxMatch: 'mint',
    },
    macos: {
      vboxMatch: 'mint',
    },
  },
  fedora: {
    windows: {
      wslDistro: 'Fedora',
      vboxMatch: 'fedora',
    },
    macos: {
      vboxMatch: 'fedora',
    },
  },
  'arch-linux': {
    windows: {
      wslDistro: 'Arch',
      vboxMatch: 'arch',
    },
    macos: {
      vboxMatch: 'arch',
    },
  },
  'arduino-ide': {
    windows: {
      commands: ['arduino-ide'],
      paths: [
        '$env:LOCALAPPDATA\\Programs\\Arduino IDE\\Arduino IDE.exe',
        'C:\\Program Files\\Arduino IDE\\Arduino IDE.exe',
        'C:\\Program Files (x86)\\Arduino\\arduino.exe',
      ],
    },
    macos: {
      apps: ['Arduino IDE.app', 'Arduino.app'],
    },
  },
  mariadb: {
    windows: {
      commands: ['mariadb', 'mariadbd'],
      paths: [
        'C:\\Program Files\\MariaDB*\\bin\\mariadb.exe',
        'C:\\Program Files\\MariaDB*\\bin\\mysqld.exe',
      ],
      versionCmd: '(mariadb --version 2>$null)',
    },
    macos: {
      commands: ['mariadb', 'mariadbd'],
      versionCmd: 'mariadb --version 2>/dev/null',
    },
  },
  'vmware-workstation-pro': {
    windows: {
      commands: ['vmware', 'vmrun'],
      paths: [
        'C:\\Program Files (x86)\\VMware\\VMware Workstation\\vmware.exe',
        'C:\\Program Files\\VMware\\VMware Workstation\\vmware.exe',
        'D:\\VMware Workstation\\vmware.exe',
      ],
    },
    macos: {},
  },
  rust: {
    windows: {
      commands: ['rustc', 'cargo', 'rustup'],
      paths: ['$env:USERPROFILE\\.cargo\\bin\\rustc.exe'],
      versionCmd: '(rustc --version 2>$null)',
    },
    macos: {
      commands: ['rustc', 'cargo'],
      versionCmd: 'rustc --version 2>/dev/null',
    },
  },
  'r-lang': {
    windows: {
      commands: ['Rscript', 'R'],
      paths: ['C:\\Program Files\\R\\R-*\\bin\\Rscript.exe'],
      versionCmd: '(Rscript --version 2>&1 | Select-Object -First 1)',
    },
    macos: {
      commands: ['Rscript', 'R'],
      apps: ['R.app'],
      versionCmd: 'Rscript --version 2>&1 | head -n 1',
    },
  },
  rstudio: {
    windows: {
      paths: [
        'C:\\Program Files\\RStudio\\rstudio.exe',
        '$env:LOCALAPPDATA\\Programs\\RStudio\\rstudio.exe',
      ],
    },
    macos: {
      apps: ['RStudio.app'],
    },
  },
  php: {
    windows: {
      commands: ['php'],
      paths: [
        '$env:LOCALAPPDATA\\Microsoft\\WinGet\\Links\\php.exe',
        'C:\\php\\php.exe',
      ],
      versionCmd: '(php -v 2>$null | Select-Object -First 1)',
    },
    macos: {
      commands: ['php'],
      versionCmd: 'php -v 2>/dev/null | head -n 1',
    },
  },
  bun: {
    windows: {
      commands: ['bun'],
      paths: ['$env:USERPROFILE\\.bun\\bin\\bun.exe'],
      versionCmd: '(bun --version 2>$null)',
    },
    macos: {
      commands: ['bun'],
      versionCmd: 'bun --version 2>/dev/null',
    },
  },
};

function sanitizeVersionString(raw: unknown): string | null {
  if (typeof raw !== 'string') return null;
  const cleaned = raw.trim().replace(/\s+/g, ' ');
  if (!cleaned) return null;
  const semver = cleaned.match(/v?\d+\.\d+(?:\.\d+)?/);
  if (semver) {
    return semver[0].startsWith('v') ? semver[0] : `v${semver[0]}`;
  }
  return cleaned.slice(0, 24);
}

export function generateSystemCheckScript(
  tools: ITTool[],
  os: PlatformOS
): {
  filename: string;
  shellLabel: string;
  content: string;
} {
  if (os === 'windows') {
    const probeEntries = tools.map((tool) => {
      const probe = SYSTEM_CHECK_PROBES[tool.id]?.windows;
      const checks: string[] = [];

      if (probe?.commands?.length) {
        const cmdChecks = probe.commands.map(
          (cmd) => `(Get-Command '${cmd}' -ErrorAction SilentlyContinue)`
        );
        checks.push(...cmdChecks);
      }
      if (probe?.paths?.length) {
        const pathChecks = probe.paths.map((p) => `(Test-Path "${p}")`);
        checks.push(...pathChecks);
      }
      if (probe?.wslDistro) {
        checks.push(`($wslList -match '${probe.wslDistro}')`);
      }
      if (probe?.vboxMatch) {
        checks.push(`($vboxVms -match '${probe.vboxMatch}')`);
      }

      const condition = checks.length > 0 ? checks.join(' -or ') : '$false';
      const versionLine = probe?.versionCmd
        ? `  $v = ${probe.versionCmd}; if ($v) { $versions['${tool.id}'] = "$v".Trim() }`
        : '';

      return [
        `if (${condition}) {`,
        `  $installed += '${tool.id}'`,
        ...(versionLine ? [versionLine] : []),
        `}`,
      ].join('\n');
    });

    const scriptLines = [
      '# Multi IT Tool (MIT) — Windows System Check (Read-Only)',
      '# วิธีใช้: เปิด PowerShell แล้ววางสคริปต์นี้ ผลลัพธ์จะถูกคัดลอกลงคลิปบอร์ดอัตโนมัติ',
      '$ErrorActionPreference = "SilentlyContinue"',
      '$installed = @()',
      '$versions = @{}',
      '$wslList = if (Get-Command wsl -ErrorAction SilentlyContinue) { (wsl -l -q 2>$null) -join "`n" } else { "" }',
      '$vboxVms = if (Get-Command VBoxManage -ErrorAction SilentlyContinue) { (VBoxManage list vms 2>$null) -join "`n" } else { "" }',
      '',
      ...probeEntries,
      '',
      '$result = [ordered]@{',
      '  mitSystemCheck = 1',
      '  os = "windows"',
      '  scannedAt = (Get-Date).ToString("o")',
      '  installed = $installed',
      '  versions = $versions',
      '} | ConvertTo-Json -Compress',
      '',
      'Set-Clipboard -Value $result',
      'Write-Host ""',
      'Write-Host "สแกนเสร็จแล้ว! พบ $($installed.Count) โปรแกรม และคัดลอกผลลัพธ์ลงคลิปบอร์ดแล้ว (กด Ctrl+V ในแอป MIT)" -ForegroundColor Green',
      'Write-Output $result',
    ];

    return {
      filename: 'mit-system-check.ps1',
      shellLabel: 'Windows PowerShell',
      content: scriptLines.join('\n'),
    };
  }

  // macOS Bash / zsh script
  const macEntries = tools.map((tool) => {
    const probe = SYSTEM_CHECK_PROBES[tool.id]?.macos;
    const checks: string[] = [];

    if (probe?.commands?.length) {
      for (const cmd of probe.commands) {
        checks.push(`command -v "${cmd}" >/dev/null 2>&1`);
      }
    }
    if (probe?.apps?.length) {
      for (const app of probe.apps) {
        checks.push(`[ -e "/Applications/${app}" ] || [ -e "$HOME/Applications/${app}" ]`);
      }
    }
    if (probe?.vboxMatch) {
      checks.push(`echo "$VBOX_VMS" | grep -iq "${probe.vboxMatch}"`);
    }

    const condition = checks.length > 0 ? checks.join(' || ') : 'false';
    const versionPart = probe?.versionCmd
      ? `  v=$(${probe.versionCmd} | tr -d '"' | tr -d '\\n' | head -c 40)\n  [ -n "$v" ] && add_version "${tool.id}" "$v"`
      : '';

    return [
      `if ${condition}; then`,
      `  add_installed "${tool.id}"`,
      ...(versionPart ? [versionPart] : []),
      `fi`,
    ].join('\n');
  });

  const macScriptLines = [
    '#!/usr/bin/env bash',
    '# Multi IT Tool (MIT) — macOS System Check (Read-Only)',
    '# วิธีใช้: เปิด Terminal แล้ววางสคริปต์นี้ ผลลัพธ์จะถูกคัดลอกลงคลิปบอร์ดอัตโนมัติ',
    'INSTALLED=""',
    'VERSIONS=""',
    'VBOX_VMS=$(command -v VBoxManage >/dev/null 2>&1 && VBoxManage list vms 2>/dev/null || true)',
    '',
    'add_installed() {',
    '  [ -n "$INSTALLED" ] && INSTALLED="$INSTALLED,"',
    '  INSTALLED="${INSTALLED}\"$1\""',
    '}',
    'add_version() {',
    '  [ -n "$VERSIONS" ] && VERSIONS="$VERSIONS,"',
    '  VERSIONS="${VERSIONS}\"$1\":\"$2\""',
    '}',
    '',
    ...macEntries,
    '',
    'NOW=$(date -u +"%Y-%m-%dT%H:%M:%SZ")',
    'RESULT="{\\"mitSystemCheck\\":1,\\"os\\":\\"macos\\",\\"scannedAt\\":\\"$NOW\\",\\"installed\\":[$INSTALLED],\\"versions\\":{$VERSIONS}}"',
    'printf "%s" "$RESULT" | pbcopy',
    'echo ""',
    'echo "สแกนเสร็จแล้ว! คัดลอกผลลัพธ์ลงคลิปบอร์ดแล้ว (กด Cmd+V ในแอป MIT)"',
    'echo "$RESULT"',
  ];

  return {
    filename: 'mit-system-check.sh',
    shellLabel: 'macOS Terminal (zsh / bash)',
    content: macScriptLines.join('\n'),
  };
}

export function parseSystemCheckResult(
  rawInput: string,
  validToolIds: string[]
): ParsedSystemCheckResult {
  const trimmed = rawInput.trim();
  if (!trimmed) {
    return {
      ok: false,
      installedIds: [],
      versions: {},
      ignoredIds: [],
      error: 'กรุณาวางผลลัพธ์ที่ได้จากการรันสคริปต์ก่อนกดนำเข้า',
    };
  }

  const validSet = new Set(validToolIds);

  // Attempt 1: Extract JSON object from raw text (tolerates surrounding terminal lines)
  const firstBrace = trimmed.indexOf('{');
  const lastBrace = trimmed.lastIndexOf('}');
  if (firstBrace !== -1 && lastBrace > firstBrace) {
    const jsonCandidate = trimmed.slice(firstBrace, lastBrace + 1);
    try {
      const parsed = JSON.parse(jsonCandidate) as Partial<SystemCheckPayload>;
      if (parsed && Array.isArray(parsed.installed)) {
        const installedIds: string[] = [];
        const ignoredIds: string[] = [];
        const seen = new Set<string>();

        for (const item of parsed.installed) {
          if (typeof item !== 'string') continue;
          const id = item.trim();
          if (!id || seen.has(id)) continue;
          seen.add(id);
          if (validSet.has(id)) {
            installedIds.push(id);
          } else {
            ignoredIds.push(id);
          }
        }

        const versions: Record<string, string> = {};
        if (parsed.versions && typeof parsed.versions === 'object') {
          for (const [id, rawVersion] of Object.entries(parsed.versions)) {
            if (!validSet.has(id)) continue;
            const cleanVer = sanitizeVersionString(rawVersion);
            if (cleanVer) {
              versions[id] = cleanVer;
            }
          }
        }

        const detectedOS: PlatformOS | undefined =
          parsed.os === 'windows' || parsed.os === 'macos' ? parsed.os : undefined;

        return {
          ok: true,
          installedIds,
          versions,
          ignoredIds,
          detectedOS,
          scannedAt:
            typeof parsed.scannedAt === 'string' && parsed.scannedAt.trim()
              ? parsed.scannedAt.trim()
              : new Date().toISOString(),
        };
      }
    } catch {
      // Fall through to array / plain ID parsing
    }
  }

  // Attempt 2: Plain JSON array of tool IDs
  const firstBracket = trimmed.indexOf('[');
  const lastBracket = trimmed.lastIndexOf(']');
  if (firstBracket !== -1 && lastBracket > firstBracket) {
    try {
      const arr = JSON.parse(trimmed.slice(firstBracket, lastBracket + 1));
      if (Array.isArray(arr)) {
        const installedIds: string[] = [];
        const ignoredIds: string[] = [];
        const seen = new Set<string>();
        for (const item of arr) {
          if (typeof item !== 'string') continue;
          const id = item.trim();
          if (!id || seen.has(id)) continue;
          seen.add(id);
          if (validSet.has(id)) installedIds.push(id);
          else ignoredIds.push(id);
        }
        return {
          ok: true,
          installedIds,
          versions: {},
          ignoredIds,
          scannedAt: new Date().toISOString(),
        };
      }
    } catch {
      // Fall through
    }
  }

  // Attempt 3: Comma or newline separated tool IDs (only if at least one valid ID matches)
  const tokens = trimmed
    .split(/[\s,;]+/)
    .map((t) => t.replace(/^["']|["']$/g, '').trim())
    .filter(Boolean);

  const matched: string[] = [];
  const ignored: string[] = [];
  const seenTokens = new Set<string>();
  for (const token of tokens) {
    if (seenTokens.has(token)) continue;
    seenTokens.add(token);
    if (validSet.has(token)) matched.push(token);
    else ignored.push(token);
  }

  if (matched.length > 0) {
    return {
      ok: true,
      installedIds: matched,
      versions: {},
      ignoredIds: ignored,
      scannedAt: new Date().toISOString(),
    };
  }

  return {
    ok: false,
    installedIds: [],
    versions: {},
    ignoredIds: [],
    error:
      'รูปแบบผลลัพธ์ไม่ถูกต้อง กรุณาคัดลอก JSON ที่ขึ้นต้นด้วย {"mitSystemCheck":1,...} จาก PowerShell หรือ Terminal',
  };
}

export function mergeInstalledState(
  currentIds: string[],
  scannedIds: string[],
  mode: 'replace' | 'merge'
): string[] {
  if (mode === 'replace') {
    return Array.from(new Set(scannedIds));
  }
  return Array.from(new Set([...currentIds, ...scannedIds]));
}

export function hasNativeDesktopScanner(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof window.mitDesktop?.scanInstalledTools === 'function'
  );
}

export const AUTO_RESCAN_COOLDOWN_MS = 30_000;

export function shouldTriggerFocusRescan(
  lastScanTimestampMs: number | null,
  nowMs: number,
  cooldownMs: number = AUTO_RESCAN_COOLDOWN_MS
): boolean {
  if (lastScanTimestampMs === null) return true;
  return nowMs - lastScanTimestampMs >= cooldownMs;
}

export async function runNativeDesktopAutoScan(
  validToolIds: string[]
): Promise<{
  available: boolean;
  result?: ParsedSystemCheckResult;
  error?: string;
}> {
  if (!hasNativeDesktopScanner() || !window.mitDesktop?.scanInstalledTools) {
    return { available: false };
  }

  try {
    const payload = await window.mitDesktop.scanInstalledTools(validToolIds);
    const parsed = parseSystemCheckResult(JSON.stringify(payload), validToolIds);
    if (!parsed.ok) {
      return {
        available: true,
        error: parsed.error ?? 'ไม่สามารถอ่านผลลัพธ์จาก Desktop Auto-Scan ได้',
      };
    }
    return { available: true, result: parsed };
  } catch {
    return {
      available: true,
      error: 'เกิดข้อผิดพลาดระหว่างสแกนเครื่องอัตโนมัติ',
    };
  }
}

export function hasNativeDesktopInstaller(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof window.mitDesktop?.installTool === 'function' &&
    typeof window.mitDesktop?.installBatch === 'function'
  );
}

export function createIdleInstallJob(): InstallJobState {
  return {
    jobId: null,
    isRunning: false,
    targetToolIds: [],
    currentToolId: null,
    currentIndex: 0,
    total: 0,
    completedIds: [],
    failed: [],
    itemsByToolId: {},
    overallProgress: 0,
    statusMessage: null,
    logs: [],
    startedAt: null,
    finishedAt: null,
    finished: false,
    cancelled: false,
  };
}

export function reduceInstallProgressEvent(
  prev: InstallJobState,
  event: NativeInstallProgressEvent
): InstallJobState {
  const nowIso = new Date().toISOString();
  const prevItem: ToolInstallProgress = prev.itemsByToolId[event.toolId] ?? {
    toolId: event.toolId,
    status: 'queued',
    phase: 'queued',
    progress: 0,
    logs: [],
  };

  const parsedLog = event.logLine
    ? parseProgressFromOutputLine(event.logLine, prevItem.progress, prevItem.phase)
    : null;

  const shouldAppendLog = Boolean(
    event.logLine && (!parsedLog || (!parsedLog.isProgressOnlyLine && parsedLog.cleanLine))
  );
  const logEntry = parsedLog?.cleanLine ?? event.logLine;

  const nextLogs =
    shouldAppendLog && logEntry
      ? [...prev.logs, logEntry].slice(-80)
      : prev.logs;

  const nextItemLogs =
    shouldAppendLog && logEntry
      ? [...prevItem.logs, logEntry].slice(-40)
      : prevItem.logs;

  let nextPhase: InstallPhase = prevItem.phase;
  let nextProgress = prevItem.progress;
  let nextError = prevItem.error;
  let nextStartedAt = prevItem.startedAt;
  let nextFinishedAt = prevItem.finishedAt;

  const nextAction = event.action ?? prevItem.action;
  const failFallback =
    nextAction === 'uninstall'
      ? 'ถอนการติดตั้งไม่สำเร็จ'
      : nextAction === 'update'
        ? 'อัปเดตไม่สำเร็จ'
        : 'ติดตั้งไม่สำเร็จ';

  if (event.status === 'starting') {
    nextPhase = event.phase ?? 'preparing';
    nextProgress = Math.max(prevItem.progress, Math.min(99, Math.round(event.progress ?? 4)));
    nextStartedAt = nextStartedAt ?? nowIso;
    nextFinishedAt = undefined;
    nextError = undefined;
  } else if (event.status === 'running') {
    nextStartedAt = nextStartedAt ?? nowIso;
    const candidateFromEvent =
      typeof event.progress === 'number' && Number.isFinite(event.progress)
        ? Math.round(event.progress)
        : prevItem.progress;
    const candidateFromLog = parsedLog ? parsedLog.progress : prevItem.progress;
    nextProgress = Math.min(99, Math.max(prevItem.progress, candidateFromEvent, candidateFromLog));
    nextPhase = event.phase ?? (parsedLog ? parsedLog.phase : prevItem.phase);
    if (nextPhase === 'queued') {
      nextPhase = 'preparing';
    }
  } else if (event.status === 'success') {
    nextPhase = 'completed';
    nextProgress = 100;
    nextFinishedAt = nowIso;
    nextError = undefined;
  } else if (event.status === 'error') {
    nextPhase = 'failed';
    nextProgress =
      typeof event.progress === 'number' && Number.isFinite(event.progress)
        ? Math.max(0, Math.min(99, Math.round(event.progress)))
        : prevItem.progress;
    nextError = event.message || failFallback;
    nextFinishedAt = nowIso;
  } else if (event.status === 'cancelled') {
    nextPhase = 'cancelled';
    nextProgress =
      typeof event.progress === 'number' && Number.isFinite(event.progress)
        ? Math.max(0, Math.min(99, Math.round(event.progress)))
        : prevItem.progress;
    nextFinishedAt = nowIso;
  }

  const nextItem: ToolInstallProgress = {
    ...prevItem,
    action: nextAction,
    status: event.status,
    phase: nextPhase,
    progress: nextProgress,
    transferredText:
      event.transferredText ?? parsedLog?.transferredText ?? prevItem.transferredText,
    message: event.message ?? prevItem.message,
    error: nextError,
    startedAt: nextStartedAt,
    finishedAt: nextFinishedAt,
    logs: nextItemLogs,
  };

  const nextItemsByToolId: Record<string, ToolInstallProgress> = {
    ...prev.itemsByToolId,
    [event.toolId]: nextItem,
  };

  const nextTargetIds = prev.targetToolIds.includes(event.toolId)
    ? prev.targetToolIds
    : [...prev.targetToolIds, event.toolId];

  const nextCompleted =
    event.status === 'success' && !prev.completedIds.includes(event.toolId)
      ? [...prev.completedIds, event.toolId]
      : prev.completedIds;

  const nextFailed =
    event.status === 'error'
      ? [
          ...prev.failed.filter((f) => f.toolId !== event.toolId),
          { toolId: event.toolId, error: event.message || failFallback },
        ]
      : event.status === 'success'
        ? prev.failed.filter((f) => f.toolId !== event.toolId)
        : prev.failed;

  const preserveActiveSession = prev.isRunning && prev.targetToolIds.length > 0;
  const nextJobId =
    preserveActiveSession && prev.jobId ? prev.jobId : (event.jobId ?? prev.jobId);
  const nextTotal = Math.max(nextTargetIds.length, event.total ?? prev.total);
  const toolPos = nextTargetIds.indexOf(event.toolId);
  const nextCurrentIndex =
    preserveActiveSession && nextTargetIds.length > 1 && event.total === 1 && toolPos >= 0
      ? toolPos + 1
      : (event.index ?? prev.currentIndex);
  const hasRemainingQueued = nextTargetIds.some(
    (id) => id !== event.toolId && nextItemsByToolId[id]?.status === 'queued'
  );

  return {
    ...prev,
    jobId: nextJobId,
    targetToolIds: nextTargetIds,
    currentToolId: event.toolId,
    currentIndex: nextCurrentIndex,
    total: nextTotal,
    completedIds: nextCompleted,
    failed: nextFailed,
    itemsByToolId: nextItemsByToolId,
    overallProgress: calculateOverallInstallProgress(nextTargetIds, nextItemsByToolId),
    statusMessage: event.message ?? prev.statusMessage,
    logs: nextLogs,
    cancelled: event.status === 'cancelled' && !hasRemainingQueued ? true : prev.cancelled,
  };
}


