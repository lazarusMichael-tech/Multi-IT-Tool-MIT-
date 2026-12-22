import type { ITTool, PlatformOS } from '../types/toolkit';
import { canAutoInstallToolOnOS, isToolSupportedOnOS } from './toolkitLogic';

export interface ToolUninstallPolicy {
  canAutoUninstall: boolean;
  protectedReason?: string;
  deepCleanItems: string[];
  preservedItems: string[];
}

const DEFAULT_PRESERVED_ITEMS = [
  'ไฟล์โปรเจกต์ โค้ด และเอกสารทั้งหมดในเครื่อง (Desktop, Documents, Downloads)',
  'คีย์ SSH, GPG และไฟล์ตั้งค่า Git ส่วนตัว (.ssh, .gnupg, .gitconfig)',
  'ไฟล์ที่สร้างโดยผู้ใช้หรือโฟลเดอร์งานภายนอกโฟลเดอร์แคชของโปรแกรม',
];

const CUSTOM_RESIDUE_MAP: Record<
  string,
  { windows: string[]; macos: string[]; preserved?: string[] }
> = {
  vscode: {
    windows: [
      'การตั้งค่าและส่วนขยายของโปรแกรม (%APPDATA%\\Code และ .vscode)',
      'แคชและไฟล์ตกค้างใน %LOCALAPPDATA%\\Programs\\Microsoft VS Code',
    ],
    macos: [
      'การตั้งค่าและส่วนขยาย (Application Support/Code และ ~/.vscode)',
      'แคชตัวอัปเดตและไฟล์ Preferences (ShipIt / .plist / savedState)',
    ],
    preserved: ['โฟลเดอร์ซอร์สโค้ด โปรเจกต์ทั้งหมด และค่า Git/SSH ส่วนตัว'],
  },
  cursor: {
    windows: [
      'การตั้งค่า แคช และส่วนขยาย (%APPDATA%\\Cursor และ .cursor)',
      'โฟลเดอร์โปรแกรมตกค้างใน %LOCALAPPDATA%\\Programs\\cursor',
    ],
    macos: [
      'การตั้งค่า แคช และส่วนขยาย (Application Support/Cursor และ ~/.cursor)',
      'แคชตัวอัปเดต ShipIt ของ Cursor',
    ],
    preserved: ['โฟลเดอร์ซอร์สโค้ด โปรเจกต์ทั้งหมด และค่า Git/SSH ส่วนตัว'],
  },
  'github-desktop': {
    windows: ['แคชและข้อมูลแอป (%LOCALAPPDATA%\\GitHubDesktop และ %APPDATA%\\GitHub Desktop)'],
    macos: ['แคชและข้อมูลแอป (Application Support / Caches / Preferences)'],
    preserved: ['โฟลเดอร์ Repository โค้ดทั้งหมดในเครื่อง และ SSH key'],
  },
  intellij: {
    windows: ['แคชและการตั้งค่าเฉพาะ IntelliJ IDEA (ไม่แตะต้อง JetBrains IDE ตัวอื่น)'],
    macos: ['แคชและการตั้งค่าเฉพาะ IntelliJ IDEA (ไม่แตะต้อง JetBrains IDE ตัวอื่น)'],
    preserved: ['โฟลเดอร์โปรเจกต์ทั้งหมด และโปรแกรมตระกูล JetBrains ตัวอื่น (เช่น PyCharm, Rider)'],
  },
  pycharm: {
    windows: ['แคชและการตั้งค่าเฉพาะ PyCharm (ไม่แตะต้อง JetBrains IDE ตัวอื่น)'],
    macos: ['แคชและการตั้งค่าเฉพาะ PyCharm (ไม่แตะต้อง JetBrains IDE ตัวอื่น)'],
    preserved: ['โฟลเดอร์โปรเจกต์ Python และโปรแกรมตระกูล JetBrains ตัวอื่น'],
  },
  rider: {
    windows: ['แคชและการตั้งค่าเฉพาะ Rider (ไม่แตะต้อง JetBrains IDE ตัวอื่น)'],
    macos: ['แคชและการตั้งค่าเฉพาะ Rider (ไม่แตะต้อง JetBrains IDE ตัวอื่น)'],
    preserved: ['โฟลเดอร์โปรเจกต์ .NET และโปรแกรมตระกูล JetBrains ตัวอื่น'],
  },
  'android-studio': {
    windows: ['แคชและการตั้งค่าเฉพาะ Android Studio ในโฟลเดอร์ Google\\AndroidStudio*'],
    macos: ['แคชและการตั้งค่าเฉพาะ Android Studio ใน Google/AndroidStudio*'],
    preserved: ['โฟลเดอร์โปรเจกต์ Flutter/Android และ Android SDK ที่อาจใช้ร่วมกับเครื่องมืออื่น'],
  },
  neovim: {
    windows: ['แคชปลั๊กอินและข้อมูลรันไทม์ (%LOCALAPPDATA%\\nvim-data)'],
    macos: ['แคชปลั๊กอินและข้อมูลรันไทม์ (~/.local/share/nvim และ ~/.cache/nvim)'],
    preserved: ['ไฟล์คอนฟิก nvim ของผู้ใช้และโปรเจกต์ทั้งหมด'],
  },
  nodejs: {
    windows: ['แคชแพ็กเกจ npm (%LOCALAPPDATA%\\npm-cache)'],
    macos: ['แคชแพ็กเกจ npm (~/.npm/_cacache)'],
    preserved: ['โฟลเดอร์โปรเจกต์และไฟล์ node_modules ในงานแต่ละโฟลเดอร์'],
  },
  python: {
    windows: ['แคชแพ็กเกจ pip (%LOCALAPPDATA%\\pip\\Cache)'],
    macos: ['แคชแพ็กเกจ pip (Library/Caches/pip)'],
    preserved: ['Virtual Environments (.venv), Jupyter Notebooks และโปรเจกต์ Python'],
  },
  postman: {
    windows: ['แคชและข้อมูลแอป Postman ใน %APPDATA% / %LOCALAPPDATA%'],
    macos: ['แคชและไฟล์ Preferences ของ Postman'],
    preserved: ['ข้อมูล Collection ที่ซิงก์ไว้บนบัญชีคลาวด์ และไฟล์ JSON ที่ส่งออกไว้'],
  },
  bruno: {
    windows: ['แคชและตัวอัปเดตของ Bruno ใน %APPDATA% / %LOCALAPPDATA%'],
    macos: ['แคชและไฟล์ Preferences ของ Bruno'],
    preserved: ['โฟลเดอร์ API Collection ที่บันทึกไว้ในโปรเจกต์'],
  },
  docker: {
    windows: ['การตั้งค่าหน้าจอและไฟล์ log ของ Docker Desktop (%APPDATA%\\Docker / log)'],
    macos: ['แคชและไฟล์ Preferences ของ Docker Desktop'],
    preserved: ['โฟลเดอร์โปรเจกต์ Dockerfile, docker-compose.yml และ WSL distro ข้อมูลอื่น'],
  },
  dbeaver: {
    windows: ['แคชไดรเวอร์และไฟล์ชั่วคราว (%LOCALAPPDATA%\\DBeaver และ DBeaverData\\drivers)'],
    macos: ['แคชและไฟล์ Preferences ของ DBeaver'],
    preserved: ['สคริปต์ SQL โปรเจกต์ และข้อมูลการเชื่อมต่อ/ฐานข้อมูลจริงในเครื่อง'],
  },
  'mysql-workbench': {
    windows: ['แคชและไฟล์ log ของ MySQL Workbench (cache / log)'],
    macos: ['แคชของ MySQL Workbench'],
    preserved: ['ฐานข้อมูล MySQL จริง ไฟล์โมเดล (.mwb) และสคริปต์ SQL'],
  },
  mongodb: {
    windows: ['แคชและข้อมูลแอป MongoDB Compass'],
    macos: ['แคชและไฟล์ Preferences ของ MongoDB Compass'],
    preserved: ['ฐานข้อมูล MongoDB จริงและไฟล์ JSON/BSON ที่ส่งออกไว้'],
  },
  redis: {
    windows: ['แคชและตัวอัปเดตของ Redis Insight'],
    macos: ['แคชและข้อมูลแอป Redis Insight'],
    preserved: ['ข้อมูล Redis server และไฟล์โปรเจกต์'],
  },
  pgadmin: {
    windows: ['แคชและข้อมูลหน้าเว็บ pgAdmin'],
    macos: ['แคชและไฟล์ Preferences ของ pgAdmin'],
    preserved: ['ฐานข้อมูล PostgreSQL จริงและไฟล์สำรองข้อมูล (.sql/.backup)'],
  },
  termius: {
    windows: ['แคชและตัวอัปเดตของ Termius'],
    macos: ['แคชและไฟล์ Preferences ของ Termius'],
    preserved: ['คีย์ SSH และคอนฟิก ~/.ssh ของระบบ'],
  },
  filezilla: {
    windows: ['แคชโปรแกรมใน %LOCALAPPDATA%\\FileZilla'],
    macos: ['แคชของ FileZilla'],
    preserved: ['ไฟล์โปรเจกต์และคีย์ SSH ของระบบ'],
  },
  wireshark: {
    windows: ['การตั้งค่าและฟิลเตอร์แคช (%APPDATA%\\Wireshark)'],
    macos: ['แคชและไฟล์ Preferences ของ Wireshark'],
    preserved: ['ไฟล์บันทึกแพ็กเก็ต (.pcap / .pcapng) ที่บันทึกไว้ในโฟลเดอร์งาน'],
  },
  burpsuite: {
    windows: ['แคชและการตั้งค่า (%APPDATA%\\BurpSuite)'],
    macos: ['แคชและการตั้งค่า (~/.BurpSuite)'],
    preserved: ['ไฟล์โปรเจกต์และรายงานที่ส่งออกไว้ในเครื่อง'],
  },
  ollama: {
    windows: ['ไฟล์แอปและ log ใน %LOCALAPPDATA%\\Ollama และ Programs\\Ollama'],
    macos: ['ไฟล์แอปและแคชของ Ollama'],
    preserved: ['โมเดล AI ทั้งหมดที่ดาวน์โหลดไว้ (~/.ollama/models) เพื่อไม่ต้องเสียเวลาโหลดใหม่'],
  },
  anaconda: {
    windows: ['แคชไฟล์ติดตั้งแพ็กเกจ (~/.conda/pkgs)'],
    macos: ['แคชไฟล์ติดตั้งแพ็กเกจ (~/.conda/pkgs)'],
    preserved: ['ไฟล์ Jupyter Notebook, ชุดข้อมูล และงานโปรเจกต์ทั้งหมด'],
  },
  miniconda: {
    windows: ['แคชไฟล์ติดตั้งแพ็กเกจ (~/.conda/pkgs)'],
    macos: ['แคชไฟล์ติดตั้งแพ็กเกจ (~/.conda/pkgs)'],
    preserved: ['ไฟล์ Jupyter Notebook, ชุดข้อมูล และงานโปรเจกต์ทั้งหมด'],
  },
  jupyter: {
    windows: ['แคชและการตั้งค่ารันไทม์ของ Jupyter (%APPDATA% / %LOCALAPPDATA%\\jupyter)'],
    macos: ['แคชและการตั้งค่ารันไทม์ของ Jupyter (~/.jupyter / Caches)'],
    preserved: ['ไฟล์สมุดงาน .ipynb และชุดข้อมูลโปรเจกต์ทั้งหมด'],
  },
  figma: {
    windows: ['แคชและไฟล์แอปเดสก์ท็อป Figma'],
    macos: ['แคชและไฟล์ Preferences ของ Figma'],
    preserved: ['งานออกแบบทั้งหมดบนบัญชี Figma Cloud และไฟล์ที่ export ไว้'],
  },
  obsidian: {
    windows: ['แคชแอปและตัวอัปเดตของ Obsidian'],
    macos: ['แคชและไฟล์ Preferences ของ Obsidian'],
    preserved: ['โฟลเดอร์ Vault และไฟล์โน้ต Markdown (.md) ทั้งหมดในเครื่อง'],
  },
  notion: {
    windows: ['แคชแอปและตัวอัปเดตของ Notion'],
    macos: ['แคชและไฟล์ Preferences ของ Notion'],
    preserved: ['หน้าโน้ตและฐานข้อมูลทั้งหมดที่ซิงก์ไว้บนบัญชี Notion Cloud'],
  },
  blender: {
    windows: ['แคชและการตั้งค่า Blender Foundation'],
    macos: ['แคชและการตั้งค่า Blender'],
    preserved: ['ไฟล์งาน 3D (.blend), เท็กซ์เจอร์ และไฟล์เรนเดอร์ทั้งหมด'],
  },
  drawio: {
    windows: ['แคชแอปและตัวอัปเดตของ draw.io'],
    macos: ['แคชและไฟล์ Preferences ของ draw.io'],
    preserved: ['ไฟล์แผนภาพ (.drawio / .svg / .png) ที่บันทึกไว้ในเครื่อง'],
  },
  'balena-etcher': {
    windows: ['แคชและตัวอัปเดตของ balenaEtcher'],
    macos: ['แคชและข้อมูลแอป balenaEtcher'],
    preserved: ['ไฟล์อิมเมจ ISO ที่ดาวน์โหลดเก็บไว้ในเครื่อง'],
  },
  iterm2: {
    windows: [],
    macos: ['แคชและไฟล์ Preferences ของ iTerm2'],
    preserved: ['ไฟล์ ~/.zshrc, ~/.bash_profile, คีย์ SSH และโปรเจกต์'],
  },
  'laravel-herd': {
    windows: [],
    macos: ['แคชของ Laravel Herd'],
    preserved: ['โฟลเดอร์โปรเจกต์ Laravel/PHP และฐานข้อมูลทั้งหมด'],
  },
  'kali-linux': {
    windows: [],
    macos: ['แคชแอป UTM (macOS)'],
    preserved: ['เครื่องเสมือน (VM) และดิสก์อิมเมจทั้งหมดของ UTM'],
  },
  virtualbox: {
    windows: [],
    macos: ['แคชของ VirtualBox'],
    preserved: ['เครื่องเสมือนทั้งหมดในโฟลเดอร์ VirtualBox VMs'],
  },
  xampp: {
    windows: [],
    macos: [],
    preserved: ['โฟลเดอร์เว็บไซต์ htdocs และข้อมูลฐานข้อมูลทั้งหมด'],
  },
  laragon: {
    windows: [],
    macos: [],
    preserved: ['โฟลเดอร์เว็บไซต์ www และข้อมูลฐานข้อมูลทั้งหมด'],
  },
  'mysql-server': {
    windows: [],
    macos: [],
    preserved: ['ข้อมูลฐานข้อมูล MySQL ทั้งหมดที่สร้างไว้ในเครื่อง'],
  },
  mariadb: {
    windows: [],
    macos: [],
    preserved: ['ข้อมูลฐานข้อมูล MariaDB และไฟล์สำรอง (.sql) ทั้งหมดที่สร้างไว้ในเครื่อง'],
  },
  'arduino-ide': {
    windows: ['แคชและตัวอัปเดตของ Arduino IDE (%APPDATA%\\arduino-ide และ %LOCALAPPDATA%\\arduino-ide-updater)'],
    macos: ['แคชและไฟล์ Preferences ของ Arduino IDE'],
    preserved: ['โฟลเดอร์โค้ด Sketch และไลบรารีทั้งหมดใน Documents/Arduino รวมถึงแพ็กเกจบอร์ด (Arduino15)'],
  },
  postgresql: {
    windows: [],
    macos: [],
    preserved: ['ข้อมูลฐานข้อมูล PostgreSQL ทั้งหมดที่สร้างไว้ในเครื่อง'],
  },
  'sqlite-browser': {
    windows: [],
    macos: ['ไฟล์ Preferences ของ DB Browser for SQLite'],
    preserved: ['ไฟล์ฐานข้อมูล .sqlite / .db ทั้งหมดในเครื่อง'],
  },
  git: {
    windows: [],
    macos: [],
    preserved: ['ไฟล์ตั้งค่า Git ส่วนตัว (.gitconfig), คีย์ SSH และโฟลเดอร์ Repository ทั้งหมด'],
  },
  rust: {
    windows: ['แคชดาวน์โหลด Cargo crates (~/.cargo/registry/cache)'],
    macos: ['แคชดาวน์โหลด Cargo crates (~/.cargo/registry/cache)'],
    preserved: ['โฟลเดอร์โปรเจกต์ Rust (Cargo.toml / src) และซอร์สโค้ดทั้งหมดในเครื่อง'],
  },
  'r-lang': {
    windows: [],
    macos: [],
    preserved: ['ไฟล์สคริปต์ .R, ข้อมูล .RData และแพ็กเกจ R ที่ติดตั้งไว้ในโฟลเดอร์ผู้ใช้'],
  },
  rstudio: {
    windows: ['แคชและการตั้งค่า RStudio (%APPDATA%\\RStudio และ %LOCALAPPDATA%\\RStudio)'],
    macos: ['แคชและไฟล์ Preferences ของ RStudio Desktop'],
    preserved: ['ไฟล์สคริปต์ .R, R Markdown (.Rmd), Quarto (.qmd) และชุดข้อมูลโปรเจกต์ทั้งหมด'],
  },
  php: {
    windows: [],
    macos: [],
    preserved: ['โฟลเดอร์โปรเจกต์ PHP / Laravel และไฟล์คอนฟิกของงานทั้งหมด'],
  },
  bun: {
    windows: ['แคชแพ็กเกจ Bun (~/.bun/install/cache)'],
    macos: ['แคชแพ็กเกจ Bun (~/.bun/install/cache)'],
    preserved: ['โฟลเดอร์โปรเจกต์ TypeScript/JavaScript และไฟล์ bun.lock ของงานแต่ละโฟลเดอร์'],
  },
};

export function getToolUninstallPolicy(tool: ITTool, os: PlatformOS): ToolUninstallPolicy {
  if (tool.manualDownloadOnly) {
    return {
      canAutoUninstall: false,
      protectedReason:
        'รายการนี้เป็นไฟล์ ISO หรือตัวติดตั้งจากเว็บไซต์ทางการ ไม่สามารถถอนการติดตั้งอัตโนมัติได้',
      deepCleanItems: [],
      preservedItems: DEFAULT_PRESERVED_ITEMS,
    };
  }

  if (tool.id === 'windows-terminal' && os === 'windows') {
    return {
      canAutoUninstall: false,
      protectedReason:
        'Windows Terminal เป็นเทอร์มินัลหลักของระบบ Windows เพื่อความปลอดภัยจึงยกเว้นการลบอัตโนมัติ',
      deepCleanItems: [],
      preservedItems: ['Windows Terminal และโปรไฟล์ระบบปฏิบัติการทั้งหมด'],
    };
  }

  if (tool.id === 'wsl-ubuntu' && os === 'windows') {
    return {
      canAutoUninstall: false,
      protectedReason:
        'WSL 2 (Ubuntu) เก็บดิสก์อิมเมจและไฟล์โปรเจกต์ Linux ทั้งหมด หากต้องการลบกรุณาจัดการเองด้วยคำสั่ง wsl --unregister',
      deepCleanItems: [],
      preservedItems: ['ดิสก์อิมเมจ Linux และไฟล์งานทั้งหมดภายใน WSL'],
    };
  }

  if (tool.id === 'kali-linux' && os === 'windows') {
    return {
      canAutoUninstall: false,
      protectedReason:
        'Kali Linux (WSL) เก็บดิสก์อิมเมจและข้อมูลแล็บทั้งหมด เพื่อป้องกันข้อมูลสูญหายจึงยกเว้นการลบอัตโนมัติ',
      deepCleanItems: [],
      preservedItems: ['ดิสก์อิมเมจ Kali Linux และข้อมูลแล็บทั้งหมดภายใน WSL'],
    };
  }

  if (!isToolSupportedOnOS(tool, os) || !canAutoInstallToolOnOS(tool, os)) {
    return {
      canAutoUninstall: false,
      protectedReason: `โปรแกรมนี้ไม่รองรับการถอนการติดตั้งอัตโนมัติบน ${os === 'windows' ? 'Windows' : 'macOS'}`,
      deepCleanItems: [],
      preservedItems: DEFAULT_PRESERVED_ITEMS,
    };
  }

  const entry = CUSTOM_RESIDUE_MAP[tool.id];
  const deepCleanItems = entry?.[os] ?? [];
  const preservedItems = entry?.preserved
    ? [...entry.preserved, DEFAULT_PRESERVED_ITEMS[0], DEFAULT_PRESERVED_ITEMS[1]]
    : DEFAULT_PRESERVED_ITEMS;

  return {
    canAutoUninstall: true,
    deepCleanItems:
      deepCleanItems.length > 0
        ? deepCleanItems
        : ['ไฟล์โปรแกรมหลักและรายการที่จัดการโดยแพ็กเกจเจอร์เท่านั้น (ไม่มีรายการแคชพิเศษเพิ่มเติม)'],
    preservedItems: Array.from(new Set(preservedItems)),
  };
}

export function getUninstallCliPreview(tool: ITTool, os: PlatformOS): string {
  const cli = tool.downloads[os].cliCommand.trim();
  if (os === 'windows') {
    const idMatch = cli.match(/--id\s+([^\s]+)/i);
    if (idMatch?.[1]) {
      return `winget uninstall -e --id ${idMatch[1]} --purge`;
    }
    return cli.replace(/^winget\s+install\b/i, 'winget uninstall') + ' --purge';
  }
  return cli.replace(/^brew\s+install\b/i, 'brew uninstall');
}
