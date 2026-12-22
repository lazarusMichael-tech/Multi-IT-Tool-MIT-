import type { ITTool, PlatformOS } from '../types/toolkit';

/**
 * Tools that require an ethical/academic-use reminder under Thailand's
 * Computer-Related Crime Act (พ.ร.บ. คอมพิวเตอร์ฯ).
 */
const EXPLICIT_SECURITY_TOOL_IDS = new Set([
  'wireshark',
  'nmap',
  'burpsuite',
  'kali-linux',
]);

/**
 * Tools whose native installers commonly trigger a Windows UAC Admin prompt
 * or macOS administrator password prompt during installation.
 */
const PRIVILEGED_INSTALL_TOOL_IDS = new Set([
  'docker',
  'virtualbox',
  'wireshark',
  'nmap',
  'postgresql',
  'pgadmin',
  'mysql-workbench',
  'mysql-server',
  'mariadb',
  'arduino-ide',
  'laragon',
  'xampp',
  'wsl-ubuntu',
  'multipass',
  'kali-linux',
  'android-studio',
  'cpp-gcc',
  'dotnet-sdk',
  'visual-studio',
  'rider',
  'rufus',
  'balena-etcher',
  'git',
  'nodejs',
  'python',
  'java',
  'go',
  'r-lang',
  'rstudio',
  'php',
  'dbeaver',
  'blender',
]);

export interface InstallConsentSummary {
  totalCount: number;
  packageManagerLabel: string;
  requiresAdminPrompt: boolean;
  privilegedToolNames: string[];
  hasSecurityTools: boolean;
  securityToolNames: string[];
}

export function isCybersecurityTool(tool: Pick<ITTool, 'id' | 'category'>): boolean {
  return EXPLICIT_SECURITY_TOOL_IDS.has(tool.id);
}

export function requiresElevatedInstall(toolId: string, os: PlatformOS): boolean {
  if (os === 'windows') {
    return PRIVILEGED_INSTALL_TOOL_IDS.has(toolId);
  }
  return (
    toolId === 'docker' ||
    toolId === 'virtualbox' ||
    toolId === 'wireshark' ||
    toolId === 'xampp' ||
    toolId === 'postgresql'
  );
}

export function analyzeInstallConsent(
  tools: ITTool[],
  os: PlatformOS
): InstallConsentSummary {
  const privilegedToolNames = tools
    .filter((tool) => requiresElevatedInstall(tool.id, os))
    .map((tool) => tool.name);

  const securityToolNames = tools
    .filter((tool) => isCybersecurityTool(tool))
    .map((tool) => tool.name);

  return {
    totalCount: tools.length,
    packageManagerLabel: os === 'windows' ? 'Windows winget / WSL' : 'macOS Homebrew',
    requiresAdminPrompt: privilegedToolNames.length > 0,
    privilegedToolNames,
    hasSecurityTools: securityToolNames.length > 0,
    securityToolNames,
  };
}

export function isSafeExternalHttpsUrl(rawUrl: string): boolean {
  if (!rawUrl || typeof rawUrl !== 'string') return false;
  try {
    const parsed = new URL(rawUrl);
    return parsed.protocol === 'https:' && !parsed.username && !parsed.password;
  } catch {
    return false;
  }
}
