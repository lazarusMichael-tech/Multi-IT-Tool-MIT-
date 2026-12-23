use crate::toolkit_logic::{can_auto_install_tool_on_os, is_tool_supported_on_os};
use crate::types::{ITTool, PlatformOS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolUninstallPolicy {
    pub can_auto_uninstall: bool,
    pub protected_reason: Option<&'static str>,
    pub deep_clean_items: Vec<&'static str>,
    pub preserved_items: Vec<&'static str>,
    pub deep_clean_default: bool,
    pub deep_clean_warning: Option<&'static str>,
}

const DEFAULT_PRESERVED_ITEMS: &[&str] = &[
    "ไฟล์โปรเจกต์ โค้ด และเอกสารทั้งหมดในเครื่อง (Desktop, Documents, Downloads)",
    "คีย์ SSH, GPG และไฟล์ตั้งค่า Git ส่วนตัว (.ssh, .gnupg, .gitconfig)",
    "ไฟล์ที่สร้างโดยผู้ใช้หรือโฟลเดอร์งานภายนอกโฟลเดอร์แคชของโปรแกรม",
];

struct CustomResidue {
    windows: &'static [&'static str],
    macos: &'static [&'static str],
    preserved: &'static [&'static str],
}

fn custom_residue_for(tool_id: &str) -> Option<CustomResidue> {
    Some(match tool_id {
        "vscode" => CustomResidue {
            windows: &[
                "การตั้งค่าและส่วนขยายของโปรแกรม (%APPDATA%\\Code และ .vscode)",
                "แคชและไฟล์ตกค้างใน %LOCALAPPDATA%\\Programs\\Microsoft VS Code",
            ],
            macos: &[
                "การตั้งค่าและส่วนขยาย (Application Support/Code และ ~/.vscode)",
                "แคชตัวอัปเดตและไฟล์ Preferences (ShipIt / .plist / savedState)",
            ],
            preserved: &["โฟลเดอร์ซอร์สโค้ด โปรเจกต์ทั้งหมด และค่า Git/SSH ส่วนตัว"],
        },
        "cursor" => CustomResidue {
            windows: &[
                "การตั้งค่า แคช และส่วนขยาย (%APPDATA%\\Cursor และ .cursor)",
                "โฟลเดอร์โปรแกรมตกค้างใน %LOCALAPPDATA%\\Programs\\cursor",
            ],
            macos: &[
                "การตั้งค่า แคช และส่วนขยาย (Application Support/Cursor และ ~/.cursor)",
                "แคชตัวอัปเดต ShipIt ของ Cursor",
            ],
            preserved: &["โฟลเดอร์ซอร์สโค้ด โปรเจกต์ทั้งหมด และค่า Git/SSH ส่วนตัว"],
        },
        "github-desktop" => CustomResidue {
            windows: &["แคชและข้อมูลแอป (%LOCALAPPDATA%\\GitHubDesktop และ %APPDATA%\\GitHub Desktop)"],
            macos: &["แคชและข้อมูลแอป (Application Support / Caches / Preferences)"],
            preserved: &["โฟลเดอร์ Repository โค้ดทั้งหมดในเครื่อง และ SSH key"],
        },
        "intellij" => CustomResidue {
            windows: &["แคชและการตั้งค่าเฉพาะ IntelliJ IDEA (ไม่แตะต้อง JetBrains IDE ตัวอื่น)"],
            macos: &["แคชและการตั้งค่าเฉพาะ IntelliJ IDEA (ไม่แตะต้อง JetBrains IDE ตัวอื่น)"],
            preserved: &["โฟลเดอร์โปรเจกต์ทั้งหมด และโปรแกรมตระกูล JetBrains ตัวอื่น (เช่น PyCharm, Rider)"],
        },
        "pycharm" => CustomResidue {
            windows: &["แคชและการตั้งค่าเฉพาะ PyCharm (ไม่แตะต้อง JetBrains IDE ตัวอื่น)"],
            macos: &["แคชและการตั้งค่าเฉพาะ PyCharm (ไม่แตะต้อง JetBrains IDE ตัวอื่น)"],
            preserved: &["โฟลเดอร์โปรเจกต์ Python และโปรแกรมตระกูล JetBrains ตัวอื่น"],
        },
        "rider" => CustomResidue {
            windows: &["แคชและการตั้งค่าเฉพาะ Rider (ไม่แตะต้อง JetBrains IDE ตัวอื่น)"],
            macos: &["แคชและการตั้งค่าเฉพาะ Rider (ไม่แตะต้อง JetBrains IDE ตัวอื่น)"],
            preserved: &["โฟลเดอร์โปรเจกต์ .NET และโปรแกรมตระกูล JetBrains ตัวอื่น"],
        },
        "android-studio" => CustomResidue {
            windows: &["แคชและการตั้งค่าเฉพาะ Android Studio ในโฟลเดอร์ Google\\AndroidStudio*"],
            macos: &["แคชและการตั้งค่าเฉพาะ Android Studio ใน Google/AndroidStudio*"],
            preserved: &["โฟลเดอร์โปรเจกต์ Flutter/Android และ Android SDK ที่อาจใช้ร่วมกับเครื่องมืออื่น"],
        },
        "neovim" => CustomResidue {
            windows: &["แคชปลั๊กอินและข้อมูลรันไทม์ (%LOCALAPPDATA%\\nvim-data)"],
            macos: &["แคชปลั๊กอินและข้อมูลรันไทม์ (~/.local/share/nvim และ ~/.cache/nvim)"],
            preserved: &["ไฟล์คอนฟิก nvim ของผู้ใช้และโปรเจกต์ทั้งหมด"],
        },
        "nodejs" => CustomResidue {
            windows: &["แคชแพ็กเกจ npm (%LOCALAPPDATA%\\npm-cache)"],
            macos: &["แคชแพ็กเกจ npm (~/.npm/_cacache)"],
            preserved: &["โฟลเดอร์โปรเจกต์และไฟล์ node_modules ในงานแต่ละโฟลเดอร์"],
        },
        "python" => CustomResidue {
            windows: &["แคชแพ็กเกจ pip (%LOCALAPPDATA%\\pip\\Cache)"],
            macos: &["แคชแพ็กเกจ pip (Library/Caches/pip)"],
            preserved: &["Virtual Environments (.venv), Jupyter Notebooks และโปรเจกต์ Python"],
        },
        "postman" => CustomResidue {
            windows: &["แคชและข้อมูลแอป Postman ใน %APPDATA% / %LOCALAPPDATA%"],
            macos: &["แคชและไฟล์ Preferences ของ Postman"],
            preserved: &["ข้อมูล Collection ที่ซิงก์ไว้บนบัญชีคลาวด์ และไฟล์ JSON ที่ส่งออกไว้"],
        },
        "bruno" => CustomResidue {
            windows: &["แคชและตัวอัปเดตของ Bruno ใน %APPDATA% / %LOCALAPPDATA%"],
            macos: &["แคชและไฟล์ Preferences ของ Bruno"],
            preserved: &["โฟลเดอร์ API Collection ที่บันทึกไว้ในโปรเจกต์"],
        },
        "docker" => CustomResidue {
            windows: &["การตั้งค่าหน้าจอและไฟล์ log ของ Docker Desktop (%APPDATA%\\Docker / log)"],
            macos: &["แคชและไฟล์ Preferences ของ Docker Desktop"],
            preserved: &["โฟลเดอร์โปรเจกต์ Dockerfile, docker-compose.yml และ WSL distro ข้อมูลอื่น"],
        },
        "dbeaver" => CustomResidue {
            windows: &["แคชไดรเวอร์และไฟล์ชั่วคราว (%LOCALAPPDATA%\\DBeaver และ DBeaverData\\drivers)"],
            macos: &["แคชและไฟล์ Preferences ของ DBeaver"],
            preserved: &["สคริปต์ SQL โปรเจกต์ และข้อมูลการเชื่อมต่อ/ฐานข้อมูลจริงในเครื่อง"],
        },
        "mysql-workbench" => CustomResidue {
            windows: &["แคชและไฟล์ log ของ MySQL Workbench (cache / log)"],
            macos: &["แคชของ MySQL Workbench"],
            preserved: &["ฐานข้อมูล MySQL จริง ไฟล์โมเดล (.mwb) และสคริปต์ SQL"],
        },
        "mongodb" => CustomResidue {
            windows: &["แคชและข้อมูลแอป MongoDB Compass"],
            macos: &["แคชและไฟล์ Preferences ของ MongoDB Compass"],
            preserved: &["ฐานข้อมูล MongoDB จริงและไฟล์ JSON/BSON ที่ส่งออกไว้"],
        },
        "redis" => CustomResidue {
            windows: &["แคชและตัวอัปเดตของ Redis Insight"],
            macos: &["แคชและข้อมูลแอป Redis Insight"],
            preserved: &["ข้อมูล Redis server และไฟล์โปรเจกต์"],
        },
        "pgadmin" => CustomResidue {
            windows: &["แคชและข้อมูลหน้าเว็บ pgAdmin"],
            macos: &["แคชและไฟล์ Preferences ของ pgAdmin"],
            preserved: &["ฐานข้อมูล PostgreSQL จริงและไฟล์สำรองข้อมูล (.sql/.backup)"],
        },
        "termius" => CustomResidue {
            windows: &["แคชและตัวอัปเดตของ Termius"],
            macos: &["แคชและไฟล์ Preferences ของ Termius"],
            preserved: &["คีย์ SSH และคอนฟิก ~/.ssh ของระบบ"],
        },
        "filezilla" => CustomResidue {
            windows: &["แคชโปรแกรมใน %LOCALAPPDATA%\\FileZilla"],
            macos: &["แคชของ FileZilla"],
            preserved: &["ไฟล์โปรเจกต์และคีย์ SSH ของระบบ"],
        },
        "wireshark" => CustomResidue {
            windows: &["การตั้งค่าและฟิลเตอร์แคช (%APPDATA%\\Wireshark)"],
            macos: &["แคชและไฟล์ Preferences ของ Wireshark"],
            preserved: &["ไฟล์บันทึกแพ็กเก็ต (.pcap / .pcapng) ที่บันทึกไว้ในโฟลเดอร์งาน"],
        },
        "burpsuite" => CustomResidue {
            windows: &["แคชและการตั้งค่า (%APPDATA%\\BurpSuite)"],
            macos: &["แคชและการตั้งค่า (~/.BurpSuite)"],
            preserved: &["ไฟล์โปรเจกต์และรายงานที่ส่งออกไว้ในเครื่อง"],
        },
        "ollama" => CustomResidue {
            windows: &["ไฟล์แอปและ log ใน %LOCALAPPDATA%\\Ollama และ Programs\\Ollama"],
            macos: &["ไฟล์แอปและแคชของ Ollama"],
            preserved: &["โมเดล AI ทั้งหมดที่ดาวน์โหลดไว้ (~/.ollama/models) เพื่อไม่ต้องเสียเวลาโหลดใหม่"],
        },
        "anaconda" | "miniconda" => CustomResidue {
            windows: &["แคชไฟล์ติดตั้งแพ็กเกจ (~/.conda/pkgs)"],
            macos: &["แคชไฟล์ติดตั้งแพ็กเกจ (~/.conda/pkgs)"],
            preserved: &["ไฟล์ Jupyter Notebook, ชุดข้อมูล และงานโปรเจกต์ทั้งหมด"],
        },
        "jupyter" => CustomResidue {
            windows: &["แคชและการตั้งค่ารันไทม์ของ Jupyter (%APPDATA% / %LOCALAPPDATA%\\jupyter)"],
            macos: &["แคชและการตั้งค่ารันไทม์ของ Jupyter (~/.jupyter / Caches)"],
            preserved: &["ไฟล์สมุดงาน .ipynb และชุดข้อมูลโปรเจกต์ทั้งหมด"],
        },
        "figma" => CustomResidue {
            windows: &["แคชและไฟล์แอปเดสก์ท็อป Figma"],
            macos: &["แคชและไฟล์ Preferences ของ Figma"],
            preserved: &["งานออกแบบทั้งหมดบนบัญชี Figma Cloud และไฟล์ที่ export ไว้"],
        },
        "obsidian" => CustomResidue {
            windows: &["แคชแอปและตัวอัปเดตของ Obsidian"],
            macos: &["แคชและไฟล์ Preferences ของ Obsidian"],
            preserved: &["โฟลเดอร์ Vault และไฟล์โน้ต Markdown (.md) ทั้งหมดในเครื่อง"],
        },
        "notion" => CustomResidue {
            windows: &["แคชแอปและตัวอัปเดตของ Notion"],
            macos: &["แคชและไฟล์ Preferences ของ Notion"],
            preserved: &["หน้าโน้ตและฐานข้อมูลทั้งหมดที่ซิงก์ไว้บนบัญชี Notion Cloud"],
        },
        "blender" => CustomResidue {
            windows: &["แคชและการตั้งค่า Blender Foundation"],
            macos: &["แคชและการตั้งค่า Blender"],
            preserved: &["ไฟล์งาน 3D (.blend), เท็กซ์เจอร์ และไฟล์เรนเดอร์ทั้งหมด"],
        },
        "drawio" => CustomResidue {
            windows: &["แคชแอปและตัวอัปเดตของ draw.io"],
            macos: &["แคชและไฟล์ Preferences ของ draw.io"],
            preserved: &["ไฟล์แผนภาพ (.drawio / .svg / .png) ที่บันทึกไว้ในเครื่อง"],
        },
        "balena-etcher" => CustomResidue {
            windows: &["แคชและตัวอัปเดตของ balenaEtcher"],
            macos: &["แคชและข้อมูลแอป balenaEtcher"],
            preserved: &["ไฟล์อิมเมจ ISO ที่ดาวน์โหลดเก็บไว้ในเครื่อง"],
        },
        "iterm2" => CustomResidue {
            windows: &[],
            macos: &["แคชและไฟล์ Preferences ของ iTerm2"],
            preserved: &["ไฟล์ ~/.zshrc, ~/.bash_profile, คีย์ SSH และโปรเจกต์"],
        },
        "laravel-herd" => CustomResidue {
            windows: &[],
            macos: &["แคชของ Laravel Herd"],
            preserved: &["โฟลเดอร์โปรเจกต์ Laravel/PHP และฐานข้อมูลทั้งหมด"],
        },
        "kali-linux" => CustomResidue {
            windows: &[],
            macos: &["แคชแอป UTM (macOS)"],
            preserved: &["เครื่องเสมือน (VM) และดิสก์อิมเมจทั้งหมดของ UTM"],
        },
        "virtualbox" => CustomResidue {
            windows: &[],
            macos: &["แคชของ VirtualBox"],
            preserved: &["เครื่องเสมือนทั้งหมดในโฟลเดอร์ VirtualBox VMs"],
        },
        "xampp" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["โฟลเดอร์เว็บไซต์ htdocs และข้อมูลฐานข้อมูลทั้งหมด"],
        },
        "laragon" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["โฟลเดอร์เว็บไซต์ www และข้อมูลฐานข้อมูลทั้งหมด"],
        },
        "mysql-server" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["ข้อมูลฐานข้อมูล MySQL ทั้งหมดที่สร้างไว้ในเครื่อง"],
        },
        "mariadb" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["ข้อมูลฐานข้อมูล MariaDB และไฟล์สำรอง (.sql) ทั้งหมดที่สร้างไว้ในเครื่อง"],
        },
        "arduino-ide" => CustomResidue {
            windows: &["แคชและตัวอัปเดตของ Arduino IDE (%APPDATA%\\arduino-ide และ %LOCALAPPDATA%\\arduino-ide-updater)"],
            macos: &["แคชและไฟล์ Preferences ของ Arduino IDE"],
            preserved: &["โฟลเดอร์โค้ด Sketch และไลบรารีทั้งหมดใน Documents/Arduino รวมถึงแพ็กเกจบอร์ด (Arduino15)"],
        },
        "postgresql" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["ข้อมูลฐานข้อมูล PostgreSQL ทั้งหมดที่สร้างไว้ในเครื่อง"],
        },
        "sqlite-browser" => CustomResidue {
            windows: &[],
            macos: &["ไฟล์ Preferences ของ DB Browser for SQLite"],
            preserved: &["ไฟล์ฐานข้อมูล .sqlite / .db ทั้งหมดในเครื่อง"],
        },
        "git" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["โฟลเดอร์ Repository โค้ดทั้งหมดและประวัติ Commit ในเครื่อง"],
        },
        "rust" => CustomResidue {
            windows: &["แคชดาวน์โหลด Cargo crates (~/.cargo/registry/cache)"],
            macos: &["แคชดาวน์โหลด Cargo crates (~/.cargo/registry/cache)"],
            preserved: &["โฟลเดอร์โปรเจกต์ Rust (Cargo.toml / src) และซอร์สโค้ดทั้งหมดในเครื่อง"],
        },
        "r-lang" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["ไฟล์สคริปต์ .R, ข้อมูล .RData และแพ็กเกจ R ที่ติดตั้งไว้ในโฟลเดอร์ผู้ใช้"],
        },
        "rstudio" => CustomResidue {
            windows: &["แคชและการตั้งค่า RStudio (%APPDATA%\\RStudio และ %LOCALAPPDATA%\\RStudio)"],
            macos: &["แคชและไฟล์ Preferences ของ RStudio Desktop"],
            preserved: &["ไฟล์สคริปต์ .R, R Markdown (.Rmd), Quarto (.qmd) และชุดข้อมูลโปรเจกต์ทั้งหมด"],
        },
        "php" => CustomResidue {
            windows: &[],
            macos: &[],
            preserved: &["โฟลเดอร์โปรเจกต์ PHP / Laravel และไฟล์คอนฟิกของงานทั้งหมด"],
        },
        "bun" => CustomResidue {
            windows: &["แคชแพ็กเกจ Bun (~/.bun/install/cache)"],
            macos: &["แคชแพ็กเกจ Bun (~/.bun/install/cache)"],
            preserved: &["โฟลเดอร์โปรเจกต์ TypeScript/JavaScript และไฟล์ bun.lock ของงานแต่ละโฟลเดอร์"],
        },
        _ => return None,
    })
}

pub fn get_tool_uninstall_policy(tool: &ITTool, os: PlatformOS) -> ToolUninstallPolicy {
    if tool.manual_download_only {
        return ToolUninstallPolicy {
            can_auto_uninstall: false,
            protected_reason: Some(
                "รายการนี้เป็นไฟล์ ISO หรือตัวติดตั้งจากเว็บไซต์ทางการ ไม่สามารถถอนการติดตั้งอัตโนมัติได้",
            ),
            deep_clean_items: Vec::new(),
            preserved_items: DEFAULT_PRESERVED_ITEMS.to_vec(),
            deep_clean_default: false,
            deep_clean_warning: None,
        };
    }

    if tool.id == "windows-terminal" && os == PlatformOS::Windows {
        return ToolUninstallPolicy {
            can_auto_uninstall: false,
            protected_reason: Some(
                "Windows Terminal เป็นเทอร์มินัลหลักของระบบ Windows เพื่อความปลอดภัยจึงยกเว้นการลบอัตโนมัติ",
            ),
            deep_clean_items: Vec::new(),
            preserved_items: vec!["Windows Terminal และโปรไฟล์ระบบปฏิบัติการทั้งหมด"],
            deep_clean_default: false,
            deep_clean_warning: None,
        };
    }

    if tool.id == "wsl-ubuntu" && os == PlatformOS::Windows {
        return ToolUninstallPolicy {
            can_auto_uninstall: false,
            protected_reason: Some(
                "WSL 2 (Ubuntu) เก็บดิสก์อิมเมจและไฟล์โปรเจกต์ Linux ทั้งหมด หากต้องการลบกรุณาจัดการเองด้วยคำสั่ง wsl --unregister",
            ),
            deep_clean_items: Vec::new(),
            preserved_items: vec!["ดิสก์อิมเมจ Linux และไฟล์งานทั้งหมดภายใน WSL"],
            deep_clean_default: false,
            deep_clean_warning: None,
        };
    }

    if tool.id == "kali-linux" && os == PlatformOS::Windows {
        return ToolUninstallPolicy {
            can_auto_uninstall: false,
            protected_reason: Some(
                "Kali Linux (WSL) เก็บดิสก์อิมเมจและข้อมูลแล็บทั้งหมด เพื่อป้องกันข้อมูลสูญหายจึงยกเว้นการลบอัตโนมัติ",
            ),
            deep_clean_items: Vec::new(),
            preserved_items: vec!["ดิสก์อิมเมจ Kali Linux และข้อมูลแล็บทั้งหมดภายใน WSL"],
            deep_clean_default: false,
            deep_clean_warning: None,
        };
    }

    if !is_tool_supported_on_os(tool, os) || !can_auto_install_tool_on_os(tool, os) {
        let reason = if os == PlatformOS::Windows {
            "โปรแกรมนี้ไม่รองรับการถอนการติดตั้งอัตโนมัติบน Windows"
        } else {
            "โปรแกรมนี้ไม่รองรับการถอนการติดตั้งอัตโนมัติบน macOS"
        };
        return ToolUninstallPolicy {
            can_auto_uninstall: false,
            protected_reason: Some(reason),
            deep_clean_items: Vec::new(),
            preserved_items: DEFAULT_PRESERVED_ITEMS.to_vec(),
            deep_clean_default: false,
            deep_clean_warning: None,
        };
    }

    let entry = custom_residue_for(tool.id);
    let deep_clean_items = match (&entry, os) {
        (Some(e), PlatformOS::Windows) if !e.windows.is_empty() => e.windows.to_vec(),
        (Some(e), PlatformOS::Macos) if !e.macos.is_empty() => e.macos.to_vec(),
        _ => vec!["ไฟล์โปรแกรมหลักและรายการที่จัดการโดยแพ็กเกจเจอร์เท่านั้น (ไม่มีรายการแคชพิเศษเพิ่มเติม)"],
    };

    let mut preserved_items = Vec::new();
    if let Some(e) = entry {
        for item in e.preserved {
            if !preserved_items.contains(item) {
                preserved_items.push(*item);
            }
        }
        let custom_mentions_git_ssh = preserved_items
            .iter()
            .any(|s| s.contains(".gitconfig") || s.contains("Git/SSH") || s.contains(".ssh"));
        for (idx, item) in DEFAULT_PRESERVED_ITEMS[..2].iter().enumerate() {
            if idx == 1 && custom_mentions_git_ssh {
                continue;
            }
            if !preserved_items.contains(item) {
                preserved_items.push(*item);
            }
        }
    } else {
        preserved_items.extend_from_slice(DEFAULT_PRESERVED_ITEMS);
    }

    let (deep_clean_default, deep_clean_warning) = match tool.id {
        "vscode" => (
            false,
            Some("คำเตือน: การเลือกตัวเลือกนี้จะลบส่วนขยาย (Extensions) ใน ~/.vscode และการตั้งค่าทั้งหมด (settings.json / keybindings) ถาวร หากต้องการเก็บส่วนขยายไว้ให้ไม่ติ๊กช่องนี้"),
        ),
        "cursor" => (
            false,
            Some("คำเตือน: การเลือกตัวเลือกนี้จะลบส่วนขยาย (Extensions) ใน ~/.cursor และการตั้งค่าทั้งหมดของ Cursor ถาวร หากต้องการเก็บส่วนขยายไว้ให้ไม่ติ๊กช่องนี้"),
        ),
        _ => (true, None),
    };

    ToolUninstallPolicy {
        can_auto_uninstall: true,
        protected_reason: None,
        deep_clean_items,
        preserved_items,
        deep_clean_default,
        deep_clean_warning,
    }
}

pub fn get_uninstall_cli_preview(tool: &ITTool, os: PlatformOS) -> String {
    let cli = tool.downloads.get(os).cli_command.trim();
    if os == PlatformOS::Windows {
        if let Some(pos) = cli.find("--id ") {
            let after = &cli[pos + 5..];
            let id = after.split_whitespace().next().unwrap_or("");
            if !id.is_empty() {
                return format!("winget uninstall -e --id {id} --purge");
            }
        }
        if let Some(rest) = cli.strip_prefix("winget install") {
            return format!("winget uninstall{rest} --purge");
        }
        return format!("{cli} --purge");
    }

    if let Some(rest) = cli.strip_prefix("brew install") {
        format!("brew uninstall{rest}")
    } else {
        cli.to_string()
    }
}
