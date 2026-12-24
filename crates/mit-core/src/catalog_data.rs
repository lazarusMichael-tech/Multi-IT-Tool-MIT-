// Authoritative Multi IT Tool (MIT) catalog data (71 tools, 6 starter packs, and detection probes).
use crate::types::*;

pub static CATEGORIES: &[CategoryMeta] = &[
    CategoryMeta { id: ToolCategoryId::All, label: "โปรแกรมทั้งหมด" },
    CategoryMeta { id: ToolCategoryId::CodeIde, label: "Code & IDE" },
    CategoryMeta { id: ToolCategoryId::WebRuntime, label: "Web, Mobile & Languages" },
    CategoryMeta { id: ToolCategoryId::DatabaseDevops, label: "Database & Backend" },
    CategoryMeta { id: ToolCategoryId::NetworkSecurity, label: "Network & Cybersecurity" },
    CategoryMeta { id: ToolCategoryId::VirtualizationLinux, label: "Virtualization & Linux" },
    CategoryMeta { id: ToolCategoryId::OsBoot, label: "ระบบปฏิบัติการ & Boot" },
    CategoryMeta { id: ToolCategoryId::DataAi, label: "Data Science & AI" },
    CategoryMeta { id: ToolCategoryId::DesignDocs, label: "UI/UX, 3D & Docs" },
    CategoryMeta { id: ToolCategoryId::Favorites, label: "รายการที่บันทึกไว้" },
];

pub fn complexity_meta(complexity: InstallComplexity) -> ComplexityMeta {
    match complexity {
        InstallComplexity::Easy => ComplexityMeta {
            label: "ติดตั้งง่าย",
            short_label: "ติดตั้งง่าย",
            description: "กดติดตั้งแล้วใช้งานได้ทันที ไม่ต้องตั้งค่าตัวแปรระบบเพิ่ม",
        },
        InstallComplexity::Moderate => ComplexityMeta {
            label: "ตั้งค่าพื้นฐานเพิ่มเติม",
            short_label: "ตั้งค่าเพิ่มเล็กน้อย",
            description: "ควรตรวจสอบ PATH, Driver หรือเชื่อมต่อ Service หลังติดตั้ง",
        },
        InstallComplexity::Complex => ComplexityMeta {
            label: "ติดตั้งซับซ้อน (มีคู่มือละเอียด)",
            short_label: "ติดตั้งซับซ้อน",
            description: "มีหลายขั้นตอน เช่น ตั้งค่า PATH, BIOS Virtualization, SDK หรือใบรับรอง SSL",
        },
    }
}

pub static STARTER_PACKS: &[StarterPack] = &[
    StarterPack {
        id: "year1-essentials",
        name: "ชุดนักศึกษา IT ปี 1",
        subtitle: "เขียนโค้ดพื้นฐาน ส่งงาน GitHub และเริ่มต้นภาษา Python",
        tool_ids: &["vscode", "git", "github-desktop", "python"],
    },
    StarterPack {
        id: "fullstack-web",
        name: "ชุด Web Full-Stack",
        subtitle: "ครบจบสำหรับพัฒนาเว็บ API, Docker และฐานข้อมูล",
        tool_ids: &["vscode", "git", "nodejs", "postman", "docker", "dbeaver", "postgresql"],
    },
    StarterPack {
        id: "mobile-java",
        name: "ชุด Mobile & Java OOP",
        subtitle: "เรียน Java, Android Studio และพัฒนาแอปมือถือ Flutter",
        tool_ids: &["intellij", "java", "android-studio", "flutter", "vscode"],
    },
    StarterPack {
        id: "network-cyber",
        name: "ชุด Network & Cyber Lab",
        subtitle: "ดักจับแพ็กเก็ต สแกนพอร์ต ทดสอบเว็บ และทำ Lab บน VM",
        tool_ids: &["wireshark", "nmap", "burpsuite", "termius", "virtualbox"],
    },
    StarterPack {
        id: "data-ai",
        name: "ชุด Data Science & AI",
        subtitle: "วิเคราะห์ข้อมูล รัน Notebook และทดสอบ Local AI ในเครื่อง",
        tool_ids: &["python", "anaconda", "jupyter", "pycharm", "ollama"],
    },
    StarterPack {
        id: "os-boot-lab",
        name: "ชุดลง OS & ทำแล็บ Server",
        subtitle: "สร้าง USB Boot ด้วย Rufus จำลอง VM และฝึกดูแลระบบปฏิบัติการ",
        tool_ids: &["rufus", "virtualbox", "windows-terminal", "putty"],
    },
];

pub static IT_TOOLS: &[ITTool] = &[
    ITTool {
        id: "vscode",
        name: "Visual Studio Code",
        developer: "Microsoft",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมเขียนโค้ดยอดนิยม น้ำหนักเบา รองรับทุกภาษาพร้อมระบบ Extension ครบครัน",
        overview: "Visual Studio Code (VS Code) คือ Code Editor หลักที่นักเรียน IT และนักพัฒนาทั่วโลกใช้เขียนโปรแกรม ตั้งแต่ HTML/CSS, JavaScript, Python, Java ไปจนถึง C/C++ มี Terminal ในตัว, ระบบช่วยเติมโค้ดอัตโนมัติ และทำงานร่วมกับ Git ได้ทันที",
        student_use_cases: &["เขียนโค้ดส่งงานทุกวิชา ตั้งแต่พื้นฐานเขียนโปรแกรมจนถึงโปรเจกต์จบ", "ใช้ Live Server รันหน้าเว็บแบบเห็นผลทันทีขณะแก้ไขโค้ด", "เชื่อมต่อแก้ไขโค้ดบนเซิร์ฟเวอร์ผ่าน Remote - SSH ในวิชา Linux/Server"],
        recommended_addons: &[
            RecommendedAddon { name: "Prettier - Code formatter", detail: "จัดระเบียบโค้ดให้อ่านง่ายอัตโนมัติทุกครั้งที่กดบันทึก" },
            RecommendedAddon { name: "ESLint", detail: "ช่วยตรวจสอบข้อผิดพลาดของโค้ด JavaScript และ TypeScript" },
            RecommendedAddon { name: "GitLens", detail: "ดูประวัติการแก้โค้ดแต่ละบรรทัดและผู้แก้ไขได้อย่างละเอียด" },
            RecommendedAddon { name: "Live Server", detail: "เปิดหน้าเว็บจำลองบน Localhost พร้อมรีเฟรชอัตโนมัติ" }
        ],
        accent_color: "#007ACC",
        icon_key: ToolIconKey::Vscode,
        docs_url: "https://code.visualstudio.com/docs",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://code.visualstudio.com/sha/download?build=stable&os=win32-x64-user",
                installer_label: "Windows User Installer (.exe 64-bit)",
                file_size: "96 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Microsoft.VisualStudioCode",
                requirements: "Windows 10 / 11 (64-bit), RAM ขั้นต่ำ 4 GB",
                architecture_note: "แนะนำ User Installer ไม่ต้องใช้สิทธิ์ Admin และอัปเดตอัตโนมัติได้",
            },
            macos: PlatformDownload {
                url: "https://code.visualstudio.com/sha/download?build=stable&os=darwin-universal",
                installer_label: "macOS Universal (.zip)",
                file_size: "215 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask visual-studio-code",
                requirements: "macOS 12 Monterey ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "ไฟล์ Universal ทำงานได้ทั้งชิป M1/M2/M3/M4 และ Intel",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["Windows 10/11 64-bit", "พื้นที่ว่างอย่างน้อย 500 MB"],
                steps: &[
                    InstallStep {
                        title: "ดาวน์โหลดและเปิดไฟล์ User Installer (.exe)",
                        detail: "กดปุ่มดาวน์โหลดด้านบนหรือใช้คำสั่ง winget ใน PowerShell แล้วกด Next ตามขั้นตอน",
                        command: Some("winget install -e --id Microsoft.VisualStudioCode"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ติ๊กตัวเลือกสำคัญในหน้า Select Additional Tasks",
                        detail: "ติ๊กถูกครบทั้ง \"Add Open with Code action to Windows Explorer\", \"Register Code as an editor\" และ \"Add to PATH (requires shell restart)\"",
                        command: None,
                        warning: Some("อย่าลืมติ๊ก Add to PATH เพื่อให้พิมพ์คำสั่ง code . ใน Terminal ได้"),
                    },
                    InstallStep {
                        title: "ปิดและเปิด Terminal ใหม่เพื่อทดสอบคำสั่ง",
                        detail: "หลังติดตั้งเสร็จ ปิด PowerShell เดิมแล้วเปิดใหม่ จากนั้นทดสอบเวอร์ชัน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("code --version"),
                verify_expected: Some("แสดงเลขเวอร์ชัน VS Code 3 บรรทัด (เช่น 1.95.x)"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "พิมพ์ code . แล้วขึ้น \"code is not recognized\"",
                        solution: "ปิดแล้วเปิด Terminal ใหม่ หรือเพิ่มโฟลเดอร์ bin ของ VS Code เข้า User PATH",
                        command: Some("$env:Path += \";$env:LOCALAPPDATA\\Programs\\Microsoft VS Code\\bin\""),
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "พื้นที่ว่างอย่างน้อย 600 MB"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือแตกไฟล์ .zip",
                        detail: "หากดาวน์โหลดไฟล์ .zip ให้แตกไฟล์แล้วลาก Visual Studio Code.app เข้าโฟลเดอร์ Applications (ห้ามเปิดรันจาก Downloads ตรงๆ)",
                        command: Some("brew install --cask visual-studio-code"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เปิดใช้งานคำสั่ง code ใน Terminal",
                        detail: "เปิดแอป VS Code แล้วกด Cmd + Shift + P พิมพ์คำว่า \"shell command\" แล้วเลือก Shell Command: Install 'code' command in PATH",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("code --version"),
                verify_expected: Some("แสดงเลขเวอร์ชัน VS Code และสถาปัตยกรรม arm64/x64"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เปิดโปรเจกต์จาก Terminal ด้วยคำสั่ง code .",
                description: "เข้าไปยังโฟลเดอร์งานแล้วพิมพ์ code . เพื่อเปิดทั้งโปรเจกต์ใน VS Code ทันที",
                code_snippet: Some(OsPair { windows: "cd my-project && code .", macos: "cd my-project && code ." }),
                tip: None,
            },
            GuideStep {
                title: "ตั้งค่า Auto Save และ Format on Save",
                description: "เปิด Settings แล้วเปิด Auto Save (afterDelay) และ Format On Save เพื่อกันลืมเซฟและจัดโค้ดอัตโนมัติ",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ใช้งาน Integrated Terminal ด้านล่าง",
                description: "กดคีย์ลัดเพื่อเปิด Terminal ในหน้าต่างเดียวกัน ไม่ต้องสลับแอปไปมา",
                code_snippet: Some(OsPair { windows: "Ctrl + `", macos: "Control + `" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "vscode-open",
                label: "เปิดโฟลเดอร์ปัจจุบันใน VS Code",
                description: "เปิดโปรเจกต์จากตำแหน่งปัจจุบันผ่าน Terminal",
                group: CommandGroup::Cli,
                command: OsPair { windows: "code .", macos: "code ." },
            },
            ToolCommand {
                id: "vscode-ext",
                label: "ติดตั้ง Extension ผ่าน CLI",
                description: "ติดตั้ง Prettier ทันทีจาก Terminal",
                group: CommandGroup::Cli,
                command: OsPair { windows: "code --install-extension esbenp.prettier-vscode", macos: "code --install-extension esbenp.prettier-vscode" },
            },
            ToolCommand {
                id: "vscode-palette",
                label: "เปิด Command Palette",
                description: "ค้นหาและเรียกใช้ทุกคำสั่งของโปรแกรม",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + P", macos: "Cmd + Shift + P" },
            },
            ToolCommand {
                id: "vscode-quick",
                label: "ค้นหาและเปิดไฟล์อย่างรวดเร็ว",
                description: "กระโดดไปยังไฟล์ที่ต้องการในโปรเจกต์ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + P", macos: "Cmd + P" },
            },
            ToolCommand {
                id: "vscode-multi",
                label: "เลือกคำซ้ำเพื่อแก้พร้อมกัน",
                description: "ไฮไลต์ตัวแปรแล้วกดซ้ำเพื่อแก้ทุกจุดพร้อมกัน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + D", macos: "Cmd + D" },
            },
            ToolCommand {
                id: "vscode-fmt",
                label: "จัดระเบียบโค้ดทั้งไฟล์",
                description: "จัดย่อหน้าและช่องว่างให้สวยงาม",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Shift + Alt + F", macos: "Shift + Option + F" },
            }
        ],
    },
    ITTool {
        id: "git",
        name: "Git",
        developer: "Software Freedom Conservancy",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "ระบบจัดการเวอร์ชันโค้ดมาตรฐานสำหรับการทำงานกลุ่มและส่งงานผ่าน GitHub",
        overview: "Git คือ Version Control System ที่จำเป็นที่สุดสำหรับนักเรียน IT ใช้บันทึกประวัติการแก้ไขโค้ด ย้อนกลับเมื่อโค้ดพัง และทำงานกลุ่มผ่าน GitHub/GitLab ได้อย่างเป็นระบบ",
        student_use_cases: &["สำรองโค้ดโปรเจกต์ขึ้น GitHub ไม่ต้องกลัวไฟล์หายก่อนพรีเซนต์", "แบ่งหน้าที่ทำงานกลุ่มด้วย Branch และรวมงานด้วย Pull Request", "สร้าง Portfolio โค้ดสาธารณะสำหรับสมัครฝึกงานสหกิจศึกษา"],
        recommended_addons: &[
            RecommendedAddon { name: "GitHub CLI (gh)", detail: "สร้าง Repo และจัดการ Pull Request จาก Terminal โดยตรง" },
            RecommendedAddon { name: "Git Graph", detail: "ดูแผนภาพ Branch และ Commit ใน VS Code ได้ชัดเจน" }
        ],
        accent_color: "#F05032",
        icon_key: ToolIconKey::Git,
        docs_url: "https://git-scm.com/doc",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://git-scm.com/download/win",
                installer_label: "Git for Windows + Git Bash (.exe)",
                file_size: "65 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Git.Git",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "มาพร้อม Git Bash ให้รันคำสั่ง Linux พื้นฐานบน Windows ได้",
            },
            macos: PlatformDownload {
                url: "https://git-scm.com/download/mac",
                installer_label: "Homebrew / Xcode Command Line Tools",
                file_size: "42 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install git",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "สามารถติดตั้งได้ทั้งผ่าน Homebrew หรือรัน xcode-select --install",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["Windows 10/11"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Git for Windows",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget แนะนำเลือก Default Editor เป็น Visual Studio Code และ Default Branch เป็น main",
                        command: Some("winget install -e --id Git.Git"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ตั้งค่าชื่อและอีเมลผู้ใช้ครั้งแรก",
                        detail: "เปิด PowerShell หรือ Git Bash แล้วตั้งค่าตัวตนให้ตรงกับบัญชี GitHub",
                        command: Some("git config --global user.name \"Your Name\"\ngit config --global user.email \"you@student.ac.th\""),
                        warning: None,
                    },
                    InstallStep {
                        title: "กำหนด Branch เริ่มต้นเป็น main",
                        detail: "ตั้งค่ามาตรฐานเดียวกับ GitHub เพื่อลดความสับสน",
                        command: Some("git config --global init.defaultBranch main"),
                        warning: None,
                    }
                ],
                verify_command: Some("git --version && git config --list"),
                verify_expected: Some("แสดงเวอร์ชัน git และชื่อ user.name / user.email ที่ตั้งไว้"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "Homebrew (แนะนำ)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Xcode Command Line Tools หรือผ่าน Homebrew",
                        detail: "พิมพ์คำสั่งใน Terminal เพื่อติดตั้ง Git เวอร์ชันล่าสุด",
                        command: Some("brew install git"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ตั้งค่าชื่อ อีเมล และ Branch เริ่มต้น",
                        detail: "กำหนดตัวตนก่อนทำการ Commit ครั้งแรก",
                        command: Some("git config --global user.name \"Your Name\"\ngit config --global user.email \"you@student.ac.th\"\ngit config --global init.defaultBranch main"),
                        warning: None,
                    }
                ],
                verify_command: Some("git --version"),
                verify_expected: Some("git version 2.4x.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เริ่มต้นและเชื่อมโปรเจกต์กับ GitHub",
                description: "สร้าง Repo บน GitHub แล้วใช้ git clone เพื่อดึงมาทำงานในเครื่อง",
                code_snippet: Some(OsPair { windows: "git clone https://github.com/user/repo.git", macos: "git clone https://github.com/user/repo.git" }),
                tip: None,
            },
            GuideStep {
                title: "บันทึกการแก้ไขและอัปโหลดขึ้น GitHub",
                description: "ใช้ลำดับคำสั่ง status -> add -> commit -> push ทุกครั้งที่ทำงานเสร็จแต่ละส่วน",
                code_snippet: None,
                tip: Some("สร้างไฟล์ .gitignore เสมอเพื่อไม่ให้อัปโหลด node_modules หรือไฟล์รหัสผ่าน .env"),
            }
        ],
        commands: &[
            ToolCommand {
                id: "git-init",
                label: "เริ่มต้น Git ในโฟลเดอร์ใหม่",
                description: "สร้าง .git เพื่อติดตามประวัติไฟล์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "git init", macos: "git init" },
            },
            ToolCommand {
                id: "git-status",
                label: "ตรวจสอบสถานะไฟล์ที่แก้",
                description: "ดูไฟล์ที่ถูกแก้ไขหรือรอการ Commit",
                group: CommandGroup::Cli,
                command: OsPair { windows: "git status", macos: "git status" },
            },
            ToolCommand {
                id: "git-commit",
                label: "Stage และ Commit โค้ด",
                description: "บันทึกเวอร์ชันพร้อมข้อความอธิบาย",
                group: CommandGroup::Cli,
                command: OsPair { windows: "git add . && git commit -m \"feat: add login\"", macos: "git add . && git commit -m \"feat: add login\"" },
            },
            ToolCommand {
                id: "git-branch",
                label: "สร้างและสลับไปยัง Branch ใหม่",
                description: "แยกสาขางานใหม่โดยไม่กระทบโค้ดหลัก",
                group: CommandGroup::Cli,
                command: OsPair { windows: "git checkout -b feature/ui", macos: "git checkout -b feature/ui" },
            },
            ToolCommand {
                id: "git-push",
                label: "ส่งโค้ดขึ้น GitHub",
                description: "อัปโหลด Commit ขึ้น Remote Repository",
                group: CommandGroup::Cli,
                command: OsPair { windows: "git push -u origin main", macos: "git push -u origin main" },
            },
            ToolCommand {
                id: "git-log",
                label: "ดูประวัติ Commit แบบกราฟย่อ",
                description: "ดูเส้น Branch และประวัติแบบอ่านง่าย",
                group: CommandGroup::Cli,
                command: OsPair { windows: "git log --oneline --graph --all", macos: "git log --oneline --graph --all" },
            }
        ],
    },
    ITTool {
        id: "github-desktop",
        name: "GitHub Desktop",
        developer: "GitHub",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "แอปจัดการ Git แบบหน้าตา GUI ใช้งานง่าย เหมาะสำหรับมือใหม่ที่ยังไม่คล่อง Terminal",
        overview: "GitHub Desktop ช่วยให้นักศึกษาปี 1–2 สามารถ Clone, Commit, สลับ Branch และแก้ Conflict ของโค้ดได้แบบเห็นภาพชัดเจนโดยไม่ต้องจำคำสั่ง Git ทั้งหมดตั้งแต่แรก",
        student_use_cases: &["ดูความแตกต่างของโค้ดแต่ละบรรทัด (Diff) แบบสีเขียว-แดงก่อนกด Commit", "แก้ Merge Conflict ในงานกลุ่มได้ง่ายโดยเปิดไฟล์ใน VS Code ทันที", "ส่งโค้ดขึ้น GitHub ได้โดยไม่ต้องตั้งค่า Personal Access Token เอง"],
        recommended_addons: &[
            RecommendedAddon { name: "GitHub Student Developer Pack", detail: "ใช้เมลสถาบันรับสิทธิประโยชน์ Copilot, JetBrains และ Domain ฟรี" }
        ],
        accent_color: "#24292F",
        icon_key: ToolIconKey::Github,
        docs_url: "https://docs.github.com/en/desktop",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://desktop.github.com/download/",
                installer_label: "Windows Installer (.exe)",
                file_size: "142 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id GitHub.GitHubDesktop",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ล็อกอินผ่านเบราว์เซอร์เชื่อมต่อบัญชี GitHub อัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://desktop.github.com/download/",
                installer_label: "macOS Apple Silicon / Intel (.zip)",
                file_size: "150 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask github",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ลากไฟล์เข้า Applications แล้วเปิดล็อกอิน GitHub ได้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["บัญชี GitHub (github.com)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งโปรแกรม",
                        detail: "รันตัวติดตั้ง .exe หรือติดตั้งผ่าน winget โปรแกรมจะเปิดขึ้นมาทันที",
                        command: Some("winget install -e --id GitHub.GitHubDesktop"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เชื่อมต่อบัญชี GitHub",
                        detail: "กด Sign in to GitHub.com แล้วกด Authorize ในเบราว์เซอร์ เพื่อยืนยันตัวตนอัตโนมัติ",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "เลือก External Editor เป็น VS Code",
                        detail: "ไปที่ File > Options > Integrations แล้วเลือก Visual Studio Code",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["บัญชี GitHub (github.com)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือไฟล์ดาวน์โหลด",
                        detail: "ติดตั้งแล้วลากเข้าโฟลเดอร์ Applications",
                        command: Some("brew install --cask github"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เชื่อมต่อบัญชีและเลือก VS Code",
                        detail: "กด Sign in to GitHub.com แล้วตั้ง External Editor ใน Settings > Integrations",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "Clone โปรเจกต์จาก GitHub",
                description: "กด File > Clone Repository เลือกชื่อ Repo ที่ต้องการแล้วเลือกโฟลเดอร์เก็บงาน",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "Commit และ Push",
                description: "ตรวจดูไฟล์ที่แก้ด้านซ้าย ใส่ข้อความ Summary แล้วกด Commit to main ตามด้วย Push origin ด้านบน",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ghd-open-vscode",
                label: "เปิดโปรเจกต์ปัจจุบันใน VS Code",
                description: "สลับไปแก้โค้ดใน Editor ที่ตั้งไว้ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + A", macos: "Cmd + Shift + A" },
            },
            ToolCommand {
                id: "ghd-term",
                label: "เปิด Terminal ในโฟลเดอร์โปรเจกต์",
                description: "เปิด PowerShell / Terminal ที่ตำแหน่ง Repo ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + `", macos: "Control + `" },
            },
            ToolCommand {
                id: "ghd-push",
                label: "Push โค้ดขึ้น GitHub",
                description: "ส่ง Commit ล่าสุดขึ้นเซิร์ฟเวอร์",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + P", macos: "Cmd + P" },
            },
            ToolCommand {
                id: "ghd-pull",
                label: "Pull โค้ดล่าสุดจากทีม",
                description: "ดึงโค้ดที่เพื่อนอัปเดตลงเครื่อง",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + P", macos: "Cmd + Shift + P" },
            }
        ],
    },
    ITTool {
        id: "intellij",
        name: "IntelliJ IDEA Community",
        developer: "JetBrains",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "IDE ระดับมืออาชีพสำหรับเรียนวิชา Java OOP, Data Structures และ Kotlin",
        overview: "IntelliJ IDEA Community Edition คือ IDE ที่ช่วยให้นักเรียน IT เขียนภาษา Java และ Kotlin ได้เร็วและแม่นยำ มีระบบตรวจสอบโค้ดอัจฉริยะ, Refactor และ Visual Debugger ที่ไล่ดูค่าตัวแปรทีละขั้นได้ง่าย",
        student_use_cases: &["เรียนวิชา Object-Oriented Programming (OOP) และ Data Structures ด้วย Java", "ใช้ Debugger ตั้ง Breakpoint ไล่ดูการทำงานของ Loop และ Object ในหน่วยความจำ", "จัดการโปรเจกต์ Maven / Gradle อัตโนมัติโดยไม่ต้องตั้ง Classpath เอง"],
        recommended_addons: &[
            RecommendedAddon { name: "JetBrains Student License", detail: "ใช้อีเมลสถาบันสมัครรับ IntelliJ IDEA Ultimate (รองรับ Spring Boot) ฟรี" },
            RecommendedAddon { name: "Rainbow Brackets", detail: "แยกสีวงเล็บแต่ละชั้นช่วยให้ไล่โค้ดซ้อนกันง่ายขึ้น" }
        ],
        accent_color: "#FE315D",
        icon_key: ToolIconKey::Intellij,
        docs_url: "https://www.jetbrains.com/idea/documentation/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.jetbrains.com/idea/download/?section=windows",
                installer_label: "Windows Installer (.exe)",
                file_size: "690 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id JetBrains.IntelliJIDEA.Community",
                requirements: "Windows 10 / 11 (64-bit), RAM แนะนำ 8 GB ขึ้นไป",
                architecture_note: "สามารถดาวน์โหลด JDK 21 จากในหน้า New Project ได้เลย",
            },
            macos: PlatformDownload {
                url: "https://www.jetbrains.com/idea/download/?section=mac",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "740 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask intellij-idea-ce",
                requirements: "macOS 12 ขึ้นไป, RAM แนะนำ 8 GB ขึ้นไป",
                architecture_note: "เลือกไฟล์ Apple Silicon (M1–M4) หรือติดตั้งผ่าน Homebrew",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["RAM อย่างน้อย 8 GB", "พื้นที่ว่าง 3.5 GB (รวม JDK)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง IntelliJ IDEA Community",
                        detail: "รันตัวติดตั้ง .exe แล้วติ๊กช่อง Add \"bin\" folder to the PATH และ Add \"Open Folder as Project\"",
                        command: Some("winget install -e --id JetBrains.IntelliJIDEA.Community"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ดาวน์โหลด JDK 21 LTS ภายในโปรแกรม",
                        detail: "เปิดโปรแกรม > กด New Project > ตรงช่อง JDK เลือก Download JDK > เลือกเวอร์ชัน 21 (Eclipse Temurin / Oracle OpenJDK) แล้วกด Download",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ทดสอบสร้างและรัน Main.java",
                        detail: "สร้างโปรเจกต์เปล่าแล้วกดปุ่มสามเหลี่ยมสีเขียวเพื่อยืนยันว่าคอมไพล์และรันได้ปกติ",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "กดรันแล้วขึ้น \"JDK is not specified\"",
                        solution: "ไปที่ File > Project Structure > Project > เลือก SDK เป็น JDK 21 ที่ดาวน์โหลดไว้ แล้วกด Apply",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["RAM อย่างน้อย 8 GB", "พื้นที่ว่าง 3.5 GB"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือไฟล์ .dmg",
                        detail: "เลือกเวอร์ชันให้ตรงกับชิป Apple Silicon หรือ Intel",
                        command: Some("brew install --cask intellij-idea-ce"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ดาวน์โหลด JDK 21 ในหน้า New Project",
                        detail: "คลิกช่อง JDK > Download JDK > เลือกเวอร์ชัน 21 (aarch64 สำหรับชิป M-Series)",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้ Live Templates ลดการพิมพ์ซ้ำ",
                description: "พิมพ์ psvm แล้วกด Tab เพื่อสร้าง main() และพิมพ์ sout แล้วกด Tab เพื่อสร้าง System.out.println()",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ฝึกใช้ Breakpoint และ Debug Mode",
                description: "คลิกที่เลขบรรทัดให้ขึ้นจุดแดง แล้วกดรูปแมลง (Debug) เพื่อตรวจสอบค่าตัวแปรทีละขั้น",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "idea-search",
                label: "ค้นหาทุกอย่าง (Search Everywhere)",
                description: "ค้นหาไฟล์ คลาส เมธอด หรือตั้งค่าในหน้าต่างเดียว",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "กด Shift สองครั้ง", macos: "กด Shift สองครั้ง" },
            },
            ToolCommand {
                id: "idea-fix",
                label: "แก้โค้ดและ Import อัตโนมัติ",
                description: "แสดงคำแนะนำแก้ Error และ Import คลาสทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + Enter", macos: "Option + Enter" },
            },
            ToolCommand {
                id: "idea-gen",
                label: "สร้าง Constructor / Getter / Setter",
                description: "สร้างเมธอดมาตรฐานสำหรับคลาส Java OOP ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + Insert", macos: "Cmd + N" },
            },
            ToolCommand {
                id: "idea-fmt",
                label: "จัดระเบียบโค้ดทั้งไฟล์",
                description: "จัดย่อหน้าตามมาตรฐาน Java Code Style",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + L", macos: "Cmd + Option + L" },
            },
            ToolCommand {
                id: "idea-run",
                label: "รันคลาสปัจจุบัน",
                description: "คอมไพล์และรันไฟล์ที่เปิดอยู่",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + F10", macos: "Control + Shift + R" },
            }
        ],
    },
    ITTool {
        id: "pycharm",
        name: "PyCharm Community",
        developer: "JetBrains",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "IDE เฉพาะทางสำหรับ Python พร้อมจัดการ Virtual Environment และ Debugger อัตโนมัติ",
        overview: "PyCharm Community Edition ออกแบบมาเพื่อเขียน Python โดยเฉพาะ ช่วยสร้าง Virtual Environment (.venv) อัตโนมัติทุกโปรเจกต์ ตรวจสอบ Type และ Error ก่อนรัน และดูตารางตัวแปรขณะ Debug ได้สะดวกมาก",
        student_use_cases: &["เขียนโปรเจกต์ Python ขนาดกลางถึงใหญ่โดยไม่ต้องตั้งค่า Extension เอง", "ติดตั้งแพ็กเกจ pip ผ่านหน้าจอ Python Packages โดยไม่ต้องจำคำสั่ง", "ใช้วิเคราะห์โครงสร้างข้อมูลและไล่บั๊กในวิชา Algorithms & Data Science"],
        recommended_addons: &[
            RecommendedAddon { name: "JetBrains Education License", detail: "รับ PyCharm Professional ฟรี (รองรับ Jupyter Notebook, Django และ SQL)" }
        ],
        accent_color: "#21D789",
        icon_key: ToolIconKey::Pycharm,
        docs_url: "https://www.jetbrains.com/pycharm/documentation/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.jetbrains.com/pycharm/download/?section=windows",
                installer_label: "Windows Installer (.exe)",
                file_size: "490 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id JetBrains.PyCharm.Community",
                requirements: "Windows 10 / 11 (64-bit), RAM 8 GB, ติดตั้ง Python 3 แล้ว",
                architecture_note: "ควรติดตั้ง Python 3 ก่อนเพื่อให้ PyCharm ตรวจจับ Base Interpreter อัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://www.jetbrains.com/pycharm/download/?section=mac",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "540 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask pycharm-ce",
                requirements: "macOS 12 ขึ้นไป, RAM 8 GB",
                architecture_note: "รองรับชิป Apple Silicon เต็มรูปแบบ ทำงานเร็วและประหยัดแบตเตอรี่",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["ติดตั้ง Python 3 แล้ว", "RAM อย่างน้อย 8 GB"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง PyCharm Community",
                        detail: "รันตัวติดตั้งหรือติดตั้งด้วย winget",
                        command: Some("winget install -e --id JetBrains.PyCharm.Community"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ตั้งค่า Python Interpreter ในโปรเจกต์แรก",
                        detail: "กด New Project > เลือก Interpreter type เป็น Project venv > ตรวจสอบช่อง Base Python ให้ชี้ไปที่ Python 3.12",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้น \"No Python interpreter configured\"",
                        solution: "ไปที่ File > Settings > Project > Python Interpreter > Add Interpreter > Add Local Interpreter แล้วเลือกไฟล์ python.exe",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["ติดตั้ง Python 3 (python3) แล้ว", "RAM อย่างน้อย 8 GB"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งแอปเข้าโฟลเดอร์ Applications",
                        command: Some("brew install --cask pycharm-ce"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เลือก Base Interpreter เป็น python3",
                        detail: "เมื่อสร้าง New Project เลือก venv ที่อ้างอิงจาก /opt/homebrew/bin/python3",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ติดตั้ง Library ผ่านแท็บ Python Packages",
                description: "คลิกแท็บ Python Packages ด้านล่างซ้าย แล้วพิมพ์ชื่อแพ็กเกจเช่น numpy, pandas แล้วกด Install",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "รันและ Debug ทีละบรรทัด",
                description: "คลิกขวาที่ไฟล์ .py แล้วเลือก Run หรือ Debug เพื่อดูค่าตัวแปรทั้งหมดแบบเรียลไทม์",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "pyc-run",
                label: "รันสคริปต์ Python ปัจจุบัน",
                description: "สั่งรันไฟล์ที่เปิดอยู่ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + F10", macos: "Control + Shift + R" },
            },
            ToolCommand {
                id: "pyc-fmt",
                label: "จัดระเบียบโค้ดตาม PEP 8",
                description: "จัดช่องว่างและบรรทัดตามมาตรฐาน Python",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + L", macos: "Cmd + Option + L" },
            },
            ToolCommand {
                id: "pyc-fix",
                label: "แก้ Import / Quick Fix",
                description: "เติมคำสั่ง import ที่ขาดอัตโนมัติ",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + Enter", macos: "Option + Enter" },
            }
        ],
    },
    ITTool {
        id: "android-studio",
        name: "Android Studio",
        developer: "Google",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "IDE ทางการสำหรับพัฒนาแอป Android (Kotlin/Java) และจำเป็นสำหรับทำแอป Flutter",
        overview: "Android Studio คือชุดเครื่องมือครบวงจรจาก Google ที่รวม Code Editor, Android SDK, Gradle และ Android Emulator (มือถือจำลอง) การติดตั้งมีหลายขั้นตอนทั้งการโหลด SDK, ตั้งค่า Virtualization และตัวแปรระบบ ANDROID_HOME",
        student_use_cases: &["พัฒนาแอป Android ด้วย Kotlin, Jetpack Compose หรือ Java ในวิชา Mobile App", "ติดตั้ง Android SDK และ Emulator สำหรับรันและทดสอบแอป Flutter / React Native", "ใช้ Logcat และ Layout Inspector ตรวจสอบบั๊กและประสิทธิภาพของแอปบนมือถือจริง"],
        recommended_addons: &[
            RecommendedAddon { name: "Flutter & Dart Plugin", detail: "ติดตั้งจากหน้า Plugins เพื่อพัฒนาและ Debug แอป Flutter ได้ทันที" }
        ],
        accent_color: "#3DDC84",
        icon_key: ToolIconKey::Androidstudio,
        docs_url: "https://developer.android.com/studio/intro",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://developer.android.com/studio",
                installer_label: "Windows Installer (.exe 64-bit)",
                file_size: "1.1 GB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Google.AndroidStudio",
                requirements: "Windows 10/11 64-bit, RAM แนะนำ 16 GB (ขั้นต่ำ 8 GB), พื้นที่ว่าง SSD 15 GB+",
                architecture_note: "ต้องเปิด CPU Virtualization (VT-x / AMD-V) ใน BIOS เพื่อให้เปิด Emulator ลื่นไหล",
            },
            macos: PlatformDownload {
                url: "https://developer.android.com/studio",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "1.2 GB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask android-studio",
                requirements: "macOS 13 ขึ้นไป, RAM แนะนำ 16 GB (ขั้นต่ำ 8 GB), พื้นที่ว่าง 15 GB+",
                architecture_note: "ชิป Apple Silicon ต้องเลือก System Image ของ Emulator แบบ arm64-v8a เท่านั้น",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "20–35 นาที (ขึ้นอยู่กับความเร็วอินเทอร์เน็ต)",
                prerequisites: &["พื้นที่ว่างบนไดรฟ์ C: อย่างน้อย 15 GB (สำหรับ IDE + SDK + Emulator Image)", "เปิด Virtualization (Intel VT-x หรือ AMD SVM) ใน BIOS (เช็กได้ใน Task Manager > Performance > CPU > Virtualization: Enabled)", "ชื่อโฟลเดอร์ User ของ Windows ไม่ควรมีภาษาไทยหรือช่องว่าง (ป้องกัน Gradle error)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Android Studio ตัวหลัก",
                        detail: "ดาวน์โหลดและรันไฟล์ .exe (หรือใช้ winget) ในหน้า Choose Components ให้ติ๊ก Android Virtual Device ไว้ด้วย แล้วกด Next จนเสร็จ",
                        command: Some("winget install -e --id Google.AndroidStudio"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ดาวน์โหลด Android SDK ผ่าน Setup Wizard",
                        detail: "เปิดแอปครั้งแรก เลือก Standard Installation เพื่อดาวน์โหลด Android SDK, Build-Tools และ Emulator ล่าสุด กด Accept ใบอนุญาตทั้งหมด (รอโหลดประมาณ 2–4 GB)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ติดตั้ง Android SDK Command-line Tools (สำคัญมากสำหรับ Flutter)",
                        detail: "ไปที่ More Actions > SDK Manager > แท็บ SDK Tools > ติ๊กถูกช่อง \"Android SDK Command-line Tools (latest)\" และ \"Google USB Driver\" แล้วกด Apply",
                        command: None,
                        warning: Some("หากไม่ติ๊ก Command-line Tools คำสั่ง flutter doctor จะฟ้อง Error ทันที"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ตั้งค่าตัวแปรระบบ ANDROID_HOME และ PATH",
                        detail: "ค้นหา \"Edit the system environment variables\" > Environment Variables > เพิ่ม User Variable ชื่อ ANDROID_HOME ค่าคือ %LOCALAPPDATA%\\Android\\Sdk จากนั้นเพิ่ม %ANDROID_HOME%\\platform-tools เข้าไปใน Path",
                        command: Some("[System.Environment]::SetEnvironmentVariable(\"ANDROID_HOME\", \"$env:LOCALAPPDATA\\Android\\Sdk\", \"User\")"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 5: สร้างมือถือจำลอง (AVD Emulator)",
                        detail: "ไปที่ Device Manager > Create Virtual Device > เลือกรุ่น Pixel 7 > เลือก System Image (API 34/35 แบบ x86_64) กดดาวน์โหลดแล้วกด Finish",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("adb --version"),
                verify_expected: Some("แสดง Android Debug Bridge version 1.0.xx แปลว่า SDK และ PATH พร้อมใช้งานแล้ว"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เปิด Emulator ไม่ขึ้น ฟ้อง \"Intel HAXM / Hypervisor is required\"",
                        solution: "เปิด Windows Features (ค้นหา Turn Windows features on or off) แล้วติ๊กเปิด \"Windows Hypervisor Platform\" จากนั้นรีสตาร์ตเครื่อง และตรวจว่า BIOS เปิด Virtualization แล้ว",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "Build Gradle ล้มเหลวเพราะชื่อ User Windows เป็นภาษาไทย",
                        solution: "ย้ายโฟลเดอร์ Android SDK ไปไว้ที่ C:\\Android\\Sdk และตั้งตัวแปร GRADLE_USER_HOME = C:\\.gradle แทน",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "20–30 นาที",
                prerequisites: &["พื้นที่ว่างอย่างน้อย 15 GB และ RAM แนะนำ 16 GB", "macOS 13 Ventura ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Android Studio",
                        detail: "ติดตั้งผ่าน Homebrew (เลือกสถาปัตยกรรมให้อัตโนมัติ) หรือโหลดไฟล์ .dmg สำหรับ Apple Silicon / Intel แล้วลากเข้า Applications",
                        command: Some("brew install --cask android-studio"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: โหลด SDK และ Command-line Tools",
                        detail: "เปิดแอปครั้งแรกทำตาม Setup Wizard แบบ Standard จากนั้นไปที่ Settings > Languages & Frameworks > Android SDK > แท็บ SDK Tools > ติ๊ก \"Android SDK Command-line Tools (latest)\" แล้วกด Apply",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เพิ่ม ANDROID_HOME และ platform-tools ลงใน ~/.zshrc",
                        detail: "รันคำสั่งด้านล่างใน Terminal เพื่อให้เรียกใช้ adb และ sdkmanager จากทุกที่ได้",
                        command: Some("echo 'export ANDROID_HOME=$HOME/Library/Android/sdk' >> ~/.zshrc\necho 'export PATH=$PATH:$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools' >> ~/.zshrc\nsource ~/.zshrc"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: สร้าง Android Emulator สำหรับ Mac",
                        detail: "เปิด Device Manager > Create Device > เลือก Pixel 7 > หากใช้ชิป M1–M4 ให้เลือก System Image ที่มีคำว่า arm64-v8a เท่านั้น (จะเร็วกว่า x86 มาก)",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("adb --version"),
                verify_expected: Some("แสดง Android Debug Bridge version และตำแหน่ง ~/Library/Android/sdk/platform-tools/adb"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "Emulator ช้ามากหรือเปิดไม่ขึ้นบน Mac ชิป M1/M2/M3/M4",
                        solution: "ลบ AVD เดิมที่เป็น x86_64 ออก แล้วสร้างใหม่โดยเลือก System Image แบบ arm64-v8a เท่านั้น",
                        command: None,
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ต่อมือถือ Android จริงเพื่อทดสอบแทน Emulator",
                description: "เปิด Developer Options บนมือถือ (แตะ Build Number 7 ครั้ง) แล้วเปิด USB Debugging จะช่วยประหยัด RAM คอมพิวเตอร์ได้มาก",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ใช้ Logcat ดู Error ขณะแอปรัน",
                description: "เปิดแท็บ Logcat ด้านล่างแล้วกรองระดับ Error เพื่อดู Stack Trace ทันทีเมื่อแอปเด้งปิด",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "as-adb-devices",
                label: "ดูรายการมือถือและ Emulator ที่เชื่อมต่อ",
                description: "ตรวจสอบว่าเครื่องมองเห็นอุปกรณ์ Android แล้วหรือยัง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "adb devices", macos: "adb devices" },
            },
            ToolCommand {
                id: "as-adb-install",
                label: "ติดตั้งไฟล์ APK ลงมือถือผ่านสาย USB",
                description: "ส่งไฟล์ .apk ไปติดตั้งบนเครื่องทดสอบทันที",
                group: CommandGroup::Cli,
                command: OsPair { windows: "adb install app-debug.apk", macos: "adb install app-debug.apk" },
            },
            ToolCommand {
                id: "as-logcat",
                label: "ดู Log ของแอปแบบเรียลไทม์",
                description: "แสดง Log เฉพาะ Error จากอุปกรณ์ Android",
                group: CommandGroup::Cli,
                command: OsPair { windows: "adb logcat *:E", macos: "adb logcat *:E" },
            },
            ToolCommand {
                id: "as-fmt",
                label: "จัดระเบียบโค้ด Kotlin / XML",
                description: "จัดรูปแบบไฟล์โค้ดและ Layout XML อัตโนมัติ",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + L", macos: "Cmd + Option + L" },
            }
        ],
    },
    ITTool {
        id: "neovim",
        name: "Neovim",
        developer: "Neovim Contributors",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "Terminal Code Editor ความเร็วสูง ปรับแต่งด้วย Lua เหมาะสำหรับสาย Linux & DevOps",
        overview: "Neovim คือ Code Editor บน Terminal ที่พัฒนามาจาก Vim ทำงานเร็วมาก ใช้ RAM น้อยนิด และปรับแต่งให้มี LSP, Fuzzy Finder และ Git ได้ครบเหมือน IDE ผ่านภาษา Lua เหมาะมากเมื่อต้องเข้าไปแก้โค้ดบน Linux Server ผ่าน SSH",
        student_use_cases: &["แก้ไขไฟล์คอนฟิก Nginx, Docker และโค้ดบนเซิร์ฟเวอร์ Linux ผ่าน SSH อย่างรวดเร็ว", "ฝึกใช้คีย์บอร์ดเขียนโค้ดโดยไม่ต้องละมือไปจับเมาส์ (Vim Motions)", "เรียนรู้การปรับแต่งสภาพแวดล้อมนักพัฒนาด้วย Lua และ plugin manager (lazy.nvim)"],
        recommended_addons: &[
            RecommendedAddon { name: "kickstart.nvim", detail: "ไฟล์ตั้งค่าเริ่มต้นแบบอ่านง่ายสำหรับมือใหม่พร้อม LSP และ Telescope" },
            RecommendedAddon { name: "JetBrainsMono Nerd Font", detail: "ฟอนต์ที่มีไอคอนไฟล์และ Git เพื่อให้หน้าตา Neovim แสดงผลสวยงามไม่เป็นสี่เหลี่ยม" }
        ],
        accent_color: "#57A143",
        icon_key: ToolIconKey::Neovim,
        docs_url: "https://neovim.io/doc/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://github.com/neovim/neovim/releases/latest",
                installer_label: "Windows Installer (.msi)",
                file_size: "32 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Neovim.Neovim",
                requirements: "Windows Terminal, Git, C Compiler (GCC/LLVM), Nerd Font",
                architecture_note: "ต้องติดตั้ง ripgrep และ compiler เพิ่มเพื่อให้ plugin อย่าง Telescope และ Treesitter ทำงานได้",
            },
            macos: PlatformDownload {
                url: "https://github.com/neovim/neovim/releases/latest",
                installer_label: "macOS Homebrew",
                file_size: "28 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install neovim",
                requirements: "macOS 12 ขึ้นไป, Xcode CLT, Nerd Font (เช่น iTerm2 / Warp / Ghostty)",
                architecture_note: "แนะนำติดตั้งคู่กับ ripgrep และ fd ผ่าน Homebrew",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–20 นาที",
                prerequisites: &["Windows Terminal (โหลดจาก Microsoft Store)", "Git for Windows", "ฟอนต์ Nerd Font (เช่น JetBrainsMono Nerd Font)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Neovim และเครื่องมือเสริม (ripgrep, fd, zig/gcc)",
                        detail: "รันคำสั่ง winget เพื่อติดตั้งตัวหลักและเครื่องมือค้นหาที่ปลั๊กอินจำเป็นต้องใช้",
                        command: Some("winget install -e --id Neovim.Neovim\nwinget install -e --id BurntSushi.ripgrep.MSVC\nwinget install -e --id sharkdp.fd"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้งและตั้งค่า Nerd Font ใน Windows Terminal",
                        detail: "โหลด JetBrainsMono Nerd Font จาก nerdfonts.com แตกไฟล์แล้วคลิกขวา Install จากนั้นไปที่ Settings ของ Windows Terminal > Profiles > Appearance > Font face เลือก JetBrainsMono Nerd Font",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ติดตั้งชุดตั้งค่าเริ่มต้น kickstart.nvim",
                        detail: "โคลนคอนฟิกลงใน %LOCALAPPDATA%\\nvim เพื่อให้มี LSP, Autocomplete และค้นหาไฟล์พร้อมใช้ทันที",
                        command: Some("git clone https://github.com/nvim-lua/kickstart.nvim.git \"$env:LOCALAPPDATA\\nvim\""),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: เปิด nvim ครั้งแรกเพื่อดาวน์โหลดปลั๊กอินอัตโนมัติ",
                        detail: "พิมพ์ nvim ใน PowerShell แล้วรอ lazy.nvim ติดตั้งปลั๊กอินจนเสร็จ จากนั้นรัน :checkhealth เพื่อตรวจสอบความสมบูรณ์",
                        command: Some("nvim"),
                        warning: None,
                    }
                ],
                verify_command: Some("nvim --version"),
                verify_expected: Some("NVIM v0.10.x พร้อม LuaJIT"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ไอคอนไฟล์ขึ้นเป็นช่องสี่เหลี่ยม (▯)",
                        solution: "ยังไม่ได้ตั้งค่าฟอนต์เป็น Nerd Font ในการตั้งค่าของ Windows Terminal",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "Treesitter คอมไพล์ไม่ผ่าน ฟ้อง \"No C compiler found\"",
                        solution: "ติดตั้ง LLVM หรือ MinGW GCC ผ่าน winget install LLVM.LLVM แล้วเปิด Terminal ใหม่",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["Homebrew", "Xcode Command Line Tools (xcode-select --install)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Neovim, ripgrep, fd และ Nerd Font",
                        detail: "ติดตั้งครบทั้งชุดในครั้งเดียวผ่าน Homebrew",
                        command: Some("brew install neovim ripgrep fd\nbrew install --cask font-jetbrains-mono-nerd-font"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปลี่ยนฟอนต์ใน Terminal / iTerm2",
                        detail: "เปิด Settings ของแอป Terminal เลือกฟอนต์เป็น JetBrainsMono Nerd Font ขนาด 14px",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ติดตั้งชุดคอนฟิก kickstart.nvim",
                        detail: "โคลนไฟล์ตั้งค่าไปที่ ~/.config/nvim แล้วเปิด nvim ให้ lazy.nvim โหลดปลั๊กอินอัตโนมัติ",
                        command: Some("git clone https://github.com/nvim-lua/kickstart.nvim.git ~/.config/nvim && nvim"),
                        warning: None,
                    }
                ],
                verify_command: Some("nvim --version"),
                verify_expected: Some("NVIM v0.10.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เข้าใจโหมดหลักของ Neovim",
                description: "กด i เพื่อเข้า Insert Mode (พิมพ์โค้ด), กด Esc เพื่อกลับ Normal Mode (สั่งงาน/เคลื่อนที่), พิมพ์ : เพื่อเข้า Command Mode",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ตรวจสอบสุขภาพคอนฟิกด้วย :checkhealth",
                description: "พิมพ์ :checkhealth ใน Neovim เพื่อดูว่าขาด Dependency ตัวไหนบ้าง",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "nvim-save-quit",
                label: "บันทึกไฟล์และออก",
                description: "พิมพ์ใน Normal Mode เพื่อเซฟและปิดไฟล์",
                group: CommandGroup::Config,
                command: OsPair { windows: ":wq", macos: ":wq" },
            },
            ToolCommand {
                id: "nvim-force-quit",
                label: "ออกโดยไม่บันทึก",
                description: "ปิดไฟล์ทันทีเมื่อแก้ไขพลาดและไม่อยากเซฟ",
                group: CommandGroup::Config,
                command: OsPair { windows: ":q!", macos: ":q!" },
            },
            ToolCommand {
                id: "nvim-health",
                label: "ตรวจสอบความพร้อมของระบบ",
                description: "ตรวจหา Dependency ที่ขาดใน Neovim",
                group: CommandGroup::Config,
                command: OsPair { windows: ":checkhealth", macos: ":checkhealth" },
            },
            ToolCommand {
                id: "nvim-mason",
                label: "เปิดหน้าจัดการ LSP (Mason)",
                description: "ติดตั้ง Language Server สำหรับ Python, TS, Go",
                group: CommandGroup::Config,
                command: OsPair { windows: ":Mason", macos: ":Mason" },
            }
        ],
    },
    ITTool {
        id: "nodejs",
        name: "Node.js (LTS)",
        developer: "OpenJS Foundation",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "Runtime สำหรับรัน JavaScript ฝั่งเซิร์ฟเวอร์ พร้อม npm สำหรับพัฒนาเว็บยุคใหม่",
        overview: "Node.js คือสภาพแวดล้อมสำหรับรัน JavaScript นอกเบราว์เซอร์ มาพร้อมตัวจัดการแพ็กเกจ npm เป็นพื้นฐานสำคัญสำหรับการเรียน React, Next.js, Vue, Express และสร้าง REST API",
        student_use_cases: &["รันโปรเจกต์ Frontend สมัยใหม่ เช่น React, Vite, Next.js และ Tailwind CSS", "สร้าง Backend API ด้วย Express หรือ NestJS เชื่อมต่อฐานข้อมูล", "ติดตั้งเครื่องมือ CLI สำหรับนักพัฒนาเว็บผ่าน npm หรือ npx"],
        recommended_addons: &[
            RecommendedAddon { name: "pnpm", detail: "ตัวจัดการแพ็กเกจที่เร็วกว่า npm และประหยัดพื้นที่ดิสก์มาก" },
            RecommendedAddon { name: "fnm / nvm", detail: "สลับเวอร์ชัน Node.js หลายเวอร์ชันในเครื่องเดียวได้อย่างง่ายดาย" }
        ],
        accent_color: "#339933",
        icon_key: ToolIconKey::Nodejs,
        docs_url: "https://nodejs.org/en/docs",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://nodejs.org/en/download",
                installer_label: "Windows LTS Installer (.msi)",
                file_size: "31 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id OpenJS.NodeJS.LTS",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "แนะนำรุ่น LTS (Long-Term Support) เสมอเพื่อความเสถียรกับทุก Library",
            },
            macos: PlatformDownload {
                url: "https://nodejs.org/en/download",
                installer_label: "macOS LTS Installer (.pkg)",
                file_size: "45 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install node@22",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "หากต้องทำหลายโปรเจกต์ แนะนำติดตั้ง nvm ควบคู่ไปด้วย",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Node.js รุ่น LTS",
                        detail: "โหลดไฟล์ .msi รุ่น LTS หรือติดตั้งผ่าน winget แล้วกด Next จนเสร็จ (ไม่ต้องติ๊ก Chocolatey ในหน้าสุดท้ายก็ได้)",
                        command: Some("winget install -e --id OpenJS.NodeJS.LTS"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ปลดล็อก PowerShell Execution Policy (แก้ปัญหา npm รันไม่ได้)",
                        detail: "เปิด PowerShell แล้วรันคำสั่งด้านล่างเพื่ออนุญาตให้รันสคริปต์ npm.ps1 ของผู้ใช้ปัจจุบัน",
                        command: Some("Set-ExecutionPolicy -Scope CurrentUser RemoteSigned"),
                        warning: None,
                    }
                ],
                verify_command: Some("node -v && npm -v"),
                verify_expected: Some("v22.x.x และ 10.x.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "รัน npm แล้วขึ้น \"running scripts is disabled on this system\"",
                        solution: "เปิด PowerShell แล้วรันคำสั่งปลดล็อกสิทธิ์ระดับ CurrentUser",
                        command: Some("Set-ExecutionPolicy -Scope CurrentUser RemoteSigned"),
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Node.js LTS ผ่าน Homebrew หรือไฟล์ .pkg",
                        detail: "รันคำสั่ง brew หรือดับเบิลคลิกไฟล์ .pkg",
                        command: Some("brew install node@22"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เพิ่ม PATH หากติดตั้งแบบเวอร์ชันเจาะจง (node@22)",
                        detail: "หากพิมพ์ node -v แล้วไม่พบ ให้เพิ่มบรรทัด export ลงใน ~/.zshrc",
                        command: Some("echo 'export PATH=\"/opt/homebrew/opt/node@22/bin:$PATH\"' >> ~/.zshrc && source ~/.zshrc"),
                        warning: None,
                    }
                ],
                verify_command: Some("node -v && npm -v"),
                verify_expected: Some("v22.x.x และ 10.x.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างเว็บโปรเจกต์แรกด้วย Vite",
                description: "สร้างเทมเพลต React + TypeScript พร้อมใช้งานทันที",
                code_snippet: Some(OsPair { windows: "npm create vite@latest my-web-app", macos: "npm create vite@latest my-web-app" }),
                tip: None,
            },
            GuideStep {
                title: "ติดตั้ง Library หลังโคลนโปรเจกต์",
                description: "ทุกครั้งที่ git clone โปรเจกต์เพื่อนมา ให้รัน npm install ก่อนสั่ง npm run dev เสมอ",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "node-init",
                label: "สร้าง package.json เริ่มต้น",
                description: "เริ่มโปรเจกต์ Node.js ใหม่",
                group: CommandGroup::Cli,
                command: OsPair { windows: "npm init -y", macos: "npm init -y" },
            },
            ToolCommand {
                id: "node-install",
                label: "ติดตั้ง Library ทั้งหมด",
                description: "โหลดแพ็กเกจทั้งหมดจาก package.json",
                group: CommandGroup::Cli,
                command: OsPair { windows: "npm install", macos: "npm install" },
            },
            ToolCommand {
                id: "node-dev",
                label: "รันเซิร์ฟเวอร์พัฒนา",
                description: "เริ่มรันแอปตามสคริปต์ dev",
                group: CommandGroup::Cli,
                command: OsPair { windows: "npm run dev", macos: "npm run dev" },
            },
            ToolCommand {
                id: "node-watch",
                label: "รัน JS พร้อมรีสตาร์ตอัตโนมัติ",
                description: "สั่งรันไฟล์ server.js พร้อม Watch mode",
                group: CommandGroup::Cli,
                command: OsPair { windows: "node --watch server.js", macos: "node --watch server.js" },
            }
        ],
    },
    ITTool {
        id: "python",
        name: "Python 3",
        developer: "Python Software Foundation",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ภาษาเขียนโปรแกรมที่เรียนง่ายที่สุด ใช้ทั้งพื้นฐาน Programming, Data Science และ AI",
        overview: "Python เป็นภาษาหลักสำหรับนักเรียน IT ในวิชาพื้นฐานการเขียนโปรแกรม, Data Science, Machine Learning, Automation และงาน Cybersecurity Script ด้วยไวยากรณ์ที่อ่านเข้าใจง่ายและมี Library มหาศาลบน PyPI",
        student_use_cases: &["เขียนโปรแกรมวิชา Introduction to Programming และ Algorithms", "วิเคราะห์ข้อมูลและสร้างโมเดล Machine Learning ด้วย pandas, NumPy และ scikit-learn", "เขียนสคริปต์ Automation หรือทำเว็บ Backend ด้วย FastAPI / Flask"],
        recommended_addons: &[
            RecommendedAddon { name: "uv", detail: "ตัวจัดการ Python package และ Virtual Environment ที่เร็วมาก" }
        ],
        accent_color: "#3776AB",
        icon_key: ToolIconKey::Python,
        docs_url: "https://docs.python.org/3/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.python.org/downloads/windows/",
                installer_label: "Windows Installer (.exe 64-bit)",
                file_size: "26 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Python.Python.3.13",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "สำคัญมาก: ต้องติ๊กช่อง \"Add python.exe to PATH\" ในหน้าแรกของตัวติดตั้ง",
            },
            macos: PlatformDownload {
                url: "https://www.python.org/downloads/macos/",
                installer_label: "macOS Universal2 Installer (.pkg)",
                file_size: "44 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install python",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "บน macOS ควรเรียกใช้ด้วยคำสั่ง python3 และ pip3 เสมอ",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Python 3.13 และติ๊ก Add to PATH",
                        detail: "หากใช้ไฟล์ .exe หน้าแรกด้านล่างสุดต้องติ๊ก \"Add python.exe to PATH\" ก่อนกด Install Now",
                        command: Some("winget install -e --id Python.Python.3.13"),
                        warning: Some("หากลืมติ๊ก Add to PATH จะพิมพ์ python ใน Terminal ไม่ได้"),
                    },
                    InstallStep {
                        title: "ปิด App Execution Aliases ที่ชนกัน (หากจำเป็น)",
                        detail: "หากพิมพ์ python แล้วเด้งไป Microsoft Store ให้เปิด Settings > Apps > Advanced app settings > App execution aliases แล้วปิดสวิตช์ python.exe / python3.exe",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("python --version && pip --version"),
                verify_expected: Some("Python 3.13.x และ pip 24.x / 25.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "พิมพ์ python แล้วเปิดหน้า Microsoft Store แทน",
                        solution: "ปิด App Execution Aliases ของ python.exe ใน Windows Settings แล้วเปิด Terminal ใหม่",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5 นาที",
                prerequisites: &["Homebrew (แนะนำ)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Python 3 ผ่าน Homebrew",
                        detail: "รันคำสั่ง brew install python ใน Terminal เพื่อรับ Python 3 รุ่นเสถียรล่าสุด",
                        command: Some("brew install python"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ใช้งานผ่านคำสั่ง python3 และ .venv เสมอ",
                        detail: "Python บน macOS รุ่นใหม่ป้องกันการลงแพ็กเกจปนกับระบบ (externally-managed-environment) จึงควรสร้าง .venv ทุกโปรเจกต์",
                        command: Some("python3 -m venv .venv && source .venv/bin/activate"),
                        warning: None,
                    }
                ],
                verify_command: Some("python3 --version && pip3 --version"),
                verify_expected: Some("Python 3.13.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "รัน pip3 install แล้วขึ้น \"error: externally-managed-environment\"",
                        solution: "สร้าง Virtual Environment ก่อนลงแพ็กเกจด้วย python3 -m venv .venv แล้ว source .venv/bin/activate",
                        command: None,
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้าง Virtual Environment แยกแต่ละวิชา",
                description: "ฝึกสร้าง .venv ทุกครั้งเพื่อไม่ให้ Library ของแต่ละวิชาตีกัน",
                code_snippet: Some(OsPair { windows: "python -m venv .venv\n.venv\\Scripts\\Activate.ps1", macos: "python3 -m venv .venv\nsource .venv/bin/activate" }),
                tip: None,
            },
            GuideStep {
                title: "ส่งออกรายการแพ็กเกจก่อนส่งงาน",
                description: "สร้างไฟล์ requirements.txt เพื่อให้อาจารย์หรือเพื่อนรันตามได้ทันที",
                code_snippet: Some(OsPair { windows: "pip freeze > requirements.txt", macos: "pip3 freeze > requirements.txt" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "py-run",
                label: "รันไฟล์ Python",
                description: "ประมวลผลสคริปต์ .py",
                group: CommandGroup::Cli,
                command: OsPair { windows: "python main.py", macos: "python3 main.py" },
            },
            ToolCommand {
                id: "py-venv",
                label: "สร้าง Virtual Environment",
                description: "สร้างสภาพแวดล้อมแยกเฉพาะโปรเจกต์",
                group: CommandGroup::Config,
                command: OsPair { windows: "python -m venv .venv", macos: "python3 -m venv .venv" },
            },
            ToolCommand {
                id: "py-act",
                label: "เปิดใช้งาน .venv",
                description: "สลับเข้าใช้ Python ในโปรเจกต์",
                group: CommandGroup::Config,
                command: OsPair { windows: ".venv\\Scripts\\Activate.ps1", macos: "source .venv/bin/activate" },
            },
            ToolCommand {
                id: "py-req",
                label: "ติดตั้งจาก requirements.txt",
                description: "ติดตั้งแพ็กเกจทั้งหมดในคำสั่งเดียว",
                group: CommandGroup::Cli,
                command: OsPair { windows: "pip install -r requirements.txt", macos: "pip3 install -r requirements.txt" },
            },
            ToolCommand {
                id: "py-http",
                label: "เปิดเว็บเซิร์ฟเวอร์ชั่วคราว",
                description: "รัน HTTP Server พอร์ต 8000 ในโฟลเดอร์ปัจจุบัน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "python -m http.server 8000", macos: "python3 -m http.server 8000" },
            }
        ],
    },
    ITTool {
        id: "java",
        name: "OpenJDK (Java 21 LTS)",
        developer: "Eclipse Adoptium (Temurin)",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ชุดพัฒนา Java รุ่นมาตรฐาน LTS พร้อมคอมไพเลอร์ javac สำหรับวิชา OOP, Spring Boot และ Android",
        overview: "OpenJDK (Eclipse Temurin 21 LTS) คือชุดเครื่องมือหลักสำหรับคอมไพล์และรันโปรแกรมภาษา Java โดยนักเรียน IT มักติดปัญหาการตั้งค่าตัวแปร JAVA_HOME และ PATH เพื่อให้เครื่องมืออย่าง Maven, Gradle และ VS Code หา Java เจอ",
        student_use_cases: &["คอมไพล์และรันโค้ด Java จาก Terminal ด้วย javac และ java ในวิชา OOP", "เป็นพื้นฐานสำคัญสำหรับ Spring Boot, Android Studio, Gradle และ Apache Maven", "ทำข้อสอบปฏิบัติการที่จำกัดให้คอมไพล์ผ่าน Command Line โดยไม่ใช้ IDE"],
        recommended_addons: &[
            RecommendedAddon { name: "Extension Pack for Java (VS Code)", detail: "เขียนและ Debug ภาษา Java บน VS Code ได้สะดวก" },
            RecommendedAddon { name: "Apache Maven", detail: "ตัวจัดการ Dependency และ Build โปรเจกต์ Java" }
        ],
        accent_color: "#EA2D2E",
        icon_key: ToolIconKey::Java,
        docs_url: "https://adoptium.net/installation/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://adoptium.net/temurin/releases/?os=windows&arch=x64&version=21",
                installer_label: "Temurin 21 LTS Installer (.msi)",
                file_size: "192 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id EclipseAdoptium.Temurin.21.JDK",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "แนะนำติ๊กตั้งค่า JAVA_HOME ในหน้า Custom Setup ของไฟล์ .msi",
            },
            macos: PlatformDownload {
                url: "https://adoptium.net/temurin/releases/?os=mac&version=21",
                installer_label: "Temurin 21 LTS Installer (.pkg)",
                file_size: "198 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask temurin@21",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "ติดตั้งผ่าน Homebrew จะวางไว้ที่ /Library/Java/JavaVirtualMachines อัตโนมัติ",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["Windows 10/11 64-bit", "สิทธิ์ Administrator สำหรับตั้งค่า System Environment Variable"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Eclipse Temurin 21 JDK",
                        detail: "ดาวน์โหลดไฟล์ .msi หรือรันคำสั่ง winget หากใช้ .msi ในหน้า Custom Setup ให้คลิกที่ \"Set JAVA_HOME variable\" แล้วเปลี่ยนเป็น \"Will be installed on local hard drive\"",
                        command: Some("winget install -e --id EclipseAdoptium.Temurin.21.JDK"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตรวจสอบและตั้งค่า JAVA_HOME ด้วยตนเอง (หากไม่ได้ติ๊ก)",
                        detail: "เปิด Start ค้นหา \"Edit the system environment variables\" > Environment Variables > กด New ใน System variables ตั้งชื่อ JAVA_HOME และใส่พาธโฟลเดอร์ JDK (เช่น C:\\Program Files\\Eclipse Adoptium\\jdk-21.0.x-hotspot)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เพิ่ม %JAVA_HOME%\\bin ลงในตัวแปร Path",
                        detail: "ดับเบิลคลิกตัวแปร Path ใน System variables > กด New > พิมพ์ %JAVA_HOME%\\bin แล้วเลื่อนขึ้นบนสุด กด OK ทั้งหมดแล้วเปิด PowerShell ใหม่",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ทดสอบทั้ง java และ javac",
                        detail: "ตรวจสอบว่าเครื่องรู้จักทั้ง Runtime (java) และ Compiler (javac)",
                        command: Some("java -version && javac -version && echo $env:JAVA_HOME"),
                        warning: None,
                    }
                ],
                verify_command: Some("javac -version"),
                verify_expected: Some("javac 21.0.x (แสดงว่ามีชุด JDK ครบ ไม่ใช่แค่ JRE)"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "รัน java ได้ แต่รัน javac ไม่ได้",
                        solution: "เครื่องลงไว้แค่ JRE ไม่ใช่ JDK หรือ Path ยังชี้ไปที่โฟลเดอร์ Java เก่า ให้เลื่อน %JAVA_HOME%\\bin ขึ้นบนสุดใน Path",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "Homebrew (แนะนำ)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Temurin 21 JDK",
                        detail: "ติดตั้งผ่าน Homebrew Cask หรือไฟล์ .pkg",
                        command: Some("brew install --cask temurin@21"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตั้งค่า JAVA_HOME ใน ~/.zshrc แบบไดนามิก",
                        detail: "ใช้คำสั่ง /usr/libexec/java_home เพื่อให้ระบบชี้ไปยัง Java 21 เสมอแม้มีการอัปเดตเวอร์ชันย่อย",
                        command: Some("echo 'export JAVA_HOME=$(/usr/libexec/java_home -v 21)' >> ~/.zshrc\necho 'export PATH=\"$JAVA_HOME/bin:$PATH\"' >> ~/.zshrc\nsource ~/.zshrc"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ทดสอบ java, javac และ JAVA_HOME",
                        detail: "เปิด Terminal ใหม่แล้วรันคำสั่งตรวจสอบ",
                        command: Some("java -version && javac -version && echo $JAVA_HOME"),
                        warning: None,
                    }
                ],
                verify_command: Some("javac -version"),
                verify_expected: Some("javac 21.0.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้นข้อความ \"Unable to locate a Java Runtime\"",
                        solution: "ตรวจสอบรายชื่อ JDK ที่ติดตั้งด้วยคำสั่ง /usr/libexec/java_home -V แล้วปรับเลขเวอร์ชันใน ~/.zshrc ให้ตรงกัน",
                        command: None,
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "คอมไพล์และรันไฟล์ Java จาก Terminal",
                description: "ใช้ javac เพื่อแปลง .java เป็น .class แล้วสั่งรันด้วย java ตามด้วยชื่อคลาส (ไม่ต้องใส่ .class)",
                code_snippet: Some(OsPair { windows: "javac Hello.java && java Hello", macos: "javac Hello.java && java Hello" }),
                tip: None,
            },
            GuideStep {
                title: "รันไฟล์เดียวแบบไม่ต้องคอมไพล์แยก (Java 11+)",
                description: "สามารถสั่ง java Hello.java ได้ทันทีสำหรับโค้ดไฟล์เดียว",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "java-compile",
                label: "คอมไพล์ไฟล์ Java เป็น Bytecode",
                description: "สร้างไฟล์ .class จากซอร์สโค้ด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "javac Main.java", macos: "javac Main.java" },
            },
            ToolCommand {
                id: "java-run",
                label: "รันโปรแกรม Java",
                description: "รันเมธอด main ของคลาส",
                group: CommandGroup::Cli,
                command: OsPair { windows: "java Main", macos: "java Main" },
            },
            ToolCommand {
                id: "java-jar",
                label: "รันไฟล์แพ็กเกจ .jar",
                description: "รันแอปพลิเคชัน Java หรือ Spring Boot ที่ Build แล้ว",
                group: CommandGroup::Cli,
                command: OsPair { windows: "java -jar app.jar", macos: "java -jar app.jar" },
            },
            ToolCommand {
                id: "java-home",
                label: "ตรวจสอบตำแหน่ง JAVA_HOME",
                description: "ดูพาธ JDK ที่ระบบกำลังใช้งานอยู่",
                group: CommandGroup::Config,
                command: OsPair { windows: "echo $env:JAVA_HOME", macos: "/usr/libexec/java_home -V" },
            }
        ],
    },
    ITTool {
        id: "flutter",
        name: "Flutter SDK",
        developer: "Google",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "Framework พัฒนาแอปมือถือ iOS, Android และเว็บจากโค้ด Dart ชุดเดียว (Cross-Platform)",
        overview: "Flutter คือเครื่องมือยอดนิยมที่สุดสำหรับโปรเจกต์จบและวิชา Mobile Application Development เพราะเขียนโค้ดภาษา Dart ชุดเดียวสร้างได้ทั้งแอป Android, iOS และ Web แต่การติดตั้งครั้งแรกต้องเชื่อมต่อกับ Android Studio (และ Xcode/CocoaPods บน macOS) ให้ครบทุกจุดผ่าน flutter doctor",
        student_use_cases: &["พัฒนาแอปมือถือ Cross-Platform ส่งโปรเจกต์วิชา Mobile App และโปรเจกต์จบ", "ใช้ Hot Reload แก้ไขหน้าตา UI แล้วเห็นผลบนมือถือภายในไม่ถึง 1 วินาที", "เชื่อมต่อ Firebase หรือ REST API เพื่อสร้างแอปใช้งานจริงได้รวดเร็ว"],
        recommended_addons: &[
            RecommendedAddon { name: "Flutter & Dart Extension (VS Code)", detail: "ช่วยสร้างโปรเจกต์, Hot Reload และเลือกอุปกรณ์จำลองจากแถบด้านล่าง" }
        ],
        accent_color: "#02569B",
        icon_key: ToolIconKey::Flutter,
        docs_url: "https://docs.flutter.dev/get-started/install",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://docs.flutter.dev/get-started/install/windows/mobile",
                installer_label: "Windows Flutter SDK (.zip)",
                file_size: "980 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Google.Flutter",
                requirements: "Windows 10/11 64-bit, Git, Android Studio + Command-line Tools, พื้นที่ว่าง 10 GB+",
                architecture_note: "ควรวางโฟลเดอร์ SDK ที่ C:\\src\\flutter (ห้ามวางใน C:\\Program Files\\ หรือโฟลเดอร์ชื่อไทย)",
            },
            macos: PlatformDownload {
                url: "https://docs.flutter.dev/get-started/install/macos/mobile",
                installer_label: "macOS Apple Silicon / Intel (.zip)",
                file_size: "1.1 GB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask flutter",
                requirements: "macOS 13+, Xcode (สำหรับ iOS), CocoaPods, Android Studio (สำหรับ Android)",
                architecture_note: "macOS สามารถทดสอบได้ทั้ง iOS Simulator และ Android Emulator ในเครื่องเดียว",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "25–40 นาที",
                prerequisites: &["ติดตั้ง Git for Windows แล้ว", "ติดตั้ง Android Studio พร้อม Android SDK Command-line Tools แล้ว", "เปิด Developer Mode ของ Windows (Settings > System > For developers > Developer Mode: On)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดและวาง Flutter SDK ในพาธที่สะอาด",
                        detail: "แตกไฟล์ zip ไปไว้ที่ C:\\src\\flutter (ห้ามมีช่องว่างหรืออักษรไทย) หรือติดตั้งผ่าน winget",
                        command: Some("winget install -e --id Google.Flutter"),
                        warning: Some("ห้ามวางใน C:\\Program Files\\ เพราะจะติดปัญหาสิทธิ์การเขียนไฟล์"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เพิ่มโฟลเดอร์ flutter\\bin เข้า User PATH",
                        detail: "เปิด Edit environment variables for your account > ดับเบิลคลิก Path > กด New > ใส่ C:\\src\\flutter\\bin แล้วกด OK และเปิด PowerShell ใหม่",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ยอมรับ Android Licenses ทั้งหมด",
                        detail: "รันคำสั่งด้านล่างแล้วพิมพ์ y กด Enter ทุกคำถามจนครบ",
                        command: Some("flutter doctor --android-licenses"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: รัน flutter doctor เพื่อตรวจเช็กความสมบูรณ์",
                        detail: "ตรวจสอบให้เครื่องหมายถูกสีเขียวขึ้นครบที่ Flutter, Chrome และ Android toolchain",
                        command: Some("flutter doctor -v"),
                        warning: None,
                    }
                ],
                verify_command: Some("flutter doctor"),
                verify_expected: Some("[✓] Flutter และ [✓] Android toolchain แสดงเครื่องหมายถูกครบถ้วน"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "flutter doctor ฟ้อง \"cmdline-tools component is missing\"",
                        solution: "เปิด Android Studio > SDK Manager > SDK Tools > ติ๊กติดตั้ง Android SDK Command-line Tools (latest) แล้วรัน flutter doctor --android-licenses ใหม่",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "รันบน Windows Desktop ไม่ได้ ฟ้อง Visual Studio",
                        solution: "หากทำแค่มือถือ Android/Web สามารถข้ามข้อเตือน Visual Studio ได้เลย หรือติดตั้ง Visual Studio Build Tools (Desktop development with C++) หากต้องการ Build แอป .exe",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "25–45 นาที (รวมโหลด Xcode)",
                prerequisites: &["ติดตั้ง Xcode จาก App Store (สำหรับรันบน iOS Simulator)", "ติดตั้ง Android Studio (สำหรับรันบน Android Emulator)", "ติดตั้ง Homebrew"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Flutter SDK และ CocoaPods",
                        detail: "ติดตั้งผ่าน Homebrew ในคำสั่งเดียว",
                        command: Some("brew install --cask flutter && brew install cocoapods"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตั้งค่า Xcode Command-line Tools และยอมรับ License",
                        detail: "จำเป็นสำหรับการรัน iOS Simulator บน Mac",
                        command: Some("sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer\nsudo xcodebuild -runFirstLaunch\nsudo xcodebuild -license accept"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ยอมรับ Android Licenses",
                        detail: "รันคำสั่งแล้วพิมพ์ y ทุกข้อเพื่อเชื่อมกับ Android Studio",
                        command: Some("flutter doctor --android-licenses"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ตรวจเช็กทุก Toolchain ด้วย flutter doctor",
                        detail: "ตรวจสอบให้ Flutter, Xcode, CocoaPods และ Android toolchain เป็นสีเขียว",
                        command: Some("flutter doctor -v"),
                        warning: None,
                    }
                ],
                verify_command: Some("flutter doctor"),
                verify_expected: Some("[✓] Flutter, [✓] Xcode, [✓] Android toolchain พร้อมใช้งาน"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "CocoaPods ขึ้น Error ตอนรัน iOS บน Apple Silicon",
                        solution: "ติดตั้ง CocoaPods ผ่าน Homebrew (brew install cocoapods) แทน gem install เดิมของ macOS",
                        command: None,
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างโปรเจกต์ Flutter แรก",
                description: "สร้างแอปตัวอย่างแล้วรันบน Emulator หรือ Chrome ได้ทันที",
                code_snippet: Some(OsPair { windows: "flutter create my_app && cd my_app && flutter run", macos: "flutter create my_app && cd my_app && flutter run" }),
                tip: None,
            },
            GuideStep {
                title: "ใช้ Hot Reload ขณะรัน",
                description: "กดปุ่ม r ใน Terminal เพื่อรีโหลด UI ทันทีโดยไม่เสีย State ของแอป",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "fl-doctor",
                label: "ตรวจสอบสภาพแวดล้อม Flutter ทั้งระบบ",
                description: "เช็กว่าขาด SDK, License หรือเครื่องมือใดบ้าง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "flutter doctor -v", macos: "flutter doctor -v" },
            },
            ToolCommand {
                id: "fl-create",
                label: "สร้างโปรเจกต์ Flutter ใหม่",
                description: "สร้างโครงสร้างโปรเจกต์พร้อมไฟล์ตัวอย่าง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "flutter create student_app", macos: "flutter create student_app" },
            },
            ToolCommand {
                id: "fl-pubget",
                label: "ดาวน์โหลดแพ็กเกจจาก pubspec.yaml",
                description: "ติดตั้ง Library ทั้งหมดที่ประกาศไว้ในโปรเจกต์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "flutter pub get", macos: "flutter pub get" },
            },
            ToolCommand {
                id: "fl-apk",
                label: "สร้างไฟล์ติดตั้ง Android (.apk)",
                description: "Build ไฟล์ Release APK สำหรับนำไปติดตั้งบนมือถือจริง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "flutter build apk --release", macos: "flutter build apk --release" },
            }
        ],
    },
    ITTool {
        id: "go",
        name: "Go (Golang)",
        developer: "Google",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ภาษาสมัยใหม่ประสิทธิภาพสูงสำหรับสร้าง Backend API, Microservices และเครื่องมือ CLI",
        overview: "Go (Golang) เป็นภาษาที่กำลังได้รับความนิยมสูงมากในบริษัทเทคไทยและต่างประเทศ เพราะคอมไพล์เร็ว โค้ดอ่านง่าย จัดการ Concurrency (Goroutines) ได้ยอดเยี่ยม และ Build เป็นไฟล์ไบนารีเดียวส่งขึ้นเซิร์ฟเวอร์ได้ทันที",
        student_use_cases: &["สร้าง REST API ความเร็วสูงด้วย Fiber, Gin หรือ net/http มาตรฐาน", "เรียนเรื่อง Concurrency, Channels และระบบ Microservices", "สร้างเครื่องมือ CLI หรือ Network Utility ที่ทำงานได้เร็วมาก"],
        recommended_addons: &[
            RecommendedAddon { name: "Go Extension (VS Code)", detail: "รองรับ gopls, Auto-Import และรัน Unit Test ในหน้าโค้ด" }
        ],
        accent_color: "#00ADD8",
        icon_key: ToolIconKey::Go,
        docs_url: "https://go.dev/doc/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://go.dev/dl/",
                installer_label: "Windows Installer (.msi)",
                file_size: "74 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id GoLang.Go",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ตัวติดตั้งจะเพิ่ม C:\\Program Files\\Go\\bin เข้า PATH อัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://go.dev/dl/",
                installer_label: "macOS Apple Silicon / Intel (.pkg)",
                file_size: "72 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install go",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ควรเพิ่ม ~/go/bin เข้า PATH เพื่อให้เรียกใช้เครื่องมือที่ลงผ่าน go install ได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "4–5 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Go SDK",
                        detail: "รันตัวติดตั้ง .msi หรือใช้ winget แล้วปิดเปิด Terminal ใหม่",
                        command: Some("winget install -e --id GoLang.Go"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ตรวจสอบ GOPATH และเวอร์ชัน",
                        detail: "ยืนยันว่าคำสั่ง go พร้อมทำงาน",
                        command: Some("go version && go env GOPATH"),
                        warning: None,
                    }
                ],
                verify_command: Some("go version"),
                verify_expected: Some("go version go1.23.x windows/amd64"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "4–5 นาที",
                prerequisites: &["Homebrew (แนะนำ)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Go ผ่าน Homebrew",
                        detail: "ติดตั้งเวอร์ชันล่าสุดอัตโนมัติ",
                        command: Some("brew install go"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เพิ่ม ~/go/bin ลงใน PATH",
                        detail: "เพื่อให้เรียกใช้เครื่องมือ CLI ที่ติดตั้งด้วย go install ได้",
                        command: Some("echo 'export PATH=\"$PATH:$(go env GOPATH)/bin\"' >> ~/.zshrc && source ~/.zshrc"),
                        warning: None,
                    }
                ],
                verify_command: Some("go version"),
                verify_expected: Some("go version go1.23.x darwin/arm64"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้าง Module ใหม่",
                description: "เริ่มโปรเจกต์ด้วย go mod init เพื่อจัดการแพ็กเกจทั้งหมด",
                code_snippet: Some(OsPair { windows: "go mod init example.com/api && go run .", macos: "go mod init example.com/api && go run ." }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "go-init",
                label: "สร้าง Go Module ใหม่",
                description: "สร้างไฟล์ go.mod สำหรับโปรเจกต์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "go mod init myapp", macos: "go mod init myapp" },
            },
            ToolCommand {
                id: "go-run",
                label: "รันโปรแกรม Go ทันที",
                description: "คอมไพล์และรันไฟล์ main.go",
                group: CommandGroup::Cli,
                command: OsPair { windows: "go run .", macos: "go run ." },
            },
            ToolCommand {
                id: "go-tidy",
                label: "จัดระเบียบ Dependency",
                description: "ดาวน์โหลดแพ็กเกจที่ขาดและลบแพ็กเกจที่ไม่ใช้",
                group: CommandGroup::Cli,
                command: OsPair { windows: "go mod tidy", macos: "go mod tidy" },
            },
            ToolCommand {
                id: "go-test",
                label: "รัน Unit Test ทั้งโปรเจกต์",
                description: "ทดสอบไฟล์ *_test.go ทุกแพ็กเกจ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "go test -v ./...", macos: "go test -v ./..." },
            }
        ],
    },
    ITTool {
        id: "postman",
        name: "Postman",
        developer: "Postman Inc.",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี (Free Tier)",
        install_complexity: InstallComplexity::Easy,
        short_desc: "เครื่องมือทดสอบ REST API ส่ง Request GET/POST/PUT/DELETE และดู JSON Response",
        overview: "Postman ช่วยให้นักเรียน IT ทดสอบระบบ Backend API ที่พัฒนาขึ้นเองหรือเชื่อมต่อ API ภายนอกได้โดยไม่ต้องสร้างหน้า Frontend ก่อน สามารถบันทึก Collection แชร์ให้เพื่อนในทีมและตั้งค่าตัวแปร Environment ได้สะดวก",
        student_use_cases: &["ทดสอบ Endpoint ล็อกอิน สมัครสมาชิก และ CRUD ในวิชา Web Programming", "ส่ง JWT Bearer Token ใน Header เพื่อตรวจสอบระบบ Authentication", "ส่งออกเอกสาร API Documentation แนบในเล่มรายงานโปรเจกต์"],
        recommended_addons: &[
            RecommendedAddon { name: "Lightweight API Client", detail: "ใช้งานยิง API แบบไม่ต้องล็อกอินบัญชีสำหรับทดสอบรวดเร็ว" }
        ],
        accent_color: "#FF6C37",
        icon_key: ToolIconKey::Postman,
        docs_url: "https://learning.postman.com/docs/introduction/overview/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://dl.pstmn.io/download/latest/win64",
                installer_label: "Windows 64-bit (.exe)",
                file_size: "158 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Postman.Postman",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "รองรับการทดสอบทั้ง localhost และเซิร์ฟเวอร์ออนไลน์",
            },
            macos: PlatformDownload {
                url: "https://dl.pstmn.io/download/latest/osx_arm64",
                installer_label: "macOS Apple Silicon / Intel (.zip)",
                file_size: "162 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask postman",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ติดตั้งผ่าน Homebrew จะเลือกเวอร์ชันที่ตรงกับชิปเครื่องให้อัตโนมัติ",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งและเปิดใช้งาน",
                        detail: "รันตัวติดตั้ง .exe หรือ winget สามารถกด \"Continue with Lightweight API Client\" หากยังไม่ต้องการล็อกอิน",
                        command: Some("winget install -e --id Postman.Postman"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .zip",
                        detail: "ติดตั้งเข้า Applications แล้วเปิดใช้งานได้ทันที",
                        command: Some("brew install --cask postman"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ส่งข้อมูลแบบ JSON ในเมธอด POST",
                description: "เลือกแท็บ Body > raw > เปลี่ยนชนิดเป็น JSON แล้วกรอกข้อมูลออบเจกต์ที่ต้องการส่ง",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ตั้งตัวแปร Environment",
                description: "สร้างตัวแปร {{baseUrl}} = http://localhost:3000 เพื่อไม่ต้องพิมพ์ URL ซ้ำทุกเส้น",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "pm-tab",
                label: "เปิดแท็บ Request ใหม่",
                description: "สร้างหน้ายิง API ใหม่",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + T", macos: "Cmd + T" },
            },
            ToolCommand {
                id: "pm-send",
                label: "ส่ง API Request ทันที",
                description: "ส่งคำขอโดยไม่ต้องคลิกปุ่ม Send",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Enter", macos: "Cmd + Enter" },
            },
            ToolCommand {
                id: "pm-save",
                label: "บันทึก Request",
                description: "เซฟคำขอลง Collection",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + S", macos: "Cmd + S" },
            },
            ToolCommand {
                id: "pm-curl",
                label: "ทดสอบ GET API ด้วย curl",
                description: "ยิงทดสอบ API จาก Terminal โดยตรง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "curl.exe -i http://localhost:3000/api/health", macos: "curl -i http://localhost:3000/api/health" },
            }
        ],
    },
    ITTool {
        id: "docker",
        name: "Docker Desktop",
        developer: "Docker Inc.",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรีสำหรับนักศึกษา / ส่วนบุคคล",
        install_complexity: InstallComplexity::Complex,
        short_desc: "จำลอง Container สำหรับรันฐานข้อมูลและเซิร์ฟเวอร์ให้เหมือนกันทุกเครื่อง",
        overview: "Docker ช่วยแพ็กแอปพลิเคชันและฐานข้อมูล (PostgreSQL, MySQL, Redis, MongoDB) ให้อยู่ใน Container ทำให้แก้ปัญหา \"เครื่องเรารันได้ แต่เครื่องเพื่อนรันไม่ได้\" แต่บน Windows จำเป็นต้องตั้งค่า WSL 2 และ BIOS Virtualization ให้ถูกต้องก่อน",
        student_use_cases: &["รันฐานข้อมูล PostgreSQL, MySQL หรือ Redis ด้วยคำสั่งเดียวโดยไม่ต้องลงโปรแกรมหนักเครื่อง", "ใช้ Docker Compose รัน Frontend + Backend + Database พร้อมกันทั้งระบบ", "ฝึกทักษะ DevOps และ Deployment ที่บริษัทไอทีต้องการ"],
        recommended_addons: &[
            RecommendedAddon { name: "Docker Extension (VS Code)", detail: "ดู Container, Logs และเปิด Shell ได้จากใน VS Code" }
        ],
        accent_color: "#2496ED",
        icon_key: ToolIconKey::Docker,
        docs_url: "https://docs.docker.com/get-started/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://desktop.docker.com/win/main/amd64/Docker%20Desktop%20Installer.exe",
                installer_label: "Windows WSL2 Installer (.exe)",
                file_size: "520 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Docker.DockerDesktop",
                requirements: "Windows 10/11 64-bit, เปิด BIOS Virtualization + WSL 2, RAM แนะนำ 8–16 GB",
                architecture_note: "ต้องติดตั้งและอัปเดต WSL 2 ก่อนเปิด Docker Desktop มิฉะนั้น Engine จะไม่เริ่มทำงาน",
            },
            macos: PlatformDownload {
                url: "https://desktop.docker.com/mac/main/arm64/Docker.dmg",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "590 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask docker",
                requirements: "macOS 13 Ventura ขึ้นไป, RAM แนะนำ 8–16 GB",
                architecture_note: "เปิดใช้ Rosetta for x86/amd64 emulation ใน Settings เพื่อให้รัน Image เก่าบนชิป M1–M4 ได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–25 นาที (ต้องรีสตาร์ตเครื่อง 1 ครั้ง)",
                prerequisites: &["เปิด Hardware Virtualization (Intel VT-x / AMD SVM) ใน BIOS (ตรวจดูที่ Task Manager > Performance > CPU)", "Windows 10 เวอร์ชัน 2004+ หรือ Windows 11 64-bit", "RAM อย่างน้อย 8 GB (แนะนำ 16 GB)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: เปิดใช้งานและอัปเดต WSL 2 ก่อนลง Docker",
                        detail: "คลิกขวาเปิด PowerShell แบบ Run as Administrator แล้วรันคำสั่งติดตั้ง WSL 2 จากนั้นรีสตาร์ตเครื่อง 1 ครั้ง",
                        command: Some("wsl --install --no-distribution\nwsl --update\nwsl --set-default-version 2"),
                        warning: Some("หากไม่รีสตาร์ตเครื่องหลังเปิด WSL 2 ตัว Docker Desktop จะขึ้น Error \"WSL 2 installation is incomplete\""),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้ง Docker Desktop",
                        detail: "รันไฟล์ Docker Desktop Installer.exe หรือใช้ winget และติ๊กช่อง \"Use WSL 2 instead of Hyper-V (recommended)\" ไว้เสมอ",
                        command: Some("winget install -e --id Docker.DockerDesktop"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เปิดแอป Docker Desktop และรอ Engine พร้อมทำงาน",
                        detail: "เปิดแอป กด Accept ข้อตกลง (สามารถกด Skip sign in ได้) แล้วรอจนแถบมุมซ้ายล่างขึ้นสถานะ Engine running สีเขียว",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ทดสอบรัน Container แรก",
                        detail: "เปิด PowerShell แล้วรัน hello-world เพื่อยืนยันว่าดึง Image และสร้าง Container ได้สมบูรณ์",
                        command: Some("docker run --rm hello-world"),
                        warning: None,
                    }
                ],
                verify_command: Some("docker --version && docker compose version"),
                verify_expected: Some("แสดงเวอร์ชัน Docker และ Docker Compose v2.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้น \"Docker Desktop stopped\" หรือ \"WSL 2 kernel update required\"",
                        solution: "เปิด PowerShell (Admin) แล้วรัน wsl --update จากนั้นรีสตาร์ตเครื่องและเปิด Docker Desktop ใหม่",
                        command: Some("wsl --update"),
                    },
                    TroubleshootingItem {
                        problem: "Docker กิน RAM มากเกินไป (vmmemwsl สูง)",
                        solution: "สร้างไฟล์ %USERPROFILE%\\.wslconfig แล้วกำหนด [wsl2] memory=4GB เพื่อจำกัด RAM สูงสุดของ WSL 2",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["macOS 13 ขึ้นไป", "RAM อย่างน้อย 8 GB", "ติดตั้ง Rosetta 2 (สำหรับ Apple Silicon)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Rosetta 2 (สำหรับชิป M1–M4)",
                        detail: "ช่วยให้รัน Docker Image ที่สร้างมาสำหรับ x86_64 ได้ไม่ติด Error",
                        command: Some("softwareupdate --install-rosetta --agree-to-license"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้ง Docker Desktop",
                        detail: "ติดตั้งผ่าน Homebrew หรือลาก Docker.app จาก .dmg เข้า Applications",
                        command: Some("brew install --cask docker"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เปิดแอปและตั้งค่า VirtioFS + Rosetta",
                        detail: "เปิดแอป Docker จาก Applications กดอนุญาต Privileged Access จากนั้นไปที่ Settings > General > ติ๊ก \"Use Rosetta for x86_64/amd64 emulation on Apple Silicon\"",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ทดสอบผ่าน Terminal",
                        detail: "รัน hello-world เพื่อยืนยันว่า Docker Daemon ทำงานปกติ",
                        command: Some("docker run --rm hello-world"),
                        warning: None,
                    }
                ],
                verify_command: Some("docker --version && docker ps"),
                verify_expected: Some("แสดงเวอร์ชัน Docker และหัวตาราง CONTAINER ID โดยไม่ Error"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้น \"Cannot connect to the Docker daemon\"",
                        solution: "เปิดแอป Docker Desktop จาก Applications ก่อนใช้งานทุกครั้ง และรอจนไอคอนรูปปลาวาฬบน Menu Bar หยุดขยับ",
                        command: None,
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "รันฐานข้อมูล PostgreSQL ใน 1 คำสั่ง",
                description: "ไม่ต้องลงโปรแกรมฐานข้อมูลให้รกเครื่อง สั่งรันและลบออกได้สะอาด",
                code_snippet: Some(OsPair { windows: "docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16", macos: "docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16" }),
                tip: None,
            },
            GuideStep {
                title: "ใช้ Docker Compose สำหรับโปรเจกต์กลุ่ม",
                description: "สร้างไฟล์ compose.yml แล้วสั่ง docker compose up -d เพื่อให้ทุกคนมีฐานข้อมูลและพอร์ตเหมือนกันเป๊ะ",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "dk-ps",
                label: "ดู Container ทั้งหมด",
                description: "ดูชื่อ พอร์ต และสถานะของทุก Container",
                group: CommandGroup::Cli,
                command: OsPair { windows: "docker ps -a", macos: "docker ps -a" },
            },
            ToolCommand {
                id: "dk-pg",
                label: "รัน PostgreSQL 16 ทันที",
                description: "เปิดฐานข้อมูลพอร์ต 5432 พร้อมรหัสผ่าน student",
                group: CommandGroup::Cli,
                command: OsPair { windows: "docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16", macos: "docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16" },
            },
            ToolCommand {
                id: "dk-up",
                label: "รันโปรเจกต์ด้วย Docker Compose",
                description: "Build และรันทุก Service ใน compose.yml",
                group: CommandGroup::Cli,
                command: OsPair { windows: "docker compose up -d --build", macos: "docker compose up -d --build" },
            },
            ToolCommand {
                id: "dk-down",
                label: "หยุดและลบ Container ของโปรเจกต์",
                description: "คืนหน่วยความจำ RAM เมื่อเลิกใช้งาน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "docker compose down", macos: "docker compose down" },
            },
            ToolCommand {
                id: "dk-logs",
                label: "ดู Log แบบเรียลไทม์",
                description: "ตรวจสอบ Error ภายใน Container",
                group: CommandGroup::Cli,
                command: OsPair { windows: "docker logs -f pg-lab", macos: "docker logs -f pg-lab" },
            }
        ],
    },
    ITTool {
        id: "dbeaver",
        name: "DBeaver Community",
        developer: "DBeaver Corp",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมจัดการฐานข้อมูลครอบจักรวาล เชื่อมต่อได้ทั้ง MySQL, PostgreSQL, SQLite และ MariaDB",
        overview: "DBeaver Community เชื่อมต่อฐานข้อมูลได้แทบทุกชนิดในแอปเดียว มีระบบโหลด JDBC Driver อัตโนมัติ และสร้างแผนภาพ ER Diagram จากตารางจริงเพื่อนำไปใส่รายงานวิชา Database ได้ทันที",
        student_use_cases: &["เขียนและรันคำสั่ง SQL Query ในวิชา Database Management Systems", "สร้าง ER Diagram จากตารางจริงเพื่อตรวจสอบความสัมพันธ์ Primary/Foreign Key", "นำเข้า/ส่งออกข้อมูลตารางเป็นไฟล์ CSV หรือ SQL Dump"],
        recommended_addons: &[
            RecommendedAddon { name: "Auto Driver Download", detail: "โหลด JDBC Driver อัตโนมัติเมื่อกดเชื่อมต่อฐานข้อมูลครั้งแรก" }
        ],
        accent_color: "#382923",
        icon_key: ToolIconKey::Dbeaver,
        docs_url: "https://dbeaver.com/docs/dbeaver/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://dbeaver.io/files/dbeaver-ce-latest-x86_64-setup.exe",
                installer_label: "Windows Installer (.exe 64-bit)",
                file_size: "115 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id dbeaver.dbeaver",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "มี Java Runtime ในตัว ไม่ต้องลง Java แยก",
            },
            macos: PlatformDownload {
                url: "https://dbeaver.io/files/dbeaver-ce-latest-macos-aarch64.dmg",
                installer_label: "macOS Installer (.dmg)",
                file_size: "124 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask dbeaver-community",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "ติดตั้งผ่าน Homebrew จะเลือกสถาปัตยกรรมให้อัตโนมัติ",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง DBeaver Community",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget กด Next จนจบ",
                        command: Some("winget install -e --id dbeaver.dbeaver"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ดาวน์โหลด Driver ตอนเชื่อมต่อครั้งแรก",
                        detail: "กดปุ่มปลั๊กไฟ (+) เลือก MySQL หรือ PostgreSQL แล้วกด Test Connection > กด Download Driver เมื่อหน้าต่างเด้งขึ้น",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เชื่อม MySQL 8 แล้วขึ้น \"Public Key Retrieval is not allowed\"",
                        solution: "ไปที่แท็บ Driver Properties ของการเชื่อมต่อนั้น เปลี่ยน allowPublicKeyRetrieval เป็น true และ useSSL เป็น false",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งเข้า Applications แล้วเปิดเชื่อมต่อฐานข้อมูลได้ทันที",
                        command: Some("brew install --cask dbeaver-community"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้าง ER Diagram อัตโนมัติ",
                description: "ดับเบิลคลิกที่ชื่อ Schema ด้านซ้ายแล้วเปิดแท็บ ER Diagram เพื่อดูและส่งออกรูปแผนภาพความสัมพันธ์ตาราง",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "db-exec",
                label: "รัน SQL เฉพาะบรรทัดที่เลือก",
                description: "ประมวลผลคำสั่งที่เคอร์เซอร์วางอยู่",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Enter", macos: "Cmd + Enter" },
            },
            ToolCommand {
                id: "db-script",
                label: "รันสคริปต์ SQL ทั้งหน้า",
                description: "รันทุกคำสั่งในแท็บปัจจุบัน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + X", macos: "Option + X" },
            },
            ToolCommand {
                id: "db-fmt",
                label: "จัดรูปแบบ SQL",
                description: "จัดย่อหน้าคำสั่ง SQL ให้อ่านง่าย",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + F", macos: "Cmd + Shift + F" },
            }
        ],
    },
    ITTool {
        id: "mysql-workbench",
        name: "MySQL Workbench",
        developer: "Oracle",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "เครื่องมือออกแบบ EER Model และจัดการฐานข้อมูล MySQL ยอดนิยมในห้องเรียน",
        overview: "MySQL Workbench เป็นเครื่องมือทางการจาก MySQL ที่หลายมหาวิทยาลัยใช้สอนในวิชาฐานข้อมูล จุดเด่นคือลากวางสร้าง EER Diagram แล้วแปลงเป็นสคริปต์ SQL สร้างตารางจริงได้ทันที (Forward Engineer)",
        student_use_cases: &["ออกแบบ EER Diagram ตามโจทย์การบ้านและโปรเจกต์วิชา Database", "ใช้ Forward Engineering แปลงแผนภาพเป็นตาราง MySQL จริงอัตโนมัติ", "สำรองและนำเข้าฐานข้อมูล (Data Export / Import)"],
        recommended_addons: &[
            RecommendedAddon { name: "MySQL Server / XAMPP / Docker", detail: "Workbench เป็นเพียงหน้าจอควบคุม ต้องมี MySQL Server รันอยู่เพื่อเชื่อมต่อ" }
        ],
        accent_color: "#00758F",
        icon_key: ToolIconKey::Mysql,
        docs_url: "https://dev.mysql.com/doc/workbench/en/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://dev.mysql.com/downloads/workbench/",
                installer_label: "Windows Installer (.msi)",
                file_size: "42 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Oracle.MySQLWorkbench",
                requirements: "Windows 10/11 (64-bit) และ Microsoft Visual C++ 2019+ Redistributable",
                architecture_note: "เชื่อมต่อกับ MySQL ใน XAMPP หรือ Docker พอร์ต 3306 ได้ทันที",
            },
            macos: PlatformDownload {
                url: "https://dev.mysql.com/downloads/workbench/",
                installer_label: "macOS Installer (.dmg)",
                file_size: "128 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask mysqlworkbench",
                requirements: "macOS 13 ขึ้นไป",
                architecture_note: "รองรับทั้ง Apple Silicon และ Intel",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["Visual C++ Redistributable 2015–2022 (x64)", "มี MySQL Server รันอยู่ (เช่น XAMPP หรือ Docker)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Visual C++ Redistributable (หากยังไม่มี)",
                        detail: "ตัวติดตั้ง Workbench จะบังคับให้มี VC++ Redistributable ก่อนเสมอ",
                        command: Some("winget install -e --id Microsoft.VCRedist.2015+.x64"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ติดตั้ง MySQL Workbench",
                        detail: "ติดตั้งผ่าน winget หรือไฟล์ .msi",
                        command: Some("winget install -e --id Oracle.MySQLWorkbench"),
                        warning: None,
                    },
                    InstallStep {
                        title: "สร้าง Connection เข้า MySQL Localhost",
                        detail: "กด + ข้าง MySQL Connections กรอก Hostname 127.0.0.1 พอร์ต 3306 Username root แล้วกด Test Connection",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5 นาที",
                prerequisites: &["macOS 13 ขึ้นไป", "มี MySQL Server รันอยู่ (brew services start mysql หรือ Docker)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง MySQL Workbench",
                        detail: "ติดตั้งผ่าน Homebrew หรือไฟล์ .dmg",
                        command: Some("brew install --cask mysqlworkbench"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ออกแบบ EER Diagram และแปลงเป็นตารางจริง",
                description: "ไปที่ File > New Model > Add Diagram ลากวางตารางและความสัมพันธ์ แล้วกด Database > Forward Engineer",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "mysql-exec",
                label: "รัน SQL ที่เลือก",
                description: "รันคำสั่ง SQL เฉพาะจุดที่วางเคอร์เซอร์",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Enter", macos: "Cmd + Enter" },
            },
            ToolCommand {
                id: "mysql-all",
                label: "รัน SQL ทั้งแท็บ",
                description: "รันสคริปต์ทั้งหมดในหน้า",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + Enter", macos: "Cmd + Shift + Enter" },
            },
            ToolCommand {
                id: "mysql-cli",
                label: "เข้าใช้งาน MySQL ผ่าน Terminal",
                description: "ล็อกอินเข้า MySQL Shell",
                group: CommandGroup::Cli,
                command: OsPair { windows: "mysql -u root -p", macos: "mysql -u root -p" },
            },
            ToolCommand {
                id: "mysql-dump",
                label: "สำรองฐานข้อมูลเป็นไฟล์ .sql",
                description: "ส่งออกฐานข้อมูลเก็บไว้สำรอง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "mysqldump -u root -p school_db > backup.sql", macos: "mysqldump -u root -p school_db > backup.sql" },
            }
        ],
    },
    ITTool {
        id: "postgresql",
        name: "PostgreSQL",
        developer: "PostgreSQL Global Development Group",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ฐานข้อมูลเชิงสัมพันธ์ (RDBMS) ยอดนิยมอันดับหนึ่งของนักพัฒนาเว็บยุคใหม่ รองรับ SQL, JSONB และ pgvector",
        overview: "PostgreSQL คือฐานข้อมูล Open Source ประสิทธิภาพสูงที่รองรับทั้ง SQL มาตรฐาน, JSONB และ Vector Search (pgvector) การติดตั้งบนเครื่องต้องตั้งรหัสผ่าน Superuser (postgres), พอร์ต 5432, เพิ่มคำสั่ง psql เข้า PATH และจัดการ Background Service ให้เรียบร้อย",
        student_use_cases: &["เป็นฐานข้อมูลหลักสำหรับโปรเจกต์ Next.js, Prisma, Drizzle, FastAPI และ Spring Boot", "เรียนวิชา Database ขั้นสูงเรื่อง Indexing, Transactions, Views และ Stored Procedures", "ใช้งานร่วมกับ pgAdmin 4 หรือ DBeaver เพื่อจัดการตารางและทดสอบ Query"],
        recommended_addons: &[
            RecommendedAddon { name: "pgAdmin 4", detail: "โปรแกรม GUI ทางการสำหรับบริหารจัดการฐานข้อมูล PostgreSQL (แยกติดตั้งอิสระได้ในแค็ตตาล็อก)" }
        ],
        accent_color: "#336791",
        icon_key: ToolIconKey::Postgresql,
        docs_url: "https://www.postgresql.org/docs/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.enterprisedb.com/downloads/postgres-postgresql-downloads",
                installer_label: "Windows EDB Installer + pgAdmin 4 (.exe)",
                file_size: "365 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id PostgreSQL.PostgreSQL.17",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "จดจำรหัสผ่านของ user \"postgres\" ที่ตั้งระหว่างติดตั้งไว้ให้ดี (ห้ามลืม!)",
            },
            macos: PlatformDownload {
                url: "https://postgresapp.com/",
                installer_label: "Postgres.app / Homebrew postgresql@17",
                file_size: "185 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install postgresql@17",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "บน macOS สามารถใช้ Postgres.app (คลิกเปิด/ปิดง่าย) หรือ Homebrew Service ก็ได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["Windows 10/11 64-bit", "พอร์ต 5432 ว่าง (ไม่มี Postgres เวอร์ชันเก่าชนกัน)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง PostgreSQL 17 พร้อม pgAdmin 4",
                        detail: "เปิดไฟล์ตัวติดตั้ง EDB (.exe) เลือก Components ให้ครบทั้ง PostgreSQL Server, pgAdmin 4 และ Command Line Tools (ยกเลิก Stack Builder ในหน้าสุดท้ายได้)",
                        command: Some("winget install -e --id PostgreSQL.PostgreSQL.17"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตั้งรหัสผ่าน Superuser (postgres) และพอร์ต 5432",
                        detail: "กรอกรหัสผ่านที่จำง่ายสำหรับใช้เรียนในเครื่อง (เช่น student1234) และคงค่าพอร์ตไว้ที่ 5432 จากนั้นเลือก Locale เป็น Default locale",
                        command: None,
                        warning: Some("จดรหัสผ่านนี้ไว้ทันที เพราะจะใช้ใน Connection String (DATABASE_URL) ทุกโปรเจกต์"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เพิ่มโฟลเดอร์ bin เข้า PATH เพื่อใช้คำสั่ง psql",
                        detail: "เพิ่ม C:\\Program Files\\PostgreSQL\\17\\bin ลงใน System Environment Variables > Path แล้วเปิด PowerShell ใหม่",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ทดสอบเชื่อมต่อผ่าน psql",
                        detail: "รันคำสั่งด้านล่างแล้วกรอกรหัสผ่านที่ตั้งไว้ หากขึ้น postgres=# แปลว่าสำเร็จ",
                        command: Some("psql -U postgres -h localhost -p 5432"),
                        warning: None,
                    }
                ],
                verify_command: Some("psql --version"),
                verify_expected: Some("psql (PostgreSQL) 17.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "พิมพ์ psql แล้วขึ้น \"not recognized\"",
                        solution: "เพิ่ม C:\\Program Files\\PostgreSQL\\17\\bin ลงใน System Path แล้วปิดเปิด Terminal ใหม่",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "เชื่อมต่อไม่ได้ ขึ้น \"connection refused on port 5432\"",
                        solution: "เปิดแอป Services ของ Windows ค้นหา postgresql-x64-17 แล้วคลิกขวาเลือก Start",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["Homebrew (แนะนำ)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง PostgreSQL 17 และสั่งเริ่มทำงานเบื้องหลัง",
                        detail: "ติดตั้งและสั่งให้ Service เริ่มทำงานอัตโนมัติทุกครั้งที่เปิดเครื่อง",
                        command: Some("brew install postgresql@17\nbrew services start postgresql@17"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เพิ่มคำสั่ง psql เข้า PATH ใน ~/.zshrc",
                        detail: "เนื่องจากเป็นเวอร์ชันเจาะจง (@17) ต้องเพิ่มพาธเข้า zsh ก่อน",
                        command: Some("echo 'export PATH=\"/opt/homebrew/opt/postgresql@17/bin:$PATH\"' >> ~/.zshrc\nsource ~/.zshrc"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: สร้างฐานข้อมูลเริ่มต้นและติดตั้ง pgAdmin 4 (ทางเลือก)",
                        detail: "สร้างฐานข้อมูลชื่อเดียวกับผู้ใช้ macOS เพื่อเข้าใช้งานได้ทันที",
                        command: Some("createdb $(whoami) && brew install --cask pgadmin4"),
                        warning: None,
                    }
                ],
                verify_command: Some("psql --version && pg_isready"),
                verify_expected: Some("psql 17.x และ /tmp:5432 - accepting connections"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้น error \"role postgres does not exist\"",
                        solution: "บน macOS (Homebrew) user เริ่มต้นคือชื่อเครื่องของคุณเอง หากต้องการสร้าง user postgres ให้รัน createuser -s postgres",
                        command: Some("createuser -s postgres"),
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "รูปแบบ Connection String สำหรับ Backend",
                description: "ใช้รูปแบบ URL นี้ใส่ในไฟล์ .env ของโปรเจกต์ Node.js / Prisma / Python",
                code_snippet: Some(OsPair { windows: "DATABASE_URL=\"postgresql://postgres:student1234@localhost:5432/mydb\"", macos: "DATABASE_URL=\"postgresql://postgres@localhost:5432/mydb\"" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "pg-login",
                label: "ล็อกอินเข้า PostgreSQL CLI",
                description: "เข้าสู่หน้าต่างคำสั่ง psql",
                group: CommandGroup::Cli,
                command: OsPair { windows: "psql -U postgres", macos: "psql -U postgres" },
            },
            ToolCommand {
                id: "pg-list",
                label: "ดูรายชื่อฐานข้อมูลทั้งหมด (ใน psql)",
                description: "แสดง Database ทั้งหมดที่มีอยู่",
                group: CommandGroup::Config,
                command: OsPair { windows: "\\l", macos: "\\l" },
            },
            ToolCommand {
                id: "pg-tables",
                label: "ดูรายชื่อตารางทั้งหมด (ใน psql)",
                description: "แสดงตารางในฐานข้อมูลที่เชื่อมต่ออยู่",
                group: CommandGroup::Config,
                command: OsPair { windows: "\\dt", macos: "\\dt" },
            },
            ToolCommand {
                id: "pg-dump",
                label: "สำรองฐานข้อมูลเป็นไฟล์ .sql",
                description: "ส่งออกข้อมูลทั้งหมดด้วย pg_dump",
                group: CommandGroup::Cli,
                command: OsPair { windows: "pg_dump -U postgres mydb > backup.sql", macos: "pg_dump mydb > backup.sql" },
            }
        ],
    },
    ITTool {
        id: "pgadmin",
        name: "pgAdmin 4",
        developer: "The pgAdmin Development Team",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรม GUI อย่างเป็นทางการสำหรับบริหารจัดการฐานข้อมูล PostgreSQL ดูตาราง วาด ERD และรัน SQL Query",
        overview: "pgAdmin 4 คือเครื่องมือจัดการฐานข้อมูล PostgreSQL แบบหน้าจอ Graphic ยอดนิยม ช่วยให้สร้าง Database, Table, ดูกราฟการทำงานของเซิร์ฟเวอร์, สร้าง ER Diagram อัตโนมัติ และสำรอง/กู้คืนไฟล์ SQL ได้ง่ายโดยไม่ต้องจำคำสั่ง psql ทั้งหมด",
        student_use_cases: &["เชื่อมต่อกับ PostgreSQL บนเครื่องตัวเอง, Docker หรือ Cloud (Supabase / Neon) เพื่อดูและแก้ข้อมูลในตาราง", "ใช้ ERD Tool สร้างแผนภาพความสัมพันธ์ตารางส่งงานวิชา Database Systems", "รันคำสั่ง SQL พร้อมดู Execution Plan (EXPLAIN ANALYZE) เพื่อฝึกทำ Indexing"],
        recommended_addons: &[
            RecommendedAddon { name: "PostgreSQL", detail: "ติดตั้ง PostgreSQL Server ก่อนหากต้องการเชื่อมฐานข้อมูลในเครื่องตัวเอง" }
        ],
        accent_color: "#336791",
        icon_key: ToolIconKey::Pgadmin,
        docs_url: "https://www.pgadmin.org/docs/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.pgadmin.org/download/pgadmin-4-windows/",
                installer_label: "pgAdmin 4 Windows Installer (.exe)",
                file_size: "215 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id PostgreSQL.pgAdmin",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ติดตั้งแยกเดี่ยวได้โดยไม่ต้องลง PostgreSQL Server ซ้ำ",
            },
            macos: PlatformDownload {
                url: "https://www.pgadmin.org/download/pgadmin-4-macos/",
                installer_label: "pgAdmin 4 macOS DMG / Homebrew Cask",
                file_size: "240 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask pgadmin4",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "ติดตั้งลง Applications แล้วเชื่อมต่อกับ PostgreSQL ในเครื่องหรือ Docker ได้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–4 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง pgAdmin 4 ผ่าน winget หรือไฟล์ .exe",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้ง pgAdmin 4 แยกเดี่ยวลงในเครื่อง",
                        command: Some("winget install -e --id PostgreSQL.pgAdmin"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตั้ง Master Password และเพิ่ม Server Connection",
                        detail: "เปิด pgAdmin 4 > ตั้ง Master Password > คลิกขวา Servers > Register > Server ใส่ Host = localhost, Port = 5432, Username = postgres",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง pgAdmin 4 ผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างแล้วเปิด pgAdmin 4 จากโฟลเดอร์ Applications",
                        command: Some("brew install --cask pgadmin4"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เปิด Query Tool เพื่อเขียนและรันคำสั่ง SQL",
                description: "คลิกขวาที่ชื่อฐานข้อมูล > เลือก Query Tool > พิมพ์คำสั่ง SQL แล้วกด F5 เพื่อรันทันที",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "สร้าง ER Diagram อัตโนมัติจากตารางที่มีอยู่",
                description: "คลิกขวาที่ชื่อ Database > เลือก ERD For Database เพื่อดูแผนภาพความสัมพันธ์ PK/FK และส่งออกเป็นรูปภาพ",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "pgadmin-run",
                label: "รันคำสั่ง SQL ใน Query Tool",
                description: "รันคำสั่ง SQL ทั้งหมดหรือเฉพาะส่วนที่คลุมดำไว้",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "F5", macos: "F5 (หรือ Fn + F5)" },
            },
            ToolCommand {
                id: "pgadmin-explain",
                label: "วิเคราะห์ความเร็ว Query (Explain Analyze)",
                description: "ดูแผนการทำงานของ PostgreSQL เพื่อปรับปรุง Index",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Shift + F7", macos: "Shift + F7" },
            }
        ],
    },
    ITTool {
        id: "mongodb",
        name: "MongoDB Compass",
        developer: "MongoDB Inc.",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "โปรแกรม GUI จัดการฐานข้อมูล NoSQL (MongoDB) ดูข้อมูล JSON Document และรัน Aggregation",
        overview: "MongoDB Compass คือหน้าต่างจัดการฐานข้อมูล NoSQL สำหรับวิชา Web Stack (MERN / MEVN) เชื่อมต่อได้ทั้งฐานข้อมูลในเครื่องและคลาวด์ฟรี MongoDB Atlas พร้อมตัวช่วยสร้าง Query และดูโครงสร้าง Schema อัตโนมัติ",
        student_use_cases: &["ตรวจสอบและแก้ไขข้อมูล Document แบบ JSON ในโปรเจกต์ MERN Stack", "เชื่อมต่อฐานข้อมูลฟรีบน MongoDB Atlas โดยไม่ต้องลง Server หนักเครื่อง", "สร้าง Index และทดสอบ Aggregation Pipeline แบบเห็นผลทันที"],
        recommended_addons: &[
            RecommendedAddon { name: "MongoDB Atlas (Free M0)", detail: "ฐานข้อมูลคลาวด์ฟรี 512 MB สำหรับโปรเจกต์นักศึกษา" }
        ],
        accent_color: "#47A248",
        icon_key: ToolIconKey::Mongodb,
        docs_url: "https://www.mongodb.com/docs/compass/current/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.mongodb.com/try/download/compass",
                installer_label: "Windows Installer (.exe)",
                file_size: "155 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id MongoDB.Compass.Full",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "แนะนำใช้คู่กับ MongoDB Atlas หรือรัน MongoDB ผ่าน Docker",
            },
            macos: PlatformDownload {
                url: "https://www.mongodb.com/try/download/compass",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "165 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask mongodb-compass",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "รองรับชิป Apple Silicon และมี mongosh ฝังอยู่ด้านล่างของแอป",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง MongoDB Compass",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget",
                        command: Some("winget install -e --id MongoDB.Compass.Full"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เชื่อมต่อกับ MongoDB Atlas หรือ Local Docker",
                        detail: "วาง URI เช่น mongodb://localhost:27017 หรือ mongodb+srv://... จาก Atlas แล้วกด Connect",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เชื่อม Atlas ไม่ได้ ฟ้อง \"IP not whitelisted\"",
                        solution: "เข้าไปที่หน้าเว็บ MongoDB Atlas > Network Access > Add IP Address > เลือก Allow Access From Anywhere (0.0.0.0/0) สำหรับช่วงพัฒนา",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งเข้า Applications แล้ววาง Connection String เพื่อเชื่อมต่อได้ทันที",
                        command: Some("brew install --cask mongodb-compass"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "รัน MongoDB Local เร็วๆ ด้วย Docker",
                description: "หากต้องการฐานข้อมูลออฟไลน์ในเครื่อง สั่งรัน Container ใน 1 คำสั่ง",
                code_snippet: Some(OsPair { windows: "docker run -d --name mongo-lab -p 27017:27017 mongo:7", macos: "docker run -d --name mongo-lab -p 27017:27017 mongo:7" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "mg-find",
                label: "ค้นหา Document ด้วยเงื่อนไข (Filter)",
                description: "วางในช่อง Filter ของ Compass",
                group: CommandGroup::Config,
                command: OsPair { windows: "{ \"role\": \"student\", \"year\": { \"$gte\": 2 } }", macos: "{ \"role\": \"student\", \"year\": { \"$gte\": 2 } }" },
            },
            ToolCommand {
                id: "mg-shell",
                label: "เปิด MongoDB Shell ภายในแอป",
                description: "สลับเปิดหน้าต่าง mongosh ด้านล่าง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "show dbs; use school_db; db.users.find().pretty()", macos: "show dbs; use school_db; db.users.find().pretty()" },
            }
        ],
    },
    ITTool {
        id: "xampp",
        name: "XAMPP",
        developer: "Apache Friends",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ชุดจำลองเว็บเซิร์ฟเวอร์ครบชุด (Apache + MariaDB/MySQL + PHP + phpMyAdmin) สำหรับเรียนเว็บ PHP",
        overview: "XAMPP คือเครื่องมือคู่บุญของวิชา Web Programming (PHP & MySQL) ในมหาวิทยาลัยไทย รวม Apache, MariaDB และ phpMyAdmin ไว้ครบในตัวเดียว แต่บน Windows มักเจอบ่อยเรื่องพอร์ต 80/443 หรือพอร์ต 3306 ชนกับโปรแกรมอื่นจนกด Start ไม่ติด",
        student_use_cases: &["เขียนเว็บ PHP เชื่อมต่อฐานข้อมูล MySQL/MariaDB ในวิชา Web Development", "จัดการฐานข้อมูลผ่านหน้าเว็บ http://localhost/phpmyadmin ได้ทันที", "จำลองการทำงานของ WordPress หรือระบบร้านค้าออนไลน์บนเครื่องตัวเอง"],
        recommended_addons: &[
            RecommendedAddon { name: "PHP Intelephense (VS Code)", detail: "ช่วยเติมโค้ดและตรวจเช็ก Syntax ภาษา PHP ใน VS Code" }
        ],
        accent_color: "#FB7A24",
        icon_key: ToolIconKey::Xampp,
        docs_url: "https://www.apachefriends.org/faq_windows.html",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.apachefriends.org/download.html",
                installer_label: "Windows Installer (.exe PHP 8.2)",
                file_size: "150 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id ApacheFriends.Xampp.8.2",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ติดตั้งไว้ที่ C:\\xampp เท่านั้น (ห้ามย้ายเข้า C:\\Program Files\\ เพื่อเลี่ยงปัญหา UAC)",
            },
            macos: PlatformDownload {
                url: "https://www.apachefriends.org/download.html",
                installer_label: "macOS Installer (.dmg)",
                file_size: "162 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask xampp",
                requirements: "macOS 12 ขึ้นไป (หากใช้ Apple Silicon ต้องติดตั้ง Rosetta 2)",
                architecture_note: "โฟลเดอร์วางไฟล์เว็บอยู่ที่ /Applications/XAMPP/xamppfiles/htdocs",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["Windows 10/11 64-bit", "ปิดโปรแกรมที่ใช้พอร์ต 80 หรือ 3306 ชนอยู่ (เช่น MySQL Server แยก)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้งไว้ที่ C:\\xampp",
                        detail: "เปิดไฟล์ติดตั้ง .exe หากขึ้นหน้าต่างเตือน UAC ให้กด OK และเลือกโฟลเดอร์ติดตั้งเป็น C:\\xampp (ค่าเริ่มต้น) เสมอ",
                        command: Some("winget install -e --id ApacheFriends.Xampp.8.2"),
                        warning: Some("ห้ามติดตั้งใน C:\\Program Files\\ เพราะจะติดสิทธิ์การเขียนไฟล์คอนฟิก"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิด XAMPP Control Panel แบบ Run as Administrator",
                        detail: "คลิกขวาไอคอน XAMPP Control Panel > Run as Administrator แล้วกดปุ่ม Start ที่แถว Apache และ MySQL จนพื้นหลังชื่อเปลี่ยนเป็นสีเขียว",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ทดสอบหน้าแรกและ phpMyAdmin",
                        detail: "เปิดเบราว์เซอร์ไปที่ http://localhost/dashboard และ http://localhost/phpmyadmin เพื่อยืนยันว่าทั้ง Apache และ MySQL ทำงานสมบูรณ์",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ตำแหน่งเก็บไฟล์โค้ด PHP",
                        detail: "สร้างโฟลเดอร์โปรเจกต์ไว้ใน C:\\xampp\\htdocs\\myproject แล้วเปิดดูผ่าน http://localhost/myproject",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("C:\\xampp\\php\\php.exe -v"),
                verify_expected: Some("PHP 8.2.x (cli)"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "กด Start ที่ Apache ไม่ติด ขึ้นตัวแดง \"Port 80 in use\"",
                        solution: "คลิกปุ่ม Config ที่แถว Apache > เลือก httpd.conf > ค้นหา Listen 80 เปลี่ยนเป็น Listen 8080 และ ServerName localhost:8080 แล้วกด Save จากนั้นเข้าเว็บผ่าน http://localhost:8080 แทน",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "กด Start ที่ MySQL ไม่ติด ขึ้น \"MySQL shutdown unexpectedly\" หรือ Port 3306 ชน",
                        solution: "1) เช็กว่ามี MySQL Service อื่นรันอยู่หรือไม่ หรือ 2) หากไฟล์ฐานข้อมูลพัง ให้สำรองโฟลเดอร์ C:\\xampp\\mysql\\data แล้วคัดลอกไฟล์จาก C:\\xampp\\mysql\\backup (ยกเว้น ibdata1) มาทับแทน",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "Rosetta 2 (สำหรับ Apple Silicon)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Rosetta 2 (สำหรับ Mac ชิป M1–M4)",
                        detail: "XAMPP บน Mac ยังรันผ่านสถาปัตยกรรม Intel จึงต้องมี Rosetta 2 ก่อน",
                        command: Some("softwareupdate --install-rosetta --agree-to-license"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้ง XAMPP",
                        detail: "ติดตั้งผ่าน Homebrew หรือเปิดไฟล์ .dmg แล้วดับเบิลคลิกตัวติดตั้ง",
                        command: Some("brew install --cask xampp"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เปิด Manager-OSX และตั้งสิทธิ์โฟลเดอร์ htdocs",
                        detail: "เปิดแอป manager-osx > แท็บ Manage Servers > กด Start ที่ Apache และ MySQL Database หากสร้างไฟล์ใน htdocs ไม่ได้ให้ปลดล็อกสิทธิ์เขียนด้วยคำสั่งด้านล่าง",
                        command: Some("sudo chmod -R 777 /Applications/XAMPP/xamppfiles/htdocs"),
                        warning: None,
                    }
                ],
                verify_command: Some("/Applications/XAMPP/xamppfiles/bin/php -v"),
                verify_expected: Some("PHP 8.2.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "แก้ไฟล์ในโฟลเดอร์ htdocs ไม่ได้ ขึ้น Permission Denied",
                        solution: "รัน sudo chown -R $(whoami) /Applications/XAMPP/xamppfiles/htdocs เพื่อให้สิทธิ์เจ้าของโฟลเดอร์แก่ผู้ใช้ปัจจุบัน",
                        command: Some("sudo chown -R $(whoami) /Applications/XAMPP/xamppfiles/htdocs"),
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างฐานข้อมูลใน phpMyAdmin",
                description: "เข้า http://localhost/phpmyadmin > คลิก New ด้านซ้าย > ตั้งชื่อฐานข้อมูลและเลือก Collation เป็น utf8mb4_unicode_ci เพื่อรองรับภาษาไทยสมบูรณ์",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "xmp-php",
                label: "ตรวจเวอร์ชัน PHP ของ XAMPP",
                description: "เช็กเวอร์ชัน PHP จาก Terminal",
                group: CommandGroup::Cli,
                command: OsPair { windows: "C:\\xampp\\php\\php.exe -v", macos: "/Applications/XAMPP/xamppfiles/bin/php -v" },
            },
            ToolCommand {
                id: "xmp-mysql",
                label: "เข้า MySQL CLI ของ XAMPP",
                description: "ล็อกอิน MySQL พื้นฐาน (รหัสผ่านว่าง)",
                group: CommandGroup::Cli,
                command: OsPair { windows: "C:\\xampp\\mysql\\bin\\mysql.exe -u root", macos: "/Applications/XAMPP/xamppfiles/bin/mysql -u root" },
            },
            ToolCommand {
                id: "xmp-port",
                label: "เช็กโปรแกรมที่แย่งพอร์ต 80 / 3306",
                description: "ตรวจสอบ PID ของโปรแกรมที่ยึดพอร์ตอยู่",
                group: CommandGroup::Config,
                command: OsPair { windows: "netstat -ano | findstr :3306", macos: "lsof -i :3306" },
            }
        ],
    },
    ITTool {
        id: "redis",
        name: "Redis Insight",
        developer: "Redis Ltd.",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "เครื่องมือ GUI ดูข้อมูล Cache, Key-Value และทดสอบคำสั่ง Redis แบบเรียลไทม์",
        overview: "Redis Insight ช่วยให้นักเรียน IT มองเห็นโครงสร้าง Key-Value, TTL (เวลาหมดอายุของแคช) และ Session ที่เก็บใน Redis ได้อย่างชัดเจน พร้อม Profiler ตรวจสอบคำสั่งที่ยิงเข้ามาแบบเรียลไทม์",
        student_use_cases: &["ตรวจสอบ Session, Rate Limiter และ API Cache ในโปรเจกต์ Backend", "ฝึกใช้คำสั่ง Redis (SET, GET, HSET, LPUSH) ผ่าน Workbench ในตัวแอป"],
        recommended_addons: &[
            RecommendedAddon { name: "Redis Container (Docker)", detail: "รัน Redis Server ในเครื่องได้ทันทีใน 1 คำสั่งโดยไม่ต้องคอมไพล์บน Windows" }
        ],
        accent_color: "#DC382D",
        icon_key: ToolIconKey::Redis,
        docs_url: "https://redis.io/docs/latest/operate/redisinsight/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://redis.io/insight/",
                installer_label: "Windows Installer (.exe)",
                file_size: "118 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Redis.RedisInsight",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "สำหรับตัว Redis Server บน Windows แนะนำรันผ่าน Docker หรือ WSL 2",
            },
            macos: PlatformDownload {
                url: "https://redis.io/insight/",
                installer_label: "macOS Installer (.dmg)",
                file_size: "126 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask redis-insight",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ติดตั้งตัว Redis Server เพิ่มได้ง่ายๆ ด้วย brew install redis",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5 นาที",
                prerequisites: &["Docker Desktop (สำหรับรัน Redis Server บน Windows)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Redis Insight",
                        detail: "ติดตั้งหน้าจอ GUI ผ่าน winget หรือ .exe",
                        command: Some("winget install -e --id Redis.RedisInsight"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เปิด Redis Server ด้วย Docker",
                        detail: "รัน Redis พอร์ต 6379 แล้วเชื่อมต่อจาก Redis Insight ที่ 127.0.0.1:6379",
                        command: Some("docker run -d --name redis-lab -p 6379:6379 redis:7"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5 นาที",
                prerequisites: &["Homebrew"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Redis Server และ Redis Insight",
                        detail: "ติดตั้งครบทั้ง Server และ GUI พร้อมสั่งเริ่มทำงาน",
                        command: Some("brew install redis && brew services start redis\nbrew install --cask redis-insight"),
                        warning: None,
                    }
                ],
                verify_command: Some("redis-cli ping"),
                verify_expected: Some("PONG"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมต่อและดู Key ทั้งหมด",
                description: "กด Add Redis Database ใส่ Host 127.0.0.1 พอร์ต 6379 แล้วดู Key และเวลา TTL ได้ทันที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "rd-ping",
                label: "ทดสอบการเชื่อมต่อ Redis",
                description: "ตรวจสอบว่า Redis Server ตอบสนองปกติ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "docker exec -it redis-lab redis-cli ping", macos: "redis-cli ping" },
            },
            ToolCommand {
                id: "rd-set",
                label: "บันทึกค่า Cache พร้อมตั้งเวลาหมดอายุ",
                description: "เก็บค่าพร้อม TTL 60 วินาที",
                group: CommandGroup::Config,
                command: OsPair { windows: "SET session:101 \"active\" EX 60", macos: "SET session:101 \"active\" EX 60" },
            },
            ToolCommand {
                id: "rd-keys",
                label: "ดูรายการ Key ทั้งหมด",
                description: "ตรวจสอบ Key ที่มีอยู่ในฐานข้อมูลทดสอบ",
                group: CommandGroup::Config,
                command: OsPair { windows: "KEYS *", macos: "KEYS *" },
            }
        ],
    },
    ITTool {
        id: "wireshark",
        name: "Wireshark",
        developer: "Wireshark Foundation",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "เครื่องมือดักจับและวิเคราะห์แพ็กเก็ตเครือข่ายอันดับหนึ่งสำหรับวิชา Computer Networks",
        overview: "Wireshark คือ Network Protocol Analyzer ที่นักเรียน IT ใช้เรียนวิชา Computer Networks และ Cybersecurity มองเห็นขั้นตอน TCP 3-Way Handshake, DNS, HTTP และ ARP ได้ถึงระดับไบต์ แต่ต้องติดตั้งไดรเวอร์ดักจับแพ็กเก็ต (Npcap บน Windows / ChmodBPF บน macOS) ให้ถูกต้องจึงจะเห็นการ์ดแลนและ Wi-Fi",
        student_use_cases: &["วิเคราะห์ขั้นตอน TCP 3-Way Handshake (SYN, SYN-ACK, ACK) ในแล็บเครือข่าย", "กรองดูแพ็กเก็ต HTTP, DNS, ICMP (Ping) และตรวจสอบโครงสร้าง IP Header", "เปิดไฟล์ .pcap เพื่อทำโจทย์ CTF หรือวิเคราะห์ทราฟฟิกผิดปกติ"],
        recommended_addons: &[
            RecommendedAddon { name: "Npcap (Windows)", detail: "ไดรเวอร์ดักจับแพ็กเก็ตที่ต้องติ๊กติดตั้งระหว่างลง Wireshark" },
            RecommendedAddon { name: "ChmodBPF (macOS)", detail: "แพ็กเกจตั้งสิทธิ์ดักจับแพ็กเก็ตบน macOS โดยไม่ต้องรันด้วย sudo" }
        ],
        accent_color: "#1679A7",
        icon_key: ToolIconKey::Wireshark,
        docs_url: "https://www.wireshark.org/docs/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.wireshark.org/download.html",
                installer_label: "Windows x64 Installer (.exe)",
                file_size: "86 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id WiresharkFoundation.Wireshark",
                requirements: "Windows 10 / 11 (64-bit) พร้อมสิทธิ์ Admin เพื่อติดตั้ง Npcap",
                architecture_note: "ต้องอนุญาตให้ติดตั้ง Npcap ระหว่างขั้นตอนติดตั้งมิฉะนั้นจะไม่เห็น Wi-Fi/Ethernet",
            },
            macos: PlatformDownload {
                url: "https://www.wireshark.org/download.html",
                installer_label: "macOS Arm64 / Intel (.dmg)",
                file_size: "79 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask wireshark",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ต้องติดตั้ง Install ChmodBPF.pkg เพิ่มเพื่อให้ผู้ใช้ทั่วไปดักจับแพ็กเก็ตได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["สิทธิ์ Administrator บน Windows"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: รันตัวติดตั้ง Wireshark (.exe)",
                        detail: "กด Next ไปเรื่อยๆ จนถึงหน้า Install Npcap ให้ติ๊กถูกช่อง \"Install Npcap\" ไว้เสมอ",
                        command: Some("winget install -e --id WiresharkFoundation.Wireshark"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตั้งค่าหน้าต่างติดตั้ง Npcap (สำคัญมาก)",
                        detail: "เมื่อหน้าต่าง Npcap Setup เด้งขึ้น ให้ติ๊ก \"Support raw 802.11 traffic\" (หากต้องการดู Wi-Fi) และ \"Install Npcap in WinPcap API-compatible Mode\" แล้วกด Install",
                        command: None,
                        warning: Some("หากกด Cancel หน้าต่าง Npcap โปรแกรม Wireshark จะไม่พบ Network Interface ใดเลย"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เปิด Wireshark และตรวจสอบกราฟ Interface",
                        detail: "เปิดโปรแกรม หากเห็นเส้นกราฟสีดำขยับที่ Wi-Fi หรือ Ethernet แปลว่าดักจับแพ็กเก็ตได้สมบูรณ์",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("\"C:\\Program Files\\Wireshark\\tshark.exe\" -D"),
                verify_expected: Some("แสดงรายการ Network Interfaces เช่น Wi-Fi, Ethernet"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เปิด Wireshark แล้วไม่เห็น Wi-Fi / Ethernet ว่างเปล่า",
                        solution: "ดาวน์โหลดและติดตั้ง Npcap ใหม่จาก npcap.com แล้วรีสตาร์ตเครื่อง 1 ครั้ง",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["รหัสผ่าน Admin ของเครื่อง Mac"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Wireshark พร้อม ChmodBPF",
                        detail: "หากติดตั้งด้วย Homebrew จะลง ChmodBPF ให้อัตโนมัติ แต่หากโหลดไฟล์ .dmg ให้ลาก Wireshark เข้า Applications แล้วดับเบิลคลิกไฟล์ \"Install ChmodBPF.pkg\" ที่อยู่ในไฟล์ .dmg ด้วย",
                        command: Some("brew install --cask wireshark"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: รีสตาร์ตหรือ Log out / Log in ใหม่",
                        detail: "เพื่อให้สิทธิ์กลุ่ม access_bpf มีผลกับบัญชีผู้ใช้ปัจจุบัน",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ทดสอบจับแพ็กเก็ตบน en0 (Wi-Fi)",
                        detail: "เปิด Wireshark แล้วดับเบิลคลิกที่ Wi-Fi: en0 เพื่อเริ่มจับแพ็กเก็ต",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("ls -l /dev/bpf0"),
                verify_expected: Some("แสดงสิทธิ์ crw-rw---- ที่กลุ่ม access_bpf อ่านได้"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้น \"You don't have permission to capture on that device\"",
                        solution: "เปิดไฟล์ .dmg ของ Wireshark แล้วดับเบิลคลิกติดตั้ง Install ChmodBPF.pkg หรือรัน brew install --cask wireshark-chmodbpf จากนั้น Log out แล้วเข้าใหม่",
                        command: None,
                    }
                ],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้ Display Filter กรองเฉพาะโปรโตคอลที่สนใจ",
                description: "พิมพ์เงื่อนไขในช่อง Filter ด้านบนเช่น http || dns แล้วกด Enter (แถบสีเขียวแปลว่าพิมพ์ถูก)",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "อ่านบทสนทนาด้วย Follow TCP Stream",
                description: "คลิกขวาที่แพ็กเก็ต HTTP/TCP แล้วเลือก Follow > TCP Stream เพื่อดูข้อมูลที่รวมกันแล้วอ่านเข้าใจง่าย",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ws-ip",
                label: "กรองตามหมายเลข IP",
                description: "แสดงเฉพาะแพ็กเก็ตที่สื่อสารกับ IP ที่ระบุ",
                group: CommandGroup::Config,
                command: OsPair { windows: "ip.addr == 192.168.1.1", macos: "ip.addr == 192.168.1.1" },
            },
            ToolCommand {
                id: "ws-http",
                label: "กรองเฉพาะ HTTP และ DNS",
                description: "ดูการแปลงชื่อโดเมนและทราฟฟิกเว็บพร้อมกัน",
                group: CommandGroup::Config,
                command: OsPair { windows: "http || dns", macos: "http || dns" },
            },
            ToolCommand {
                id: "ws-port",
                label: "กรองตามพอร์ต TCP",
                description: "ดูเฉพาะทราฟฟิกพอร์ต 443 หรือ 80",
                group: CommandGroup::Config,
                command: OsPair { windows: "tcp.port == 443", macos: "tcp.port == 443" },
            },
            ToolCommand {
                id: "ws-syn",
                label: "กรองเฉพาะแพ็กเก็ต TCP SYN",
                description: "ตรวจจับจุดเริ่ม 3-Way Handshake",
                group: CommandGroup::Config,
                command: OsPair { windows: "tcp.flags.syn == 1 && tcp.flags.ack == 0", macos: "tcp.flags.syn == 1 && tcp.flags.ack == 0" },
            }
        ],
    },
    ITTool {
        id: "nmap",
        name: "Nmap",
        developer: "Gordon Lyon (Insecure.org)",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "เครื่องมือสแกนพอร์ตและสำรวจอุปกรณ์ในเครือข่ายสำหรับห้องแล็บ Cybersecurity",
        overview: "Nmap (Network Mapper) คือเครื่องมือบรรทัดคำสั่งมาตรฐานสำหรับสำรวจอุปกรณ์ที่เชื่อมต่ออยู่ในวงแลน ตรวจสอบพอร์ตที่เปิดอยู่ และระบุเวอร์ชันของบริการเครือข่าย ใช้ในวิชา Network Security และ Ethical Hacking Lab",
        student_use_cases: &["ตรวจสอบว่าพอร์ตของเซิร์ฟเวอร์ที่ตั้งเอง (80, 443, 22, 3306) เปิดรับการเชื่อมต่อถูกต้อง", "ค้นหาหมายเลข IP ของอุปกรณ์ในวงแล็บ เช่น Raspberry Pi หรือ Virtual Machine", "ฝึกปฏิบัติการสแกนบนเครื่องจำลองที่ได้รับอนุญาต (Metasploitable / TryHackMe)"],
        recommended_addons: &[
            RecommendedAddon { name: "Zenmap", detail: "หน้าตา GUI สำหรับผู้เริ่มต้นใช้งาน Nmap" }
        ],
        accent_color: "#1D4ED8",
        icon_key: ToolIconKey::Nmap,
        docs_url: "https://nmap.org/book/man.html",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://nmap.org/download.html#windows",
                installer_label: "Windows Installer + Zenmap (.exe)",
                file_size: "29 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Insecure.Nmap",
                requirements: "Windows 10 / 11 (พร้อม Npcap)",
                architecture_note: "ควรสแกนเฉพาะเครื่องของตนเองหรือห้องแล็บที่ได้รับอนุญาตเท่านั้น",
            },
            macos: PlatformDownload {
                url: "https://nmap.org/download.html#macosx",
                installer_label: "macOS Installer (.dmg)",
                file_size: "36 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install nmap",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "โหมดสแกนขั้นสูง (-sS, -O) ต้องใช้คำสั่ง sudo นำหน้า",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["สิทธิ์ Admin สำหรับลง Npcap"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Nmap และ Npcap",
                        detail: "รันตัวติดตั้ง .exe หรือ winget และอนุญาตให้ติดตั้ง Npcap ระหว่างขั้นตอน",
                        command: Some("winget install -e --id Insecure.Nmap"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ทดสอบสแกนเครื่องตัวเอง (localhost)",
                        detail: "เปิด PowerShell ใหม่แล้วรันคำสั่งทดสอบ",
                        command: Some("nmap 127.0.0.1"),
                        warning: None,
                    }
                ],
                verify_command: Some("nmap --version"),
                verify_expected: Some("Nmap version 7.9x"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["Homebrew"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Nmap ผ่าน Homebrew",
                        detail: "รันคำสั่งใน Terminal แล้วทดสอบทันที",
                        command: Some("brew install nmap"),
                        warning: None,
                    }
                ],
                verify_command: Some("nmap --version"),
                verify_expected: Some("Nmap version 7.9x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สแกนอย่างปลอดภัยเฉพาะในห้องแล็บ",
                description: "เริ่มฝึกกับ 127.0.0.1 หรือเครื่อง VM ในวง Host-Only/NAT ของตัวเองเท่านั้น",
                code_snippet: None,
                tip: Some("ห้ามสแกนเว็บไซต์หรือเครือข่ายภายนอกที่ไม่ได้รับอนุญาตเป็นอันขาด"),
            }
        ],
        commands: &[
            ToolCommand {
                id: "nmap-sn",
                label: "ค้นหาเครื่องออนไลน์ในวงแลน",
                description: "ตรวจหา IP ที่เปิดอยู่โดยไม่ยิงสแกนพอร์ต",
                group: CommandGroup::Cli,
                command: OsPair { windows: "nmap -sn 192.168.1.0/24", macos: "nmap -sn 192.168.1.0/24" },
            },
            ToolCommand {
                id: "nmap-sv",
                label: "สแกนพอร์ตพร้อมระบุเวอร์ชัน Service",
                description: "ตรวจสอบพอร์ตยอดนิยม 1,000 พอร์ต",
                group: CommandGroup::Cli,
                command: OsPair { windows: "nmap -sV 127.0.0.1", macos: "nmap -sV 127.0.0.1" },
            },
            ToolCommand {
                id: "nmap-p",
                label: "สแกนเฉพาะพอร์ตที่ระบุ",
                description: "เช็กพอร์ต SSH, HTTP, HTTPS และ Dev",
                group: CommandGroup::Cli,
                command: OsPair { windows: "nmap -p 22,80,443,3000 127.0.0.1", macos: "nmap -p 22,80,443,3000 127.0.0.1" },
            },
            ToolCommand {
                id: "nmap-f",
                label: "สแกนด่วน 100 พอร์ตหลัก",
                description: "ดูภาพรวมอย่างรวดเร็ว",
                group: CommandGroup::Cli,
                command: OsPair { windows: "nmap -F 127.0.0.1", macos: "nmap -F 127.0.0.1" },
            }
        ],
    },
    ITTool {
        id: "burpsuite",
        name: "Burp Suite Community",
        developer: "PortSwigger",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรี (Community Edition)",
        install_complexity: InstallComplexity::Complex,
        short_desc: "เครื่องมือดักจับและแก้ไข HTTP/HTTPS Request สำหรับเรียน Web Security & OWASP Top 10",
        overview: "Burp Suite Community คือเครื่องมือหลักในวิชา Web Application Security และ CTF ใช้ดักจับ (Intercept) และแก้ไข HTTP Request/Response ก่อนส่งถึงเซิร์ฟเวอร์ ขั้นตอนสำคัญคือการตั้งค่า Proxy 127.0.0.1:8080 และติดตั้งใบรับรอง PortSwigger CA Certificate เพื่อให้ดักจับเว็บ HTTPS ได้โดยไม่ติดหน้าเตือน SSL",
        student_use_cases: &["ฝึกวิเคราะห์ช่องโหว่ OWASP Top 10 (SQLi, XSS, IDOR) บน PortSwigger Web Security Academy หรือ DVWA", "ใช้ Repeater ส่งคำขอซ้ำเพื่อทดสอบการทำงานของ API และระบบ Authentication", "ใช้ Decoder เข้ารหัส/ถอดรหัส Base64, URL Encode และ JWT"],
        recommended_addons: &[
            RecommendedAddon { name: "FoxyProxy (Firefox/Chrome)", detail: "ส่วนขยายสลับเปิด-ปิด Proxy 127.0.0.1:8080 ได้ในคลิกเดียว" }
        ],
        accent_color: "#FF6633",
        icon_key: ToolIconKey::Burpsuite,
        docs_url: "https://portswigger.net/burp/documentation/desktop",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://portswigger.net/burp/releases/community/latest",
                installer_label: "Windows x64 Installer (.exe)",
                file_size: "340 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id PortSwigger.BurpSuite.Community",
                requirements: "Windows 10 / 11 (64-bit), RAM แนะนำ 8 GB",
                architecture_note: "มี Embedded Chromium Browser ในตัวที่ตั้งค่า Proxy และ Certificate ให้พร้อมแล้ว",
            },
            macos: PlatformDownload {
                url: "https://portswigger.net/burp/releases/community/latest",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "355 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask burp-suite",
                requirements: "macOS 12 ขึ้นไป, RAM แนะนำ 8 GB",
                architecture_note: "หากต้องการใช้กับ Firefox/Chrome ภายนอก ต้องติดตั้ง PortSwigger CA Certificate เพิ่ม",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["Windows 10/11 64-bit", "RAM อย่างน้อย 8 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Burp Suite Community",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget เมื่อเปิดแอปเลือก Temporary project > Use Burp defaults > Start Burp",
                        command: Some("winget install -e --id PortSwigger.BurpSuite.Community"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2 (วิธีเร็วที่สุด): ใช้เบราว์เซอร์ในตัว Burp",
                        detail: "ไปที่แท็บ Proxy > Intercept > กดปุ่ม \"Open browser\" จะเปิด Chromium ที่เชื่อม Proxy และใบรับรอง HTTPS พร้อมดักจับทันทีโดยไม่ต้องตั้งค่าเพิ่ม",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3 (กรณีใช้กับ Firefox ภายนอก): ตั้งค่า Proxy 127.0.0.1:8080",
                        detail: "ลงส่วนขยาย FoxyProxy บน Firefox > เพิ่ม Proxy แบบ HTTP Host 127.0.0.1 Port 8080 แล้วเปิดใช้งาน",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ดาวน์โหลดและติดตั้ง PortSwigger CA Certificate",
                        detail: "ขณะเปิด Proxy ให้เข้าเว็บ http://burpsuite > คลิกมุมขวาบน \"CA Certificate\" เพื่อโหลดไฟล์ cacert.der จากนั้นใน Firefox ไปที่ Settings > Privacy & Security > View Certificates > Authorities > Import ไฟล์ cacert.der แล้วติ๊ก \"Trust this CA to identify websites\"",
                        command: None,
                        warning: Some("หากไม่ Import CA Certificate เว็บ HTTPS ทั้งหมดจะขึ้นเตือน Potential Security Risk"),
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เปิดเว็บแล้วหมุนค้างไม่โหลดสักที",
                        solution: "ตรวจสอบแท็บ Proxy > Intercept ว่าปุ่ม Intercept is on ค้างอยู่หรือไม่ ให้กดเปลี่ยนเป็น Intercept is off เพื่อให้ทราฟฟิกวิ่งผ่านปกติ หรือกดปุ่ม Forward",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "พอร์ต 8080 ชนกับโปรแกรมอื่น",
                        solution: "ไปที่ Proxy > Proxy settings > แก้ Listener เป็นพอร์ต 8081 แล้วปรับ FoxyProxy ให้ตรงกัน",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "RAM อย่างน้อย 8 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Burp Suite Community",
                        detail: "ติดตั้งผ่าน Homebrew หรือไฟล์ .dmg",
                        command: Some("brew install --cask burp-suite"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ทดสอบดักจับด้วย Embedded Browser",
                        detail: "เปิด Burp > Temporary project > แท็บ Proxy > Intercept > กดปุ่ม \"Open browser\" (วิธีนี้สะดวกที่สุดสำหรับแล็บในห้องเรียน)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3 (หากใช้กับ Firefox/Safari ภายนอก): นำเข้า CA Certificate",
                        detail: "ตั้ง Proxy 127.0.0.1:8080 > โหลดไฟล์จาก http://burpsuite > นำเข้าใน Firefox Authorities หรือดับเบิลคลิกเข้า Keychain Access ของ macOS แล้วตั้งค่า Trust เป็น Always Trust",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ส่ง Request ไปทดสอบซ้ำใน Repeater",
                description: "คลิกขวาที่ Request ในหน้า HTTP History แล้วเลือก Send to Repeater เพื่อแก้พารามิเตอร์แล้วกด Send ดูผลตอบกลับซ้ำๆ ได้ทันที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "bp-repeater",
                label: "ส่ง Request ไปหน้า Repeater",
                description: "คัดลอก HTTP Request ไปแก้ไขและส่งซ้ำ",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + R", macos: "Cmd + R" },
            },
            ToolCommand {
                id: "bp-forward",
                label: "ส่งต่อ Request ที่ดักไว้ (Forward)",
                description: "ปล่อยแพ็กเก็ตที่ถูก Intercept ผ่านไป",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + F", macos: "Cmd + F" },
            },
            ToolCommand {
                id: "bp-proxy",
                label: "ค่า Proxy มาตรฐานของ Burp",
                description: "IP และพอร์ตสำหรับตั้งในเบราว์เซอร์หรือ FoxyProxy",
                group: CommandGroup::Config,
                command: OsPair { windows: "127.0.0.1:8080 (โหลด Cert ที่ http://burpsuite)", macos: "127.0.0.1:8080 (โหลด Cert ที่ http://burpsuite)" },
            }
        ],
    },
    ITTool {
        id: "termius",
        name: "Termius (SSH Client)",
        developer: "Termius Corp",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรีสำหรับนักศึกษา (GitHub Student Pack)",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมเชื่อมต่อ SSH และ SFTP หน้าตาสวยงาม บันทึกรายชื่อเซิร์ฟเวอร์และคีย์ได้ง่าย",
        overview: "Termius เป็น SSH และ SFTP Client สมัยใหม่ รองรับทั้ง Windows และ macOS ช่วยจัดการรายชื่อ Linux Server, Raspberry Pi หรือ Cloud VM พร้อมหน้าโอนย้ายไฟล์ SFTP แบบลากวางสองฝั่ง",
        student_use_cases: &["เชื่อมต่อ Linux Server และ Cloud VM ในวิชา Operating Systems และ Cloud Computing", "อัปโหลด/ดาวน์โหลดไฟล์ขึ้นเซิร์ฟเวอร์ผ่าน SFTP แบบลากวาง", "เก็บ Snippet คำสั่ง Linux และ SSH Key ไว้อย่างเป็นระเบียบ"],
        recommended_addons: &[
            RecommendedAddon { name: "GitHub Student Developer Pack", detail: "รับ Termius Pro ฟรีตลอดช่วงเรียนด้วยอีเมลสถาบัน" }
        ],
        accent_color: "#1E293B",
        icon_key: ToolIconKey::Termius,
        docs_url: "https://termius.com/documentation",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://autoupdate.termius.com/windows/Termius.exe",
                installer_label: "Windows Installer (.exe)",
                file_size: "128 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Termius.Termius",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ใช้งานร่วมกับ OpenSSH ของ Windows ได้สมบูรณ์",
            },
            macos: PlatformDownload {
                url: "https://autoupdate.termius.com/mac-arm64/Termius.dmg",
                installer_label: "macOS Installer (.dmg)",
                file_size: "132 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask termius",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ซิงก์รายชื่อ Host ระหว่าง Windows และ macOS ได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Termius",
                        detail: "รันไฟล์ .exe หรือใช้ winget แล้วสร้าง Host แรกได้ทันที",
                        command: Some("winget install -e --id Termius.Termius"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งเข้า Applications แล้วเปิดเชื่อมต่อ SSH ได้ทันที",
                        command: Some("brew install --cask termius"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้าง SSH Key แบบ Ed25519",
                description: "สร้างคู่กุญแจเพื่อล็อกอินเซิร์ฟเวอร์อย่างปลอดภัยโดยไม่ต้องพิมพ์รหัสผ่าน",
                code_snippet: Some(OsPair { windows: "ssh-keygen -t ed25519 -C \"student@mit\"", macos: "ssh-keygen -t ed25519 -C \"student@mit\"" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ssh-conn",
                label: "เชื่อมต่อ SSH พื้นฐาน",
                description: "ล็อกอินเข้าเครื่อง Linux ด้วยชื่อผู้ใช้และ IP",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ssh ubuntu@192.168.1.50", macos: "ssh ubuntu@192.168.1.50" },
            },
            ToolCommand {
                id: "ssh-pem",
                label: "เชื่อมต่อด้วยไฟล์ Key (.pem)",
                description: "ใช้เชื่อมต่อ Cloud VM เช่น AWS EC2",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ssh -i key.pem ubuntu@server-ip", macos: "chmod 400 key.pem && ssh -i key.pem ubuntu@server-ip" },
            },
            ToolCommand {
                id: "ssh-scp",
                label: "ส่งไฟล์ขึ้นเซิร์ฟเวอร์ด้วย SCP",
                description: "คัดลอกไฟล์แบบเข้ารหัสผ่าน SSH",
                group: CommandGroup::Cli,
                command: OsPair { windows: "scp app.zip ubuntu@192.168.1.50:/home/ubuntu/", macos: "scp app.zip ubuntu@192.168.1.50:/home/ubuntu/" },
            },
            ToolCommand {
                id: "ssh-tun",
                label: "ทำ Port Forwarding เข้าฐานข้อมูล",
                description: "เชื่อมพอร์ต 5432 ระยะไกลมาที่เครื่องเรา",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ssh -L 5432:localhost:5432 ubuntu@192.168.1.50", macos: "ssh -L 5432:localhost:5432 ubuntu@192.168.1.50" },
            }
        ],
    },
    ITTool {
        id: "filezilla",
        name: "FileZilla Client",
        developer: "Tim Kosse",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมรับ-ส่งไฟล์ขึ้น Web Hosting และ Linux Server ผ่าน FTP, FTPS และ SFTP",
        overview: "FileZilla Client เป็นโปรแกรมโอนย้ายไฟล์มาตรฐานสำหรับนักเรียน IT ใช้ส่งไฟล์เว็บ HTML/PHP ขึ้นโฮสติ้งของมหาวิทยาลัยหรือส่งงานขึ้นเซิร์ฟเวอร์ผ่านโปรโตคอล SFTP พอร์ต 22 ได้อย่างรวดเร็ว",
        student_use_cases: &["อัปโหลดไฟล์เว็บไซต์ขึ้น Hosting ส่งอาจารย์วิชา Web Programming", "เชื่อมต่อ SFTP พอร์ต 22 เพื่อดึงและส่งไฟล์บน Linux Server"],
        recommended_addons: &[],
        accent_color: "#BF0000",
        icon_key: ToolIconKey::Filezilla,
        docs_url: "https://wiki.filezilla-project.org/Documentation",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://filezilla-project.org/download.php?type=client",
                installer_label: "Windows x64 Installer (.exe)",
                file_size: "12 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id TimKosse.FileZilla.Client",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "แนะนำติดตั้งผ่าน winget เพื่อหลีกเลี่ยงโฆษณาแถมในหน้าตัวติดตั้งบางรุ่น",
            },
            macos: PlatformDownload {
                url: "https://filezilla-project.org/download.php?type=client",
                installer_label: "macOS (.tar.bz2)",
                file_size: "18 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask filezilla",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ติดตั้งผ่าน Homebrew สะดวกและสะอาดที่สุด",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["Windows 10/11"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน winget",
                        detail: "รันคำสั่ง winget เพื่อติดตั้งแบบสะอาดไม่มีโปรแกรมแถม",
                        command: Some("winget install -e --id TimKosse.FileZilla.Client"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew",
                        detail: "รันคำสั่งติดตั้งแล้วเปิดแอปจาก Applications",
                        command: Some("brew install --cask filezilla"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมต่อ SFTP อย่างปลอดภัย",
                description: "ใส่ Host เป็น sftp://your-server-ip, กรอก Username, Password และ Port 22 แล้วกด Quickconnect",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "fz-site",
                label: "เปิด Site Manager",
                description: "บันทึกข้อมูลเซิร์ฟเวอร์ที่เชื่อมต่อบ่อย",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + S", macos: "Cmd + S" },
            },
            ToolCommand {
                id: "fz-refresh",
                label: "รีเฟรชรายการไฟล์",
                description: "อัปเดตรายชื่อไฟล์ทั้งสองฝั่ง",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "F5", macos: "Cmd + R" },
            }
        ],
    },
    ITTool {
        id: "putty",
        name: "PuTTY",
        developer: "Simon Tatham",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "เครื่องมือเชื่อมต่อ SSH, Telnet และ Serial Console (Cisco Switch/Router) น้ำหนักเบา",
        overview: "PuTTY เป็นเครื่องมือคลาสสิกที่นักเรียนสาย Network ต้องมี เพราะนอกจากเชื่อมต่อ SSH แล้ว ยังรองรับการต่อสาย Console (Serial / COM Port) เพื่อตั้งค่าอุปกรณ์จริงอย่าง Cisco Router และ Switch ในห้องปฏิบัติการเครือข่าย",
        student_use_cases: &["เชื่อมต่อสาย Console (Serial COM Port) ตั้งค่า Cisco Switch และ Router ในแล็บ CCNA", "ใช้ PuTTYgen แปลงไฟล์คีย์ .pem เป็น .ppk เพื่อเชื่อมต่อเซิร์ฟเวอร์"],
        recommended_addons: &[],
        accent_color: "#2563EB",
        icon_key: ToolIconKey::Putty,
        docs_url: "https://www.chiark.greenend.org.uk/~sgtatham/putty/docs.html",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.chiark.greenend.org.uk/~sgtatham/putty/latest.html",
                installer_label: "Windows 64-bit MSI (.msi)",
                file_size: "3.8 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id PuTTY.PuTTY",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "มาพร้อมเครื่องมือ PuTTYgen และ PSCP ในชุดเดียว",
            },
            macos: PlatformDownload {
                url: "https://formulae.brew.sh/formula/putty",
                installer_label: "macOS CLI / ใช้คำสั่ง screen สำหรับ Serial",
                file_size: "4 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install putty",
                requirements: "macOS 12 ขึ้นไป (หรือใช้คำสั่ง screen ในตัว macOS สำหรับสาย Console)",
                architecture_note: "บน macOS สามารถใช้คำสั่ง screen /dev/tty.usbserial* 9600 ต่อสาย Cisco Console ได้เลย",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ไดรเวอร์สาย USB-to-Serial (กรณีต่อ Cisco Console)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง PuTTY",
                        detail: "รันคำสั่ง winget หรือไฟล์ .msi",
                        command: Some("winget install -e --id PuTTY.PuTTY"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ดูหมายเลข COM Port สำหรับสาย Console",
                        detail: "เปิด Device Manager > Ports (COM & LPT) เพื่อดูหมายเลข เช่น COM3 แล้วนำมากรอกในโหมด Serial ของ PuTTY (Speed 9600)",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["Homebrew (หากต้องการเครื่องมือ puttygen)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง putty CLI หรือใช้ screen ในตัว macOS",
                        detail: "ติดตั้งด้วย brew install putty สำหรับใช้งาน puttygen หรือใช้ screen ต่อสาย Console ได้ทันที",
                        command: Some("brew install putty"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ต่อสาย Console เข้า Cisco Router / Switch",
                description: "เลือก Connection type เป็น Serial ตั้ง Speed เป็น 9600 แล้วกด Open จากนั้นกด Enter 1–2 ครั้ง",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "pt-serial",
                label: "ต่อสาย Serial Console (9600 baud)",
                description: "เชื่อมต่อ Cisco Console จาก Terminal",
                group: CommandGroup::Cli,
                command: OsPair { windows: "putty.exe -serial COM3 -sercfg 9600,8,n,1,N", macos: "screen /dev/tty.usbserial* 9600" },
            },
            ToolCommand {
                id: "pt-lsdev",
                label: "ค้นหาพอร์ต USB Serial ที่เสียบอยู่",
                description: "ดูชื่ออุปกรณ์สาย Console ที่เชื่อมต่อ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Get-CimInstance Win32_SerialPort | Select DeviceID,Description", macos: "ls /dev/tty.usb*" },
            }
        ],
    },
    ITTool {
        id: "wsl-ubuntu",
        name: "WSL 2 (Ubuntu)",
        developer: "Microsoft & Canonical",
        category: ToolCategoryId::VirtualizationLinux,
        category_label: "Virtualization & Linux",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "สภาพแวดล้อม Linux Ubuntu แท้บน Windows ผ่าน WSL 2 สำหรับเรียนวิชา OS, Bash, C/C++ และ Docker",
        overview: "WSL 2 (Windows Subsystem for Linux) ช่วยให้นักเรียน IT บน Windows รัน Linux Ubuntu แท้เคียงข้าง Windows ได้ลื่นไหลโดยไม่ต้องเปิด VM หนักเครื่อง ใช้ฝึกคำสั่ง Linux Shell, คอมไพล์ภาษา C/C++ ด้วย GCC และเป็นฐานรัน Docker Desktop ได้เต็มประสิทธิภาพ",
        student_use_cases: &["ฝึกคำสั่ง Linux Shell, Permissions (chmod/chown), Bash Script และ Cronjob ในวิชา OS", "คอมไพล์ภาษา C/C++ ด้วย GCC และ Makefile บนสภาพแวดล้อม Linux แท้", "เป็นฐานรัน Docker Desktop บน Windows ให้ทำงานเต็มประสิทธิภาพ"],
        recommended_addons: &[
            RecommendedAddon { name: "WSL Extension (VS Code)", detail: "เปิดโค้ดที่อยู่ใน Ubuntu จาก VS Code บน Windows ได้อย่างไร้รอยต่อ" },
            RecommendedAddon { name: "Canonical Multipass (หากใช้ macOS)", detail: "ฝั่ง macOS สามารถเลือกใช้ Canonical Multipass แยกจากแค็ตตาล็อกเพื่อสร้าง Ubuntu VM ได้ทันที" }
        ],
        accent_color: "#E95420",
        icon_key: ToolIconKey::Ubuntu,
        docs_url: "https://learn.microsoft.com/en-us/windows/wsl/install",
        manual_download_only: false,
        supported_os: Some(&[PlatformOS::Windows]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://learn.microsoft.com/en-us/windows/wsl/install",
                installer_label: "Windows WSL 2 + Ubuntu LTS (PowerShell)",
                file_size: "580 MB",
                package_manager: PackageManager::Winget,
                cli_command: "wsl --install -d Ubuntu",
                requirements: "Windows 10 (2004+) / Windows 11 64-bit, เปิด BIOS Virtualization",
                architecture_note: "ติดตั้งผ่าน PowerShell (Run as Administrator) 1 คำสั่งแล้วรีสตาร์ตเครื่อง",
            },
            macos: PlatformDownload {
                url: "https://learn.microsoft.com/en-us/windows/wsl/install",
                installer_label: "รองรับเฉพาะ Windows (macOS ใช้ Multipass แทน)",
                file_size: "Windows Only",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://learn.microsoft.com/en-us/windows/wsl/install\"",
                requirements: "รองรับเฉพาะ Windows 10/11",
                architecture_note: "WSL 2 เป็นฟีเจอร์เฉพาะของ Windows — หากใช้ macOS ให้เลือกโปรแกรม \"Canonical Multipass\" ในหมวดนี้แทน",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "10–15 นาที (รวมรีสตาร์ตเครื่อง)",
                prerequisites: &["Windows 10 เวอร์ชัน 2004 ขึ้นไป หรือ Windows 11", "เปิด Virtualization ใน BIOS (VT-x / AMD SVM)", "สิทธิ์ Administrator ใน PowerShell"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: รันคำสั่งติดตั้ง WSL 2 และ Ubuntu",
                        detail: "คลิกขวาเมนู Start > เลือก Terminal (Admin) หรือ PowerShell (Run as Administrator) แล้วรันคำสั่งด้านล่าง",
                        command: Some("wsl --install -d Ubuntu"),
                        warning: Some("หลังคำสั่งจบ ต้องรีสตาร์ตเครื่องคอมพิวเตอร์ 1 ครั้งเพื่อให้ Virtual Machine Platform ทำงาน"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตั้งชื่อผู้ใช้และรหัสผ่าน Linux",
                        detail: "หลังรีสตาร์ต หน้าต่าง Ubuntu จะเปิดขึ้นเอง ให้ตั้ง username (ตัวพิมพ์เล็กไม่มีช่องว่าง) และ password (ตอนพิมพ์รหัสผ่านจะไม่ขึ้นตัวอักษรหรือจุด ซึ่งเป็นปกติของ Linux ให้พิมพ์จบแล้วกด Enter)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: อัปเดตแพ็กเกจและลงเครื่องมือพื้นฐาน (GCC/Build Tools)",
                        detail: "อัปเดตคลังซอฟต์แวร์ Ubuntu เพื่อให้พร้อมสำหรับวิชา C/Linux",
                        command: Some("sudo apt update && sudo apt upgrade -y && sudo apt install -y build-essential git curl"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: การเข้าถึงไฟล์ระหว่าง Windows และ Ubuntu",
                        detail: "ไดรฟ์ C: ของ Windows อยู่ที่ /mnt/c ใน Ubuntu และหากต้องการเปิดโฟลเดอร์ Linux ใน Windows Explorer ให้พิมพ์ explorer.exe .",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("wsl -l -v"),
                verify_expected: Some("แสดง Ubuntu สถานะ Running และ VERSION 2"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ขึ้น Error 0x80370102 \"Please enable the Virtual Machine Platform\"",
                        solution: "เปิด BIOS ตั้งค่า Intel Virtualization Technology (VT-x) หรือ AMD SVM Mode เป็น Enabled แล้วบันทึกออก",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "VERSION แสดงเป็น 1 แทนที่จะเป็น 2",
                        solution: "อัปเกรดเป็น WSL 2 ด้วยคำสั่ง wsl --set-version Ubuntu 2",
                        command: Some("wsl --set-version Ubuntu 2"),
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["WSL 2 รองรับเฉพาะระบบปฏิบัติการ Windows"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ macOS",
                        detail: "macOS มี Unix Terminal (zsh) ในตัวอยู่แล้ว หากต้องการเครื่อง Linux Ubuntu แท้สำหรับทำแล็บ ให้เลือกติดตั้ง \"Canonical Multipass\" ที่แยกอยู่ในแค็ตตาล็อกแทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เก็บไฟล์โค้ดไว้ใน Home ของ Linux (~/) เพื่อความเร็วสูงสุด",
                description: "บน WSL 2 การวางโปรเจกต์ไว้ใน ~/projects จะคอมไพล์และรัน npm เร็วกว่าวางใน /mnt/c หลายเท่า",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "wsl-enter",
                label: "เข้าสู่ Linux Ubuntu Shell",
                description: "เปิดหน้าต่างคำสั่ง Ubuntu ทันที",
                group: CommandGroup::Cli,
                command: OsPair { windows: "wsl -d Ubuntu", macos: "wsl -d Ubuntu (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "wsl-list",
                label: "ดูสถานะเครื่อง Linux ที่ติดตั้ง",
                description: "ตรวจสอบเวอร์ชันและสถานะ Running/Stopped",
                group: CommandGroup::Cli,
                command: OsPair { windows: "wsl -l -v", macos: "wsl -l -v (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "wsl-stop",
                label: "ปิดเครื่อง Linux เพื่อคืน RAM",
                description: "หยุดการทำงานเมื่อไม่ได้ใช้งาน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "wsl --shutdown", macos: "wsl --shutdown (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "wsl-apt",
                label: "อัปเดตแพ็กเกจภายใน Ubuntu",
                description: "อัปเดตฐานข้อมูลและแพ็กเกจทั้งหมด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo apt update && sudo apt upgrade -y", macos: "sudo apt update && sudo apt upgrade -y" },
            }
        ],
    },
    ITTool {
        id: "multipass",
        name: "Canonical Multipass",
        developer: "Canonical",
        category: ToolCategoryId::VirtualizationLinux,
        category_label: "Virtualization & Linux",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "เครื่องมือสร้างและจัดการเครื่องจำลอง Ubuntu Linux VM น้ำหนักเบาผ่าน Terminal ในไม่กี่วินาที",
        overview: "Canonical Multipass ช่วยสร้างเครื่องจำลอง Ubuntu Server/Desktop VM ได้ทันทีจากคำสั่งเดียวทั้งบน macOS (Apple Silicon / Intel) และ Windows เหมาะมากสำหรับนักศึกษาที่ต้องการจำลองหลายเครื่อง Linux เพื่อฝึกวิชา System Admin, Docker, Kubernetes หรือ Ansible",
        student_use_cases: &["สร้าง Ubuntu VM สะอาดสำหรับทำแล็บวิชา Operating Systems และ Linux Server ภายใน 1 นาที", "จำลองหลาย Node พร้อมกันเพื่อฝึกเชื่อมต่อ SSH, ตั้งค่า Nginx Load Balancer หรือ Cluster", "ลบและสร้าง VM ใหม่ได้ง่ายมากเมื่อตั้งค่าระบบพลาดโดยไม่กระทบเครื่องหลัก"],
        recommended_addons: &[
            RecommendedAddon { name: "cloud-init", detail: "เขียนไฟล์ YAML กำหนดให้ Multipass ติดตั้งแพ็กเกจอัตโนมัติทันทีที่เปิดเครื่อง VM" }
        ],
        accent_color: "#E95420",
        icon_key: ToolIconKey::Multipass,
        docs_url: "https://canonical.com/multipass/docs",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://canonical.com/multipass/install",
                installer_label: "Multipass Windows Installer (.exe)",
                file_size: "120 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Canonical.Multipass",
                requirements: "Windows 10/11 64-bit (รองรับ Hyper-V หรือ VirtualBox)",
                architecture_note: "สร้างและจัดการ Ubuntu VM ได้จาก PowerShell ด้วยคำสั่ง multipass launch",
            },
            macos: PlatformDownload {
                url: "https://canonical.com/multipass/install",
                installer_label: "Canonical Multipass macOS (.pkg)",
                file_size: "125 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask multipass",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "รัน Ubuntu ARM64 บน Mac M1–M4 ได้เร็วมากด้วย Apple Virtualization Framework",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["Windows 10/11 64-bit เปิด Virtualization (VT-x / AMD-V) ใน BIOS แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Canonical Multipass",
                        detail: "รันคำสั่ง winget ด้านล่าง (หรือดาวน์โหลดตัวติดตั้ง .exe จากเว็บไซต์ทางการ)",
                        command: Some("winget install -e --id Canonical.Multipass"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้างและเข้าใช้งาน Ubuntu VM เครื่องแรก",
                        detail: "สร้างเครื่องจำลองชื่อ lab-ubuntu พร้อม RAM 2 GB และพื้นที่ 10 GB แล้วเปิด Shell เข้าใช้งานทันที",
                        command: Some("multipass launch --name lab-ubuntu --memory 2G --disk 10G\nmultipass shell lab-ubuntu"),
                        warning: None,
                    }
                ],
                verify_command: Some("multipass version"),
                verify_expected: Some("แสดง multipass 1.x และ multipassd 1.x"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "พื้นที่ว่าง 5 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Canonical Multipass ผ่าน Homebrew",
                        detail: "ติดตั้งเครื่องมือจำลอง Ubuntu VM น้ำหนักเบา",
                        command: Some("brew install --cask multipass"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้างเครื่อง Ubuntu 24.04 LTS เครื่องแรก",
                        detail: "สร้างเครื่องจำลองชื่อ lab-ubuntu พร้อม RAM 2GB และพื้นที่ 10GB",
                        command: Some("multipass launch --name lab-ubuntu --memory 2G --disk 10G"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เข้าใช้งาน Shell ของ Ubuntu",
                        detail: "เข้าสู่ Linux Terminal ได้ทันทีและติดตั้ง build-essential สำหรับเรียนวิชา OS",
                        command: Some("multipass shell lab-ubuntu"),
                        warning: None,
                    }
                ],
                verify_command: Some("multipass list"),
                verify_expected: Some("แสดง lab-ubuntu สถานะ Running พร้อม IP Address"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "แชร์โฟลเดอร์ระหว่างเครื่องหลักกับ Ubuntu VM",
                description: "ใช้คำสั่ง multipass mount เพื่อแก้ไขโค้ดด้วย VS Code บนเครื่องหลักและรันใน VM ได้ทันที",
                code_snippet: Some(OsPair { windows: "multipass mount . lab-ubuntu:/home/ubuntu/workspace", macos: "multipass mount . lab-ubuntu:/home/ubuntu/workspace" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "mp-launch",
                label: "สร้างเครื่อง Ubuntu VM ใหม่",
                description: "สร้าง VM ชื่อ lab-ubuntu พร้อมกำหนด RAM/Disk",
                group: CommandGroup::Cli,
                command: OsPair { windows: "multipass launch --name lab-ubuntu --memory 2G --disk 10G", macos: "multipass launch --name lab-ubuntu --memory 2G --disk 10G" },
            },
            ToolCommand {
                id: "mp-shell",
                label: "เข้าใช้งาน Shell ของ Ubuntu VM",
                description: "เปิด Bash Terminal ภายใน VM ทันที",
                group: CommandGroup::Cli,
                command: OsPair { windows: "multipass shell lab-ubuntu", macos: "multipass shell lab-ubuntu" },
            },
            ToolCommand {
                id: "mp-list",
                label: "ดูรายชื่อและ IP ของ VM ทั้งหมด",
                description: "ตรวจสอบสถานะ Running/Stopped และเลข IP",
                group: CommandGroup::Cli,
                command: OsPair { windows: "multipass list", macos: "multipass list" },
            },
            ToolCommand {
                id: "mp-stop",
                label: "หยุดการทำงาน VM เพื่อคืน RAM",
                description: "สั่งปิดเครื่องจำลองเมื่อเลิกใช้งาน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "multipass stop lab-ubuntu", macos: "multipass stop lab-ubuntu" },
            }
        ],
    },
    ITTool {
        id: "virtualbox",
        name: "Oracle VirtualBox",
        developer: "Oracle",
        category: ToolCategoryId::VirtualizationLinux,
        category_label: "Virtualization & Linux",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "โปรแกรมจำลองเครื่องคอมพิวเตอร์ (VM) สำหรับลง Windows Server, Ubuntu หรือ Kali Linux ทำแล็บ",
        overview: "VirtualBox คือ Hypervisor ฟรีที่เกือบทุกคณะไอทีใช้ในการสอนวิชา Operating Systems, System Administration และ Cybersecurity เพื่อสร้างห้องแล็บจำลองหลายเครื่องต่อวงเครือข่ายกันได้โดยไม่กระทบเครื่องหลัก แต่ต้องตั้งค่า Virtualization, Guest Additions และ Network Mode (NAT / Host-Only / Bridged) ให้ถูกต้อง",
        student_use_cases: &["ติดตั้ง Ubuntu Server, Windows Server หรือ Kali Linux เพื่อทำแล็บเครือข่าย", "ใช้ Snapshot บันทึกสถานะเครื่องก่อนทดลองตั้งค่า ถ้าระบบพังสามารถย้อนกลับได้ใน 5 วินาที", "จำลองเครื่องหลายตัวสื่อสารกันผ่าน Internal / NAT Network"],
        recommended_addons: &[
            RecommendedAddon { name: "VirtualBox Extension Pack", detail: "เพิ่มการรองรับ USB 3.0 และ RDP (ต้องดาวน์โหลดให้ตรงเลขเวอร์ชันหลัก)" },
            RecommendedAddon { name: "UTM (ทางเลือกสำหรับ Mac Apple Silicon)", detail: "หากใช้ Mac M1–M4 แนะนำ UTM สำหรับรัน ARM Linux VM ได้ลื่นกว่ามาก" }
        ],
        accent_color: "#2F61B4",
        icon_key: ToolIconKey::Virtualbox,
        docs_url: "https://www.virtualbox.org/manual/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.virtualbox.org/wiki/Downloads",
                installer_label: "Windows Hosts Installer (.exe)",
                file_size: "108 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Oracle.VirtualBox",
                requirements: "Windows 10/11 64-bit, เปิด BIOS VT-x/AMD-V, RAM แนะนำ 16 GB, พื้นที่ว่าง 30 GB+",
                architecture_note: "ต้องมี Visual C++ Redistributable และระวังการชนกันกับ Windows Core Isolation / Hyper-V",
            },
            macos: PlatformDownload {
                url: "https://www.virtualbox.org/wiki/Downloads",
                installer_label: "macOS Intel / Apple Silicon (.dmg)",
                file_size: "115 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask virtualbox",
                requirements: "macOS 13 ขึ้นไป (หากใช้ Apple Silicon ต้องใช้ไฟล์ ISO แบบ ARM64 เท่านั้น)",
                architecture_note: "Mac ชิป M1–M4 ใช้ VirtualBox 7.1+ (Apple Silicon) หรือ UTM ได้ลื่นกว่าสำหรับ ISO แบบ ARM64",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–20 นาที",
                prerequisites: &["เปิด Virtualization (Intel VT-x / AMD SVM) ใน BIOS", "ติดตั้ง Microsoft Visual C++ 2019–2022 Redistributable (x64)", "พื้นที่ว่างในดิสก์อย่างน้อย 30 GB สำหรับเก็บไฟล์ Virtual Disk (.vdi)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Visual C++ Redistributable และ VirtualBox",
                        detail: "รันคำสั่งติดตั้งทั้ง 2 ตัว (ระหว่างติดตั้งอินเทอร์เน็ตอาจหลุดชั่วคราว 2–3 วินาทีเพื่อสร้าง Virtual Network Adapter)",
                        command: Some("winget install -e --id Microsoft.VCRedist.2015+.x64\nwinget install -e --id Oracle.VirtualBox"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้าง VM เครื่องแรกและจัดสรรทรัพยากร",
                        detail: "กด New > เลือกไฟล์ ISO (เช่น Ubuntu) > แบ่ง RAM ไม่เกินครึ่งหนึ่งของเครื่องจริง (เช่น 4096 MB) และ CPU 2–4 Cores > สร้างดิสก์ขนาด 25–40 GB",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ติดตั้ง Guest Additions เพื่อย่อขยายหน้าจอและคัดลอกข้อความข้ามเครื่อง",
                        detail: "เมื่อเปิด VM เข้า OS แล้ว ไปที่เมนูด้านบน Devices > Insert Guest Additions CD Image > รันตัวติดตั้งใน VM แล้วรีสตาร์ต VM จะสามารถเปิด Shared Clipboard (Bidirectional) ได้",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("\"C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe\" --version"),
                verify_expected: Some("แสดงเวอร์ชัน 7.1.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "VM ทำงานช้ามาก มีไอคอนรูปเต่าสีเขียว (🐢) มุมขวาล่าง",
                        solution: "เกิดจาก Hyper-V / Memory Integrity (Core Isolation) แย่งสิทธิ์ Virtualization ให้เปิด Windows Security > Device Security > Core Isolation > ปิด Memory Integrity ชั่วคราวแล้วรีสตาร์ตเครื่อง",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "ตัวติดตั้งฟ้อง \"Needs Microsoft Visual C++ 2019 Redistributable\"",
                        solution: "ติดตั้ง Microsoft.VCRedist.2015+.x64 ก่อนแล้วรันตัวติดตั้ง VirtualBox ซ้ำอีกครั้ง",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["macOS 13 ขึ้นไป", "ดาวน์โหลดไฟล์ OS ISO ให้ตรงชิปเครื่อง (ARM64 สำหรับ M1–M4)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง VirtualBox (หรือ UTM สำหรับ Apple Silicon)",
                        detail: "ติดตั้ง VirtualBox 7.1+ ผ่าน Homebrew หรือโหลด .dmg ที่ตรงชิปเครื่อง",
                        command: Some("brew install --cask virtualbox"),
                        warning: Some("Mac ชิป M1–M4 ไม่สามารถรันไฟล์ ISO ของ Windows/Linux แบบ x86_64 บน VirtualBox ได้ตรงๆ ต้องใช้ ISO แบบ ARM64 (aarch64)"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: กดอนุญาต System Extension ใน macOS Settings",
                        detail: "หากการติดตั้งขึ้น Blocked ให้ไปที่ System Settings > Privacy & Security เลื่อนลงล่างสุดแล้วกด Allow ให้ Oracle America, Inc. จากนั้นติดตั้งซ้ำอีกครั้ง",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("VBoxManage --version"),
                verify_expected: Some("7.1.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เข้าใจโหมด Network ที่ใช้บ่อยในห้องแล็บ",
                description: "NAT = ออกเน็ตได้แต่เครื่องจริงยิงเข้าไม่ได้ | Bridged = ได้ IP วง Wi-Fi เดียวกับเครื่องจริง | Host-Only / NAT Network = เชื่อมหลาย VM คุยกันเองอย่างปลอดภัย",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ใช้ Snapshot ก่อนเริ่มทำแล็บทุกครั้ง",
                description: "กดคลิกขวาเครื่อง VM > Snapshots > Take เพื่อเก็บจุดเซฟก่อนแก้ไฟล์ระบบสำคัญ",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "vb-list",
                label: "ดูรายชื่อ VM ทั้งหมดในเครื่อง",
                description: "แสดงชื่อและ UUID ของเครื่องจำลองทั้งหมด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "\"C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe\" list vms", macos: "VBoxManage list vms" },
            },
            ToolCommand {
                id: "vb-running",
                label: "ดู VM ที่กำลังเปิดทำงานอยู่",
                description: "ตรวจสอบเครื่องที่เปิดอยู่เบื้องหลัง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "\"C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe\" list runningvms", macos: "VBoxManage list runningvms" },
            },
            ToolCommand {
                id: "vb-hostkey",
                label: "ปลดเมาส์ออกจากหน้าต่าง VM (Host Key)",
                description: "ดึงเคอร์เซอร์เมาส์กลับมายังเครื่องหลัก",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Right Ctrl", macos: "Left Cmd" },
            }
        ],
    },
    ITTool {
        id: "kali-linux",
        name: "Kali Linux (VM Lab)",
        developer: "OffSec",
        category: ToolCategoryId::VirtualizationLinux,
        category_label: "Virtualization & Linux",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ระบบปฏิบัติการ Linux เฉพาะทางสำหรับวิชา Cybersecurity, Pentest และแข่ง CTF (รวมเครื่องมือกว่าร้อยตัว)",
        overview: "Kali Linux คือ OS มาตรฐานสำหรับวิชา Ethical Hacking และ Cybersecurity มาพร้อมเครื่องมืออย่าง Nmap, Burp Suite, Metasploit, Wireshark, John the Ripper และ Gobuster วิธีติดตั้งที่เร็วและเสถียรที่สุดสำหรับนักเรียนคือการดาวน์โหลด Pre-built VM Image ไปเปิดใน VirtualBox หรือ UTM แทนการลงแบบ ISO ทีละขั้น",
        student_use_cases: &["ทำแล็บวิชา Ethical Hacking, Penetration Testing และ Computer Security", "ฝึกโจทย์ TryHackMe, Hack The Box และแข่ง CTF ในระดับมหาวิทยาลัย", "ทดลองโจมตีและป้องกันในวงเครือข่ายจำลองที่ปลอดภัย (Isolated Lab)"],
        recommended_addons: &[
            RecommendedAddon { name: "Oracle VirtualBox / UTM", detail: "โปรแกรมจำลองเครื่องสำหรับเปิดไฟล์ Pre-built Kali VM" }
        ],
        accent_color: "#557C94",
        icon_key: ToolIconKey::Kalilinux,
        docs_url: "https://www.kali.org/docs/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.kali.org/get-kali/#kali-virtual-machines",
                installer_label: "Kali WSL 2 / Pre-built VirtualBox VM (.7z)",
                file_size: "3.1 GB",
                package_manager: PackageManager::Winget,
                cli_command: "wsl --install -d kali-linux",
                requirements: "Windows 10/11 (WSL 2) หรือ VirtualBox 7+, RAM 8–16 GB, พื้นที่ว่าง 25 GB+",
                architecture_note: "ติดตั้งเร็วผ่าน WSL (wsl --install -d kali-linux) หรือดาวน์โหลด Pre-built VirtualBox VM จากเว็บไซต์ทางการ",
            },
            macos: PlatformDownload {
                url: "https://www.kali.org/get-kali/#kali-virtual-machines",
                installer_label: "Kali Apple Silicon (UTM) / VirtualBox (.7z)",
                file_size: "3.0 GB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask utm",
                requirements: "UTM (สำหรับ Apple Silicon) หรือ VirtualBox, พื้นที่ว่าง 25 GB+",
                architecture_note: "Mac ชิป M1–M4 เลือกไฟล์ Kali \"Apple Silicon (ARM64)\" เพื่อเปิดบน UTM ได้ลื่นมาก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "20–30 นาที (รวมเวลาดาวน์โหลด 3 GB)",
                prerequisites: &["ติดตั้ง Oracle VirtualBox แล้ว", "ติดตั้ง 7-Zip สำหรับแตกไฟล์ .7z", "พื้นที่ว่างอย่างน้อย 25 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Kali Pre-built VirtualBox VM",
                        detail: "เข้าหน้าดาวน์โหลดของ Kali > เลือกหมวด \"Virtual Machines\" > กดดาวน์โหลดช่อง VirtualBox (64-bit) จะได้ไฟล์นามสกุล .7z",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: แตกไฟล์ .7z และนำเข้า VirtualBox",
                        detail: "คลิกขวาไฟล์ .7z > 7-Zip > Extract Here จะได้โฟลเดอร์ที่มีไฟล์ .vbox และ .vdi จากนั้นดับเบิลคลิกไฟล์ .vbox เพื่อเพิ่มเข้า VirtualBox ทันที (ไม่ต้องสร้างเครื่องใหม่เอง)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ล็อกอินด้วยบัญชีเริ่มต้นและเปลี่ยนรหัสผ่านทันที",
                        detail: "กด Start เครื่อง VM ล็อกอินด้วย Username: kali / Password: kali จากนั้นเปิด Terminal แล้วเปลี่ยนรหัสผ่านใหม่เพื่อความปลอดภัย",
                        command: Some("passwd"),
                        warning: Some("ควรเปลี่ยนรหัสผ่านเริ่มต้น kali/kali เสมอก่อนเชื่อมต่อเครือข่าย"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: อัปเดตเครื่องมือและสร้าง Snapshot เก็บไว้",
                        detail: "อัปเดตแพ็กเกจให้เป็นล่าสุด จากนั้นกด Take Snapshot ใน VirtualBox ไว้เป็นจุดสำรอง",
                        command: Some("sudo apt update && sudo apt full-upgrade -y"),
                        warning: None,
                    }
                ],
                verify_command: Some("cat /etc/os-release"),
                verify_expected: Some("PRETTY_NAME=\"Kali GNU/Linux Rolling\""),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "Antivirus ของ Windows (Defender) แจ้งเตือนลบไฟล์ในโฟลเดอร์ Kali",
                        solution: "เป็นเรื่องปกติเพราะไฟล์ VM มีชุดเครื่องมือ Pentest ให้เพิ่มโฟลเดอร์ที่เก็บ Kali VM เข้า Exclusions ของ Windows Security (เฉพาะไฟล์แล็บของแท้จาก kali.org)",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "20–30 นาที",
                prerequisites: &["ติดตั้ง UTM (brew install --cask utm) สำหรับชิป Apple Silicon", "พื้นที่ว่าง 25 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง UTM สำหรับ Apple Silicon",
                        detail: "UTM ใช้ Apple Virtualization Framework ทำให้รัน Kali ARM64 บน Mac M1–M4 เร็วเทียบเท่าเครื่องจริง",
                        command: Some("brew install --cask utm"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: โหลด Kali Installer หรือ Pre-built ARM64",
                        detail: "เข้า kali.org/get-kali เลือก Apple Silicon (ARM64) > สร้าง VM ใหม่ใน UTM แบบ Virtualize > Linux แล้วเลือกไฟล์ ISO/Image ที่โหลดมา",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ล็อกอิน เปลี่ยนรหัสผ่าน และอัปเดตระบบ",
                        detail: "บัญชีเริ่มต้นคือ kali / kali ให้เปลี่ยนรหัสผ่านด้วย passwd และอัปเดตระบบทันที",
                        command: Some("passwd && sudo apt update && sudo apt full-upgrade -y"),
                        warning: None,
                    }
                ],
                verify_command: Some("uname -a"),
                verify_expected: Some("Linux kali ... aarch64 GNU/Linux"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมต่อ VPN เข้าแล็บ TryHackMe / Hack The Box",
                description: "โหลดไฟล์ .ovpn จากเว็บฝึกซ้อมแล้วสั่งรัน OpenVPN ใน Terminal ของ Kali",
                code_snippet: Some(OsPair { windows: "sudo openvpn student.ovpn", macos: "sudo openvpn student.ovpn" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "kali-upd",
                label: "อัปเดตเครื่องมือทั้งหมดใน Kali",
                description: "อัปเดตแพ็กเกจความปลอดภัยล่าสุด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo apt update && sudo apt full-upgrade -y", macos: "sudo apt update && sudo apt full-upgrade -y" },
            },
            ToolCommand {
                id: "kali-vpn",
                label: "เชื่อมต่อ OpenVPN สำหรับห้องแล็บ",
                description: "เชื่อมวง VPN ของ TryHackMe / HTB",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo openvpn lab.ovpn", macos: "sudo openvpn lab.ovpn" },
            },
            ToolCommand {
                id: "kali-ip",
                label: "เช็ก IP ของเครื่อง Kali (eth0 / tun0)",
                description: "ดู IP ปัจจุบันสำหรับทำ Reverse Shell ในแล็บ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ip -br addr", macos: "ip -br addr" },
            }
        ],
    },
    ITTool {
        id: "anaconda",
        name: "Anaconda",
        developer: "Anaconda Inc.",
        category: ToolCategoryId::DataAi,
        category_label: "Data Science & AI",
        license: "ฟรีสำหรับนักศึกษา / การศึกษา",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ชุดเครื่องมือ Python สำหรับ Data Science และ AI แบบครบเซ็ต พร้อม Anaconda Navigator GUI และไลบรารีหลักกว่า 250 ตัว",
        overview: "Anaconda Distribution มาพร้อมหน้าจอ GUI (Anaconda Navigator), JupyterLab, Spyder และแพ็กเกจวิทยาศาสตร์ข้อมูล (NumPy, Pandas, SciPy, Matplotlib, Scikit-learn) ครบชุดทันทีหลังติดตั้ง เหมาะสำหรับผู้เริ่มต้นสาย Data Science ที่อยากเปิดใช้งานผ่านหน้าต่าง GUI ได้ทันที",
        student_use_cases: &["เริ่มเรียนวิชา Data Science, สถิติ และ Machine Learning ได้ทันทีโดยมีแพ็กเกจหลักพร้อมใช้ในตัว", "จัดการ Python Environments ผ่านหน้าจอ GUI ของ Anaconda Navigator ได้โดยไม่ต้องพิมพ์คำสั่งทั้งหมด", "เปิดตัว JupyterLab และ Spyder จากหน้าหลักได้ในคลิกเดียว"],
        recommended_addons: &[
            RecommendedAddon { name: "Miniconda (ทางเลือกน้ำหนักเบา)", detail: "หากพื้นที่ดิสก์จำกัดหรือชอบลงเฉพาะแพ็กเกจที่ใช้จริงผ่าน CLI ให้เลือก Miniconda ที่แยกอยู่ในแค็ตตาล็อก" }
        ],
        accent_color: "#44A833",
        icon_key: ToolIconKey::Anaconda,
        docs_url: "https://docs.anaconda.com/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.anaconda.com/download",
                installer_label: "Anaconda Distribution Windows x64 (.exe)",
                file_size: "950 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Anaconda.Anaconda3",
                requirements: "Windows 10 / 11 (64-bit), พื้นที่ว่าง 5 GB+",
                architecture_note: "แนะนำเลือก \"Just Me\" และใช้ Anaconda Navigator หรือ Anaconda Powershell Prompt",
            },
            macos: PlatformDownload {
                url: "https://www.anaconda.com/download",
                installer_label: "Anaconda Distribution macOS (.pkg)",
                file_size: "900 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask anaconda",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel), พื้นที่ว่าง 5 GB+",
                architecture_note: "มาพร้อม Anaconda Navigator สำหรับจัดการ Environment และเปิด JupyterLab ได้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "10–15 นาที",
                prerequisites: &["Windows 10/11 64-bit", "พื้นที่ว่างอย่างน้อย 5 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Anaconda Distribution แบบ \"Just Me\"",
                        detail: "รันคำสั่ง winget หรือไฟล์ติดตั้ง .exe แนะนำเลือก Install for: Just Me เพื่อไม่ต้องใช้สิทธิ์ Admin",
                        command: Some("winget install -e --id Anaconda.Anaconda3"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิด Anaconda Navigator หรือเชื่อม conda เข้า PowerShell",
                        detail: "เปิด \"Anaconda Navigator\" จาก Start Menu เพื่อใช้งานแบบ GUI หรือรัน conda init powershell ใน Anaconda Powershell Prompt",
                        command: Some("conda init powershell\nSet-ExecutionPolicy -Scope CurrentUser RemoteSigned"),
                        warning: None,
                    }
                ],
                verify_command: Some("conda --version"),
                verify_expected: Some("conda 24.x.x หรือสูงกว่า"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "พื้นที่ว่างอย่างน้อย 5 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Anaconda ผ่าน Homebrew หรือ .pkg",
                        detail: "ติดตั้งชุดเต็มพร้อม Anaconda Navigator",
                        command: Some("brew install --cask anaconda"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ผูกคำสั่ง conda เข้ากับ zsh Terminal",
                        detail: "รันคำสั่ง conda init zsh แล้วเปิด Terminal ใหม่",
                        command: Some("/opt/homebrew/anaconda3/bin/conda init zsh && source ~/.zshrc"),
                        warning: None,
                    }
                ],
                verify_command: Some("conda --version"),
                verify_expected: Some("conda 24.x.x หรือสูงกว่า"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้าง Environment แยกแต่ละวิชาใน Anaconda Navigator",
                description: "ไปที่แถบ Environments > Create ตั้งชื่อเช่น ml-lab แล้วเลือกเวอร์ชัน Python เพื่อแยกไลบรารีแต่ละวิชาไม่ให้ตีกัน",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ana-nav",
                label: "เปิดหน้าจอ Anaconda Navigator",
                description: "เปิด GUI จัดการ Environment และ JupyterLab",
                group: CommandGroup::Cli,
                command: OsPair { windows: "anaconda-navigator", macos: "anaconda-navigator" },
            },
            ToolCommand {
                id: "ana-env",
                label: "ดูรายการ Environment ทั้งหมด",
                description: "ตรวจสอบสภาพแวดล้อม Python ใน Anaconda",
                group: CommandGroup::Cli,
                command: OsPair { windows: "conda env list", macos: "conda env list" },
            }
        ],
    },
    ITTool {
        id: "miniconda",
        name: "Miniconda",
        developer: "Anaconda Inc.",
        category: ToolCategoryId::DataAi,
        category_label: "Data Science & AI",
        license: "ฟรีสำหรับนักศึกษา / การศึกษา",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ตัวจัดการสภาพแวดล้อม Python (conda) รุ่นน้ำหนักเบา ใช้พื้นที่น้อยกว่า Anaconda กว่า 10 เท่า เหมาะสำหรับสาย AI/ML",
        overview: "Miniconda คือรุ่นมินิมอลของ Anaconda ที่มีเฉพาะ Python และตัวจัดการสภาพแวดล้อม conda (ไม่มี GUI หนักเครื่อง) ช่วยแยกสภาพแวดล้อม Python ของแต่ละวิชา AI/ML เช่น PyTorch, TensorFlow หรือ OpenCV ได้อย่างสะอาดและประหยัดพื้นที่ดิสก์",
        student_use_cases: &["สร้าง Environment แยกสำหรับวิชา Data Mining, Machine Learning และ Deep Learning โดยไม่เปลืองพื้นที่ดิสก์", "ติดตั้ง Library ทางวิทยาศาสตร์ที่คอมไพล์ยาก (NumPy, SciPy, PyTorch, OpenCV) ได้โดยไม่ติด Error", "สลับเวอร์ชัน Python ต่างกันได้ในคำสั่งเดียว"],
        recommended_addons: &[
            RecommendedAddon { name: "VS Code Python Extension", detail: "เลือก Miniconda Environment ได้ตรงจากแถบด้านล่างของ VS Code" }
        ],
        accent_color: "#44A833",
        icon_key: ToolIconKey::Miniconda,
        docs_url: "https://docs.conda.io/projects/miniconda/en/latest/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://docs.anaconda.com/miniconda/",
                installer_label: "Miniconda Windows x64 (.exe)",
                file_size: "82 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Anaconda.Miniconda3",
                requirements: "Windows 10 / 11 (64-bit), พื้นที่ว่าง 1 GB+",
                architecture_note: "แนะนำเลือก \"Just Me\" และอย่าติ๊ก Add to PATH แบบบังคับ ให้ใช้ conda init แทน",
            },
            macos: PlatformDownload {
                url: "https://docs.anaconda.com/miniconda/",
                installer_label: "Miniconda macOS Apple Silicon / Intel (.pkg)",
                file_size: "78 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask miniconda",
                requirements: "macOS 12 ขึ้นไป (Apple Silicon & Intel)",
                architecture_note: "รองรับการเร่งความเร็ว GPU (MPS) บน PyTorch สำหรับ Mac Apple Silicon",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["Windows 10/11 64-bit", "พื้นที่ว่างอย่างน้อย 1 GB"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Miniconda3 แบบ \"Just Me\"",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget แนะนำเลือก Install for: Just Me (ไม่ต้องใช้สิทธิ์ Admin และไม่ชนกับไฟล์ระบบ)",
                        command: Some("winget install -e --id Anaconda.Miniconda3"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิด Anaconda Powershell Prompt แล้วสั่ง conda init",
                        detail: "ค้นหาคำว่า \"Anaconda Powershell Prompt\" ใน Start Menu เปิดขึ้นมาแล้วรันคำสั่งด้านล่าง เพื่อให้ใช้ conda ใน VS Code Terminal และ PowerShell ปกติได้",
                        command: Some("conda init powershell\nSet-ExecutionPolicy -Scope CurrentUser RemoteSigned"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: สร้าง Environment แยกสำหรับวิชา Data Science",
                        detail: "ปิดแล้วเปิด PowerShell ใหม่ (จะเห็นคำว่า (base) ด้านหน้า) แล้วสร้างสภาพแวดล้อมใหม่พร้อม pandas และ jupyter",
                        command: Some("conda create -n ds-lab python=3.11 numpy pandas matplotlib scikit-learn -y\nconda activate ds-lab"),
                        warning: None,
                    }
                ],
                verify_command: Some("conda --version && conda env list"),
                verify_expected: Some("conda 24.x.x และแสดงรายชื่อ env (base และ ds-lab)"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "พิมพ์ conda ใน VS Code Terminal แล้วขึ้น \"conda is not recognized\"",
                        solution: "เปิด Anaconda Powershell Prompt แล้วรัน conda init powershell จากนั้นรีสตาร์ต VS Code",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "ไม่อยากให้ (base) เปิดอัตโนมัติทุกครั้งที่เปิด Terminal",
                        solution: "ปิด auto_activate_base เพื่อความเร็วตอนเปิด Terminal",
                        command: Some("conda config --set auto_activate_base false"),
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Miniconda",
                        detail: "ติดตั้งผ่าน Homebrew หรือไฟล์ .pkg (เลือก Apple Silicon สำหรับ M1–M4)",
                        command: Some("brew install --cask miniconda"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ผูกคำสั่ง conda เข้ากับ zsh Terminal",
                        detail: "รันคำสั่ง conda init zsh แล้วปิดเปิด Terminal ใหม่",
                        command: Some("/opt/homebrew/Caskroom/miniconda/base/bin/conda init zsh && source ~/.zshrc"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: สร้าง Environment สำหรับวิชา AI/ML",
                        detail: "สร้างสภาพแวดล้อมแยกเพื่อไม่ให้แพ็กเกจชนกัน",
                        command: Some("conda create -n ds-lab python=3.11 numpy pandas matplotlib -y\nconda activate ds-lab"),
                        warning: None,
                    }
                ],
                verify_command: Some("conda --version"),
                verify_expected: Some("conda 24.x.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ส่งออกสภาพแวดล้อมให้เพื่อนในทีม",
                description: "สร้างไฟล์ environment.yml เพื่อบันทึกเวอร์ชันทุก Library ในโปรเจกต์ AI",
                code_snippet: Some(OsPair { windows: "conda env export > environment.yml", macos: "conda env export > environment.yml" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "cd-create",
                label: "สร้าง Conda Environment ใหม่",
                description: "สร้างสภาพแวดล้อมแยกพร้อมระบุเวอร์ชัน Python",
                group: CommandGroup::Cli,
                command: OsPair { windows: "conda create -n ai-lab python=3.11 -y", macos: "conda create -n ai-lab python=3.11 -y" },
            },
            ToolCommand {
                id: "cd-act",
                label: "สลับเข้า Environment",
                description: "เปิดใช้งานสภาพแวดล้อมที่สร้างไว้",
                group: CommandGroup::Cli,
                command: OsPair { windows: "conda activate ai-lab", macos: "conda activate ai-lab" },
            },
            ToolCommand {
                id: "cd-deact",
                label: "ออกจาก Environment ปัจจุบัน",
                description: "กลับสู่สภาพแวดล้อมปกติ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "conda deactivate", macos: "conda deactivate" },
            },
            ToolCommand {
                id: "cd-list",
                label: "ดูรายการ Environment ทั้งหมด",
                description: "ตรวจสอบสภาพแวดล้อมที่มีในเครื่อง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "conda env list", macos: "conda env list" },
            }
        ],
    },
    ITTool {
        id: "jupyter",
        name: "JupyterLab",
        developer: "Project Jupyter",
        category: ToolCategoryId::DataAi,
        category_label: "Data Science & AI",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "สมุดบันทึกโค้ดแบบ Interactive (.ipynb) รัน Python ทีละบล็อกพร้อมแสดงกราฟและตารางทันที",
        overview: "JupyterLab คือสภาพแวดล้อมยอดนิยมสำหรับวิชา Data Science, สถิติ และ Machine Learning ช่วยให้เขียนโค้ด Python คู่กับคำอธิบาย Markdown, สูตร LaTeX และพล็อตกราฟแสดงผลในหน้าเดียวกันได้ทันที",
        student_use_cases: &["ทำการบ้านและโปรเจกต์วิเคราะห์ข้อมูลส่งเป็นไฟล์ .ipynb", "ทดลองเทรนโมเดล Machine Learning และดูกราฟ Accuracy/Loss ทีละขั้นตอน"],
        recommended_addons: &[
            RecommendedAddon { name: "Jupyter Extension (VS Code)", detail: "เปิดและรันไฟล์ .ipynb ได้โดยตรงภายในหน้าต่าง VS Code" }
        ],
        accent_color: "#F37626",
        icon_key: ToolIconKey::Jupyter,
        docs_url: "https://jupyterlab.readthedocs.io/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://github.com/jupyterlab/jupyterlab-desktop/releases/latest",
                installer_label: "JupyterLab Desktop (.exe) / pip install",
                file_size: "145 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id ProjectJupyter.JupyterLab",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ใช้แอป JupyterLab Desktop หรือติดตั้งผ่าน pip install jupyterlab ใน .venv ก็ได้",
            },
            macos: PlatformDownload {
                url: "https://github.com/jupyterlab/jupyterlab-desktop/releases/latest",
                installer_label: "JupyterLab Desktop (.dmg) / pip3 install",
                file_size: "152 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install jupyterlab",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "รันผ่านคำสั่ง jupyter lab ใน Terminal เพื่อเปิดในเบราว์เซอร์ได้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["Python 3 หรือ Miniconda"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง JupyterLab Desktop หรือผ่าน pip",
                        detail: "ติดตั้งเป็นแอป Desktop หรือรัน pip install jupyterlab ในสภาพแวดล้อมโปรเจกต์",
                        command: Some("pip install jupyterlab ipykernel"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เพิ่ม Virtual Environment เข้าไปเป็น Kernel (กรณีใช้ .venv)",
                        detail: "เพื่อให้เลือกใช้ Library ของโปรเจกต์ใน Jupyter ได้",
                        command: Some("python -m ipykernel install --user --name=myenv"),
                        warning: None,
                    }
                ],
                verify_command: Some("jupyter --version"),
                verify_expected: Some("แสดงเวอร์ชัน jupyterlab และ ipykernel"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["Python 3 หรือ Miniconda"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ pip3",
                        detail: "ติดตั้งแล้วสั่งเปิดหน้าเว็บ Notebook ด้วยคำสั่ง jupyter lab",
                        command: Some("brew install jupyterlab"),
                        warning: None,
                    }
                ],
                verify_command: Some("jupyter --version"),
                verify_expected: Some("jupyterlab 4.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "รันทีละ Cell อย่างรวดเร็ว",
                description: "กด Shift + Enter เพื่อรันโค้ดในบล็อกปัจจุบันและเลื่อนลงบล็อกถัดไปอัตโนมัติ",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "jp-start",
                label: "เปิดเซิร์ฟเวอร์ JupyterLab",
                description: "เปิดหน้าจัดการ Notebook ในเบราว์เซอร์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "jupyter lab", macos: "jupyter lab" },
            },
            ToolCommand {
                id: "jp-run",
                label: "รัน Cell ปัจจุบันและเลื่อนลง",
                description: "คีย์ลัดหลักในการรันโค้ดทีละบล็อก",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Shift + Enter", macos: "Shift + Enter" },
            },
            ToolCommand {
                id: "jp-add",
                label: "เพิ่ม Cell ใหม่ด้านล่าง (Command Mode)",
                description: "กด Esc แล้วกด B เพื่อสร้างบล็อกโค้ดใหม่",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Esc แล้วกด B", macos: "Esc แล้วกด B" },
            }
        ],
    },
    ITTool {
        id: "ollama",
        name: "Ollama (Local AI)",
        developer: "Ollama Inc.",
        category: ToolCategoryId::DataAi,
        category_label: "Data Science & AI",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "รันโมเดล AI (Llama, Qwen, Gemma, DeepSeek) แบบออฟไลน์ในเครื่อง พร้อม Local API ฟรี",
        overview: "Ollama ช่วยให้นักเรียน IT รันโมเดลภาษาขนาดใหญ่ (Open-Weights LLM) บนคอมพิวเตอร์ตัวเองได้แบบฟรีและออฟไลน์ มี REST API บนพอร์ต 11434 สำหรับนำไปทดลองเชื่อมต่อในโปรเจกต์ AI โดยไม่ต้องเสียค่า API",
        student_use_cases: &["ทดลองสร้างระบบ RAG, Chatbot หรือ Agent ในโปรเจกต์ AI โดยไม่ต้องใช้บัตรเครดิต", "ทดสอบความแตกต่างของโมเดล Open-Source เช่น Gemma, Llama 3.2 และ Qwen2.5-Coder"],
        recommended_addons: &[
            RecommendedAddon { name: "Open WebUI", detail: "หน้าเว็บแชตสวยงามเชื่อมต่อกับ Ollama ผ่าน Docker" }
        ],
        accent_color: "#111827",
        icon_key: ToolIconKey::Ollama,
        docs_url: "https://github.com/ollama/ollama/tree/main/docs",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://ollama.com/download/windows",
                installer_label: "Windows Installer (.exe)",
                file_size: "740 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Ollama.Ollama",
                requirements: "Windows 10/11 64-bit, RAM แนะนำ 16 GB (มี GPU NVIDIA จะเร็วมาก)",
                architecture_note: "รองรับการเร่งความเร็วผ่านการ์ดจอ NVIDIA CUDA อัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://ollama.com/download/mac",
                installer_label: "macOS Universal (.zip)",
                file_size: "185 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask ollama",
                requirements: "macOS 12 ขึ้นไป (แนะนำ Apple Silicon RAM 16 GB+)",
                architecture_note: "ใช้ Unified Memory + Metal GPU บนชิป M1–M4 ได้ลื่นมาก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5–10 นาที (รวมเวลาโหลดโมเดลแรก)",
                prerequisites: &["RAM ขั้นต่ำ 8 GB (สำหรับโมเดลขนาด 3B–4B) หรือ 16 GB (สำหรับ 7B–8B)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Ollama",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget แอปจะรันไอคอนลามะอยู่ที่ System Tray",
                        command: Some("winget install -e --id Ollama.Ollama"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ดาวน์โหลดและทดสอบโมเดลขนาดเบาเครื่องแรก",
                        detail: "เปิด PowerShell แล้วลองรันโมเดล Gemma 3 หรือ Llama 3.2 ขนาดเล็ก",
                        command: Some("ollama run gemma3:4b"),
                        warning: None,
                    }
                ],
                verify_command: Some("ollama --version && ollama list"),
                verify_expected: Some("แสดงเวอร์ชัน ollama และรายการโมเดลที่โหลดไว้"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5–10 นาที",
                prerequisites: &["macOS 12 ขึ้นไป", "RAM อย่างน้อย 8–16 GB"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew และเปิดแอป Ollama",
                        detail: "ติดตั้งแล้วเปิดแอปจาก Applications เพื่อให้ Ollama Server ทำงานบน Menu Bar",
                        command: Some("brew install --cask ollama"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ทดสอบรันโมเดลแรกใน Terminal",
                        detail: "ดาวน์โหลดและแชตกับโมเดลในเครื่องได้ทันที",
                        command: Some("ollama run gemma3:4b"),
                        warning: None,
                    }
                ],
                verify_command: Some("ollama --version"),
                verify_expected: Some("ollama version 0.x.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมต่อผ่าน Local REST API",
                description: "ยิง POST ไปที่ http://localhost:11434/api/generate จาก Python หรือ Node.js ได้เลย",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ol-run",
                label: "ดาวน์โหลดและรันโมเดลใน Terminal",
                description: "เริ่มแชตกับโมเดลในเครื่อง (พิมพ์ /bye เพื่อออก)",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ollama run gemma3:4b", macos: "ollama run gemma3:4b" },
            },
            ToolCommand {
                id: "ol-list",
                label: "ดูโมเดลทั้งหมดที่โหลดไว้",
                description: "เช็กชื่อและขนาดพื้นที่ของโมเดลในเครื่อง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ollama list", macos: "ollama list" },
            },
            ToolCommand {
                id: "ol-rm",
                label: "ลบโมเดลที่ไม่ใช้เพื่อคืนพื้นที่",
                description: "ลบไฟล์โมเดลออกจากดิสก์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ollama rm gemma3:4b", macos: "ollama rm gemma3:4b" },
            }
        ],
    },
    ITTool {
        id: "figma",
        name: "Figma Desktop",
        developer: "Figma Inc.",
        category: ToolCategoryId::DesignDocs,
        category_label: "UI/UX, 3D & Docs",
        license: "ฟรีสำหรับนักศึกษา (Education Plan)",
        install_complexity: InstallComplexity::Easy,
        short_desc: "เครื่องมือออกแบบ UI/UX, Wireframe และ Prototype พร้อมทำ Flowchart ร่วมกับทีม",
        overview: "Figma Desktop คือมาตรฐานของการออกแบบหน้าจอเว็บไซต์และแอปพลิเคชัน นักเรียน IT ใช้สำหรับออกแบบ Mockup ก่อนลงมือเขียนโค้ดจริง รวมถึงใช้ FigJam วาดแผนภาพ Architecture, Use Case และ Flow ระบบร่วมกับเพื่อนแบบเรียลไทม์",
        student_use_cases: &["ออกแบบ Wireframe และ Prototype ส่งวิชา HCI และ Software Engineering", "ดูค่าสี ระยะห่าง และขนาดตัวอักษรเพื่อนำไปเขียน CSS / Tailwind ได้ตรงเป๊ะ", "ใช้ FigJam วาด System Flowchart และ Brainstorm งานกลุ่มพร้อมกัน"],
        recommended_addons: &[
            RecommendedAddon { name: "Lucide Icons Plugin", detail: "ดึงไอคอนลายเส้นคมชัดเข้าสู่หน้าออกแบบได้ทันที" }
        ],
        accent_color: "#A259FF",
        icon_key: ToolIconKey::Figma,
        docs_url: "https://help.figma.com/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.figma.com/download/desktop/win",
                installer_label: "Windows Installer (.exe)",
                file_size: "112 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Figma.Figma",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "รองรับฟอนต์ภาษาไทยที่ติดตั้งในเครื่อง (Local Fonts) อัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://www.figma.com/download/desktop/mac-arm",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "124 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask figma",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "ทำงานลื่นกว่าบนเบราว์เซอร์และสลับแท็บไฟล์ออกแบบได้เร็วกว่า",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["บัญชี Figma (แนะนำยืนยันสิทธิ์ฟรีที่ figma.com/education)"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Figma Desktop",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget แล้วล็อกอินผ่านเบราว์เซอร์",
                        command: Some("winget install -e --id Figma.Figma"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["บัญชี Figma"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งเข้า Applications แล้วล็อกอินใช้งานได้ทันที",
                        command: Some("brew install --cask figma"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้ Auto Layout ออกแบบให้ตรงกับ CSS Flexbox",
                description: "เลือกองค์ประกอบแล้วกด Shift + A เพื่อจัดระยะห่างและ Padding อัตโนมัติ",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "fg-frame",
                label: "สร้าง Frame หน้าจอใหม่",
                description: "เลือกขนาด Desktop / Mobile ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "F", macos: "F" },
            },
            ToolCommand {
                id: "fg-auto",
                label: "เพิ่ม Auto Layout",
                description: "จัดกลุ่มองค์ประกอบแบบยืดหยุ่นเหมือน Flexbox",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Shift + A", macos: "Shift + A" },
            },
            ToolCommand {
                id: "fg-comp",
                label: "สร้าง Component",
                description: "สร้างแม่แบบปุ่มหรือการ์ดเพื่อนำกลับมาใช้ซ้ำ",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + K", macos: "Cmd + Option + K" },
            },
            ToolCommand {
                id: "fg-act",
                label: "เปิด Quick Actions / Plugin",
                description: "ค้นหาคำสั่งหรือ Plugin ด่วน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + /", macos: "Cmd + /" },
            }
        ],
    },
    ITTool {
        id: "obsidian",
        name: "Obsidian",
        developer: "Dynalist Inc.",
        category: ToolCategoryId::DesignDocs,
        category_label: "UI/UX, 3D & Docs",
        license: "ฟรีสำหรับการใช้งานส่วนตัว",
        install_complexity: InstallComplexity::Easy,
        short_desc: "แอปจดบันทึกด้วย Markdown เก็บโน้ตเรียน โค้ดสั้นๆ และเชื่อมโยงความรู้แบบกราฟ",
        overview: "Obsidian เก็บทุกโน้ตเป็นไฟล์ Markdown (.md) ในเครื่องของคุณเอง รองรับการแทรกบล็อกโค้ดแบบไฮไลต์สี, สูตรคณิตศาสตร์ LaTeX และแผนภาพ Mermaid เหมาะมากสำหรับสรุปเนื้อหาสอบและเก็บคลังคำสั่งส่วนตัว",
        student_use_cases: &["สรุปเลกเชอร์แต่ละวิชาพร้อมวาง Code Block ที่อ่านง่ายและคัดลอกใช้ต่อได้", "วาด Flowchart หรือ ER Diagram ด้วย Mermaid ในหน้าบันทึกเดียวกัน", "เก็บโน้ตคำสั่ง Linux, SQL และวิธีแก้บั๊กไว้ค้นหาภายหลัง"],
        recommended_addons: &[
            RecommendedAddon { name: "Excalidraw Plugin", detail: "วาดไดอะแกรมและสเก็ตช์ระบบในโน้ตได้โดยตรง" },
            RecommendedAddon { name: "Obsidian Git", detail: "ซิงก์โน้ตเรียนทุกเครื่องฟรีผ่าน Private Repo บน GitHub" }
        ],
        accent_color: "#7C3AED",
        icon_key: ToolIconKey::Obsidian,
        docs_url: "https://help.obsidian.md/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://obsidian.md/download",
                installer_label: "Windows Installer (.exe)",
                file_size: "78 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Obsidian.Obsidian",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ไฟล์โน้ตทั้งหมดเป็น .md เปิดแก้ไขด้วย VS Code ได้ด้วย",
            },
            macos: PlatformDownload {
                url: "https://obsidian.md/download",
                installer_label: "macOS Universal (.dmg)",
                file_size: "120 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask obsidian",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "เก็บ Vault บน iCloud Drive เพื่อซิงก์ข้าม Mac / iPad ฟรี",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["Windows 10/11"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งและสร้าง Vault แรก",
                        detail: "ติดตั้งแล้วเลือก Create new vault ตั้งชื่อเช่น IT-Study-Notes",
                        command: Some("winget install -e --id Obsidian.Obsidian"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งแล้วสร้าง Vault เก็บโน้ตได้ทันที",
                        command: Some("brew install --cask obsidian"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมโน้ตที่เกี่ยวข้องด้วย [[WikiLink]]",
                description: "พิมพ์ [[ชื่อโน้ต]] เพื่อลิงก์เนื้อหาแต่ละวิชาเข้าหากันแล้วเปิดดูใน Graph View",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "obs-open",
                label: "เปิด Quick Switcher สลับโน้ต",
                description: "ค้นหาและเปิดโน้ตทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + O", macos: "Cmd + O" },
            },
            ToolCommand {
                id: "obs-cmd",
                label: "เปิด Command Palette",
                description: "เรียกใช้คำสั่งทั้งหมด เช่น Export PDF",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + P", macos: "Cmd + P" },
            },
            ToolCommand {
                id: "obs-mode",
                label: "สลับโหมดแก้ไข / โหมดอ่าน",
                description: "สลับดูหน้าตาเอกสารที่จัดรูปแบบแล้ว",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + E", macos: "Cmd + E" },
            },
            ToolCommand {
                id: "obs-merm",
                label: "สร้าง Flowchart ด้วย Mermaid",
                description: "วางบล็อกนี้ในโน้ตเพื่อสร้างแผนภาพอัตโนมัติ",
                group: CommandGroup::Config,
                command: OsPair { windows: "```mermaid\ngraph LR\n  Client --> API --> DB\n```", macos: "```mermaid\ngraph LR\n  Client --> API --> DB\n```" },
            }
        ],
    },
    ITTool {
        id: "notion",
        name: "Notion Desktop",
        developer: "Notion Labs",
        category: ToolCategoryId::DesignDocs,
        category_label: "UI/UX, 3D & Docs",
        license: "ฟรีสำหรับนักศึกษา (Plus Education)",
        install_complexity: InstallComplexity::Easy,
        short_desc: "พื้นที่ทำงานรวมเอกสาร ตาราง Kanban แบ่งงานกลุ่ม และวางแผนโปรเจกต์จบ",
        overview: "Notion Desktop ช่วยให้นักเรียน IT จัดการตารางเรียน แบ่งหน้าที่งานกลุ่มแบบ Kanban Board เก็บเอกสารสเปกโปรเจกต์ และทำงานร่วมกับเพื่อนในทีมแบบเรียลไทม์ นักศึกษาใช้อีเมลสถาบันอัปเกรดเป็นแผน Plus ฟรี",
        student_use_cases: &["วางแผน Sprint และแบ่งงานในโปรเจกต์กลุ่มด้วยบอร์ด Kanban", "รวบรวมเอกสาร SRS, Meeting Notes และลิงก์สำคัญของโปรเจกต์จบไว้ในที่เดียว"],
        recommended_addons: &[],
        accent_color: "#0F172A",
        icon_key: ToolIconKey::Notion,
        docs_url: "https://www.notion.so/help",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.notion.so/desktop",
                installer_label: "Windows Installer (.exe)",
                file_size: "126 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Notion.Notion",
                requirements: "Windows 10 / 11 (64-bit)",
                architecture_note: "ใช้อีเมล .ac.th / .edu สมัครเพื่อปลดล็อกสิทธิ์ Education Plus ฟรี",
            },
            macos: PlatformDownload {
                url: "https://www.notion.so/desktop",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "142 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask notion",
                requirements: "macOS 12 ขึ้นไป",
                architecture_note: "รองรับแท็บหลายหน้าและแจ้งเตือนงานกลุ่มบน Desktop",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["บัญชี Notion"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Notion Desktop",
                        detail: "รันตัวติดตั้ง .exe หรือใช้ winget แล้วล็อกอินบัญชี",
                        command: Some("winget install -e --id Notion.Notion"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["บัญชี Notion"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "ติดตั้งเข้า Applications แล้วล็อกอินใช้งานได้ทันที",
                        command: Some("brew install --cask notion"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้คำสั่ง / (Slash Command) สร้างทุกองค์ประกอบ",
                description: "พิมพ์ /code เพื่อวางโค้ด, /table เพื่อสร้างตาราง หรือ /board เพื่อสร้างกระดานแบ่งงานกลุ่ม",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "nt-search",
                label: "ค้นหาหน้าเอกสารทั้งหมด",
                description: "กระโดดไปยังหน้าใดก็ได้ใน Workspace",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + K", macos: "Cmd + K" },
            },
            ToolCommand {
                id: "nt-code",
                label: "แทรกบล็อกโค้ดอย่างรวดเร็ว",
                description: "พิมพ์ในหน้าเอกสารเพื่อสร้าง Code Block",
                group: CommandGroup::Config,
                command: OsPair { windows: "/code", macos: "/code" },
            },
            ToolCommand {
                id: "nt-dark",
                label: "สลับโหมดมืด/สว่างใน Notion",
                description: "สลับธีมทันทีด้วยคีย์ลัด",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + L", macos: "Cmd + Shift + L" },
            }
        ],
    },
    ITTool {
        id: "blender",
        name: "Blender",
        developer: "Blender Foundation",
        category: ToolCategoryId::DesignDocs,
        category_label: "UI/UX, 3D & Docs",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "โปรแกรมปั้นโมเดล 3D, แอนิเมชัน และสร้าง Asset สำหรับเกม Unity / Unreal / Three.js",
        overview: "Blender คือซอฟต์แวร์ 3D Open Source ระดับอุตสาหกรรมที่ใช้ฟรี 100% นักเรียน IT ใช้ในวิชา Computer Graphics, Game Development และสร้างโมเดล .glb/.gltf ไปแสดงผลบนเว็บไซต์ด้วย Three.js",
        student_use_cases: &["สร้างโมเดล 3D และส่งออกไฟล์ .glb สำหรับเกมและเว็บ 3D (Three.js)", "เรียนพื้นฐาน Modeling, UV Mapping, Lighting และ Rendering ในวิชา Computer Graphics"],
        recommended_addons: &[
            RecommendedAddon { name: "Node Wrangler (Built-in)", detail: "เปิดใช้ใน Preferences > Add-ons เพื่อจัดการ Material Shader ได้เร็วขึ้นมาก" }
        ],
        accent_color: "#E87D0D",
        icon_key: ToolIconKey::Blender,
        docs_url: "https://docs.blender.org/manual/en/latest/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.blender.org/download/",
                installer_label: "Windows Installer (.msi)",
                file_size: "335 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id BlenderFoundation.Blender",
                requirements: "Windows 10/11 64-bit, RAM แนะนำ 16 GB, การ์ดจอแยกจะเรนเดอร์เร็วมาก",
                architecture_note: "อย่าลืมเปิดใช้ GPU Rendering (CUDA/OptiX/HIP) ใน Edit > Preferences > System",
            },
            macos: PlatformDownload {
                url: "https://www.blender.org/download/",
                installer_label: "macOS Apple Silicon / Intel (.dmg)",
                file_size: "345 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask blender",
                requirements: "macOS 12 ขึ้นไป (ชิป Apple Silicon รองรับ Metal GPU Rendering)",
                architecture_note: "เปิดใช้ Metal ใน Preferences > System > Cycles Render Devices เพื่อให้เรนเดอร์ไวขึ้นมาก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["อัปเดตไดรเวอร์การ์ดจอ (NVIDIA/AMD/Intel) ให้เป็นเวอร์ชันล่าสุด"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Blender",
                        detail: "รันตัวติดตั้ง .msi หรือใช้ winget",
                        command: Some("winget install -e --id BlenderFoundation.Blender"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เปิดใช้งาน GPU เร่งความเร็วเรนเดอร์",
                        detail: "เปิดแอป > Edit > Preferences > System > เลือก OptiX (สำหรับ NVIDIA RTX) หรือ CUDA/HIP แล้วติ๊กถูกที่การ์ดจอของคุณ",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["macOS 12 ขึ้นไป"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew หรือ .dmg",
                        detail: "เลือกเวอร์ชัน Apple Silicon (M1–M4) หรือ Intel ให้ตรงเครื่อง",
                        command: Some("brew install --cask blender"),
                        warning: None,
                    },
                    InstallStep {
                        title: "เปิดใช้งาน Metal GPU",
                        detail: "ไปที่ Blender > Settings > System > Cycles Render Devices > เลือกแท็บ Metal แล้วติ๊กถูกชิป Apple GPU",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ส่งออกโมเดล 3D สำหรับเว็บและเกม (.glb)",
                description: "ไปที่ File > Export > glTF 2.0 (.glb/.gltf) ซึ่งเป็นฟอร์แมตมาตรฐานที่เบาและใช้กับ Three.js / Unity ได้ทันที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "bl-grab",
                label: "เลื่อนตำแหน่งวัตถุ (Grab/Move)",
                description: "กด G ตามด้วย X, Y หรือ Z เพื่อล็อกแกน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "G (ตามด้วย X / Y / Z)", macos: "G (ตามด้วย X / Y / Z)" },
            },
            ToolCommand {
                id: "bl-rot",
                label: "หมุนวัตถุ (Rotate)",
                description: "กด R ตามด้วยแกนและองศา เช่น R Z 90",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "R", macos: "R" },
            },
            ToolCommand {
                id: "bl-scale",
                label: "ย่อ-ขยายวัตถุ (Scale)",
                description: "ปรับขนาดโมเดลที่เลือก",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "S", macos: "S" },
            },
            ToolCommand {
                id: "bl-tab",
                label: "สลับ Object Mode / Edit Mode",
                description: "เข้าแก้ไขจุด Vertex / Edge / Face",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Tab", macos: "Tab" },
            }
        ],
    },
    ITTool {
        id: "mysql-server",
        name: "MySQL Community Server",
        developer: "Oracle Corporation",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / GPL Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "เซิร์ฟเวอร์ฐานข้อมูล MySQL แท้สำหรับเชื่อมต่อกับ MySQL Workbench, DBeaver, Spring Boot และ Node.js",
        overview: "MySQL Community Server คือตัวฐานข้อมูลจริงที่ทำงานอยู่เบื้องหลัง (พอร์ต 3306) ต่างจาก MySQL Workbench ที่เป็นเพียงหน้าจอจัดการ เหมาะสำหรับวิชา Database Design, Web Backend และระบบจริงที่ต้องการความเสถียรสูง",
        student_use_cases: &["รันฐานข้อมูล MySQL แท้คู่กับ MySQL Workbench หรือ DBeaver โดยไม่ต้องเปิด XAMPP", "เชื่อมต่อกับโปรเจกต์ Spring Boot (Java), Express/Prisma (Node.js) และ Laravel (PHP)", "ฝึกสร้าง User, กำหนดสิทธิ์ GRANT และสำรองข้อมูลด้วย mysqldump"],
        recommended_addons: &[
            RecommendedAddon { name: "MySQL Workbench", detail: "หน้าจอ GUI สำหรับออกแบบ ER Diagram และเขียนคำสั่ง SQL" },
            RecommendedAddon { name: "DBeaver Community", detail: "โปรแกรมจัดการฐานข้อมูลที่ต่อได้ทั้ง MySQL, PostgreSQL และ SQLite" }
        ],
        accent_color: "#00758F",
        icon_key: ToolIconKey::Mysql,
        docs_url: "https://dev.mysql.com/doc/refman/8.4/en/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://dev.mysql.com/downloads/mysql/",
                installer_label: "MySQL Installer / MSI (64-bit)",
                file_size: "310 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Oracle.MySQL",
                requirements: "Windows 10/11 64-bit · RAM 4 GB+",
                architecture_note: "แนะนำตั้งค่าเป็น Windows Service (MySQL80/MySQL84) เพื่อให้เปิดเครื่องแล้วใช้งานได้ทันที",
            },
            macos: PlatformDownload {
                url: "https://dev.mysql.com/downloads/mysql/",
                installer_label: "macOS DMG / Homebrew",
                file_size: "280 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install mysql",
                requirements: "macOS 13+ · Apple Silicon & Intel",
                architecture_note: "ติดตั้งผ่าน Homebrew จะจัดการ Start/Stop Service ด้วยคำสั่ง brew services ได้ง่ายกว่า",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["ตรวจสอบว่าไม่ได้เปิด MySQL ของ XAMPP ค้างอยู่ (เพื่อไม่ให้พอร์ต 3306 ชนกัน)", "เตรียมรหัสผ่านสำหรับบัญชี root ไว้จดบันทึก"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง MySQL Server ด้วย winget หรือตัวติดตั้ง MSI",
                        detail: "รันคำสั่ง winget ด้านล่าง หรือดาวน์โหลด MySQL Community Server MSI จากเว็บทางการแล้วเลือก Setup Type เป็น Typical",
                        command: Some("winget install -e --id Oracle.MySQL"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: รัน MySQL Configurator เพื่อกำหนดพอร์ตและรหัสผ่าน root",
                        detail: "เปิดโปรแกรม MySQL Configurator จาก Start Menu > เลือก Port 3306 > ตั้งรหัสผ่านบัญชี root > ติ๊ก \"Configure MySQL Server as a Windows Service\" แล้วกด Execute",
                        command: None,
                        warning: Some("จำรหัสผ่าน root ให้แม่น เพราะต้องใช้ตอนเชื่อมต่อจาก MySQL Workbench และโค้ด Backend"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เพิ่มโฟลเดอร์ bin เข้า PATH (เพื่อให้พิมพ์ mysql ใน Terminal ได้)",
                        detail: "เปิด Edit the system environment variables > Environment Variables > Path > เพิ่ม C:\\Program Files\\MySQL\\MySQL Server 8.4\\bin แล้วเปิด PowerShell ใหม่",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("mysql --version"),
                verify_expected: Some("แสดง mysql Ver 8.4.x หรือ 8.0.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "Port 3306 ถูกใช้งานอยู่แล้ว (เชื่อมต่อไม่ได้)",
                        solution: "ปิด MySQL ใน XAMPP Control Panel หรือเปลี่ยนพอร์ตของตัวใดตัวหนึ่งเป็น 3307",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "พิมพ์ mysql แล้วขึ้น not recognized",
                        solution: "ยังไม่ได้เพิ่มโฟลเดอร์ bin ของ MySQL ลงใน System PATH หรือยังไม่ได้ปิดแล้วเปิด PowerShell ใหม่",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง MySQL ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้ง MySQL Community Server เวอร์ชันเสถียร",
                        command: Some("brew install mysql"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิด Service และตั้งรหัสผ่าน root",
                        detail: "สั่งให้ MySQL ทำงานเบื้องหลังอัตโนมัติ แล้วตั้งรหัสผ่านบัญชี root ด้วย mysql_secure_installation",
                        command: Some("brew services start mysql && mysql_secure_installation"),
                        warning: None,
                    }
                ],
                verify_command: Some("mysql -u root -p -e \"SELECT VERSION();\""),
                verify_expected: Some("แสดงเลขเวอร์ชันของ MySQL Server เมื่อใส่รหัสผ่านถูกต้อง"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เข้าสู่ระบบฐานข้อมูลผ่าน Terminal",
                description: "ล็อกอินด้วยบัญชี root เพื่อเริ่มสร้างฐานข้อมูลและตาราง",
                code_snippet: Some(OsPair { windows: "mysql -u root -p", macos: "mysql -u root -p" }),
                tip: None,
            },
            GuideStep {
                title: "สร้างฐานข้อมูลและบัญชีผู้ใช้สำหรับโปรเจกต์",
                description: "แยกบัญชีผู้ใช้สำหรับแต่ละโปรเจกต์แทนการใช้ root โดยตรงเพื่อความปลอดภัย",
                code_snippet: Some(OsPair { windows: "CREATE DATABASE student_db CHARACTER SET utf8mb4;\nCREATE USER 'dev'@'localhost' IDENTIFIED BY 'DevPass123!';\nGRANT ALL PRIVILEGES ON student_db.* TO 'dev'@'localhost';", macos: "CREATE DATABASE student_db CHARACTER SET utf8mb4;\nCREATE USER 'dev'@'localhost' IDENTIFIED BY 'DevPass123!';\nGRANT ALL PRIVILEGES ON student_db.* TO 'dev'@'localhost';" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "mysql-login",
                label: "ล็อกอินเข้า MySQL Shell",
                description: "เชื่อมต่อฐานข้อมูลด้วยบัญชี root",
                group: CommandGroup::Cli,
                command: OsPair { windows: "mysql -u root -p", macos: "mysql -u root -p" },
            },
            ToolCommand {
                id: "mysql-dump",
                label: "สำรองฐานข้อมูลเป็นไฟล์ .sql",
                description: "ส่งออกโครงสร้างและข้อมูลทั้งหมดเพื่อส่งงานหรือย้ายเครื่อง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "mysqldump -u root -p student_db > backup.sql", macos: "mysqldump -u root -p student_db > backup.sql" },
            },
            ToolCommand {
                id: "mysql-service",
                label: "ตรวจสอบสถานะ Service MySQL",
                description: "ดูว่าเซิร์ฟเวอร์ MySQL กำลังทำงานอยู่หรือไม่",
                group: CommandGroup::Config,
                command: OsPair { windows: "Get-Service MySQL*", macos: "brew services list | grep mysql" },
            }
        ],
    },
    ITTool {
        id: "sqlite-browser",
        name: "DB Browser for SQLite",
        developer: "DB4S Contributors",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมเปิดดู แก้ไข และรัน SQL บนไฟล์ฐานข้อมูล .sqlite / .db แบบเบา ไม่ต้องลง Server",
        overview: "DB Browser for SQLite (DB4S) ช่วยให้นักเรียนเปิดไฟล์ฐานข้อมูล SQLite ที่สร้างจาก Python, Flutter, Android, Electron หรือ Prisma เพื่อตรวจดูข้อมูล แก้ไขแถว และนำเข้าไฟล์ CSV ได้ทันที",
        student_use_cases: &["ตรวจสอบข้อมูลในไฟล์ .db ของโปรเจกต์ Python (sqlite3 / Django / Flask)", "เปิดดูฐานข้อมูลออฟไลน์ของแอปมือถือ Flutter / Android", "นำเข้าไฟล์ Excel/CSV มาฝึกเขียนคำสั่ง SELECT, JOIN และ GROUP BY"],
        recommended_addons: &[
            RecommendedAddon { name: "SQLite3 CLI", detail: "คำสั่ง sqlite3 ใน Terminal สำหรับสคริปต์อัตโนมัติ" }
        ],
        accent_color: "#003B57",
        icon_key: ToolIconKey::Sqlite,
        docs_url: "https://sqlitebrowser.org/dl/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://sqlitebrowser.org/dl/",
                installer_label: "Windows Installer (.msi)",
                file_size: "18 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id DBBrowserForSQLite.DBBrowserForSQLite",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "ขนาดเล็กมาก เปิดใช้งานได้ทันที ไม่ต้องรัน Service เบื้องหลัง",
            },
            macos: PlatformDownload {
                url: "https://sqlitebrowser.org/dl/",
                installer_label: "macOS Universal DMG / Homebrew",
                file_size: "26 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask db-browser-for-sqlite",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "รองรับทั้งชิป Apple Silicon และ Intel ในตัวเดียว",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ไม่มีเงื่อนไขเพิ่มเติม"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน winget หรือไฟล์ MSI",
                        detail: "รันคำสั่ง winget หรือดับเบิลคลิกไฟล์ติดตั้งแล้วกด Next จนเสร็จ",
                        command: Some("winget install -e --id DBBrowserForSQLite.DBBrowserForSQLite"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว หรือดาวน์โหลดไฟล์ .dmg"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications",
                        command: Some("brew install --cask db-browser-for-sqlite"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เปิดหรือสร้างไฟล์ฐานข้อมูล .db",
                description: "กดปุ่ม \"New Database\" เพื่อสร้างไฟล์ใหม่ หรือลากไฟล์ .sqlite / .db มาวางในหน้าต่างโปรแกรมได้ทันที",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "กด Write Changes ทุกครั้งหลังแก้ไขข้อมูล",
                description: "เมื่อเพิ่ม/แก้ไขข้อมูลในแท็บ Browse Data อย่าลืมกดปุ่ม \"Write Changes\" ด้านบนเพื่อบันทึกลงไฟล์จริง",
                code_snippet: None,
                tip: Some("หากไม่กด Write Changes โปรแกรมภาษา Python หรือ Node.js จะยังมองไม่เห็นข้อมูลที่แก้ไว้"),
            }
        ],
        commands: &[
            ToolCommand {
                id: "sqlite-exec",
                label: "รันคำสั่ง SQL ในแท็บ Execute SQL",
                description: "คีย์ลัดสำหรับรันคำสั่ง SQL ที่เขียนไว้ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Enter (หรือ F5)", macos: "Cmd + Enter (หรือ F5)" },
            },
            ToolCommand {
                id: "sqlite-save",
                label: "บันทึกการเปลี่ยนแปลงลงไฟล์ (Write Changes)",
                description: "บันทึกข้อมูลที่แก้ไขในหน้าจอ GUI ลงไฟล์ฐานข้อมูลจริง",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + S", macos: "Cmd + S" },
            }
        ],
    },
    ITTool {
        id: "laragon",
        name: "Laragon",
        developer: "Le Ngoc Khoa (Laragon)",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี (เวอร์ชันเริ่มต้น / Education)",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ตัวจำลองเซิร์ฟเวอร์ครบชุดสำหรับ Windows (PHP, MySQL, Nginx/Apache, Node.js) เบา เร็ว และไม่ค่อยชนพอร์ตแทน XAMPP",
        overview: "Laragon เป็นสภาพแวดล้อมพัฒนาเว็บฝั่ง Windows ที่ได้รับความนิยมสูงมากในกลุ่มนักพัฒนา PHP/Laravel และนักศึกษา IT เพราะกินแรมน้อยมาก สร้างโดเมนจำลอง (.test) ให้อัตโนมัติ และสลับเวอร์ชัน PHP/MySQL ได้ง่ายกว่า XAMPP",
        student_use_cases: &["รันโปรเจกต์ PHP, Laravel และ WordPress ด้วย URL สวยๆ เช่น http://myproject.test", "ใช้แทน XAMPP เมื่อเจอปัญหาพอร์ต Apache/MySQL ชนบ่อยบน Windows", "เปิดใช้งาน SSL (HTTPS) จำลองในเครื่องภายใน 1 คลิก"],
        recommended_addons: &[
            RecommendedAddon { name: "HeidiSQL (ติดมากับ Laragon)", detail: "กดปุ่ม Database ใน Laragon เพื่อเปิดจัดการ MySQL ได้ทันที" },
            RecommendedAddon { name: "Laravel Herd (หากใช้ macOS)", detail: "ฝั่ง macOS เลือกใช้ Laravel Herd ที่แยกอยู่ในแค็ตตาล็อกแทนได้ทันที" }
        ],
        accent_color: "#0E83CD",
        icon_key: ToolIconKey::Laragon,
        docs_url: "https://laragon.org/docs/",
        manual_download_only: false,
        supported_os: Some(&[PlatformOS::Windows]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://laragon.org/download/",
                installer_label: "Laragon Full Installer (.exe)",
                file_size: "175 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id LeNgocKhoa.Laragon",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "แนะนำติดตั้งไว้ที่ C:\\laragon (หลีกเลี่ยงโฟลเดอร์ที่มีช่องว่างหรือภาษาไทย)",
            },
            macos: PlatformDownload {
                url: "https://laragon.org/download/",
                installer_label: "รองรับเฉพาะ Windows (macOS ใช้ Laravel Herd แทน)",
                file_size: "Windows Only",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://laragon.org/download/\"",
                requirements: "รองรับเฉพาะ Windows 10/11",
                architecture_note: "Laragon พัฒนาสำหรับ Windows เท่านั้น — ฝั่ง macOS ให้เลือกใช้ \"Laravel Herd\" ที่แยกอยู่ในแค็ตตาล็อกแทน",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "4 นาที",
                prerequisites: &["ปิด Apache/MySQL ของ XAMPP ก่อนเพื่อไม่ให้พอร์ต 80/3306 ชนกัน"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Laragon ลงที่ C:\\laragon",
                        detail: "รันคำสั่ง winget หรือดาวน์โหลดตัวติดตั้ง Full Edition แล้วเลือกติ๊ก \"Auto virtual hosts\" เพื่อให้สร้างโดเมน .test อัตโนมัติ",
                        command: Some("winget install -e --id LeNgocKhoa.Laragon"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: กดปุ่ม Start All และทดสอบเปิดเว็บ",
                        detail: "เปิดโปรแกรม Laragon > กดปุ่ม Start All (กด Allow Firewall เมื่อ Windows ถาม) จากนั้นนำโฟลเดอร์โปรเจกต์ไปวางใน C:\\laragon\\www\\",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("php -v"),
                verify_expected: Some("แสดง PHP 8.x เมื่อเปิดผ่าน Terminal ใน Laragon"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["Laragon รองรับเฉพาะระบบปฏิบัติการ Windows"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ macOS",
                        detail: "Laragon ไม่มีเวอร์ชันสำหรับ macOS กรุณาเลือกติดตั้ง \"Laravel Herd\" ที่แยกอยู่ในหมวด Database & Backend แทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างโปรเจกต์ใหม่อย่างรวดเร็วด้วย Quick app",
                description: "คลิกขวาที่หน้าต่าง Laragon > Quick app > เลือก Laravel, WordPress หรือ Blank Project ระบบจะสร้างโฟลเดอร์ ฐานข้อมูล และลิงก์ .test ให้เสร็จสรรพ",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "เปิด Terminal ที่มี PHP, Composer และ Node.js พร้อมใช้",
                description: "กดปุ่ม Terminal บนหน้าต่าง Laragon เพื่อใช้งานคำสั่ง php, composer และ mysql โดยไม่ต้องตั้งค่า PATH เอง",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "laragon-www",
                label: "เปิดโฟลเดอร์เก็บเว็บ (Document Root)",
                description: "โฟลเดอร์สำหรับวางโค้ด PHP/Web เพื่อรันผ่านโดเมน .test",
                group: CommandGroup::Config,
                command: OsPair { windows: "explorer C:\\laragon\\www", macos: "explorer C:\\laragon\\www (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "laragon-php-ver",
                label: "เช็กเวอร์ชัน PHP และ Composer",
                description: "ตรวจสอบเวอร์ชัน PHP และตัวจัดการแพ็กเกจที่พร้อมใช้งาน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "php -v && composer -V", macos: "php -v && composer -V" },
            }
        ],
    },
    ITTool {
        id: "laravel-herd",
        name: "Laravel Herd",
        developer: "Beyond Code & Laravel",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี (มีแพ็กเกจ Pro เพิ่มเติม)",
        install_complexity: InstallComplexity::Easy,
        short_desc: "สภาพแวดล้อมพัฒนา PHP และ Laravel แบบ Native ที่เร็วที่สุด รองรับโดเมน .test อัตโนมัติทั้ง Windows และ macOS",
        overview: "Laravel Herd รวม PHP หลายเวอร์ชัน, Composer, Nginx และ Laravel CLI ไว้ในแอปเดียวที่เปิดแล้วใช้ได้ทันที ไม่ต้องตั้งค่าพอร์ตหรือ Virtual Host เอง พร้อมรองรับสลับเวอร์ชัน PHP ต่อโปรเจกต์ได้ในคลิกเดียว",
        student_use_cases: &["พัฒนาเว็บแอปพลิเคชันด้วย PHP และ Laravel พร้อมโดเมน http://project.test อัตโนมัติ", "สลับเวอร์ชัน PHP 8.2 / 8.3 / 8.4 ได้ทันทีโดยไม่ชนกับโปรเจกต์วิชาอื่น", "ใช้งาน PHP และ Composer ใน Terminal ได้ทันทีหลังติดตั้งโดยไม่ต้องตั้ง PATH เอง"],
        recommended_addons: &[
            RecommendedAddon { name: "DBeaver Community / TablePlus", detail: "ใช้คู่กับ Herd เพื่อเชื่อมต่อและดูข้อมูลใน SQLite / MySQL / PostgreSQL" }
        ],
        accent_color: "#FF2D20",
        icon_key: ToolIconKey::Laravel,
        docs_url: "https://herd.laravel.com/docs",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://herd.laravel.com/windows",
                installer_label: "Laravel Herd Windows Installer (.exe)",
                file_size: "98 MB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://herd.laravel.com/windows\"",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "ดาวน์โหลดตัวติดตั้งทางการ (.exe) จาก herd.laravel.com/windows แล้วกดติดตั้งได้ทันที",
            },
            macos: PlatformDownload {
                url: "https://herd.laravel.com/",
                installer_label: "Laravel Herd macOS DMG / Homebrew Cask",
                file_size: "95 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask herd",
                requirements: "macOS 13+ · Apple Silicon & Intel",
                architecture_note: "เป็นเครื่องมือพัฒนา PHP/Laravel ที่เร็วและเสถียรที่สุดบน macOS",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3 นาที",
                prerequisites: &["ปิด Apache/Nginx ที่ใช้พอร์ต 80 อยู่ก่อน"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดและติดตั้ง Laravel Herd สำหรับ Windows",
                        detail: "เปิดเว็บ herd.laravel.com/windows แล้วดาวน์โหลดไฟล์ .exe มาติดตั้ง เมื่อเปิดแอปครั้งแรก Herd จะตั้งค่า PHP, Composer และ Nginx ให้ครบอัตโนมัติ",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: วางโปรเจกต์ในโฟลเดอร์ Herd และเปิดเว็บ .test",
                        detail: "นำโฟลเดอร์โปรเจกต์ไปวางใน %USERPROFILE%\\Herd แล้วเปิดเบราว์เซอร์ไปที่ http://<ชื่อโฟลเดอร์>.test",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("herd --version && php -v"),
                verify_expected: Some("แสดงเวอร์ชัน Herd และ PHP 8.x"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Laravel Herd ผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างแล้วเปิดแอป Herd เพื่อเปิดใช้งาน PHP, Composer และโดเมน .test อัตโนมัติ",
                        command: Some("brew install --cask herd"),
                        warning: None,
                    }
                ],
                verify_command: Some("herd --version && php -v"),
                verify_expected: Some("แสดงเวอร์ชัน Herd และ PHP 8.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างโปรเจกต์ Laravel ใหม่ภายในไม่กี่วินาที",
                description: "เข้าไปที่โฟลเดอร์ Herd แล้วใช้คำสั่ง laravel new เพื่อขึ้นโครงโปรเจกต์พร้อมเปิดดูที่ http://my-app.test ได้ทันที",
                code_snippet: Some(OsPair { windows: "cd $env:USERPROFILE\\Herd && laravel new my-app", macos: "cd ~/Herd && laravel new my-app" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "herd-park",
                label: "เพิ่มโฟลเดอร์ปัจจุบันให้รองรับโดเมน .test",
                description: "ทุกโฟลเดอร์ย่อยในตำแหน่งนี้จะเข้าผ่าน http://<folder>.test ได้ทันที",
                group: CommandGroup::Cli,
                command: OsPair { windows: "herd park", macos: "herd park" },
            },
            ToolCommand {
                id: "herd-php",
                label: "เช็กเวอร์ชัน PHP และรายชื่อไซต์ทั้งหมด",
                description: "ตรวจสอบเวอร์ชัน PHP ที่กำลังใช้งานและโดเมน .test ทั้งหมด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "herd parked && php -v", macos: "herd parked && php -v" },
            }
        ],
    },
    ITTool {
        id: "cpp-gcc",
        name: "C / C++ (MSYS2 MinGW-w64 / GCC)",
        developer: "MSYS2 & GNU Project",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "คอมไพเลอร์ภาษา C และ C++ มาตรฐาน (gcc, g++, gdb) สำหรับวิชาพื้นฐาน Programming และ Data Structures",
        overview: "นักศึกษา IT และวิทยาการคอมพิวเตอร์ปี 1 เกือบทุกสถาบันต้องเรียนเขียนโปรแกรมภาษา C/C++ ด้วย GCC หรือ Clang โดยบน Windows แนะนำติดตั้งผ่าน MSYS2 (UCRT64) ซึ่งเป็นวิธีทางการที่ VS Code แนะนำอย่างเป็นทางการ",
        student_use_cases: &["คอมไพล์และรันโค้ดวิชา Computer Programming (ภาษา C) และ Data Structures (C++)", "ใช้คู่กับ VS Code และส่วนขยาย C/C++ เพื่อกด Debug ดูค่าตัวแปรและ Pointer ทีละบรรทัด", "ฝึกโจทย์ Competitive Programming (POSN / LeetCode / Codeforces) ด้วย g++ มาตรฐาน C++20"],
        recommended_addons: &[
            RecommendedAddon { name: "C/C++ Extension Pack (VS Code)", detail: "ช่วยให้ VS Code เติมโค้ด ตรวจ Error และสั่ง Debug ด้วย gdb ได้อัตโนมัติ" },
            RecommendedAddon { name: "Code Runner (VS Code)", detail: "กดปุ่ม Play มุมขวาบนเพื่อคอมไพล์และรันไฟล์ C/C++ อย่างรวดเร็ว" }
        ],
        accent_color: "#00599C",
        icon_key: ToolIconKey::Cplusplus,
        docs_url: "https://code.visualstudio.com/docs/cpp/config-mingw",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.msys2.org/",
                installer_label: "MSYS2 Installer (.exe)",
                file_size: "95 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id MSYS2.MSYS2",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "หลังลง MSYS2 ต้องรันคำสั่ง pacman เพื่อติดตั้งแพ็กเกจ gcc/g++ และเพิ่ม C:\\msys64\\ucrt64\\bin เข้า PATH",
            },
            macos: PlatformDownload {
                url: "https://developer.apple.com/xcode/resources/",
                installer_label: "Xcode Command Line Tools / Homebrew GCC",
                file_size: "450 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install gcc",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "macOS มี clang++ จาก xcode-select --install หรือจะลง GNU GCC เพิ่มผ่าน Homebrew ก็ได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "8–12 นาที",
                prerequisites: &["เชื่อมต่ออินเทอร์เน็ตสำหรับโหลดแพ็กเกจ toolchain ผ่าน pacman"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง MSYS2",
                        detail: "รันคำสั่ง winget หรือดาวน์โหลดตัวติดตั้งจาก msys2.org แล้วติดตั้งไว้ที่ C:\\msys64",
                        command: Some("winget install -e --id MSYS2.MSYS2"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้ง MinGW-w64 GCC/G++ และ GDB ภายในหน้าต่าง MSYS2 UCRT64",
                        detail: "เปิดโปรแกรม \"MSYS2 UCRT64\" จาก Start Menu แล้ววางคำสั่งด้านล่าง กด Enter ยืนยัน (กด Y เมื่อถาม)",
                        command: Some("pacman -S --needed base-devel mingw-w64-ucrt-x86_64-toolchain"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เพิ่ม C:\\msys64\\ucrt64\\bin เข้า Windows PATH",
                        detail: "ค้นหา \"Edit environment variables for your account\" > เลือก Path > Edit > New > พิมพ์ C:\\msys64\\ucrt64\\bin แล้วกด OK จากนั้นปิดแล้วเปิด PowerShell / VS Code ใหม่",
                        command: None,
                        warning: Some("หากลืมเพิ่ม PATH พิมพ์ g++ ใน VS Code จะขึ้นว่าไม่พบคำสั่ง"),
                    }
                ],
                verify_command: Some("g++ --version && gcc --version"),
                verify_expected: Some("แสดง g++ (Rev..., Built by MSYS2 project) 14.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "ไฟล์โค้ด .exe รันแล้วหน้าต่างดำปิดหายไปทันที",
                        solution: "ให้รันผ่าน Terminal ของ VS Code (./main.exe) แทนการดับเบิลคลิกไฟล์ .exe โดยตรง",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5 นาที",
                prerequisites: &["มีสิทธิ์ผู้ดูแลระบบบน macOS"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Xcode Command Line Tools (ได้ทั้ง clang, clang++, make)",
                        detail: "เปิด Terminal แล้วรันคำสั่งด้านล่างเพื่อดาวน์โหลดคอมไพเลอร์มาตรฐานของ macOS",
                        command: Some("xcode-select --install"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2 (ทางเลือก): ติดตั้ง GNU GCC เพิ่มเติมผ่าน Homebrew",
                        detail: "หากวิชาเรียนต้องการฟีเจอร์เฉพาะของ GNU g++ (เช่น bits/stdc++.h) ให้ติดตั้ง gcc ผ่าน Homebrew",
                        command: Some("brew install gcc"),
                        warning: None,
                    }
                ],
                verify_command: Some("clang++ --version"),
                verify_expected: Some("แสดง Apple clang version ..."),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "คอมไพล์และรันโปรแกรมภาษา C++ แรกของคุณ",
                description: "สร้างไฟล์ main.cpp แล้วสั่งคอมไพล์เป็นไฟล์รันด้วย g++ พร้อมเปิดการแจ้งเตือนจุดผิดพลาด (-Wall)",
                code_snippet: Some(OsPair { windows: "g++ -std=c++20 -Wall main.cpp -o main.exe && .\\main.exe", macos: "clang++ -std=c++20 -Wall main.cpp -o main && ./main" }),
                tip: None,
            },
            GuideStep {
                title: "คอมไพล์ภาษา C ด้วย gcc",
                description: "สำหรับวิชาภาษา C พื้นฐาน ให้ใช้คำสั่ง gcc แทน g++",
                code_snippet: Some(OsPair { windows: "gcc -Wall hello.c -o hello.exe && .\\hello.exe", macos: "clang -Wall hello.c -o hello && ./hello" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "cpp-compile",
                label: "คอมไพล์ C++ (มาตรฐาน C++20)",
                description: "คอมไพล์ไฟล์โค้ด C++ พร้อมเปิดคำเตือนโค้ดทั้งหมด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "g++ -std=c++20 -Wall main.cpp -o main.exe", macos: "clang++ -std=c++20 -Wall main.cpp -o main" },
            },
            ToolCommand {
                id: "cpp-debug",
                label: "คอมไพล์พร้อมข้อมูล Debug (-g)",
                description: "ใส่ Debug Symbols เพื่อใช้ร่วมกับ gdb หรือ VS Code Debugger",
                group: CommandGroup::Cli,
                command: OsPair { windows: "g++ -g main.cpp -o main.exe && gdb .\\main.exe", macos: "clang++ -g main.cpp -o main && lldb ./main" },
            }
        ],
    },
    ITTool {
        id: "dotnet-sdk",
        name: ".NET SDK (C#)",
        developer: "Microsoft",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / MIT Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "ชุดพัฒนาภาษา C# และ .NET สำหรับวิชา OOP, เว็บ ASP.NET Core และงานสร้างเกมด้วย Unity",
        overview: ".NET SDK (เวอร์ชัน LTS) รวมทั้ง Runtime และ CLI สำหรับสร้าง รัน และทดสอบโปรเจกต์ภาษา C# ได้ครบทั้งบน Windows และ macOS ใช้งานได้ดีทั้งกับ VS Code และ Visual Studio Community",
        student_use_cases: &["เรียนวิชา Object-Oriented Programming (OOP) ด้วยภาษา C#", "สร้าง REST API และเว็บแอปพลิเคชันด้วย ASP.NET Core", "เขียนสคริปต์ C# และเชื่อมต่อเครื่องมือสำหรับสร้างเกมบน Unity"],
        recommended_addons: &[
            RecommendedAddon { name: "C# Dev Kit (VS Code)", detail: "เติมโค้ด รัน Test และจัดการ Solution C# บน VS Code ได้สะดวก" },
            RecommendedAddon { name: "Visual Studio Community", detail: "IDE เต็มรูปแบบสำหรับ Windows Forms, WPF และ ASP.NET" }
        ],
        accent_color: "#512BD4",
        icon_key: ToolIconKey::Dotnet,
        docs_url: "https://learn.microsoft.com/en-us/dotnet/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://dotnet.microsoft.com/en-us/download",
                installer_label: ".NET 8 LTS SDK Installer (.exe)",
                file_size: "215 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Microsoft.DotNet.SDK.8",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "รองรับ x64 และ ARM64 ติดตั้งแล้วเรียกคำสั่ง dotnet ใน Terminal ได้ทันที",
            },
            macos: PlatformDownload {
                url: "https://dotnet.microsoft.com/en-us/download",
                installer_label: "macOS PKG / Homebrew Cask",
                file_size: "210 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask dotnet-sdk",
                requirements: "macOS 13+ · Apple Silicon & Intel",
                architecture_note: "Homebrew จะเลือกชุด SDK ที่ตรงกับชิป Apple Silicon หรือ Intel ให้อัตโนมัติ",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–4 นาที",
                prerequisites: &["ไม่มีเงื่อนไขเพิ่มเติม"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง .NET 8 LTS SDK",
                        detail: "รันคำสั่ง winget ด้านล่างแล้วปิด-เปิด Terminal ใหม่",
                        command: Some("winget install -e --id Microsoft.DotNet.SDK.8"),
                        warning: None,
                    }
                ],
                verify_command: Some("dotnet --version"),
                verify_expected: Some("แสดง 8.0.xxx หรือสูงกว่า"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–4 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง .NET SDK ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างแล้วเปิด Terminal ใหม่เพื่อตรวจสอบเวอร์ชัน",
                        command: Some("brew install --cask dotnet-sdk"),
                        warning: None,
                    }
                ],
                verify_command: Some("dotnet --version"),
                verify_expected: Some("แสดง 8.0.xxx หรือ 9.0.xxx"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างและรันโปรเจกต์ C# แรกใน 2 คำสั่ง",
                description: "สร้างแอป Console ด้วย dotnet CLI แล้วสั่งรันได้ทันที",
                code_snippet: Some(OsPair { windows: "dotnet new console -n HelloCSharp && cd HelloCSharp && dotnet run", macos: "dotnet new console -n HelloCSharp && cd HelloCSharp && dotnet run" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "dotnet-new",
                label: "สร้างโปรเจกต์เว็บ API (ASP.NET Core)",
                description: "ขึ้นโครงสร้าง Web API ภาษา C# พร้อมรัน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "dotnet new webapi -n MyApi", macos: "dotnet new webapi -n MyApi" },
            },
            ToolCommand {
                id: "dotnet-watch",
                label: "รันแบบ Hot Reload (dotnet watch)",
                description: "รีโหลดแอปอัตโนมัติทุกครั้งที่แก้โค้ดและกด Save",
                group: CommandGroup::Cli,
                command: OsPair { windows: "dotnet watch run", macos: "dotnet watch run" },
            }
        ],
    },
    ITTool {
        id: "visual-studio",
        name: "Visual Studio Community",
        developer: "Microsoft",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรีสำหรับนักเรียนและบุคคลทั่วไป",
        install_complexity: InstallComplexity::Complex,
        short_desc: "IDE ระดับโปรบน Windows สำหรับพัฒนา C#, C++, Windows Forms, ASP.NET และทำเกม Unity (แยกกับ VS Code)",
        overview: "Visual Studio Community เป็น IDE เต็มรูปแบบสำหรับ Windows (ต่างจาก Visual Studio Code ที่เป็น Editor น้ำหนักเบา) มีตัวออกแบบหน้าจอแบบลากวาง (WinForms/WPF), Debugger เชิงลึก และคอมไพเลอร์ C++/C# ในตัว",
        student_use_cases: &["สร้างแอปหน้าต่าง Windows Forms / WPF ส่งอาจารย์วิชา C# Programming", "พัฒนาและ Debug โปรเจกต์ภาษา C/C++ ขนาดใหญ่และเกม Unity / Unreal Engine", "พัฒนาเว็บองค์กรด้วย ASP.NET Core พร้อมเชื่อมต่อ SQL Server ในหน้าจอเดียว"],
        recommended_addons: &[
            RecommendedAddon { name: "Workload: .NET desktop development", detail: "ติ๊กเลือกใน Visual Studio Installer เพื่อสร้างแอป C# WinForms/WPF" },
            RecommendedAddon { name: "Workload: Desktop development with C++", detail: "ติ๊กเลือกหากเรียนภาษา C++ หรือพัฒนาเกม Unreal Engine" }
        ],
        accent_color: "#5C2D91",
        icon_key: ToolIconKey::Visualstudio,
        docs_url: "https://learn.microsoft.com/en-us/visualstudio/",
        manual_download_only: false,
        supported_os: Some(&[PlatformOS::Windows]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://visualstudio.microsoft.com/vs/community/",
                installer_label: "Visual Studio 2022 Community Installer (.exe)",
                file_size: "4.5 GB+ (ตาม Workload)",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Microsoft.VisualStudio.2022.Community",
                requirements: "Windows 10/11 64-bit · RAM 8–16 GB · พื้นที่ว่าง 15 GB+",
                architecture_note: "ต้องเลือก Workload ที่ต้องการในหน้า Visual Studio Installer (อย่าติ๊กทุกอันเพราะกินพื้นที่มาก)",
            },
            macos: PlatformDownload {
                url: "https://visualstudio.microsoft.com/vs/community/",
                installer_label: "รองรับเฉพาะ Windows (macOS ใช้ JetBrains Rider แทน)",
                file_size: "Windows Only",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://visualstudio.microsoft.com/vs/community/\"",
                requirements: "รองรับเฉพาะ Windows 10/11",
                architecture_note: "Microsoft ยุติ Visual Studio for Mac แล้ว — ฝั่ง macOS เลือกติดตั้ง \"JetBrains Rider\" ที่แยกอยู่ในแค็ตตาล็อกแทนได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–25 นาที",
                prerequisites: &["พื้นที่ว่างในไดรฟ์ C: อย่างน้อย 15–20 GB", "อินเทอร์เน็ตความเร็วสูง"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดและเปิด Visual Studio Installer",
                        detail: "รันคำสั่ง winget หรือเปิดไฟล์ติดตั้งจากเว็บไซต์ทางการ รอหน้าต่างเลือก Workloads ปรากฏขึ้น",
                        command: Some("winget install -e --id Microsoft.VisualStudio.2022.Community"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เลือกเฉพาะ Workload ที่เรียนจริง",
                        detail: "ติ๊กเลือก \".NET desktop development\" (สำหรับ C# WinForms) และ/หรือ \"Desktop development with C++\" แล้วกด Install",
                        command: None,
                        warning: Some("หลีกเลี่ยงการติ๊กครบทุกช่อง เพราะขนาดติดตั้งจะพุ่งเกิน 50 GB"),
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["Visual Studio Community รองรับเฉพาะระบบปฏิบัติการ Windows"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ macOS",
                        detail: "Visual Studio for Mac ถูกยุติการพัฒนาแล้ว กรุณาเลือกติดตั้ง \"JetBrains Rider\" ที่แยกอยู่ในหมวด Code & IDE แทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างโปรเจกต์ใหม่แบบมีหน้าต่าง GUI",
                description: "เปิด Visual Studio > Create a new project > ค้นหา \"Windows Forms App\" (C#) เพื่อเริ่มออกแบบหน้าจอแบบลากวางปุ่มและกล่องข้อความ",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ตั้ง Breakpoint เพื่อไล่หาบั๊กทีละบรรทัด",
                description: "คลิกหน้าเลขบรรทัดให้ขึ้นจุดสีแดงแล้วกด F5 เพื่อรันโปรแกรมแบบ Debug และส่องค่าตัวแปรแบบเรียลไทม์",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "vs-debug",
                label: "เริ่มรันพร้อม Debug",
                description: "คอมไพล์และรันโปรเจกต์พร้อมหยุดตาม Breakpoint",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "F5", macos: "F5 (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "vs-format",
                label: "จัดหน้าโค้ดอัตโนมัติทั้งไฟล์",
                description: "จัดย่อหน้าและช่องว่างให้เป็นระเบียบทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + K, Ctrl + D", macos: "Ctrl + K, Ctrl + D (เฉพาะ Windows)" },
            }
        ],
    },
    ITTool {
        id: "rider",
        name: "JetBrains Rider",
        developer: "JetBrains",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรีสำหรับนักศึกษาและงาน Non-Commercial",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "IDE ข้ามแพลตฟอร์มระดับโปรสำหรับพัฒนา C#, .NET, ASP.NET Core และเกม Unity / Unreal Engine ทั้ง Windows และ macOS",
        overview: "JetBrains Rider คือ .NET IDE ความเร็วสูงที่ทำงานได้เหมือนกันทั้งบน Windows และ macOS มีฟีเจอร์ Refactor โค้ดอัจฉริยะ, Debugger ในตัว และรองรับโปรเจกต์ Unity / Godot / ASP.NET Core อย่างสมบูรณ์ พร้อมสิทธิ์ใช้งานฟรีสำหรับนักศึกษาและงานที่ไม่แสวงหากำไร",
        student_use_cases: &["พัฒนาโปรเจกต์ภาษา C# และ ASP.NET Core บน macOS หรือ Windows ด้วยความเร็วสูง", "เขียนสคริปต์ C# และ Debug เกม Unity / Unreal Engine ได้แม่นยำพร้อมแนะนำ Best Practice", "ใช้เครื่องมือ Refactor และ Unit Test Runner แบบครบวงจรในหน้าต่างเดียว"],
        recommended_addons: &[
            RecommendedAddon { name: ".NET SDK (C#)", detail: "ติดตั้ง .NET SDK ควบคู่เพื่อให้คอมไพล์และรันโปรเจกต์ C# ใน Rider ได้ทันที" }
        ],
        accent_color: "#C90F5E",
        icon_key: ToolIconKey::Rider,
        docs_url: "https://www.jetbrains.com/help/rider/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.jetbrains.com/rider/download/",
                installer_label: "JetBrains Rider Windows Installer (.exe)",
                file_size: "950 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id JetBrains.Rider",
                requirements: "Windows 10/11 64-bit · RAM 8 GB+ · .NET SDK",
                architecture_note: "ใช้งานฟรีสำหรับงานเรียนและ Non-Commercial หรือสมัคร JetBrains Student License ฟรีด้วยอีเมลสถาบัน",
            },
            macos: PlatformDownload {
                url: "https://www.jetbrains.com/rider/download/",
                installer_label: "JetBrains Rider macOS DMG / Homebrew Cask",
                file_size: "980 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask rider",
                requirements: "macOS 13+ · Apple Silicon & Intel · .NET SDK",
                architecture_note: "เป็นตัวเลือกอันดับหนึ่งแทน Visual Studio for Mac สำหรับพัฒนา C#/.NET และ Unity บน macOS",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["ติดตั้ง .NET SDK (C#) แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง JetBrains Rider ผ่าน winget หรือเว็บไซต์ทางการ",
                        detail: "รันคำสั่งด้านล่างแล้วเปิด Rider เลือกลงชื่อเข้าใช้ด้วยบัญชี JetBrains (เลือกสิทธิ์ Non-Commercial / Student ฟรี)",
                        command: Some("winget install -e --id JetBrains.Rider"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["ติดตั้ง .NET SDK แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง JetBrains Rider ผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications และเปิดใช้งานสิทธิ์ฟรีสำหรับนักเรียน/Non-Commercial",
                        command: Some("brew install --cask rider"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ค้นหาทุกไฟล์ คลาส และคำสั่งด้วย Search Everywhere",
                description: "กดปุ่ม Shift สองครั้งติดกันเพื่อค้นหาไฟล์ เมธอด หรือการตั้งค่าได้จากทุกจุดในโปรเจกต์",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "จัดรูปโค้ดและตรวจ Refactor อัตโนมัติ",
                description: "กด Alt + Enter บนจุดที่ Rider ขีดเส้นเตือนเพื่อแก้ปัญหาหรือ Refactor โค้ดให้สะอาดขึ้นทันที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "rider-search",
                label: "ค้นหาทุกอย่างในโปรเจกต์ (Search Everywhere)",
                description: "เปิดหน้าต่างค้นหาไฟล์ คลาส เมธอด และคำสั่งทั้งหมด",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Shift + Shift", macos: "Shift + Shift" },
            },
            ToolCommand {
                id: "rider-format",
                label: "จัดหน้าโค้ดอัตโนมัติ (Reformat Code)",
                description: "จัดย่อหน้าและสไตล์โค้ด C# ให้เป็นระเบียบทั้งไฟล์",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + L", macos: "Cmd + Option + L" },
            },
            ToolCommand {
                id: "rider-debug",
                label: "รันโปรเจกต์พร้อม Debugger",
                description: "เริ่มรันและหยุดตาม Breakpoint ที่ตั้งไว้",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + Shift + F9", macos: "Cmd + D" },
            }
        ],
    },
    ITTool {
        id: "cisco-packet-tracer",
        name: "Cisco Packet Tracer",
        developer: "Cisco Networking Academy",
        category: ToolCategoryId::NetworkSecurity,
        category_label: "Network & Cybersecurity",
        license: "ฟรี (ลงทะเบียนบัญชี Cisco NetAcad ฟรี)",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "โปรแกรมจำลองเครือข่าย Router, Switch, VLAN, Routing และ IoT ตัวหลักของวิชา Computer Network",
        overview: "Cisco Packet Tracer คือโปรแกรมจำลองระบบเครือข่ายมาตรฐานที่เกือบทุกสถาบันใช้เรียนวิชา Computer Networks และเตรียมสอบ CCNA ช่วยให้นักเรียนฝึกต่อสาย LAN, ตั้งค่า VLAN, OSPF, DHCP และพิมพ์คำสั่ง Cisco IOS โดยไม่ต้องมีอุปกรณ์จริง",
        student_use_cases: &["ออกแบบและจำลองเครือข่ายองค์กร (Router, Switch, PC, Server, Wi-Fi)", "ฝึกตั้งค่า VLAN, Trunking, Inter-VLAN Routing, RIP/OSPF และ ACL", "ดูการเดินทางของแพ็กเก็ตใน Simulation Mode เพื่อเข้าใจ TCP/IP, ARP และ ICMP"],
        recommended_addons: &[
            RecommendedAddon { name: "บัญชี Cisco Skills for All / NetAcad", detail: "ต้องใช้ล็อกอินครั้งแรกเมื่อเปิดโปรแกรม (สมัครฟรีด้วยอีเมลปกติหรืออีเมลสถาบัน)" }
        ],
        accent_color: "#1BA0D7",
        icon_key: ToolIconKey::Cisco,
        docs_url: "https://www.netacad.com/resources/lab-downloads",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.netacad.com/resources/lab-downloads",
                installer_label: "Official Portal Download (.exe 64-bit)",
                file_size: "235 MB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://www.netacad.com/resources/lab-downloads\"",
                requirements: "Windows 10/11 64-bit · RAM 4 GB+",
                architecture_note: "Cisco กำหนดให้ดาวน์โหลดผ่านเว็บ NetAcad (ล็อกอินฟรี) จึงไม่สามารถโหลดตรงผ่าน winget ได้",
            },
            macos: PlatformDownload {
                url: "https://www.netacad.com/resources/lab-downloads",
                installer_label: "Official Portal Download (.dmg)",
                file_size: "250 MB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://www.netacad.com/resources/lab-downloads\"",
                requirements: "macOS 12+ · Apple Silicon (Rosetta 2) & Intel",
                architecture_note: "บน Mac Apple Silicon หากระบบถามให้ติดตั้ง Rosetta 2 ให้กด Install เพื่อรันโปรแกรมได้ลื่นไหล",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "6–8 นาที",
                prerequisites: &["สมัครบัญชีฟรีที่ netacad.com (ใช้เวลา 1 นาที)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: เข้าเว็บ Cisco NetAcad และดาวน์โหลดตัวติดตั้ง",
                        detail: "ล็อกอินบัญชี Cisco Skills for All / NetAcad > ไปที่หน้า Resources > Lab Downloads > เลือก Cisco Packet Tracer (Windows 64-bit)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้งโปรแกรมและล็อกอินครั้งแรก",
                        detail: "ดับเบิลคลิกไฟล์ .exe กด Next จนจบ จากนั้นเปิดโปรแกรมและติ๊ก \"Keep me logged in\" ก่อนกดเข้าสู่ระบบด้วยบัญชี NetAcad",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "6–8 นาที",
                prerequisites: &["สมัครบัญชีฟรีที่ netacad.com"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ .dmg จาก Cisco NetAcad",
                        detail: "ล็อกอินหน้า Lab Downloads แล้วเลือกเวอร์ชัน macOS",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ลากลง Applications และล็อกอินเข้าใช้งาน",
                        detail: "เปิดไฟล์ .dmg ลากเข้า Applications แล้วเปิดแอปเพื่อล็อกอินบัญชี NetAcad (ติ๊ก Keep me logged in)",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "วางอุปกรณ์และเลือกสายสัญญาณให้ถูกประเภท",
                description: "ลาก Router/Switch และ PC จากแถบล่างมาวาง จากนั้นใช้สาย Copper Straight-Through (PC–Switch) หรือกดสายรูปสายฟ้าเพื่อให้เลือกอัตโนมัติ",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "เข้าไปตั้งค่า Router/Switch ผ่านแท็บ CLI",
                description: "คลิกที่ตัว Router/Switch > แท็บ CLI > พิมพ์ enable และ configure terminal เพื่อเริ่มตั้ง IP, Hostname และ VLAN",
                code_snippet: Some(OsPair { windows: "enable\nconfigure terminal\nhostname SW1\ninterface vlan 1\nip address 192.168.1.2 255.255.255.0\nno shutdown", macos: "enable\nconfigure terminal\nhostname SW1\ninterface vlan 1\nip address 192.168.1.2 255.255.255.0\nno shutdown" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "cisco-conf-t",
                label: "เข้าโหมดตั้งค่า Global Configuration",
                description: "คำสั่งพื้นฐาน Cisco IOS สำหรับเริ่มตั้งค่าอุปกรณ์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "enable -> configure terminal", macos: "enable -> configure terminal" },
            },
            ToolCommand {
                id: "cisco-show-ip",
                label: "ตรวจสอบสถานะพอร์ตและ IP ทั้งหมด",
                description: "ดูว่าพอร์ตไหน Up/Down และตั้ง IP ถูกต้องหรือไม่",
                group: CommandGroup::Cli,
                command: OsPair { windows: "show ip interface brief", macos: "show ip interface brief" },
            },
            ToolCommand {
                id: "cisco-save",
                label: "บันทึกค่า Config ลงหน่วยความจำถาวร",
                description: "ป้องกันค่าที่ตั้งไว้หายเมื่อปิด-เปิด Router/Switch ใหม่",
                group: CommandGroup::Cli,
                command: OsPair { windows: "copy running-config startup-config", macos: "copy running-config startup-config" },
            }
        ],
    },
    ITTool {
        id: "drawio",
        name: "draw.io Desktop (diagrams.net)",
        developer: "JGraph Ltd",
        category: ToolCategoryId::DesignDocs,
        category_label: "UI/UX, 3D & Docs",
        license: "ฟรี 100% / Apache-2.0 Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมวาด Flowchart, ER Diagram, UML, Use Case และ Network Topology แบบออฟไลน์ฟรี ไม่ติดลายน้ำ",
        overview: "draw.io Desktop คือโปรแกรมคู่ใจนักเรียน IT สำหรับวาดแผนภาพทุกประเภทส่งรายงานและโปรเจกต์จบ ทำงานแบบออฟไลน์ได้ 100% ปลอดภัยต่อไฟล์งาน และส่งออกเป็น PNG/SVG/PDF ความคมชัดสูงได้ฟรี",
        student_use_cases: &["วาด Flowchart และ Algorithm ส่งวิชา Computer Programming", "วาด ER Diagram, Data Flow Diagram (DFD) และ UML (Use Case, Class, Sequence)", "วาดแผนผังระบบ Network Topology และ Cloud Architecture (AWS/Azure/GCP)"],
        recommended_addons: &[
            RecommendedAddon { name: "Draw.io Integration (VS Code)", detail: "เปิดและแก้ไขไฟล์ .drawio ได้โดยตรงใน VS Code พร้อมเก็บบน GitHub" }
        ],
        accent_color: "#F08705",
        icon_key: ToolIconKey::Drawio,
        docs_url: "https://www.drawio.com/doc/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://github.com/jgraph/drawio-desktop/releases",
                installer_label: "Windows Installer (.exe)",
                file_size: "92 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id JGraph.Draw",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "ทำงานออฟไลน์สมบูรณ์ ไม่มีโฆษณา และไม่จำกัดจำนวนแผนภาพ",
            },
            macos: PlatformDownload {
                url: "https://github.com/jgraph/drawio-desktop/releases",
                installer_label: "macOS Universal DMG / Homebrew",
                file_size: "120 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask drawio",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "รองรับทั้ง Apple Silicon และ Intel ในตัวเดียว",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ไม่มีเงื่อนไขเพิ่มเติม"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งด้วย winget หรือไฟล์ติดตั้งจาก GitHub Releases",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลงเครื่องทันที",
                        command: Some("winget install -e --id JGraph.Draw"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications",
                        command: Some("brew install --cask drawio"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เปิดชุดสัญลักษณ์เพิ่มเติม (UML, Entity Relation, Cisco)",
                description: "กดปุ่ม \"+ More Shapes\" มุมซ้ายล่าง แล้วติ๊กเลือก Entity Relation, UML หรือ Networking เพื่อเพิ่มไอคอนเฉพาะทาง",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ส่งออกเป็นไฟล์ PNG แบบฝังต้นฉบับ (.drawio.png)",
                description: "เลือก File > Export as > PNG แล้วติ๊ก \"Include a copy of my diagram\" เพื่อให้ไฟล์ภาพเปิดกลับมาแก้ไขใน draw.io ภายหลังได้ด้วย",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "drawio-dup",
                label: "ทำซ้ำกล่องข้อความหรือสัญลักษณ์ (Duplicate)",
                description: "คัดลอกและวางองค์ประกอบในคลิกเดียว",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + D", macos: "Cmd + D" },
            },
            ToolCommand {
                id: "drawio-group",
                label: "รวมกลุ่ม / แยกกลุ่มวัตถุ",
                description: "จัดกลุ่มหลายสัญลักษณ์ให้เลื่อนไปพร้อมกัน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + G / Ctrl + Shift + U", macos: "Cmd + G / Cmd + Shift + U" },
            }
        ],
    },
    ITTool {
        id: "windows-terminal",
        name: "Windows Terminal",
        developer: "Microsoft",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / MIT Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "หน้าต่าง Terminal สมัยใหม่สำหรับ Windows รองรับหลายแท็บ แบ่งจอ Split Pane และเปิด PowerShell/WSL/Git Bash รวมในที่เดียว",
        overview: "Windows Terminal ยกระดับการทำงานใน Command Line บน Windows ให้เปิด PowerShell, Command Prompt, Git Bash, WSL Ubuntu และ SSH หลายแท็บพร้อมแบ่งหน้าจอซ้าย-ขวาได้ในหน้าต่างเดียว แทนหน้าต่าง CMD แบบเก่า",
        student_use_cases: &["เปิดแท็บ PowerShell, Git Bash และ WSL Ubuntu พร้อมกันในหน้าต่างเดียว", "แบ่งหน้าจอ Split Pane ซ้ายรัน Backend Server ขวารัน Frontend หรือดู Log", "คัดลอกและวางคำสั่งได้สะดวก รองรับ Emoji และฟอนต์ Nerd Font คมชัด"],
        recommended_addons: &[
            RecommendedAddon { name: "Oh My Posh", detail: "ตกแต่ง Prompt ใน PowerShell ให้แสดงชื่อ Git Branch และเวอร์ชันภาษาอัตโนมัติ" },
            RecommendedAddon { name: "JetBrainsMono Nerd Font", detail: "ฟอนต์สำหรับเขียนโค้ดและ Terminal ที่รองรับไอคอน Git ครบถ้วน" }
        ],
        accent_color: "#334155",
        icon_key: ToolIconKey::Terminal,
        docs_url: "https://learn.microsoft.com/en-us/windows/terminal/",
        manual_download_only: false,
        supported_os: Some(&[PlatformOS::Windows]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://github.com/microsoft/terminal/releases",
                installer_label: "Microsoft Store / winget",
                file_size: "38 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Microsoft.WindowsTerminal",
                requirements: "Windows 10 (2004+) / Windows 11",
                architecture_note: "Windows 11 มีติดเครื่องมาแล้ว แต่สามารถสั่ง winget เพื่ออัปเดตเวอร์ชันล่าสุดได้",
            },
            macos: PlatformDownload {
                url: "https://learn.microsoft.com/en-us/windows/terminal/",
                installer_label: "รองรับเฉพาะ Windows (macOS ใช้ iTerm2 แทน)",
                file_size: "Windows Only",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://learn.microsoft.com/en-us/windows/terminal/\"",
                requirements: "รองรับเฉพาะ Windows 10/11",
                architecture_note: "Windows Terminal รองรับเฉพาะ Windows — ฝั่ง macOS ให้เลือกใช้ \"iTerm2\" ที่แยกอยู่ในหมวดนี้แทน",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["Windows 10/11"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งหรืออัปเดต Windows Terminal",
                        detail: "รันคำสั่ง winget ด้านล่าง แล้วพิมพ์ wt ในช่องค้นหาเพื่อเปิดใช้งาน",
                        command: Some("winget install -e --id Microsoft.WindowsTerminal"),
                        warning: None,
                    }
                ],
                verify_command: Some("wt --version"),
                verify_expected: Some("เปิดหรือแสดงเวอร์ชัน Windows Terminal"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["Windows Terminal รองรับเฉพาะระบบปฏิบัติการ Windows"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ macOS",
                        detail: "สำหรับผู้ใช้ macOS กรุณาเลือกติดตั้ง \"iTerm2\" ที่แยกอยู่ในหมวด Code & IDE แทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "แบ่งหน้าจอ Terminal ซ้าย-ขวา (Split Pane)",
                description: "กด Alt + Shift + + เพื่อแบ่งหน้าจอรันเซิร์ฟเวอร์และพิมพ์คำสั่ง Git ไปพร้อมกันโดยไม่ต้องสลับหน้าต่าง",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ตั้งค่า Default Profile เป็น PowerShell หรือ WSL Ubuntu",
                description: "กด Settings (Ctrl + ,) เพื่อเลือก Shell เริ่มต้นและธีมสีที่สบายตา",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "term-newtab",
                label: "เปิดแท็บ Terminal ใหม่",
                description: "เพิ่มแท็บใหม่ทันทีในหน้าต่างเดิม",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + T", macos: "Ctrl + Shift + T (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "term-split",
                label: "แบ่งหน้าจอแนวตั้ง (Split Vertical)",
                description: "แบ่งช่อง Terminal เป็นสองฝั่งซ้าย-ขวา",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + Shift + +", macos: "Alt + Shift + + (เฉพาะ Windows)" },
            },
            ToolCommand {
                id: "term-close",
                label: "ปิดช่อง Terminal ที่ใช้งานอยู่",
                description: "ปิดเฉพาะ Pane หรือแท็บปัจจุบัน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + W", macos: "Ctrl + Shift + W (เฉพาะ Windows)" },
            }
        ],
    },
    ITTool {
        id: "iterm2",
        name: "iTerm2",
        developer: "George Nachman",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / GPLv2 Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "Terminal ยอดนิยมอันดับหนึ่งสำหรับ macOS รองรับ Split Pane, Hotkey Window, ค้นหาข้อความ และปรับแต่งสีโค้ดครบครัน",
        overview: "iTerm2 คือแอป Terminal ตัวแทน Terminal เดิมของ macOS ที่นักพัฒนาและนักศึกษาสาย IT นิยมใช้มากที่สุด มีระบบแบ่งหน้าจอหลายช่อง, ประวัติ Clipboard, ค้นหา Output ย้อนหลัง และทำงานร่วมกับ Oh My Zsh ได้อย่างลงตัว",
        student_use_cases: &["แบ่งหน้าจอหลาย Pane เพื่อรัน Backend, Frontend และดู Log พร้อมกันบน macOS", "ตั้งปุ่ม Hotkey Window ให้เลื่อน Terminal ลงมาจากขอบจอได้ทุกเมื่อที่ต้องการ", "เชื่อมต่อ SSH เข้าเซิร์ฟเวอร์แล็บและบันทึก Profile สีแยกตามเครื่องได้ง่าย"],
        recommended_addons: &[
            RecommendedAddon { name: "Oh My Zsh + Powerlevel10k", detail: "ตกแต่ง zsh prompt ให้แสดงชื่อ Git Branch, สถานะโค้ด และเวลาประมวลผล" },
            RecommendedAddon { name: "JetBrainsMono Nerd Font", detail: "ฟอนต์คมชัดรองรับไอคอน Git และสัญลักษณ์สำหรับ Terminal" }
        ],
        accent_color: "#0F172A",
        icon_key: ToolIconKey::Iterm2,
        docs_url: "https://iterm2.com/documentation.html",
        manual_download_only: false,
        supported_os: Some(&[PlatformOS::Macos]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://iterm2.com/",
                installer_label: "รองรับเฉพาะ macOS (Windows ใช้ Windows Terminal แทน)",
                file_size: "macOS Only",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://iterm2.com/\"",
                requirements: "รองรับเฉพาะ macOS 12+",
                architecture_note: "iTerm2 พัฒนาเฉพาะสำหรับ macOS — ฝั่ง Windows ให้เลือกใช้ \"Windows Terminal\" ที่แยกอยู่ในหมวดนี้แทน",
            },
            macos: PlatformDownload {
                url: "https://iterm2.com/",
                installer_label: "iTerm2 macOS ZIP / Homebrew Cask",
                file_size: "34 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask iterm2",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "ติดตั้งลง Applications แล้วตั้งค่าเป็น Terminal หลักสำหรับเขียนโค้ดบน Mac ได้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["iTerm2 รองรับเฉพาะระบบปฏิบัติการ macOS"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ Windows",
                        detail: "iTerm2 เป็นโปรแกรมเฉพาะของ macOS สำหรับผู้ใช้ Windows กรุณาเลือกติดตั้ง \"Windows Terminal\" ที่แยกอยู่ในหมวด Code & IDE แทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว หรือดาวน์โหลดจาก iterm2.com"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง iTerm2 ผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications",
                        command: Some("brew install --cask iterm2"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "แบ่งหน้าจอแนวตั้งและแนวนอนในพริบตา",
                description: "กด Cmd + D เพื่อแบ่งซ้าย-ขวา หรือ Cmd + Shift + D เพื่อแบ่งบน-ล่าง และใช้ Cmd + [ หรือ ] เพื่อสลับช่อง",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "เปิด Natural Text Editing สำหรับการเลื่อนเคอร์เซอร์",
                description: "ไปที่ Settings > Profiles > Keys > Key Mappings > Presets... เลือก Natural Text Editing เพื่อให้กด Option + ลูกศรเลื่อนทีละคำได้",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "iterm-newtab",
                label: "เปิดแท็บ Terminal ใหม่",
                description: "เพิ่มแท็บใหม่ทันทีในหน้าต่าง iTerm2",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Cmd + T (เฉพาะ macOS)", macos: "Cmd + T" },
            },
            ToolCommand {
                id: "iterm-split",
                label: "แบ่งหน้าจอแนวตั้ง / แนวนอน",
                description: "แบ่งช่อง Terminal เป็นหลายฝั่งพร้อมกัน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Cmd + D / Cmd + Shift + D (เฉพาะ macOS)", macos: "Cmd + D / Cmd + Shift + D" },
            },
            ToolCommand {
                id: "iterm-close",
                label: "ปิดช่องหรือแท็บปัจจุบัน",
                description: "ปิดเฉพาะ Pane หรือแท็บที่กำลังใช้งาน",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Cmd + W (เฉพาะ macOS)", macos: "Cmd + W" },
            }
        ],
    },
    ITTool {
        id: "cursor",
        name: "Cursor (AI Code Editor)",
        developer: "Anysphere",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี (Hobby Tier) / มีแพ็กเกจ Pro",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมเขียนโค้ดยุคใหม่ที่ต่อยอดจาก VS Code พร้อมผู้ช่วย AI ช่วยอธิบายโค้ด แก้บั๊ก และ Refactor ในตัว",
        overview: "Cursor พัฒนาบนพื้นฐานของ VS Code จึงนำเข้า Extension, Theme และคีย์ลัดจาก VS Code เดิมได้ในคลิกเดียว พร้อมเครื่องมือ AI ที่ช่วยอธิบายโค้ดที่ซับซ้อน ช่วยหาสาเหตุ Error และเขียน Unit Test ได้เร็วขึ้น",
        student_use_cases: &["นำเข้า Extension และตั้งค่าทั้งหมดจาก VS Code มาใช้ต่อได้ทันที", "ใช้ AI Chat ช่วยอธิบายโค้ดที่ไม่เข้าใจและช่วยวิเคราะห์ Stack Trace เวลาเกิดบั๊ก", "ฝึกใช้ AI-assisted Coding อย่างมีหลักการควบคู่กับการอ่านและตรวจทานโค้ดเอง"],
        recommended_addons: &[
            RecommendedAddon { name: "VS Code Extensions Import", detail: "ตอนเปิด Cursor ครั้งแรก สามารถกด Import การตั้งค่าจาก VS Code ได้ทันที" }
        ],
        accent_color: "#0F172A",
        icon_key: ToolIconKey::Cursor,
        docs_url: "https://docs.cursor.com/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.cursor.com/downloads",
                installer_label: "Windows Installer (.exe)",
                file_size: "125 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Anysphere.Cursor",
                requirements: "Windows 10/11 64-bit · RAM 8 GB+",
                architecture_note: "รองรับคำสั่ง cursor . ใน Terminal เช่นเดียวกับ code . ของ VS Code",
            },
            macos: PlatformDownload {
                url: "https://www.cursor.com/downloads",
                installer_label: "macOS Universal DMG / Homebrew",
                file_size: "150 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask cursor",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "สามารถสั่ง Install \"cursor\" command ใน Command Palette เพื่อเปิดจาก Terminal ได้",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["ไม่มีเงื่อนไขเพิ่มเติม"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน winget หรือดาวน์โหลดจากเว็บไซต์ทางการ",
                        detail: "รันคำสั่งด้านล่าง เมื่อเปิดครั้งแรกเลือก Import Extensions จาก VS Code ได้ทันที",
                        command: Some("winget install -e --id Anysphere.Cursor"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้งผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications",
                        command: Some("brew install --cask cursor"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้ Inline Edit (Ctrl+K / Cmd+K) เพื่อแก้โค้ดเฉพาะจุด",
                description: "คลุมดำโค้ดส่วนที่ต้องการแล้วกดคีย์ลัดเพื่อสั่งอธิบาย ปรับโครงสร้าง หรือเพิ่มคอมเมนต์",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ตรวจทาน Diff ทุกครั้งก่อนกด Accept",
                description: "เพื่อการเรียนรู้ที่แท้จริง ควรอ่านโค้ดที่ AI เสนอและทำความเข้าใจทุกบรรทัดก่อนนำไปใช้งานจริง",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "cursor-inline",
                label: "เปิดคำสั่งแก้ไขโค้ดเฉพาะจุด (Inline Edit)",
                description: "สั่งแก้หรือสร้างโค้ดตรงบรรทัดที่เลือกอยู่",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + K", macos: "Cmd + K" },
            },
            ToolCommand {
                id: "cursor-chat",
                label: "เปิดหน้าต่าง AI Chat / Agent",
                description: "ถามคำถามหรือให้ช่วยวิเคราะห์บั๊กทั้งโปรเจกต์",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + L", macos: "Cmd + L" },
            }
        ],
    },
    ITTool {
        id: "bruno",
        name: "Bruno (Offline API Client)",
        developer: "Bruno Team",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / MIT Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "เครื่องมือทดสอบ REST & GraphQL API แบบออฟไลน์ ไม่บังคับล็อกอิน เก็บ Collection ร่วมกับ Git ได้",
        overview: "Bruno เป็นทางเลือกสมัยใหม่แทน Postman ที่เน้นความเร็ว เบาเครื่อง และความเป็นส่วนตัว ไม่บังคับสมัครบัญชีคลาวด์ และบันทึกคำสั่งทดสอบ API เป็นไฟล์ข้อความ (.bru) ลงในโฟลเดอร์โปรเจกต์เพื่อแชร์กับเพื่อนผ่าน GitHub ได้ทันที",
        student_use_cases: &["ทดสอบ GET / POST / PUT / DELETE API ในโปรเจกต์เว็บโดยไม่ต้องล็อกอินบัญชีคลาวด์", "เก็บไฟล์ API Collection ไว้ใน Repository GitHub เดียวกับโค้ด Backend เพื่อให้เพื่อนร่วมทีมรันได้ทันที", "นำเข้าไฟล์ Collection เดิมจาก Postman หรือ OpenAPI/Swagger มาใช้งานต่อได้"],
        recommended_addons: &[
            RecommendedAddon { name: "Bruno CLI (@usebruno/cli)", detail: "รันชุดทดสอบ API อัตโนมัติใน Terminal หรือ CI/CD ได้ฟรี" }
        ],
        accent_color: "#D97706",
        icon_key: ToolIconKey::Bruno,
        docs_url: "https://docs.usebruno.com/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.usebruno.com/downloads",
                installer_label: "Windows Installer (.exe)",
                file_size: "82 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Bruno.Bruno",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "ทำงานแบบ Local-First 100% ไม่ซิงก์ Token หรือรหัสผ่าน API ขึ้นคลาวด์",
            },
            macos: PlatformDownload {
                url: "https://www.usebruno.com/downloads",
                installer_label: "macOS DMG / Homebrew Cask",
                file_size: "94 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask bruno",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "รองรับ Apple Silicon แบบ Native เปิดใช้งานเร็วมาก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ไม่มีเงื่อนไขเพิ่มเติม"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Bruno ผ่าน winget",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งและเริ่มใช้งานแบบไม่ต้องสมัครสมาชิก",
                        command: Some("winget install -e --id Bruno.Bruno"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Bruno ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications",
                        command: Some("brew install --cask bruno"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้าง Collection เก็บไว้ในโฟลเดอร์โปรเจกต์",
                description: "กด Create Collection แล้วเลือกโฟลเดอร์ชื่อ api-tests ในโปรเจกต์ของคุณ เพื่อให้ git commit แชร์ให้เพื่อนร่วมทีมได้ทันที",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "นำเข้างานเก่าจาก Postman",
                description: "กด Import Collection > เลือก Postman Collection (.json) เพื่อย้ายงานเดิมมาใช้แบบออฟไลน์ได้ภายในไม่กี่วินาที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "bruno-send",
                label: "ส่งคำขอ API (Send Request)",
                description: "ยิงทดสอบ API ที่เลือกอยู่ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Enter", macos: "Cmd + Enter" },
            },
            ToolCommand {
                id: "bruno-save",
                label: "บันทึกไฟล์ Request (.bru)",
                description: "บันทึกการเปลี่ยนแปลงลงไฟล์ข้อความในเครื่อง",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + S", macos: "Cmd + S" },
            }
        ],
    },
    ITTool {
        id: "arduino-ide",
        name: "Arduino IDE",
        developer: "Arduino SA",
        category: ToolCategoryId::CodeIde,
        category_label: "Code & IDE",
        license: "ฟรี / Open Source (AGPL-3.0)",
        install_complexity: InstallComplexity::Easy,
        short_desc: "เครื่องมือเขียนโค้ด C/C++ คอมไพล์ และอัปโหลดลงบอร์ดไมโครคอนโทรลเลอร์ Arduino, ESP32 และ ESP8266 สำหรับงาน IoT",
        overview: "Arduino IDE 2.x เป็นโปรแกรมพัฒนาซอฟต์แวร์ฝังตัว (Embedded Systems) และโครงงาน IoT ที่มาพร้อมระบบเติมโค้ดอัตโนมัติ (Autocomplete), Board Manager, Library Manager และ Serial Monitor / Plotter แบบเรียลไทม์ รองรับทั้งบอร์ด Arduino Uno, Mega, Nano รวมถึงบอร์ด Wi-Fi ยอดนิยมอย่าง ESP32 และ ESP8266",
        student_use_cases: &["เขียนโค้ดควบคุมเซนเซอร์ รีเลย์ มอเตอร์ และจอ OLED สำหรับวิชา IoT และ Embedded Systems", "เชื่อมต่อบอร์ด ESP32 / ESP8266 ส่งข้อมูลผ่าน Wi-Fi หรือ MQTT ขึ้นแดชบอร์ด", "ดูค่าจากเซนเซอร์แบบเรียลไทม์ผ่าน Serial Monitor และกราฟ Serial Plotter"],
        recommended_addons: &[
            RecommendedAddon { name: "ESP32 by Espressif Systems", detail: "ติดตั้งผ่าน Boards Manager เพื่อเขียนโปรแกรมลงบอร์ด ESP32" },
            RecommendedAddon { name: "CH340 / CP210x USB Driver", detail: "ไดรเวอร์พอร์ต USB-to-Serial สำหรับบอร์ดจีนหรือบอร์ด ESP32 ทั่วไป" }
        ],
        accent_color: "#00979D",
        icon_key: ToolIconKey::Arduino,
        docs_url: "https://docs.arduino.cc/software/ide/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.arduino.cc/en/software",
                installer_label: "Windows Installer (64-bit)",
                file_size: "185 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id ArduinoSA.IDE.stable",
                requirements: "Windows 10/11 64-bit · พอร์ต USB สำหรับเชื่อมต่อบอร์ด",
                architecture_note: "Arduino IDE 2.x มาพร้อมเครื่องมือคอมไพล์และจัดการไลบรารีในตัว ไม่ต้องตั้งค่า PATH เพิ่ม",
            },
            macos: PlatformDownload {
                url: "https://www.arduino.cc/en/software",
                installer_label: "macOS DMG (Apple Silicon & Intel)",
                file_size: "195 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask arduino-ide",
                requirements: "macOS 11+ · Apple Silicon & Intel",
                architecture_note: "รองรับทั้ง Apple Silicon และ Intel พร้อม Serial Monitor ในตัว",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["เตรียมสาย USB Data (สายชาร์จอย่างเดียวจะมองไม่เห็นพอร์ต COM)", "หากใช้บอร์ด ESP32 หรือบอร์ดโคลน อาจต้องติดตั้งไดรเวอร์ CH340 หรือ CP210x เพิ่ม"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Arduino IDE ผ่าน winget หรือตัวติดตั้งทางการ",
                        detail: "รันคำสั่ง winget ด้านล่าง หรือดาวน์โหลดตัวติดตั้งจาก arduino.cc แล้วกดติดตั้งตามขั้นตอน",
                        command: Some("winget install -e --id ArduinoSA.IDE.stable"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิดแอปและอนุญาตการติดตั้งไดรเวอร์ USB",
                        detail: "เมื่อเปิด Arduino IDE 2.x ครั้งแรก โปรแกรมจะดาวน์โหลด Arduino AVR Boards และไดรเวอร์ USB อัตโนมัติ ให้กดอนุญาตหาก Windows ถามสิทธิ์",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เสียบบอร์ดและเลือก Board + Port",
                        detail: "เสียบบอร์ดผ่านสาย USB จากนั้นเลือกบอร์ดและพอร์ต (เช่น COM3) ที่ช่องเลือกบอร์ดด้านบน แล้วลองกดปุ่ม Upload กับตัวอย่าง Blink",
                        command: None,
                        warning: Some("หากไม่ขึ้นพอร์ต COM ใน Device Manager ให้เปลี่ยนสาย USB เป็นสายที่รองรับการส่งข้อมูล หรือลงไดรเวอร์ CH340/CP210x"),
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "อัปโหลดโค้ดไม่เข้า (Failed uploading / avrdude error)",
                        solution: "ตรวจสอบว่าเลือก Board และ Port ตรงรุ่นแล้ว และไม่ได้เปิด Serial Monitor ค้างจากโปรแกรมอื่นอยู่ (สำหรับ ESP32 บางรุ่นให้กดปุ่ม BOOT ค้างตอนเริ่มอัปโหลด)",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "มองไม่เห็นพอร์ต COM เมื่อเสียบบอร์ด",
                        solution: "เช็กสาย USB ว่าส่งข้อมูลได้จริง และตรวจสอบใน Device Manager ว่าต้องติดตั้งไดรเวอร์ CH340 หรือ CP2102 เพิ่มหรือไม่",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว (หรือดาวน์โหลดไฟล์ DMG จากเว็บทางการ)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Arduino IDE ผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications",
                        command: Some("brew install --cask arduino-ide"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เสียบบอร์ดและเลือกพอร์ต /dev/cu.usb*",
                        detail: "เปิด Arduino IDE จาก Applications เสียบบอร์ดแล้วเลือกพอร์ตที่ขึ้นต้นด้วย /dev/cu.usbserial หรือ /dev/cu.usbmodem",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ทดสอบไฟกระพริบ (Blink Sketch)",
                description: "ไปที่เมนู File > Examples > 01.Basics > Blink แล้วกด Verify (✓) และ Upload (→) เพื่อทดสอบว่าบอร์ดทำงานปกติ",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "เพิ่มบอร์ด ESP32 ใน Boards Manager",
                description: "เปิด Settings (Ctrl + ,) ใส่ URL ของ Espressif ในช่อง Additional Boards Manager URLs แล้วค้นหา esp32 ในเมนู Boards Manager",
                code_snippet: Some(OsPair { windows: "https://espressif.github.io/arduino-esp32/package_esp32_index.json", macos: "https://espressif.github.io/arduino-esp32/package_esp32_index.json" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "arduino-verify",
                label: "ตรวจสอบและคอมไพล์โค้ด (Verify / Compile)",
                description: "เช็ก Syntax และคอมไพล์ Sketch ก่อนอัปโหลดลงบอร์ด",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + R", macos: "Cmd + R" },
            },
            ToolCommand {
                id: "arduino-upload",
                label: "อัปโหลดโค้ดลงบอร์ด (Upload)",
                description: "คอมไพล์และส่งเฟิร์มแวร์เข้าสู่บอร์ดไมโครคอนโทรลเลอร์ทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + U", macos: "Cmd + U" },
            },
            ToolCommand {
                id: "arduino-serial",
                label: "เปิด Serial Monitor",
                description: "ดูข้อความ Serial.println() และส่งคำสั่งสื่อสารกับบอร์ดแบบเรียลไทม์",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + M", macos: "Cmd + Shift + M" },
            },
            ToolCommand {
                id: "arduino-format",
                label: "จัดหน้าโค้ดอัตโนมัติ (Auto Format)",
                description: "จัดย่อหน้าวงเล็บและโค้ด C/C++ ให้เป็นระเบียบอ่านง่าย",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + T", macos: "Cmd + T" },
            }
        ],
    },
    ITTool {
        id: "mariadb",
        name: "MariaDB Server",
        developer: "MariaDB Foundation",
        category: ToolCategoryId::DatabaseDevops,
        category_label: "Database & Backend",
        license: "ฟรี / GPL v2 Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "เซิร์ฟเวอร์ฐานข้อมูลเชิงสัมพันธ์ Open Source ที่เข้ากันได้กับ MySQL 100% ประสิทธิภาพสูง นิยมใช้ในงาน Web Backend และ Linux Server",
        overview: "MariaDB Server เป็นฐานข้อมูลเชิงสัมพันธ์ที่แยกพัฒนาต่อจาก MySQL โดยผู้สร้าง MySQL ดั้งเดิม เน้นความเป็น Open Source เต็มรูปแบบ ความเร็วในการคิวรี และความเข้ากันได้กับคำสั่ง SQL/ไดรเวอร์ของ MySQL สามารถใช้งานร่วมกับ DBeaver, HeidiSQL, PHP/Laravel, Node.js, Python และ Spring Boot ได้ทันที",
        student_use_cases: &["รันฐานข้อมูลจริงสำหรับวิชา Database Systems และโครงงาน Web Backend (พอร์ต 3306)", "ใช้งานแทน MySQL บน Linux Server หรือคู่กับ DBeaver / HeidiSQL โดยไม่ติดข้อจำกัดไลเซนส์", "ฝึกเขียน Stored Procedure, Trigger, Index Tuning และการสำรองข้อมูลด้วย mariadb-dump"],
        recommended_addons: &[
            RecommendedAddon { name: "DBeaver Community", detail: "โปรแกรม GUI จัดการฐานข้อมูล MariaDB พร้อม ER Diagram และ SQL Editor" },
            RecommendedAddon { name: "HeidiSQL (ติดมากับตัวติดตั้ง Windows)", detail: "เครื่องมือจัดการ MariaDB แบบเบาที่มักมีตัวเลือกติดตั้งพร้อมกันบน Windows" }
        ],
        accent_color: "#003545",
        icon_key: ToolIconKey::Mariadb,
        docs_url: "https://mariadb.com/kb/en/documentation/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://mariadb.org/download/",
                installer_label: "MariaDB MSI Installer (64-bit)",
                file_size: "95 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id MariaDB.Server",
                requirements: "Windows 10/11 64-bit · RAM 4 GB+",
                architecture_note: "ตัวติดตั้ง MSI จะสร้าง Windows Service (MariaDB) บนพอร์ต 3306 ให้พร้อมใช้งานหลังติดตั้ง",
            },
            macos: PlatformDownload {
                url: "https://mariadb.org/download/",
                installer_label: "Homebrew Formula",
                file_size: "120 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install mariadb",
                requirements: "macOS 13+ · Apple Silicon & Intel",
                architecture_note: "แนะนำติดตั้งผ่าน Homebrew เพื่อจัดการ Start/Stop Service ด้วย brew services ได้สะดวก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "5–8 นาที",
                prerequisites: &["ตรวจสอบว่าไม่ได้เปิด MySQL Server หรือ XAMPP MySQL ค้างอยู่ (เพื่อไม่ให้พอร์ต 3306 ชนกัน)", "จดบันทึกรหัสผ่านบัญชี root ที่กำหนดระหว่างติดตั้งไว้ใช้งาน"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง MariaDB Server ผ่าน winget หรือไฟล์ MSI",
                        detail: "รันคำสั่ง winget ด้านล่าง หรือดาวน์โหลด MSI จาก mariadb.org แล้วกดติดตั้งเป็น Windows Service",
                        command: Some("winget install -e --id MariaDB.Server"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตรวจสอบสถานะ Service และพอร์ต 3306",
                        detail: "ตรวจสอบว่าบริการ MariaDB กำลังทำงานอยู่ หากมี MySQL ตัวอื่นใช้อยู่แล้วให้เปลี่ยนพอร์ตเป็น 3307 ในไฟล์ my.ini",
                        command: Some("Get-Service *MariaDB*"),
                        warning: Some("หากติดตั้งพร้อม MySQL หรือ XAMPP ในเครื่องเดียวกัน อย่าเปิดใช้งานพอร์ต 3306 ซ้อนกัน"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เพิ่มโฟลเดอร์ bin เข้า PATH (หากต้องการเรียก mariadb จาก PowerShell)",
                        detail: "เพิ่ม C:\\Program Files\\MariaDB <version>\\bin ลงใน Environment Variables > Path แล้วเปิด Terminal ใหม่",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("mariadb --version"),
                verify_expected: Some("แสดงเลขเวอร์ชันของ MariaDB client เช่น mariadb from 11.x / 12.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "Port 3306 ชนกับ XAMPP หรือ MySQL Server",
                        solution: "ปิด MySQL ใน XAMPP หรือแก้ไขค่า port=3307 ในไฟล์ data/my.ini แล้วรีสตาร์ตบริการ MariaDB",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "พิมพ์ mariadb แล้วไม่พบคำสั่ง",
                        solution: "เพิ่มโฟลเดอร์ C:\\Program Files\\MariaDB <version>\\bin เข้า System PATH แล้วเปิด PowerShell ใหม่",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง MariaDB ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้ง MariaDB Server และเครื่องมือ CLI",
                        command: Some("brew install mariadb"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สั่งเริ่ม Service และตั้งค่าความปลอดภัยเบื้องต้น",
                        detail: "เปิดให้ MariaDB ทำงานเบื้องหลังอัตโนมัติ และตั้งรหัสผ่าน root ด้วย mariadb-secure-installation",
                        command: Some("brew services start mariadb && mariadb-secure-installation"),
                        warning: None,
                    }
                ],
                verify_command: Some("mariadb --version"),
                verify_expected: Some("แสดงเลขเวอร์ชันของ MariaDB client และสามารถล็อกอินด้วย mariadb -u root -p ได้"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมต่อเข้า MariaDB Shell",
                description: "ล็อกอินเข้าใช้งานฐานข้อมูลด้วยบัญชี root จาก Terminal",
                code_snippet: Some(OsPair { windows: "mariadb -u root -p", macos: "mariadb -u root -p" }),
                tip: None,
            },
            GuideStep {
                title: "สร้างฐานข้อมูลและบัญชีผู้ใช้สำหรับโปรเจกต์",
                description: "สร้างฐานข้อมูลด้วย utf8mb4 เพื่อรองรับภาษาไทยและอีโมจิอย่างสมบูรณ์",
                code_snippet: Some(OsPair { windows: "CREATE DATABASE app_db CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;\nCREATE USER 'student'@'localhost' IDENTIFIED BY 'StrongPass123!';\nGRANT ALL PRIVILEGES ON app_db.* TO 'student'@'localhost';\nFLUSH PRIVILEGES;", macos: "CREATE DATABASE app_db CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;\nCREATE USER 'student'@'localhost' IDENTIFIED BY 'StrongPass123!';\nGRANT ALL PRIVILEGES ON app_db.* TO 'student'@'localhost';\nFLUSH PRIVILEGES;" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "mariadb-login",
                label: "ล็อกอินเข้า MariaDB Shell",
                description: "เชื่อมต่อเซิร์ฟเวอร์ฐานข้อมูลด้วยบัญชี root",
                group: CommandGroup::Cli,
                command: OsPair { windows: "mariadb -u root -p", macos: "mariadb -u root -p" },
            },
            ToolCommand {
                id: "mariadb-dump",
                label: "สำรองฐานข้อมูลเป็นไฟล์ .sql",
                description: "ส่งออกโครงสร้างและข้อมูลทั้งหมดเพื่อส่งงานหรือแบ็กอัป",
                group: CommandGroup::Cli,
                command: OsPair { windows: "mariadb-dump -u root -p app_db > backup.sql", macos: "mariadb-dump -u root -p app_db > backup.sql" },
            },
            ToolCommand {
                id: "mariadb-service",
                label: "ตรวจสอบสถานะ Service MariaDB",
                description: "ดูว่าเซิร์ฟเวอร์ MariaDB กำลังรันอยู่หรือไม่",
                group: CommandGroup::Config,
                command: OsPair { windows: "Get-Service *MariaDB*", macos: "brew services list | grep mariadb" },
            }
        ],
    },
    ITTool {
        id: "vmware-workstation-pro",
        name: "VMware Workstation Pro",
        developer: "Broadcom (VMware)",
        category: ToolCategoryId::VirtualizationLinux,
        category_label: "Virtualization & Linux",
        license: "ฟรี (ใช้ได้ทั้งส่วนตัว การศึกษา และเชิงพาณิชย์)",
        install_complexity: InstallComplexity::Complex,
        short_desc: "โปรแกรมจำลองเครื่องเสมือน (Hypervisor) ระดับมืออาชีพบน Windows ประสิทธิภาพสูง รองรับ Snapshot, Clone และเครือข่ายแล็บหลายวง",
        overview: "VMware Workstation Pro เป็นซอฟต์แวร์ Virtualization ยอดนิยมสำหรับนักศึกษา IT และผู้ดูแลระบบ ใช้จำลอง Windows Server, Ubuntu, Kali Linux และเครือข่ายจำลองหลายเครื่องพร้อมกันได้อย่างเสถียรและลื่นไหล ปัจจุบัน Broadcom เปิดให้ใช้งานฟรีสำหรับทุกคนโดยไม่ต้องซื้อ License Key (ดาวน์โหลดผ่านบัญชี Broadcom Support Portal ฟรี)",
        student_use_cases: &["จำลอง Windows Server + Active Directory + Client หลายเครื่องเชื่อมกันในวง LAN Segment / Host-Only สำหรับวิชา System Administration", "รัน Kali Linux, Ubuntu Server และเครื่องเป้าหมาย (Metasploitable) เพื่อทำแล็บ Cybersecurity พร้อมใช้ Snapshot ย้อนสถานะได้ทันที", "โคลนเครื่องเสมือน (Linked Clone / Full Clone) เพื่อประหยัดเวลาและพื้นที่ดิสก์เมื่อต้องสร้างหลายโหนด (เช่น Kubernetes / Cluster Lab)"],
        recommended_addons: &[
            RecommendedAddon { name: "VMware Tools / open-vm-tools", detail: "ติดตั้งในเครื่อง VM เพื่อรองรับ Shared Clipboard, Drag & Drop และปรับขนาดหน้าจออัตโนมัติ" },
            RecommendedAddon { name: "บัญชี Broadcom Support Portal (ฟรี)", detail: "ใช้สำหรับล็อกอินดาวน์โหลดตัวติดตั้งทางการจาก support.broadcom.com" }
        ],
        accent_color: "#607078",
        icon_key: ToolIconKey::Vmware,
        docs_url: "https://www.vmware.com/products/desktop-hypervisor/workstation-and-fusion",
        manual_download_only: true,
        supported_os: Some(&[PlatformOS::Windows]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://support.broadcom.com/group/ecx/productdownloads?subfamily=VMware%20Workstation%20Pro",
                installer_label: "Broadcom Support Portal (.exe 64-bit)",
                file_size: "~450 MB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://support.broadcom.com/group/ecx/productdownloads?subfamily=VMware%20Workstation%20Pro\"",
                requirements: "Windows 10/11 64-bit, เปิด BIOS VT-x/AMD-V, RAM แนะนำ 16 GB, พื้นที่ว่าง 30 GB+",
                architecture_note: "Broadcom ย้ายไฟล์ติดตั้งไปอยู่หลังระบบล็อกอิน Broadcom Support Portal (ฟรี ไม่ต้องใช้ License Key) จึงไม่สามารถติดตั้งอัตโนมัติผ่าน winget ได้",
            },
            macos: PlatformDownload {
                url: "https://www.vmware.com/products/desktop-hypervisor/workstation-and-fusion",
                installer_label: "รองรับเฉพาะ Windows/Linux (macOS ใช้ VMware Fusion Pro ฟรีแทน)",
                file_size: "Windows Only",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://www.vmware.com/products/desktop-hypervisor/workstation-and-fusion\"",
                requirements: "รองรับเฉพาะ Windows 10/11 (ฝั่ง macOS ใช้ VMware Fusion Pro)",
                architecture_note: "VMware Workstation Pro พัฒนาสำหรับ Windows และ Linux — ผู้ใช้ macOS สามารถดาวน์โหลด VMware Fusion Pro (ฟรีเช่นกัน) จากหน้า Broadcom หรือใช้ VirtualBox / UTM แทน",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–20 นาที",
                prerequisites: &["เปิด Virtualization (Intel VT-x / AMD SVM) ใน BIOS", "สมัครบัญชี Broadcom Support Portal ฟรีที่ support.broadcom.com", "พื้นที่ว่างในดิสก์อย่างน้อย 30 GB สำหรับเก็บไฟล์เครื่องเสมือน (.vmdk)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: เข้าสู่ระบบ Broadcom Support Portal และดาวน์โหลดตัวติดตั้ง",
                        detail: "เปิดหน้าดาวน์โหลด Broadcom Support Portal > ลงชื่อเข้าใช้ (หรือสมัครบัญชีฟรี) > เลือก VMware Workstation Pro for Windows > เลือกรุ่นล่าสุด ติ๊กยอมรับเงื่อนไข แล้วกดดาวน์โหลดไฟล์ .exe",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้ง VMware Workstation Pro ด้วยสิทธิ์ Administrator",
                        detail: "ดับเบิลคลิกไฟล์ติดตั้ง .exe > กด Next > เลือกติ๊ก \"Enhanced Keyboard Driver\" (แนะนำหากใช้คีย์ลัดพิเศษใน VM) และ \"Add VMware Workstation console tools into system PATH\" จากนั้นกด Install แล้วรีสตาร์ตเครื่อง 1 ครั้ง",
                        command: None,
                        warning: Some("หากหน้าจอยืนยันไลเซนส์ปรากฏขึ้นในรุ่นเก่า ให้เลือก \"Use VMware Workstation Pro for Personal Use\" ส่วนรุ่นล่าสุดจาก Broadcom ใช้งานฟรีได้ทันทีโดยไม่ต้องกรอก Key"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: สร้างเครื่อง VM และติดตั้ง VMware Tools / open-vm-tools",
                        detail: "กด Create a New Virtual Machine > เลือกไฟล์ ISO > กำหนด RAM/CPU และขนาดดิสก์ หลังลง OS เสร็จให้กดเมนู VM > Install VMware Tools (หรือรัน sudo apt install -y open-vm-tools-desktop สำหรับ Ubuntu/Kali) เพื่อคัดลอกข้อความและย่อขยายหน้าจอได้ลื่นไหล",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("\"C:\\Program Files (x86)\\VMware\\VMware Workstation\\vmrun.exe\" list"),
                verify_expected: Some("แสดง Total running VMs: 0 (หรือรายชื่อไฟล์ .vmx ที่กำลังเปิดอยู่)"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เปิด VM แล้วขึ้น \"Virtualized Intel VT-x/EPT is not supported\" หรือทำงานช้าผิดปกติ",
                        solution: "ตรวจสอบว่าเปิด VT-x / AMD SVM ใน BIOS แล้ว และตรวจสอบ Windows Features > เปิด Windows Hypervisor Platform หรือปิด Memory Integrity ใน Windows Security หากชนกับ Nested Virtualization",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "หน้า Broadcom Support Portal กดดาวน์โหลดไม่ได้ (ปุ่มเป็นสีเทา)",
                        solution: "คลิกที่บรรทัด \"I agree to the Terms and Conditions\" ให้เปิดอ่านและกดยอมรับก่อน ปุ่มดาวน์โหลด (รูปก้อนเมฆ) จึงจะกดได้",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["VMware Workstation Pro รองรับเฉพาะ Windows และ Linux"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ macOS",
                        detail: "VMware Workstation Pro ไม่มีเวอร์ชันสำหรับ macOS — ผู้ใช้ Mac (ทั้ง Apple Silicon และ Intel) สามารถดาวน์โหลด VMware Fusion Pro ได้ฟรีจากหน้าเว็บเดียวกันของ Broadcom หรือเลือกใช้ VirtualBox / UTM ที่อยู่ในแค็ตตาล็อกแทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เลือกโหมดเครือข่าย (Virtual Network Editor) ให้เหมาะกับห้องแล็บ",
                description: "NAT = ออกเน็ตผ่านเครื่องหลักได้ทันที | Bridged = รับ IP จากเราเตอร์จริงเหมือนอีกเครื่องในวง LAN | Host-Only / LAN Segment = สร้างวงเครือข่ายปิดสำหรับเชื่อมหลาย VM ทำแล็บ Server และ Cybersecurity อย่างปลอดภัย",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "ใช้ Snapshot และ Linked Clone ก่อนทดลองแก้ค่าระบบสำคัญ",
                description: "กด VM > Snapshot > Take Snapshot ก่อนเริ่มแล็บทุกครั้ง หากตั้งค่าผิดพลาดสามารถกด Revert กลับมาจุดเดิมได้ภายในไม่กี่วินาที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "vmw-list",
                label: "ดูรายชื่อ VM ที่กำลังเปิดทำงานอยู่ (vmrun)",
                description: "ตรวจสอบพาธไฟล์ .vmx ของเครื่องเสมือนที่รันอยู่ในปัจจุบัน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "\"C:\\Program Files (x86)\\VMware\\VMware Workstation\\vmrun.exe\" list", macos: "เฉพาะ Windows (macOS ใช้ vmrun ของ VMware Fusion)" },
            },
            ToolCommand {
                id: "vmw-start-nogui",
                label: "เปิดเครื่อง VM แบบไม่แสดงหน้าต่าง (Headless)",
                description: "รัน Linux Server VM อยู่เบื้องหลังเพื่อประหยัด RAM และต่อผ่าน SSH แทน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "\"C:\\Program Files (x86)\\VMware\\VMware Workstation\\vmrun.exe\" -T ws start \"C:\\VMs\\Ubuntu\\Ubuntu.vmx\" nogui", macos: "เฉพาะ Windows (macOS ใช้ vmrun -T fusion)" },
            },
            ToolCommand {
                id: "vmw-snapshot",
                label: "สร้าง Snapshot ของเครื่อง VM ผ่าน CLI",
                description: "บันทึกจุดเซฟก่อนทำการทดลองหรืออัปเดตระบบในเครื่องจำลอง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "\"C:\\Program Files (x86)\\VMware\\VMware Workstation\\vmrun.exe\" -T ws snapshot \"C:\\VMs\\Ubuntu\\Ubuntu.vmx\" before-lab", macos: "เฉพาะ Windows (macOS ใช้ vmrun -T fusion)" },
            },
            ToolCommand {
                id: "vmw-ungrab",
                label: "ปลดเมาส์และคีย์บอร์ดออกจากหน้าต่าง VM",
                description: "ดึงเคอร์เซอร์กลับมายังหน้าจอ Windows หลักทันที",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt", macos: "Ctrl + Cmd (บน VMware Fusion)" },
            }
        ],
    },
    ITTool {
        id: "rust",
        name: "Rust (rustup & Cargo)",
        developer: "Rust Foundation",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / MIT & Apache-2.0 Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ภาษา Systems Programming สมัยใหม่ที่เร็วระดับ C/C++ และปลอดภัยเรื่องหน่วยความจำ พร้อมตัวจัดการแพ็กเกจ Cargo",
        overview: "Rust เป็นภาษาที่เน้นประสิทธิภาพสูงและความปลอดภัยของหน่วยความจำ (Memory Safety) โดยไม่ใช้ Garbage Collector มาพร้อมเครื่องมือครบชุดอย่าง rustc (คอมไพเลอร์), Cargo (จัดการแพ็กเกจและบิลด์) และ rustup (สลับเวอร์ชัน) นิยมใช้สร้าง Backend API, CLI, WebAssembly และ Desktop App (เช่น Tauri)",
        student_use_cases: &["เรียนแนวคิด Ownership, Borrowing และ Systems Programming แทนหรือคู่กับ C/C++", "สร้าง Desktop App น้ำหนักเบาด้วย Tauri v2, เครื่องมือ CLI หรือ WebAssembly (Wasm)", "พัฒนา Backend API ประสิทธิภาพสูงด้วย Axum หรือ Actix Web"],
        recommended_addons: &[
            RecommendedAddon { name: "rust-analyzer (VS Code)", detail: "ส่วนขยายทางการสำหรับเติมโค้ด ตรวจ Type และแจ้งเตือน Error แบบเรียลไทม์" },
            RecommendedAddon { name: "Visual Studio C++ Build Tools (Windows)", detail: "จำเป็นสำหรับ MSVC Linker เวลาคอมไพล์โปรแกรม Rust บน Windows" }
        ],
        accent_color: "#CE422B",
        icon_key: ToolIconKey::Rust,
        docs_url: "https://doc.rust-lang.org/book/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.rust-lang.org/tools/install",
                installer_label: "rustup-init.exe (64-bit)",
                file_size: "12 MB (ตัวติดตั้ง + โหลด Toolchain)",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Rustlang.Rustup",
                requirements: "Windows 10/11 64-bit · Visual Studio C++ Build Tools (MSVC)",
                architecture_note: "หลังติดตั้ง rustup จะดาวน์โหลด rustc และ cargo ไว้ใน %USERPROFILE%\\.cargo\\bin อัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://www.rust-lang.org/tools/install",
                installer_label: "Homebrew Rust Toolchain / rustup",
                file_size: "210 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install rust",
                requirements: "macOS 12+ · Apple Silicon & Intel · Xcode Command Line Tools",
                architecture_note: "ติดตั้งผ่าน brew install rust จะได้ทั้ง rustc และ cargo พร้อมใช้งานใน PATH ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "6–10 นาที",
                prerequisites: &["ติดตั้ง Visual Studio C++ Build Tools (Workload: Desktop development with C++) เพื่อให้มี MSVC Linker"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Rustup ผ่าน winget",
                        detail: "รันคำสั่ง winget ด้านล่างแล้วเลือกค่าเริ่มต้น (Standard Installation) เพื่อติดตั้ง toolchain รุ่น stable",
                        command: Some("winget install -e --id Rustlang.Rustup"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิด PowerShell ใหม่และตรวจสอบคอมไพเลอร์",
                        detail: "ปิดแล้วเปิด Terminal ใหม่เพื่อให้ PATH ชี้ไปที่ %USERPROFILE%\\.cargo\\bin จากนั้นเช็กเวอร์ชัน rustc และ cargo",
                        command: Some("rustc --version && cargo --version"),
                        warning: Some("หากคอมไพล์แล้วฟ้อง \"linker link.exe not found\" ให้ติดตั้ง Visual Studio 2022 Build Tools (Desktop development with C++) เพิ่มเติม"),
                    }
                ],
                verify_command: Some("rustc --version && cargo --version"),
                verify_expected: Some("แสดง rustc 1.xx.x และ cargo 1.xx.x"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "cargo build ฟ้อง error: linker `link.exe` not found",
                        solution: "ติดตั้ง Visual Studio Build Tools พร้อมเลือก Workload \"Desktop development with C++\" แล้วเปิด Terminal ใหม่",
                        command: Some("winget install -e --id Microsoft.VisualStudio.2022.BuildTools"),
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "4–6 นาที",
                prerequisites: &["ติดตั้ง Xcode Command Line Tools (xcode-select --install) และ Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Rust และ Cargo ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้ง rustc และ cargo ลงใน PATH โดยตรง",
                        command: Some("brew install rust"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ตรวจสอบเวอร์ชัน",
                        detail: "เปิด Terminal ใหม่แล้วยืนยันคำสั่ง rustc และ cargo",
                        command: Some("rustc --version && cargo --version"),
                        warning: None,
                    }
                ],
                verify_command: Some("rustc --version && cargo --version"),
                verify_expected: Some("แสดง rustc 1.xx.x และ cargo 1.xx.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างและรันโปรเจกต์ Rust แรกด้วย Cargo",
                description: "ใช้ cargo new เพื่อสร้างโครงสร้างโปรเจกต์พร้อมไฟล์ Cargo.toml และ src/main.rs แล้วสั่งรันได้ทันที",
                code_snippet: Some(OsPair { windows: "cargo new hello_rust && cd hello_rust && cargo run", macos: "cargo new hello_rust && cd hello_rust && cargo run" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "rust-new",
                label: "สร้างโปรเจกต์ Rust ใหม่",
                description: "สร้างโฟลเดอร์โปรเจกต์พร้อมไฟล์ Cargo.toml",
                group: CommandGroup::Cli,
                command: OsPair { windows: "cargo new my_app", macos: "cargo new my_app" },
            },
            ToolCommand {
                id: "rust-run",
                label: "คอมไพล์และรันโปรเจกต์",
                description: "บิลด์และรันโค้ดในโหมด Debug ทันที",
                group: CommandGroup::Cli,
                command: OsPair { windows: "cargo run", macos: "cargo run" },
            },
            ToolCommand {
                id: "rust-test",
                label: "รัน Unit Tests ทั้งโปรเจกต์",
                description: "ทดสอบฟังก์ชัน #[test] ทั้งหมดในโปรเจกต์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "cargo test", macos: "cargo test" },
            },
            ToolCommand {
                id: "rust-clippy",
                label: "ตรวจคุณภาพโค้ดและคำแนะนำ (Clippy)",
                description: "ให้ Rust Linter ช่วยแนะนำจุดปรับปรุงโค้ด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "cargo clippy", macos: "cargo clippy" },
            }
        ],
    },
    ITTool {
        id: "r-lang",
        name: "R (Statistical Computing)",
        developer: "The R Foundation",
        category: ToolCategoryId::DataAi,
        category_label: "Data Science & AI",
        license: "ฟรี / GPL Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "ภาษาและ Runtime มาตรฐานสำหรับวิชาสถิติ การวิเคราะห์ข้อมูล และพล็อตกราฟ (จำเป็นต้องติดตั้งก่อนใช้ RStudio)",
        overview: "R คือภาษาโปรแกรมและสภาพแวดล้อมเฉพาะทางด้านสถิติศาสตร์และวิทยาการข้อมูล (Data Science) มีแพ็กเกจวิเคราะห์ข้อมูลอย่าง tidyverse, ggplot2 และ dplyr ครบครัน เหมาะสำหรับวิชา Probability & Statistics, Data Analytics และงานวิจัย โดยต้องติดตั้งตัวภาษา R ก่อนจึงจะเปิดใช้งานร่วมกับ RStudio Desktop ได้",
        student_use_cases: &["คำนวณสถิติเชิงพรรณนา ทดสอบสมมติฐาน (t-test, ANOVA, Regression) ในวิชา Statistics for IT", "ทำความสะอาดข้อมูลและสร้างกราฟคุณภาพสูงด้วยแพ็กเกจ tidyverse และ ggplot2", "เป็น Runtime หลักเบื้องหลังสำหรับโปรแกรม RStudio Desktop"],
        recommended_addons: &[
            RecommendedAddon { name: "RStudio Desktop", detail: "IDE ยอดนิยมสำหรับเขียนโค้ด R ดูตารางข้อมูล และแสดงกราฟ (ติดตั้งแยกได้ในหมวดนี้)" },
            RecommendedAddon { name: "tidyverse (CRAN Package)", detail: "ชุดแพ็กเกจมาตรฐานรวม ggplot2, dplyr และ tidyr สำหรับวิเคราะห์ข้อมูล" }
        ],
        accent_color: "#276DC3",
        icon_key: ToolIconKey::R,
        docs_url: "https://cran.r-project.org/manuals.html",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://cran.r-project.org/bin/windows/base/",
                installer_label: "R for Windows Installer (.exe)",
                file_size: "85 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id RProject.R",
                requirements: "Windows 10/11 64-bit",
                architecture_note: "ติดตั้งไว้ที่ C:\\Program Files\\R\\R-4.x.x และ RStudio จะตรวจพบอัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://cran.r-project.org/bin/macosx/",
                installer_label: "Homebrew R / CRAN macOS (.pkg)",
                file_size: "95 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install r",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "ติดตั้งผ่าน Homebrew เพื่อเรียกใช้ R และ Rscript จาก Terminal และเชื่อมกับ RStudio ได้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["ควรติดตั้ง R ตัวนี้ให้เสร็จก่อนติดตั้ง RStudio Desktop"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง R ผ่าน winget หรือ CRAN",
                        detail: "รันคำสั่ง winget ด้านล่างหรือดาวน์โหลดไฟล์ .exe จาก cran.r-project.org แล้วกดติดตั้งตามค่าเริ่มต้น",
                        command: Some("winget install -e --id RProject.R"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: ติดตั้ง RStudio Desktop เพิ่มเติม (แนะนำ)",
                        detail: "หลังติดตั้ง R เสร็จ สามารถกดติดตั้ง \"RStudio Desktop\" ที่อยู่ในหมวด Data Science & AI เพื่อให้เขียนโค้ดและดูกราฟได้สะดวกขึ้น",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("\"C:\\Program Files\\R\\R-*\\bin\\Rscript.exe\" --version"),
                verify_expected: Some("แสดง Rscript (R) version 4.x.x"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง R ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งภาษา R และคำสั่ง Rscript ลงในระบบ",
                        command: Some("brew install r"),
                        warning: None,
                    }
                ],
                verify_command: Some("Rscript --version"),
                verify_expected: Some("แสดง Rscript (R) version 4.x.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ติดตั้งแพ็กเกจ tidyverse สำหรับวิเคราะห์ข้อมูล",
                description: "เปิด R Console หรือ RStudio แล้วติดตั้งชุดแพ็กเกจยอดนิยมด้วยคำสั่ง install.packages()",
                code_snippet: Some(OsPair { windows: "install.packages(\"tidyverse\")", macos: "install.packages(\"tidyverse\")" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "r-run-script",
                label: "รันไฟล์สคริปต์ .R จาก Terminal",
                description: "ประมวลผลโค้ด R แบบไม่เปิดหน้าต่าง Console ค้างไว้",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Rscript analysis.R", macos: "Rscript analysis.R" },
            },
            ToolCommand {
                id: "r-install-pkg",
                label: "ติดตั้งแพ็กเกจจาก CRAN ผ่าน CLI",
                description: "ติดตั้งไลบรารีเช่น ggplot2 หรือ dplyr ทันที",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Rscript -e \"install.packages('ggplot2', repos='https://cloud.r-project.org')\"", macos: "Rscript -e \"install.packages('ggplot2', repos='https://cloud.r-project.org')\"" },
            }
        ],
    },
    ITTool {
        id: "rstudio",
        name: "RStudio Desktop",
        developer: "Posit Software (PBC)",
        category: ToolCategoryId::DataAi,
        category_label: "Data Science & AI",
        license: "ฟรี / AGPLv3 Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "IDE ยอดนิยมอันดับหนึ่งสำหรับเขียนภาษา R แสดงตาราง Data Frame, กราฟ ggplot2 และทำรายงาน R Markdown ในหน้าจอเดียว",
        overview: "RStudio Desktop (โดย Posit) คือโปรแกรม IDE มาตรฐานที่ใช้เรียนวิชาสถิติและ Data Science ด้วยภาษา R แบ่งหน้าจอชัดเจนเป็น 4 ช่อง (Source Editor, Console, Environment/Data Viewer และ Plots/Help) ช่วยให้นักเรียนเห็นข้อมูลและกราฟทันทีขณะเขียนโค้ด",
        student_use_cases: &["เขียนสคริปต์วิเคราะห์ข้อมูลและเปิดดูตาราง Data Frame แบบคล้าย Excel ในหน้าจอ Environment", "สร้างรายงานวิชาสถิติและโปรเจกต์วิเคราะห์ข้อมูลแบบผสมโค้ด+กราฟด้วย R Markdown / Quarto (PDF/HTML)", "ติดตั้งและจัดการแพ็กเกจ R ผ่านปุ่ม Packages ได้โดยไม่ต้องพิมพ์คำสั่งเอง"],
        recommended_addons: &[
            RecommendedAddon { name: "R (Statistical Computing)", detail: "ต้องติดตั้งตัวภาษา R ก่อนเสมอ เพื่อให้ RStudio มี Engine สำหรับประมวลผลโค้ด" }
        ],
        accent_color: "#75AADB",
        icon_key: ToolIconKey::Rstudio,
        docs_url: "https://docs.posit.co/ide/user/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://posit.co/download/rstudio-desktop/",
                installer_label: "RStudio Desktop Windows Installer (.exe)",
                file_size: "230 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Posit.RStudio",
                requirements: "Windows 10/11 64-bit · ต้องติดตั้ง R (RProject.R) ไว้ในเครื่องแล้ว",
                architecture_note: "เมื่อเปิดครั้งแรก RStudio จะตรวจหาตำแหน่ง R ที่ติดตั้งไว้ในเครื่องโดยอัตโนมัติ",
            },
            macos: PlatformDownload {
                url: "https://posit.co/download/rstudio-desktop/",
                installer_label: "RStudio Desktop macOS DMG / Homebrew Cask",
                file_size: "275 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask rstudio",
                requirements: "macOS 13+ · Apple Silicon & Intel · ต้องติดตั้ง R ไว้ในเครื่องแล้ว",
                architecture_note: "ติดตั้งลงโฟลเดอร์ Applications พร้อมใช้งานคู่กับ R ที่ติดตั้งผ่าน Homebrew หรือ CRAN",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["ติดตั้ง R (Statistical Computing) ก่อนเปิดใช้งาน RStudio"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง RStudio Desktop",
                        detail: "รันคำสั่ง winget ด้านล่างหรือดาวน์โหลดตัวติดตั้งจาก posit.co แล้วกด Next จนเสร็จ",
                        command: Some("winget install -e --id Posit.RStudio"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิดโปรแกรมและทดสอบรันโค้ด R",
                        detail: "เปิด RStudio Desktop จาก Start Menu > สร้างไฟล์ R Script ใหม่ (Ctrl + Shift + N) แล้วพิมพ์ summary(cars) กด Ctrl + Enter เพื่อทดสอบ",
                        command: None,
                        warning: Some("หากเปิดแล้วขึ้นข้อความไม่พบ R ให้กลับไปติดตั้งรายการ \"R (Statistical Computing)\" ในหมวดนี้ก่อน"),
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["ติดตั้ง R (brew install r หรือ CRAN .pkg) แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง RStudio Desktop ผ่าน Homebrew Cask",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications แล้วเปิดใช้งานได้ทันที",
                        command: Some("brew install --cask rstudio"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "รันโค้ดทีละบรรทัดและดูผลใน Console ทันที",
                description: "วางเคอร์เซอร์ไว้ที่บรรทัดโค้ดในช่อง Source แล้วกด Ctrl + Enter (Windows) หรือ Cmd + Enter (macOS) เพื่อสั่งรันเฉพาะบรรทัดนั้น",
                code_snippet: None,
                tip: None,
            },
            GuideStep {
                title: "กด Export กราฟจากช่อง Plots ไปใส่รายงาน",
                description: "เมื่อสั่ง plot() หรือ ggplot() สามารถกด Export > Save as Image หรือ Copy to Clipboard ได้ทันที",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "rstudio-run-line",
                label: "รันบรรทัดปัจจุบันหรือโค้ดที่คลุมไว้",
                description: "คีย์ลัดหลักสำหรับรันคำสั่ง R ทีละขั้น",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Enter", macos: "Cmd + Enter" },
            },
            ToolCommand {
                id: "rstudio-assign",
                label: "พิมพ์เครื่องหมายกำหนดค่า (<-)",
                description: "คีย์ลัดสร้างโอเปอเรเตอร์ <- ของภาษา R อย่างรวดเร็ว",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Alt + -", macos: "Option + -" },
            },
            ToolCommand {
                id: "rstudio-pipe",
                label: "พิมพ์เครื่องหมาย Pipe (|> หรือ %>%)",
                description: "คีย์ลัดต่อท่อข้อมูลสำหรับ tidyverse / dplyr",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + M", macos: "Cmd + Shift + M" },
            }
        ],
    },
    ITTool {
        id: "php",
        name: "PHP (Standalone CLI)",
        developer: "The PHP Group",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / PHP License Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ตัวรันภาษา PHP แบบเดี่ยว (CLI + Built-in Server) สำหรับพัฒนาเว็บ PHP/Laravel ด้วย VS Code โดยไม่ต้องเปิด XAMPP",
        overview: "PHP Standalone ช่วยให้นักเรียนรันคำสั่ง php ใน Terminal และเปิดเว็บเซิร์ฟเวอร์จำลองในตัว (php -S localhost:8000) ได้ทันที เหมาะสำหรับผู้ที่พัฒนาเว็บ Backend ด้วย VS Code, Laravel หรือใช้งานคู่กับฐานข้อมูล MySQL/MariaDB/Docker แยกต่างหากโดยไม่ต้องการชุด XAMPP ขนาดใหญ่",
        student_use_cases: &["รันโค้ด PHP และทดสอบหน้าเว็บทันทีด้วยเซิร์ฟเวอร์ในตัว (php -S localhost:8000)", "ใช้งานร่วมกับ Composer และ Laravel Artisan ใน Terminal ของ VS Code", "เชื่อมต่อกับ MySQL Server, MariaDB หรือ PostgreSQL ที่รันแยกหรือรันใน Docker"],
        recommended_addons: &[
            RecommendedAddon { name: "PHP Intelephense (VS Code)", detail: "ส่วนขยายเติมโค้ดและตรวจสอบ Syntax ภาษา PHP ที่เร็วและแม่นยำ" },
            RecommendedAddon { name: "Composer", detail: "ตัวจัดการแพ็กเกจมาตรฐานของภาษา PHP สำหรับติดตั้งไลบรารีและสร้างโปรเจกต์ Laravel" }
        ],
        accent_color: "#777BB4",
        icon_key: ToolIconKey::Php,
        docs_url: "https://www.php.net/docs.php",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://windows.php.net/download/",
                installer_label: "PHP 8.4 Thread-Safe (WinGet / ZIP)",
                file_size: "34 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id PHP.PHP.8.4",
                requirements: "Windows 10/11 64-bit · Visual C++ Redistributable",
                architecture_note: "ติดตั้งผ่าน winget จะเพิ่มคำสั่ง php เข้า PATH ให้อัตโนมัติ พร้อมไฟล์ php.ini-development สำหรับเปิด Extension (เช่น pdo_mysql)",
            },
            macos: PlatformDownload {
                url: "https://www.php.net/manual/en/install.macosx.php",
                installer_label: "Homebrew PHP Formula",
                file_size: "55 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install php",
                requirements: "macOS 13+ · Apple Silicon & Intel",
                architecture_note: "Homebrew ติดตั้ง PHP รุ่นล่าสุดพร้อม Extension พื้นฐาน (pdo_mysql, pdo_pgsql, mbstring, curl) ครบพร้อมใช้ทันที",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "3–5 นาที",
                prerequisites: &["ติดตั้ง Visual C++ Redistributable (หากยังไม่มี)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง PHP 8.4 ผ่าน winget",
                        detail: "รันคำสั่ง winget ด้านล่างแล้วปิด-เปิด PowerShell ใหม่เพื่อให้ PATH อัปเดต",
                        command: Some("winget install -e --id PHP.PHP.8.4"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เปิด Extension ที่จำเป็นใน php.ini (หากต่อฐานข้อมูล)",
                        detail: "คัดลอก php.ini-development เป็น php.ini ในโฟลเดอร์ที่ติดตั้ง PHP แล้วเอาเครื่องหมาย ; หน้า extension=mysqli, extension=pdo_mysql และ extension=mbstring ออก",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("php -v"),
                verify_expected: Some("แสดง PHP 8.4.x (cli)"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เชื่อมต่อ MySQL ไม่ได้ ฟ้อง \"could not find driver\" หรือ \"mysqli not found\"",
                        solution: "ตรวจสอบไฟล์ php.ini ว่าเปิดใช้งาน extension_dir = \"ext\" และเอา ; หน้า extension=pdo_mysql กับ extension=mysqli ออกแล้ว",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "3–4 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง PHP ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้ง PHP เวอร์ชันล่าสุดลง PATH ทันที",
                        command: Some("brew install php"),
                        warning: None,
                    }
                ],
                verify_command: Some("php -v"),
                verify_expected: Some("แสดง PHP 8.x (cli)"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เปิดเว็บเซิร์ฟเวอร์จำลองในโฟลเดอร์โปรเจกต์ทันที",
                description: "ไม่ต้องย้ายไฟล์ไปไว้ใน htdocs สามารถรันเซิร์ฟเวอร์ PHP ในโฟลเดอร์โค้ดปัจจุบันแล้วเปิด http://localhost:8000 ได้เลย",
                code_snippet: Some(OsPair { windows: "php -S localhost:8000", macos: "php -S localhost:8000" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "php-serve",
                label: "เปิดเซิร์ฟเวอร์จำลอง PHP พอร์ต 8000",
                description: "รันเว็บ PHP จากโฟลเดอร์ปัจจุบันทันทีโดยไม่ต้องใช้ Apache/XAMPP",
                group: CommandGroup::Cli,
                command: OsPair { windows: "php -S localhost:8000", macos: "php -S localhost:8000" },
            },
            ToolCommand {
                id: "php-modules",
                label: "ดูรายชื่อ Extension ที่เปิดใช้งานอยู่",
                description: "ตรวจสอบว่ามี pdo_mysql, mysqli, curl, gd พร้อมใช้งานหรือไม่",
                group: CommandGroup::Cli,
                command: OsPair { windows: "php -m", macos: "php -m" },
            },
            ToolCommand {
                id: "php-ini",
                label: "เช็กตำแหน่งไฟล์ตั้งค่า php.ini",
                description: "ดูว่า PHP กำลังโหลดไฟล์ php.ini จากโฟลเดอร์ไหน",
                group: CommandGroup::Config,
                command: OsPair { windows: "php --ini", macos: "php --ini" },
            }
        ],
    },
    ITTool {
        id: "bun",
        name: "Bun (JS/TS Runtime)",
        developer: "Oven (Jarred Sumner)",
        category: ToolCategoryId::WebRuntime,
        category_label: "Web, Mobile & Languages",
        license: "ฟรี / MIT Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "Runtime ยุคใหม่ความเร็วสูงสำหรับ JavaScript & TypeScript รันไฟล์ .ts ได้ทันที พร้อม Package Manager และ Test Runner ในตัว",
        overview: "Bun คือ All-in-One JavaScript & TypeScript Toolkit ที่ออกแบบให้แทนที่หรือใช้คู่กับ Node.js โดยมีความเร็วในการติดตั้งแพ็กเกจ (bun install) และรันโค้ดสูงกว่ามาก สามารถรันไฟล์ .ts / .tsx ได้ทันทีโดยไม่ต้องตั้งค่า tsconfig หรือ ts-node เพิ่มเติม และเข้ากันได้กับแพ็กเกจบน npm",
        student_use_cases: &["รันไฟล์ TypeScript (.ts) และสคริปต์ JavaScript ได้ตรง ๆ ในคำสั่งเดียว (bun run index.ts)", "ติดตั้งแพ็กเกจโปรเจกต์ React / Vite / Next.js ได้เร็วกว่า npm หลายเท่าด้วย bun install", "สร้าง Backend API ความเร็วสูงด้วย ElysiaJS หรือ Hono และรัน Unit Test ด้วย bun test ในตัว"],
        recommended_addons: &[
            RecommendedAddon { name: "Bun for Visual Studio Code", detail: "รองรับ Debug โค้ด TypeScript/JavaScript ที่รันด้วย Bun โดยตรงใน VS Code" }
        ],
        accent_color: "#F472B6",
        icon_key: ToolIconKey::Bun,
        docs_url: "https://bun.sh/docs",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://bun.sh/docs/installation",
                installer_label: "Windows Native Binary (WinGet)",
                file_size: "38 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Oven-sh.Bun",
                requirements: "Windows 10 (1809+) / Windows 11 64-bit",
                architecture_note: "รันแบบ Native บน Windows ไม่ต้องพึ่ง WSL และใช้แทนคำสั่ง npm/npx ด้วย bun/bunx ได้ทันที",
            },
            macos: PlatformDownload {
                url: "https://bun.sh/docs/installation",
                installer_label: "Homebrew Bun Formula",
                file_size: "36 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install bun",
                requirements: "macOS 13+ · Apple Silicon & Intel",
                architecture_note: "รองรับ Apple Silicon แบบ Native ทำงานเร็วและประหยัดหน่วยความจำมาก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["Windows 10/11 64-bit"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง Bun ผ่าน winget",
                        detail: "รันคำสั่ง winget ด้านล่างแล้วปิด-เปิด PowerShell ใหม่เพื่อให้คำสั่ง bun พร้อมใช้งาน",
                        command: Some("winget install -e --id Oven-sh.Bun"),
                        warning: None,
                    }
                ],
                verify_command: Some("bun --version"),
                verify_expected: Some("แสดงเลขเวอร์ชัน เช่น 1.x.x"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["ติดตั้ง Homebrew แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ติดตั้ง Bun ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้ง bun และ bunx ลงใน PATH ทันที",
                        command: Some("brew install bun"),
                        warning: None,
                    }
                ],
                verify_command: Some("bun --version"),
                verify_expected: Some("แสดงเลขเวอร์ชัน เช่น 1.x.x"),
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "สร้างและรันโปรเจกต์ TypeScript ในไม่กี่วินาที",
                description: "Bun รองรับ TypeScript ในตัวทันที ไม่ต้องติดตั้ง ts-node หรือคอมไพล์ก่อนรัน",
                code_snippet: Some(OsPair { windows: "bun init -y && bun run index.ts", macos: "bun init -y && bun run index.ts" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "bun-install",
                label: "ติดตั้งแพ็กเกจทั้งหมดอย่างรวดเร็ว",
                description: "ใช้แทน npm install (อ่านจาก package.json เดิมได้ทันที)",
                group: CommandGroup::Cli,
                command: OsPair { windows: "bun install", macos: "bun install" },
            },
            ToolCommand {
                id: "bun-run-ts",
                label: "รันไฟล์ TypeScript โดยตรง",
                description: "รันไฟล์ .ts พร้อมโหมดรีสตาร์ตอัตโนมัติเมื่อแก้โค้ด (--watch)",
                group: CommandGroup::Cli,
                command: OsPair { windows: "bun --watch run index.ts", macos: "bun --watch run index.ts" },
            },
            ToolCommand {
                id: "bun-test",
                label: "รัน Unit Tests ด้วย Test Runner ในตัว",
                description: "ทดสอบไฟล์ *.test.ts ที่เข้ากันได้กับสไตล์ Jest/Vitest",
                group: CommandGroup::Cli,
                command: OsPair { windows: "bun test", macos: "bun test" },
            },
            ToolCommand {
                id: "bun-x",
                label: "รันเครื่องมือ CLI ชั่วคราว (bunx)",
                description: "ใช้แทน npx เช่น สร้างโปรเจกต์ Vite หรือรันสคริปต์ต่าง ๆ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "bunx create-vite my-app", macos: "bunx create-vite my-app" },
            }
        ],
    },
    ITTool {
        id: "rufus",
        name: "Rufus",
        developer: "Pete Batard",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรี / GPLv3 Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "โปรแกรมเขียนไฟล์ ISO (Windows 10, Windows 11, Windows Server, Linux) ลงแฟลชไดรฟ์บน Windows ขนาดเล็กและเร็วมาก",
        overview: "Rufus คือเครื่องมือมาตรฐานบน Windows สำหรับสร้าง Bootable USB Drive จากไฟล์ ISO ของระบบปฏิบัติการ รองรับทั้ง Partition แบบ GPT (UEFI) และ MBR (BIOS เก่า) พร้อมตรวจเช็กค่า Hash SHA-256 และตัวเลือกปรับแต่งตัวติดตั้ง Windows 11 ในตัว",
        student_use_cases: &["สร้างแฟลชไดรฟ์ตัวติดตั้ง Windows 11 หรือ Windows 10 สำหรับล้างเครื่องและลงระบบใหม่", "สร้าง USB Boot สำหรับ Windows Server เพื่อลงเครื่องแล็บหรือเครื่องเซิร์ฟเวอร์จริง", "สร้าง Live USB ของ Ubuntu, Linux Mint, Fedora หรือ Arch Linux เพื่อทดลองใช้หรือทำ Dual-Boot"],
        recommended_addons: &[
            RecommendedAddon { name: "แฟลชไดรฟ์ USB 3.0 ขนาด 8–16 GB ขึ้นไป", detail: "ข้อมูลทั้งหมดในแฟลชไดรฟ์จะถูกลบระหว่างสร้างตัวบูต ควรสำรองไฟล์สำคัญออกก่อน" },
            RecommendedAddon { name: "balenaEtcher (หากใช้ macOS)", detail: "ฝั่ง macOS สามารถเลือกใช้ balenaEtcher ที่แยกอยู่ในหมวดนี้เพื่อแฟลช Linux ISO แทนได้" }
        ],
        accent_color: "#1D4ED8",
        icon_key: ToolIconKey::Rufus,
        docs_url: "https://rufus.ie/en/",
        manual_download_only: false,
        supported_os: Some(&[PlatformOS::Windows]),
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://rufus.ie/en/",
                installer_label: "Rufus Portable / Installer (.exe)",
                file_size: "1.5 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Rufus.Rufus",
                requirements: "Windows 10/11 · แฟลชไดรฟ์ว่าง 8 GB+",
                architecture_note: "Rufus มีขนาดเล็กมาก (~1.5 MB) รันได้ทันทีโดยแทบไม่กินทรัพยากรเครื่อง",
            },
            macos: PlatformDownload {
                url: "https://rufus.ie/en/",
                installer_label: "รองรับเฉพาะ Windows (macOS ใช้ balenaEtcher แทน)",
                file_size: "Windows Only",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://rufus.ie/en/\"",
                requirements: "รองรับเฉพาะ Windows 10/11",
                architecture_note: "Rufus พัฒนาสำหรับ Windows เท่านั้น — ฝั่ง macOS ให้เลือกใช้ \"balenaEtcher\" ที่แยกอยู่ในหมวดนี้แทน",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2 นาที",
                prerequisites: &["เตรียมแฟลชไดรฟ์ขนาดอย่างน้อย 8 GB (Windows 11 แนะนำ 16 GB) ที่สำรองข้อมูลออกหมดแล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้งหรือดาวน์โหลด Rufus",
                        detail: "รันคำสั่ง winget หรือดาวน์โหลดไฟล์ .exe จาก rufus.ie แล้วเปิดใช้งาน (กด Yes เมื่อ Windows ถามสิทธิ์ UAC)",
                        command: Some("winget install -e --id Rufus.Rufus"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เลือกแฟลชไดรฟ์และไฟล์ ISO ที่ดาวน์โหลดมา",
                        detail: "ช่อง Device: เลือกชื่อแฟลชไดรฟ์ให้ถูกต้อง > ช่อง Boot selection: กด SELECT แล้วเลือกไฟล์ .iso ที่ต้องการ",
                        command: None,
                        warning: Some("ตรวจชื่อไดรฟ์ให้แน่ใจว่าเป็นแฟลชไดรฟ์ ไม่ใช่ External Harddisk เพราะข้อมูลในไดรฟ์ที่เลือกจะถูกลบทั้งหมด"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ตั้งค่า Partition Scheme ให้ตรงกับเครื่องเป้าหมาย",
                        detail: "คอมพิวเตอร์ยุคใหม่เลือก Partition scheme = GPT และ Target system = UEFI (non CSM) ส่วนเครื่องเก่ามากที่ไม่มี UEFI ให้เลือก MBR",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: กด START และรอจนแถบสีเขียวขึ้น READY",
                        detail: "กด OK เมื่อถามยืนยัน รอ 3–8 นาทีจนขึ้นสถานะ READY จากนั้นกด CLOSE และ Eject USB อย่างปลอดภัย",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "เปิดเครื่องแล้วไม่บูตเข้าแฟลชไดรฟ์",
                        solution: "รีสตาร์ทเครื่องแล้วกดปุ่ม Boot Menu รัวๆ (Dell/Lenovo: F12, HP: F9/Esc, ASUS: F8/Esc, Acer: F12, MSI: F11) แล้วเลือกชื่อ USB ที่ขึ้นต้นด้วย UEFI",
                        command: None,
                    },
                    TroubleshootingItem {
                        problem: "สร้าง USB Linux แล้วขึ้น Error ระหว่างบูต",
                        solution: "ให้ลองปิด Secure Boot ใน BIOS ชั่วคราว หรือลองเขียนไฟล์ ISO ใหม่ด้วยโหมด DD Image ใน Rufus",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "—",
                prerequisites: &["Rufus รองรับเฉพาะระบบปฏิบัติการ Windows"],
                steps: &[
                    InstallStep {
                        title: "คำแนะนำสำหรับผู้ใช้ macOS",
                        detail: "Rufus ไม่มีเวอร์ชันสำหรับ macOS กรุณาเลือกติดตั้ง \"balenaEtcher\" ที่แยกอยู่ในหมวดระบบปฏิบัติการ & Boot แทน",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ตรวจสอบค่า SHA-256 ของไฟล์ ISO ก่อนเขียนลง USB",
                description: "ใน Rufus กดปุ่มเครื่องหมายถูกสีน้ำเงินข้างช่อง SELECT หรือใช้คำสั่งใน PowerShell เพื่อยืนยันว่าไฟล์ ISO สมบูรณ์ไม่เสียหาย",
                code_snippet: Some(OsPair { windows: "Get-FileHash .\\ubuntu-24.04-desktop-amd64.iso -Algorithm SHA256", macos: "shasum -a 256 ~/Downloads/ubuntu-24.04-desktop-amd64.iso" }),
                tip: None,
            },
            GuideStep {
                title: "เข้า BIOS / Boot Menu เพื่อบูตจากแฟลชไดรฟ์",
                description: "เสียบแฟลชไดรฟ์ > กด Restart เครื่อง > กดปุ่ม Boot Menu ตามยี่ห้อ (F12 / F8 / F9 / Esc) แล้วเลือกบูตจาก USB (UEFI)",
                code_snippet: None,
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "rufus-hash",
                label: "ตรวจความถูกต้องไฟล์ ISO (SHA-256)",
                description: "เทียบค่า Hash กับหน้าเว็บทางการก่อนสร้าง USB Boot",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Get-FileHash .\\file.iso -Algorithm SHA256", macos: "shasum -a 256 ./file.iso" },
            },
            ToolCommand {
                id: "rufus-bootmenu",
                label: "ปุ่มลัดเข้า Boot Menu ยอดนิยม",
                description: "กดรัวๆ ทันทีหลังเปิดเครื่อง (ก่อนโลโก้ Windows ขึ้น)",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Dell/Acer/Lenovo: F12 | HP: F9 | ASUS: F8/Esc | MSI: F11", macos: "Intel Mac: กด Option ค้าง | Apple Silicon: กดปุ่ม Power ค้างไว้" },
            },
            ToolCommand {
                id: "rufus-uefi-reboot",
                label: "รีสตาร์ทเข้าหน้า BIOS/UEFI จาก Windows โดยตรง",
                description: "สั่งรีสตาร์ทเข้าหน้าตั้งค่า Firmware UEFI โดยไม่ต้องเดาปุ่มกด",
                group: CommandGroup::Cli,
                command: OsPair { windows: "shutdown /r /fw /t 0", macos: "shutdown /r /fw /t 0 (เฉพาะ Windows)" },
            }
        ],
    },
    ITTool {
        id: "balena-etcher",
        name: "balenaEtcher",
        developer: "Balena",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรี / Apache-2.0 Open Source",
        install_complexity: InstallComplexity::Easy,
        short_desc: "โปรแกรมเขียนไฟล์ OS Image (.iso / .img) ลงแฟลชไดรฟ์และ SD Card แบบ 3 ขั้นตอนพร้อมตรวจยืนยันอัตโนมัติ ทั้ง Windows และ macOS",
        overview: "balenaEtcher เป็นโปรแกรมแฟลชไฟล์ระบบปฏิบัติการ Linux และ Raspberry Pi OS ที่ใช้งานง่ายและปลอดภัยที่สุด (ป้องกันการเลือกฮาร์ดดิสก์หลักของเครื่องผิดพลาด) พร้อมตรวจทานข้อมูลหลังเขียนเสร็จอัตโนมัติ รองรับทั้ง Windows และ macOS",
        student_use_cases: &["สร้าง Live USB สำหรับ Ubuntu, Linux Mint, Fedora หรือ Arch Linux บน macOS และ Windows", "แฟลชไฟล์ระบบปฏิบัติการลง microSD Card สำหรับทำโปรเจกต์ IoT ด้วย Raspberry Pi", "ตรวจสอบความถูกต้องของข้อมูลหลังแฟลชอัตโนมัติ ลดปัญหาบูตไม่ติดจากแฟลชไดรฟ์เสีย"],
        recommended_addons: &[
            RecommendedAddon { name: "แฟลชไดรฟ์ USB 3.0 หรือ microSD Card 8–32 GB", detail: "สำรองไฟล์สำคัญออกก่อนเริ่มแฟลช เพราะข้อมูลเดิมจะถูกลบทั้งหมด" }
        ],
        accent_color: "#4D942B",
        icon_key: ToolIconKey::Balenaetcher,
        docs_url: "https://etcher.balena.io/",
        manual_download_only: false,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://etcher.balena.io/",
                installer_label: "balenaEtcher Windows Installer (.exe)",
                file_size: "155 MB",
                package_manager: PackageManager::Winget,
                cli_command: "winget install -e --id Balena.Etcher",
                requirements: "Windows 10/11 64-bit · แฟลชไดรฟ์หรือ SD Card",
                architecture_note: "เหมาะมากสำหรับแฟลชไฟล์ Linux ISO และ Raspberry Pi OS (สำหรับ Windows ISO แนะนำใช้ Rufus)",
            },
            macos: PlatformDownload {
                url: "https://etcher.balena.io/",
                installer_label: "balenaEtcher macOS DMG / Homebrew Cask",
                file_size: "140 MB",
                package_manager: PackageManager::Brew,
                cli_command: "brew install --cask balenaetcher",
                requirements: "macOS 12+ · Apple Silicon & Intel",
                architecture_note: "เครื่องมือแฟลช USB Linux และ SD Card ยอดนิยมบน macOS ใช้งานง่ายใน 3 คลิก",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["เตรียมแฟลชไดรฟ์หรือ SD Card ที่สำรองข้อมูลแล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง balenaEtcher",
                        detail: "รันคำสั่ง winget ด้านล่างหรือดาวน์โหลดไฟล์ .exe จาก etcher.balena.io",
                        command: Some("winget install -e --id Balena.Etcher"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เลือกไฟล์ > เลือกไดรฟ์ > กด Flash",
                        detail: "เปิด balenaEtcher > Flash from file (เลือก .iso หรือ .img) > Select target (เลือก USB/SD Card) > กด Flash! และรอจนขึ้น Flash Complete",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "2–3 นาที",
                prerequisites: &["เตรียมแฟลชไดรฟ์ว่าง 8 GB+ และไฟล์ Linux ISO หรือ .img"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ติดตั้ง balenaEtcher ผ่าน Homebrew",
                        detail: "รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications",
                        command: Some("brew install --cask balenaetcher"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เลือกไฟล์ ISO > เลือก USB > กด Flash",
                        detail: "เปิด balenaEtcher > Flash from file > Select target > กด Flash และใส่รหัสผ่าน Mac เพื่อเริ่มเขียนและตรวจสอบอัตโนมัติ",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ตรวจสอบดิสก์ภายนอกที่เสียบอยู่ก่อนแฟลช",
                description: "ตรวจสอบรายชื่อ USB Drive ในเครื่องเพื่อความมั่นใจก่อนเลือกไดรฟ์เป้าหมาย",
                code_snippet: Some(OsPair { windows: "Get-Disk | Where-Object BusType -eq \"USB\"", macos: "diskutil list external" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "etcher-disks",
                label: "ตรวจสอบรายชื่อแฟลชไดรฟ์ / SD Card ที่เสียบอยู่",
                description: "แสดงเฉพาะอุปกรณ์เก็บข้อมูลภายนอกเพื่อเช็กขนาดก่อนแฟลช",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Get-Disk | Where-Object BusType -eq \"USB\"", macos: "diskutil list external" },
            },
            ToolCommand {
                id: "etcher-hash",
                label: "ตรวจค่า SHA-256 ของไฟล์ ISO ก่อนแฟลช",
                description: "ยืนยันความสมบูรณ์ของไฟล์ระบบปฏิบัติการ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Get-FileHash .\\linux.iso -Algorithm SHA256", macos: "shasum -a 256 ./linux.iso" },
            }
        ],
    },
    ITTool {
        id: "windows-11",
        name: "Windows 11 ISO",
        developer: "Microsoft",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ดาวน์โหลด ISO ฟรีจาก Microsoft (ใช้คู่กับ License แท้/สถาบัน)",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ไฟล์ติดตั้ง Windows 11 แท้จาก Microsoft พร้อมคู่มือทำ Clean Install ด้วย Rufus และคำสั่งซ่อมระบบ",
        overview: "ไฟล์ ISO ทางการของ Windows 11 จาก Microsoft สำหรับการติดตั้ง Windows 11 ใหม่แบบสะอาด (Clean Install) ด้วยแฟลชไดรฟ์ที่สร้างจาก Rufus หรือใช้ทำ Virtual Machine เพื่อฝึกวิชาดูแลระบบและเชื่อมต่อ Domain",
        student_use_cases: &["ล้างเครื่องและติดตั้ง Windows 11 ใหม่ด้วยตัวเองอย่างสะอาดและปลอดภัยจากมัลแวร์", "ฝึกแบ่งพาร์ทิชัน GPT/UEFI, ติดตั้งไดรเวอร์ และตั้งค่าความปลอดภัยพื้นฐาน", "ใช้ทำ Virtual Machine เพื่อฝึกซ่อมระบบ (sfc, DISM) และการเชื่อมต่อ Domain กับ Windows Server"],
        recommended_addons: &[
            RecommendedAddon { name: "Rufus", detail: "ใช้เขียนไฟล์ Windows 11 ISO ลงแฟลชไดรฟ์ 8–16 GB เพื่อบูตลงเครื่องจริง" },
            RecommendedAddon { name: "Azure Dev Tools for Teaching", detail: "นักศึกษา IT หลายสถาบันสามารถรับ Product Key Windows แท้ฟรีผ่านอีเมลมหาวิทยาลัย" }
        ],
        accent_color: "#0078D4",
        icon_key: ToolIconKey::Windows11,
        docs_url: "https://www.microsoft.com/en-us/software-download/windows11",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.microsoft.com/en-us/software-download/windows11",
                installer_label: "Windows 11 Official ISO / Media Creation Tool",
                file_size: "5.5 GB – 6.2 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://www.microsoft.com/en-us/software-download/windows11\"",
                requirements: "CPU 64-bit 2 Core+ · RAM 4 GB+ (แนะนำ 8 GB+) · SSD 64 GB+ · UEFI + TPM 2.0",
                architecture_note: "ในหน้าเว็บ Microsoft เลือกหัวข้อ \"Download Windows 11 Disk Image (ISO) for x64 devices\"",
            },
            macos: PlatformDownload {
                url: "https://www.microsoft.com/en-us/software-download/windows11",
                installer_label: "Windows 11 Official ISO (ARM64 / x64 สำหรับ VM)",
                file_size: "5.5 GB – 6.2 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://www.microsoft.com/en-us/software-download/windows11\"",
                requirements: "macOS · ใช้คู่กับ UTM / Parallels / VMware Fusion",
                architecture_note: "Mac Apple Silicon (M1–M4) แนะนำใช้ Windows 11 ARM64 บน UTM หรือ VMware Fusion",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "25–40 นาที",
                prerequisites: &["สำรองข้อมูลสำคัญทั้งหมดออกจากไดรฟ์ C: ลงฮาร์ดดิสก์ภายนอกหรือคลาวด์ก่อน", "เตรียมแฟลชไดรฟ์ USB ที่สร้างตัวบูตด้วย Rufus จากไฟล์ Windows 11 ISO แล้ว", "เตรียมไฟล์ไดรเวอร์ Wi-Fi ของรุ่นโน้ตบุ๊กเก็บไว้ในแฟลชไดรฟ์เผื่อต่อเน็ตตอนตั้งค่าครั้งแรกไม่ได้"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Windows 11 ISO แท้จาก Microsoft",
                        detail: "เปิดเว็บ microsoft.com/software-download/windows11 > เลือก \"Download Windows 11 Disk Image (ISO)\" > เลือก Windows 11 (multi-edition ISO) > เลือกภาษาแล้วกดดาวน์โหลด",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เขียนไฟล์ ISO ลงแฟลชไดรฟ์ด้วย Rufus",
                        detail: "เปิด Rufus > เลือกแฟลชไดรฟ์ > เลือกไฟล์ Windows 11 ISO > ตั้ง Partition scheme = GPT (UEFI) > กด START รอจนขึ้น READY",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: บูตจาก USB และเลือกพาร์ทิชันติดตั้ง",
                        detail: "รีสตาร์ทเครื่องเข้า Boot Menu (F12/F9/F8) > เลือกบูตจาก UEFI USB > เลือก Custom: Install Windows only > เลือกลบเฉพาะพาร์ทิชันระบบเดิมแล้วกด Next",
                        command: None,
                        warning: Some("ระวังอย่าลบพาร์ทิชันไดรฟ์ D: ที่เก็บข้อมูลงานไว้ (ดูจากขนาดพื้นที่ GB ให้แน่ใจก่อนกด Delete)"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: อัปเดต Windows Update และลงโปรแกรมผ่าน MIT",
                        detail: "เมื่อเข้าหน้า Desktop แล้ว เปิด Settings > Windows Update เพื่อดึงไดรเวอร์ทั้งหมด จากนั้นใช้ Multi IT Tool ลงโปรแกรมเรียนครบชุด",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("winver"),
                verify_expected: Some("เปิดหน้าต่าง About Windows แสดง Windows 11"),
                troubleshooting: &[
                    TroubleshootingItem {
                        problem: "หน้าติดตั้ง Windows 11 มองไม่เห็น SSD (Intel Gen 11–14)",
                        solution: "ดาวน์โหลดไดรเวอร์ Intel RST (VMD) จากเว็บผู้ผลิตโน้ตบุ๊ก แตกไฟล์ใส่แฟลชไดรฟ์ แล้วกด \"Load driver\" ในหน้าเลือกไดรฟ์ติดตั้ง",
                        command: None,
                    }
                ],
            },
            macos: DetailedInstallGuide {
                estimated_time: "20–30 นาที (ผ่าน VM)",
                prerequisites: &["ติดตั้ง UTM (Apple Silicon) หรือ VMware Fusion"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Windows 11 ISO จาก Microsoft",
                        detail: "เลือกไฟล์ ISO ให้ตรงกับสถาปัตยกรรม (ARM64 สำหรับ Mac M1–M4 หรือ x64 สำหรับ Intel Mac)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้าง VM ใหม่และแนบไฟล์ ISO",
                        detail: "เปิด UTM / VMware Fusion > Create New VM > เลือก Windows > แนบไฟล์ ISO > กำหนด RAM 4–8 GB และพื้นที่ดิสก์ 64 GB แล้วเริ่มติดตั้ง",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ตรวจสอบและซ่อมไฟล์ระบบ Windows 11 เมื่อเครื่องรวน",
                description: "เปิด PowerShell แบบ Run as Administrator แล้วรันคำสั่ง DISM และ SFC เพื่อซ่อมไฟล์ระบบอัตโนมัติ",
                code_snippet: Some(OsPair { windows: "DISM /Online /Cleanup-Image /RestoreHealth\nsfc /scannow", macos: "# ใช้คำสั่งนี้ภายในเครื่อง Windows 11 หรือ Windows VM\nsfc /scannow" }),
                tip: None,
            },
            GuideStep {
                title: "อัปเดตโปรแกรมทั้งหมดในเครื่องด้วยคำสั่งเดียว",
                description: "ใช้ winget อัปเดตซอฟต์แวร์พื้นฐานทั้งหมดให้เป็นเวอร์ชันล่าสุด",
                code_snippet: Some(OsPair { windows: "winget upgrade --all", macos: "brew update && brew upgrade" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "win11-sfc",
                label: "สแกนและซ่อมไฟล์ระบบ Windows (SFC)",
                description: "ตรวจซ่อมไฟล์ระบบที่เสียหาย (ต้องรันใน PowerShell Admin)",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sfc /scannow", macos: "sfc /scannow (รันใน Windows VM)" },
            },
            ToolCommand {
                id: "win11-ipconfig",
                label: "ดูค่า IP / Gateway / DNS และล้าง DNS Cache",
                description: "ตรวจสอบการ์ดเครือข่ายและล้างแคช DNS เมื่อเน็ตมีปัญหา",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ipconfig /all && ipconfig /flushdns", macos: "ifconfig && sudo dscacheutil -flushcache" },
            },
            ToolCommand {
                id: "win11-sysinfo",
                label: "ดูสเปกเครื่องและเวอร์ชัน Windows 11 ละเอียด",
                description: "แสดงรุ่น OS, Build, RAM และ BIOS",
                group: CommandGroup::Cli,
                command: OsPair { windows: "systeminfo | findstr /B /C:\"OS Name\" /C:\"OS Version\"", macos: "sw_vers" },
            },
            ToolCommand {
                id: "win11-taskmgr",
                label: "เปิด Task Manager ทันที",
                description: "ตรวจสอบ CPU, RAM, Disk และปิดโปรแกรมที่ค้าง",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Shift + Esc", macos: "Cmd + Option + Esc" },
            }
        ],
    },
    ITTool {
        id: "windows-10",
        name: "Windows 10 ISO",
        developer: "Microsoft",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ดาวน์โหลด ISO ฟรีจาก Microsoft (ใช้คู่กับ License แท้/สถาบัน)",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ไฟล์ติดตั้ง Windows 10 แท้จาก Microsoft สำหรับเครื่องรุ่นเก่าที่ไม่มี TPM 2.0 และใช้ทำเครื่อง Client Lab ใน VirtualBox",
        overview: "ไฟล์ Windows 10 ISO ทางการจาก Microsoft เหมาะสำหรับเครื่องคอมพิวเตอร์รุ่นเก่าที่ไม่รองรับข้อกำหนด TPM 2.0 ของ Windows 11 หรือใช้สร้างเครื่องลูก (Windows Client VM) น้ำหนักเบาใน VirtualBox เพื่อฝึกเชื่อมต่อ Domain กับ Windows Server ในห้องแล็บ",
        student_use_cases: &["สร้างเครื่องลูก Windows 10 VM ใน VirtualBox (ใช้ RAM น้อยกว่า Win11) เพื่อฝึก Join Domain กับ Active Directory", "ลงระบบใหม่ให้คอมพิวเตอร์หรือโน้ตบุ๊กรุ่นเก่าที่ไม่มีชิป TPM 2.0", "ทดสอบความเข้ากันได้ของซอฟต์แวร์หรือโปรแกรมแล็บเฉพาะทางที่รองรับ Windows 10"],
        recommended_addons: &[
            RecommendedAddon { name: "Rufus", detail: "ใช้เขียนไฟล์ Windows 10 ISO ลงแฟลชไดรฟ์ 8 GB รองรับทั้ง UEFI (GPT) และ Legacy BIOS (MBR)" },
            RecommendedAddon { name: "Oracle VirtualBox", detail: "เหมาะมากสำหรับจำลองเครื่องลูก Windows 10 คู่กับ Windows Server ในวง Internal Network" }
        ],
        accent_color: "#0078D7",
        icon_key: ToolIconKey::Windows10,
        docs_url: "https://www.microsoft.com/en-us/software-download/windows10ISO",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.microsoft.com/en-us/software-download/windows10ISO",
                installer_label: "Windows 10 Official ISO / Media Creation Tool",
                file_size: "5.1 GB – 5.7 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://www.microsoft.com/en-us/software-download/windows10ISO\"",
                requirements: "CPU 64-bit 1 GHz+ · RAM 2–4 GB+ · พื้นที่ 32 GB+ · ไม่บังคับ TPM 2.0",
                architecture_note: "บน Windows ใช้ Media Creation Tool เลือก \"Create installation media (ISO file)\" เพื่อบันทึกเป็นไฟล์ .iso",
            },
            macos: PlatformDownload {
                url: "https://www.microsoft.com/en-us/software-download/windows10ISO",
                installer_label: "Windows 10 Official ISO (64-bit)",
                file_size: "5.7 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://www.microsoft.com/en-us/software-download/windows10ISO\"",
                requirements: "macOS · ใช้คู่กับ VirtualBox (Intel) หรือ UTM",
                architecture_note: "เมื่อเปิดลิงก์จาก macOS เว็บไซต์ Microsoft จะแสดงปุ่มดาวน์โหลดไฟล์ Windows 10 ISO โดยตรง",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "20–35 นาที",
                prerequisites: &["สำรองไฟล์สำคัญออกจากไดรฟ์ C: ก่อนลงเครื่องจริง หรือติดตั้ง VirtualBox หากทำเครื่องแล็บ VM", "แฟลชไดรฟ์ 8 GB+ (กรณีลงเครื่องจริงด้วย Rufus)"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลด Windows 10 ISO จากเว็บไซต์ Microsoft",
                        detail: "เปิดเว็บ microsoft.com/software-download/windows10ISO > ดาวน์โหลด Media Creation Tool > เลือก \"Create installation media for another PC\" > เลือกบันทึกเป็น \"ISO file\"",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้าง USB Boot ด้วย Rufus หรือแนบใน VirtualBox",
                        detail: "หากลงเครื่องจริง เปิด Rufus เลือกไฟล์ Windows 10 ISO ตั้ง GPT (เครื่องใหม่) หรือ MBR (เครื่อง BIOS เก่า) แล้วกด START ส่วนใน VirtualBox สามารถแนบไฟล์ ISO เพื่อติดตั้งได้ทันที",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ติดตั้ง Windows 10 และ Guest Additions (กรณี VM)",
                        detail: "เลือก Custom: Install Windows only > เมื่อติดตั้งเสร็จให้ลง VirtualBox Guest Additions เพื่อขยายหน้าจอเต็มจอและคัดลอกข้อความข้ามเครื่องได้",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: Some("winver"),
                verify_expected: Some("แสดงหน้าต่าง About Windows เวอร์ชัน Windows 10 22H2"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "20–30 นาที",
                prerequisites: &["VirtualBox (Intel Mac) หรือ UTM"],
                steps: &[
                    InstallStep {
                        title: "ดาวน์โหลดไฟล์ Windows 10 ISO โดยตรงและสร้าง VM",
                        detail: "เปิดลิงก์ดาวน์โหลดจาก Safari/Chrome บน macOS > เลือก Windows 10 (multi-edition ISO) > 64-bit Download > แนบเข้ากับ VM เพื่อติดตั้ง",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เชื่อมต่อเครื่องลูก Windows 10 เข้า Domain ในแล็บ",
                description: "ตั้งค่า DNS ของการ์ดแลนชี้ไปที่ IP ของ Windows Server (Domain Controller) แล้วเปิด System Properties > Change เพื่อ Join Domain",
                code_snippet: Some(OsPair { windows: "Add-Computer -DomainName \"lab.local\" -Restart", macos: "# รันคำสั่งนี้ใน PowerShell Admin ภายใน Windows 10 VM\nAdd-Computer -DomainName \"lab.local\" -Restart" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "win10-join",
                label: "เชื่อมต่อเครื่องเข้า Domain (PowerShell Admin)",
                description: "Join Domain เข้าหา Windows Server Active Directory ในแล็บ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Add-Computer -DomainName \"lab.local\" -Restart", macos: "Add-Computer -DomainName \"lab.local\" -Restart (ใน Windows VM)" },
            },
            ToolCommand {
                id: "win10-net",
                label: "เปิดหน้าตั้งค่าการ์ดเครือข่าย (Network Connections)",
                description: "ตั้งค่า Static IP และ DNS ชี้หา Domain Controller อย่างรวดเร็ว",
                group: CommandGroup::Cli,
                command: OsPair { windows: "ncpa.cpl", macos: "ncpa.cpl (ใน Windows VM)" },
            },
            ToolCommand {
                id: "win10-sfc",
                label: "ซ่อมไฟล์ระบบ Windows 10 (SFC)",
                description: "ตรวจสอบและซ่อมแซมไฟล์ระบบที่เสียหาย",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sfc /scannow", macos: "sfc /scannow (ใน Windows VM)" },
            }
        ],
    },
    ITTool {
        id: "windows-server-2022",
        name: "Windows Server 2022",
        developer: "Microsoft",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรีทดลองใช้งาน 180 วัน (Microsoft Evaluation Center)",
        install_complexity: InstallComplexity::Complex,
        short_desc: "ระบบปฏิบัติการเซิร์ฟเวอร์ยอดนิยมในห้องแล็บมหาลัย สำหรับเรียน Active Directory (AD DS), DNS, DHCP, GPO และ IIS",
        overview: "Windows Server 2022 Evaluation ISO จาก Microsoft Evaluation Center ให้สิทธิ์นักเรียนดาวน์โหลดไปใช้ฝึกทำแล็บฟรี 180 วัน เป็นรุ่นมาตรฐานที่ตำราและใบงานวิชา System Administration ส่วนใหญ่อ้างอิง เหมาะสำหรับลงบน VirtualBox จำลองเครือข่ายองค์กร",
        student_use_cases: &["ฝึกตั้งค่า Active Directory Domain Services (AD DS) สร้าง User, OU และ Group Policy (GPO)", "ตั้งค่าเซิร์ฟเวอร์ DNS, DHCP, File Server (SMB Sharing) และ Web Server (IIS)", "ทำแล็บจำลองเครือข่ายองค์กร (Windows Server 2022 + Windows 10/11 Client) บน VirtualBox"],
        recommended_addons: &[
            RecommendedAddon { name: "Oracle VirtualBox", detail: "แนะนำติดตั้ง Windows Server 2022 บน VirtualBox (RAM 4 GB, Disk 50 GB) เพื่อทำ Snapshot ย้อนกลับได้" },
            RecommendedAddon { name: "Rufus", detail: "ใช้เขียนไฟล์ ISO ลงแฟลชไดรฟ์หากต้องติดตั้งลงเครื่องเซิร์ฟเวอร์จริงในห้องแล็บ" }
        ],
        accent_color: "#0284C7",
        icon_key: ToolIconKey::Windowsserver,
        docs_url: "https://learn.microsoft.com/en-us/windows-server/",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022",
                installer_label: "Windows Server 2022 Evaluation ISO (180-Day Lab)",
                file_size: "4.9 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022\"",
                requirements: "CPU 64-bit รองรับ Virtualization · RAM 4 GB+ (สำหรับ VM) · พื้นที่ 45 GB+",
                architecture_note: "ตอนติดตั้งให้เลือกเวอร์ชัน \"Standard Evaluation (Desktop Experience)\" หากต้องการหน้าจอ GUI Server Manager",
            },
            macos: PlatformDownload {
                url: "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022",
                installer_label: "Windows Server 2022 Evaluation ISO (สำหรับ VM Lab)",
                file_size: "4.9 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022\"",
                requirements: "macOS + VirtualBox (Intel) หรือ UTM Emulation (Apple Silicon)",
                architecture_note: "Windows Server 2022 เป็น x64 แนะนำรันบน Intel Mac หรือเครื่องแล็บ Windows เพื่อความเร็วสูงสุด",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "20–30 นาที",
                prerequisites: &["ติดตั้ง Oracle VirtualBox (หรือเตรียม USB Boot ด้วย Rufus สำหรับเครื่องจริง)", "เปิด Virtualization (VT-x / AMD-V) ใน BIOS แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลด Windows Server 2022 ISO จาก Microsoft Evaluation Center",
                        detail: "เปิดลิงก์ทางการ > เลือก Download the ISO > กรอกข้อมูลพื้นฐาน > เลือกภาษา English (64-bit) เพื่อดาวน์โหลดไฟล์ .iso",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้าง VM ใน VirtualBox และเลือก Desktop Experience",
                        detail: "ตั้งค่า VM: RAM 4096 MB, 2 vCPU, Disk 50 GB > แนบไฟล์ ISO > เลือก \"Windows Server 2022 Standard Evaluation (Desktop Experience)\" เพื่อได้หน้าต่าง GUI ครบถ้วน",
                        command: None,
                        warning: Some("หากเผลอเลือกตัวที่ไม่มีคำว่า (Desktop Experience) จะได้โหมด Server Core ที่มีแต่หน้าจอดำ Command Prompt"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ตั้งรหัสผ่าน Administrator และกำหนด Static IP ก่อนลง AD DS",
                        detail: "ตั้งรหัสผ่านซับซ้อน > เปิด Server Manager > Local Server > เปลี่ยน Computer Name (เช่น DC01) และตั้งค่า Static IP (เช่น 192.168.10.10/24)",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: ติดตั้ง Active Directory (AD DS) และ DNS",
                        detail: "ติดตั้ง Role ผ่าน Server Manager หรือรันคำสั่ง PowerShell ด้านล่าง",
                        command: Some("Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools"),
                        warning: None,
                    }
                ],
                verify_command: Some("dcdiag /q"),
                verify_expected: Some("ไม่มีข้อความ Error แสดงเมื่อ Promote เป็น Domain Controller สำเร็จ"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "25–35 นาที",
                prerequisites: &["ติดตั้ง VirtualBox (Intel) หรือ UTM (Apple Silicon)"],
                steps: &[
                    InstallStep {
                        title: "ดาวน์โหลด Evaluation ISO และติดตั้งใน VM",
                        detail: "โหลดไฟล์ ISO จาก Microsoft Evaluation Center > สร้าง VM กำหนด RAM 4 GB > เลือก Standard Evaluation (Desktop Experience) และตั้ง Static IP ในเครือข่าย VM",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้เมนู sconfig เพื่อตั้งชื่อเครื่องและ IP อย่างรวดเร็ว",
                description: "พิมพ์ sconfig ใน PowerShell เพื่อเปิดเมนูตัวเลขสำหรับตั้งชื่อเครื่อง, Static IP, Remote Desktop และ Windows Update",
                code_snippet: Some(OsPair { windows: "sconfig", macos: "sconfig  # รันใน Windows Server VM" }),
                tip: None,
            },
            GuideStep {
                title: "บังคับอัปเดต Group Policy (GPO) บนเครื่องลูกทันที",
                description: "หลังแก้ไขนโยบาย GPO บน Server ให้สั่ง gpupdate /force บนเครื่องลูกเพื่อทดสอบผลลัพธ์ทันที",
                code_snippet: Some(OsPair { windows: "gpupdate /force", macos: "gpupdate /force  # รันใน Windows Client/Server VM" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ws22-adds",
                label: "ติดตั้ง Role AD DS และ DNS ผ่าน PowerShell",
                description: "ติดตั้งบริการ Domain Controller และเครื่องมือจัดการ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools", macos: "Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools" },
            },
            ToolCommand {
                id: "ws22-gpo",
                label: "บังคับอัปเดตนโยบาย Group Policy ทันที",
                description: "อัปเดต GPO ทั้งฝั่ง Computer และ User",
                group: CommandGroup::Cli,
                command: OsPair { windows: "gpupdate /force", macos: "gpupdate /force" },
            },
            ToolCommand {
                id: "ws22-dcdiag",
                label: "ตรวจสุขภาพ Domain Controller และ DNS",
                description: "ตรวจสอบข้อผิดพลาดของ Active Directory และ DNS",
                group: CommandGroup::Cli,
                command: OsPair { windows: "dcdiag /test:dns", macos: "dcdiag /test:dns" },
            },
            ToolCommand {
                id: "ws22-sconfig",
                label: "เปิดเมนูตั้งค่า Server พื้นฐาน (sconfig)",
                description: "ตั้ง IP, Hostname, RDP และอัปเดตผ่านหน้าต่าง Console",
                group: CommandGroup::Config,
                command: OsPair { windows: "sconfig", macos: "sconfig" },
            }
        ],
    },
    ITTool {
        id: "windows-server-2025",
        name: "Windows Server 2025",
        developer: "Microsoft",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรีทดลองใช้งาน 180 วัน (Microsoft Evaluation Center)",
        install_complexity: InstallComplexity::Complex,
        short_desc: "Windows Server รุ่นล่าสุด พร้อม Active Directory ยุคใหม่ (32k page DB), SMB over QUIC, Hotpatching และ OpenSSH ในตัว",
        overview: "Windows Server 2025 คือระบบปฏิบัติการเซิร์ฟเวอร์รุ่นใหม่ล่าสุดจาก Microsoft ที่อัปเกรดความปลอดภัยของ Active Directory, เพิ่ม SMB over QUIC, รองรับ OpenSSH Server และ winget ในตัว เหมาะสำหรับนักเรียน IT ที่ต้องการทำโปรเจกต์จบหรือศึกษาเทคโนโลยีเซิร์ฟเวอร์องค์กรรุ่นล่าสุด",
        student_use_cases: &["ฝึกตั้งค่า Active Directory รุ่นใหม่, Kerberos PKINIT และ SMB over QUIC สำหรับเครือข่ายสมัยใหม่", "ทดลองจัดการเซิร์ฟเวอร์ผ่าน Windows Admin Center, OpenSSH และ PowerShell 7", "เตรียมความพร้อมสำหรับการดูแลโครงสร้างพื้นฐานเซิร์ฟเวอร์ยุคใหม่ในองค์กร"],
        recommended_addons: &[
            RecommendedAddon { name: "Oracle VirtualBox", detail: "กำหนด RAM 4–8 GB และพื้นที่ดิสก์ 50 GB+ เพื่อทดลองฟีเจอร์ Windows Server 2025 ได้ลื่นไหล" },
            RecommendedAddon { name: "Rufus", detail: "ใช้เขียนไฟล์ ISO ลงแฟลชไดรฟ์ 16 GB สำหรับติดตั้งบนเครื่องเซิร์ฟเวอร์จริง" }
        ],
        accent_color: "#0369A1",
        icon_key: ToolIconKey::Windowsserver,
        docs_url: "https://learn.microsoft.com/en-us/windows-server/get-started/whats-new-windows-server-2025",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025",
                installer_label: "Windows Server 2025 Evaluation ISO (180-Day Lab)",
                file_size: "5.6 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025\"",
                requirements: "CPU 64-bit รองรับ Virtualization · RAM 4–8 GB · พื้นที่ 50 GB+",
                architecture_note: "ตอนติดตั้งให้เลือก \"Windows Server 2025 Standard Evaluation (Desktop Experience)\" หากต้องการหน้าจอ GUI",
            },
            macos: PlatformDownload {
                url: "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025",
                installer_label: "Windows Server 2025 Evaluation ISO (สำหรับ VM Lab)",
                file_size: "5.6 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025\"",
                requirements: "macOS + VirtualBox (Intel) หรือ UTM Emulation (Apple Silicon)",
                architecture_note: "Windows Server 2025 Evaluation ISO เป็นไฟล์ 64-bit (x64) สำหรับรันทำแล็บใน VM",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "20–30 นาที",
                prerequisites: &["ติดตั้ง Oracle VirtualBox หรือเตรียมแฟลชไดรฟ์ 16 GB (สร้างด้วย Rufus)", "เปิด Virtualization (VT-x / AMD-V) ใน BIOS แล้ว"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลด Windows Server 2025 ISO จาก Microsoft Evaluation Center",
                        detail: "เปิดลิงก์ทางการ > เลือก Download the ISO > กรอกข้อมูลพื้นฐาน > ดาวน์โหลดไฟล์ 64-bit ISO",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้าง VM และเลือก Standard Evaluation (Desktop Experience)",
                        detail: "ตั้งค่า VM: RAM 4096–8192 MB, 2+ vCPU, Disk 50 GB > เลือก Desktop Experience เพื่อใช้งาน GUI Server Manager และ winget",
                        command: None,
                        warning: Some("หากเลือกตัวที่ไม่มี (Desktop Experience) จะได้หน้าต่าง Server Core แบบ Command-Line เท่านั้น"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ตั้งชื่อเครื่อง, Static IP และติดตั้ง Role ที่ต้องการ",
                        detail: "ตั้งค่า Hostname และ Static IP แล้วติดตั้ง AD DS, DNS หรือเปิด OpenSSH Server ได้ทันที",
                        command: Some("Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools"),
                        warning: None,
                    }
                ],
                verify_command: Some("systeminfo | findstr /B /C:\"OS Name\""),
                verify_expected: Some("แสดง Microsoft Windows Server 2025 Standard Evaluation"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "25–35 นาที",
                prerequisites: &["ติดตั้ง VirtualBox (Intel) หรือ UTM"],
                steps: &[
                    InstallStep {
                        title: "ดาวน์โหลด Windows Server 2025 Evaluation ISO และสร้าง VM",
                        detail: "โหลดไฟล์ ISO จาก Microsoft Evaluation Center > สร้าง VM กำหนด RAM 4–8 GB > เลือก Standard Evaluation (Desktop Experience)",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "เปิดใช้งาน OpenSSH Server ในตัวเพื่อรีโมตจัดการผ่าน SSH",
                description: "Windows Server 2025 รองรับการเปิดใช้ OpenSSH Server ได้สะดวก สามารถรีโมตด้วย Termius หรือ Terminal ได้ทันที",
                code_snippet: Some(OsPair { windows: "Start-Service sshd; Set-Service -Name sshd -StartupType Automatic", macos: "# รันใน PowerShell Admin บน Windows Server 2025 VM\nStart-Service sshd" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ws25-adds",
                label: "ติดตั้ง Role AD DS และ DNS ผ่าน PowerShell",
                description: "ติดตั้ง Active Directory Domain Services และ DNS Server",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools", macos: "Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools" },
            },
            ToolCommand {
                id: "ws25-ssh",
                label: "เปิดใช้งาน OpenSSH Server (sshd)",
                description: "อนุญาตให้รีโมตเข้าจัดการ Windows Server 2025 ผ่าน SSH",
                group: CommandGroup::Cli,
                command: OsPair { windows: "Start-Service sshd; Set-Service -Name sshd -StartupType Automatic", macos: "Start-Service sshd (รันใน Windows Server 2025)" },
            },
            ToolCommand {
                id: "ws25-sconfig",
                label: "เปิดเมนูตั้งค่า Server พื้นฐาน (sconfig)",
                description: "ตั้ง IP, Hostname, RDP และอัปเดตผ่าน Console",
                group: CommandGroup::Config,
                command: OsPair { windows: "sconfig", macos: "sconfig" },
            }
        ],
    },
    ITTool {
        id: "ubuntu-desktop",
        name: "Ubuntu Desktop",
        developer: "Canonical",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรี 100% / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ระบบปฏิบัติการ Linux Desktop ยอดนิยมอันดับหนึ่งของโลก ใช้งานง่าย รองรับฮาร์ดแวร์กว้าง และมีชุมชนขนาดใหญ่ที่สุด",
        overview: "Ubuntu Desktop (LTS) คือระบบปฏิบัติการ Linux มาตรฐานที่นักเรียน IT และนักพัฒนาทั่วโลกใช้มากที่สุด สามารถทดลองบูตแบบ Live USB (\"Try Ubuntu\") โดยไม่กระทบ Windows เดิม หรือติดตั้งลง VirtualBox / Dual-Boot เพื่อเรียนวิชา Operating Systems และ Linux Server",
        student_use_cases: &["ทดลองใช้งาน Linux แบบ \"Try Ubuntu\" ผ่าน Live USB ที่สร้างด้วย Rufus โดยยังไม่ต้องลงทับเครื่องจริง", "เรียนวิชา Operating Systems: ระบบไฟล์ Linux (/etc, /var, /home), สิทธิ์ chmod/chown และ Process", "ตั้งสภาพแวดล้อมพัฒนาเว็บ, Docker และ AI บน Linux Desktop แท้ด้วยแพ็กเกจ APT และ Snap"],
        recommended_addons: &[
            RecommendedAddon { name: "Rufus / balenaEtcher", detail: "ใช้สร้าง Live USB Bootable Drive เพื่อลองเล่นหรือติดตั้งลงเครื่องจริง" }
        ],
        accent_color: "#E95420",
        icon_key: ToolIconKey::Ubuntu,
        docs_url: "https://ubuntu.com/tutorials/install-ubuntu-desktop",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://ubuntu.com/download/desktop",
                installer_label: "Ubuntu 24.04 LTS Desktop ISO (64-bit)",
                file_size: "5.8 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://ubuntu.com/download/desktop\"",
                requirements: "CPU 2 Core 64-bit · RAM 4 GB+ · พื้นที่ 25 GB+ · USB 8 GB+",
                architecture_note: "สามารถลงใน VirtualBox หรือใช้ Rufus เขียนลงแฟลชไดรฟ์เพื่อทำ Live USB / Dual-Boot กับ Windows ได้",
            },
            macos: PlatformDownload {
                url: "https://ubuntu.com/download/desktop",
                installer_label: "Ubuntu LTS ISO (x64 / ARM64)",
                file_size: "5.8 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://ubuntu.com/download/desktop\"",
                requirements: "macOS + UTM / VirtualBox หรือเขียน USB ด้วย balenaEtcher",
                architecture_note: "สำหรับ Mac Apple Silicon (M1–M4) ให้ดาวน์โหลดไฟล์ Ubuntu ARM64 ไปลงใน UTM",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–20 นาที",
                prerequisites: &["แฟลชไดรฟ์ 8 GB+ สำหรับสร้าง Live USB ด้วย Rufus หรือติดตั้ง VirtualBox สำหรับลงใน VM"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Ubuntu รุ่น LTS (Long Term Support)",
                        detail: "เปิดเว็บ ubuntu.com/download/desktop แล้วกดดาวน์โหลดรุ่น LTS (เช่น 24.04 LTS) ซึ่งได้รับการอัปเดตความปลอดภัยยาวนาน 5 ปี",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: สร้าง Live USB ด้วย Rufus หรือแนบไฟล์ใน VirtualBox",
                        detail: "หากลงเครื่องจริง ใช้ Rufus เลือกไฟล์ ISO และ Partition = GPT แล้วกด START จากนั้นบูตจาก USB แล้วเลือก \"Try or Install Ubuntu\"",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: เลือกรูปแบบการติดตั้ง (Dual-Boot หรือ VM)",
                        detail: "หากต้องการใช้คู่กับ Windows เดิม เลือก \"Install Ubuntu alongside Windows Boot Manager\" หรือหากรันใน VirtualBox เลือก Erase disk ได้เลย",
                        command: None,
                        warning: Some("หากทำ Dual-Boot บนเครื่องจริง ควรสำรองข้อมูลสำคัญบน Windows ไว้ก่อนทุกครั้ง"),
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 4: อัปเดตแพ็กเกจหลังติดตั้งเสร็จ",
                        detail: "เปิด Terminal (Ctrl + Alt + T) แล้วรันคำสั่งอัปเดตระบบให้เป็นปัจจุบัน",
                        command: Some("sudo apt update && sudo apt upgrade -y"),
                        warning: None,
                    }
                ],
                verify_command: Some("lsb_release -a"),
                verify_expected: Some("แสดง Distributor ID: Ubuntu และ Release 24.04"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "15 นาที",
                prerequisites: &["ติดตั้ง UTM หรือ balenaEtcher"],
                steps: &[
                    InstallStep {
                        title: "สร้าง Live USB ด้วย balenaEtcher หรือติดตั้งบน UTM",
                        detail: "เลือกไฟล์ Ubuntu ISO แฟลชลงแฟลชไดรฟ์เพื่อนำไปติดตั้งบนเครื่องแล็บ หรือเปิดสร้าง Linux VM ใน UTM ได้ทันที",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ทำความเข้าใจโครงสร้างโฟลเดอร์และคำสั่งจัดการไฟล์พื้นฐาน",
                description: "ฝึกใช้คำสั่งนำทาง ดูไฟล์ เปลี่ยนสิทธิ์ และเช็กพื้นที่ดิสก์ ซึ่งเป็นพื้นฐานสำคัญของทุกสายงาน IT",
                code_snippet: Some(OsPair { windows: "pwd && ls -la\nmkdir lab01 && cd lab01\nchmod +x script.sh", macos: "pwd && ls -la\nmkdir lab01 && cd lab01\nchmod +x script.sh" }),
                tip: None,
            },
            GuideStep {
                title: "ติดตั้งโปรแกรมและจัดการ Service ด้วย apt และ systemctl",
                description: "บน Ubuntu ใช้คำสั่ง apt เพื่อลงซอฟต์แวร์ และใช้ systemctl เพื่อสั่งเปิด-ปิดบริการต่างๆ เช่น Nginx หรือ SSH",
                code_snippet: Some(OsPair { windows: "sudo apt install -y curl git htop nginx\nsudo systemctl status nginx", macos: "sudo apt install -y curl git htop nginx\nsudo systemctl status nginx" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "ub-apt",
                label: "อัปเดตระบบและแพ็กเกจทั้งหมด (APT)",
                description: "ดึงรายการแพ็กเกจล่าสุดและอัปเกรดซอฟต์แวร์ในเครื่อง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo apt update && sudo apt upgrade -y", macos: "sudo apt update && sudo apt upgrade -y" },
            },
            ToolCommand {
                id: "ub-chmod",
                label: "กำหนดสิทธิ์ไฟล์ (chmod / chown)",
                description: "อนุญาตให้รันไฟล์สคริปต์ (755) หรือกำหนดสิทธิ์เจ้าของไฟล์",
                group: CommandGroup::Cli,
                command: OsPair { windows: "chmod 755 script.sh && ls -l script.sh", macos: "chmod 755 script.sh && ls -l script.sh" },
            },
            ToolCommand {
                id: "ub-systemctl",
                label: "ตรวจสอบและรีสตาร์ท Service (systemd)",
                description: "เช็กสถานะหรือรีสตาร์ทบริการเช่น nginx, ssh, mysql",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo systemctl status ssh && sudo systemctl restart ssh", macos: "sudo systemctl status ssh && sudo systemctl restart ssh" },
            },
            ToolCommand {
                id: "ub-term",
                label: "คีย์ลัดเปิด Terminal บน Ubuntu Desktop",
                description: "เปิดหน้าต่าง Bash Terminal จากหน้าจอใดก็ได้",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + T", macos: "Ctrl + Alt + T" },
            }
        ],
    },
    ITTool {
        id: "linux-mint",
        name: "Linux Mint",
        developer: "Linux Mint Team",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรี 100% / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "ระบบปฏิบัติการ Linux หน้าตาคุ้นเคยเหมือน Windows ใช้งานง่าย กินแรมน้อย เหมาะมากสำหรับมือใหม่และชุบชีวิตโน้ตบุ๊กเก่า",
        overview: "Linux Mint (รุ่น Cinnamon / XFCE) พัฒนาบนพื้นฐานของ Ubuntu LTS แต่ปรับหน้าตา Taskbar และ Start Menu ให้คุ้นเคยเหมือน Windows มากที่สุด กินทรัพยากรน้อย ไม่บังคับใช้ Snap และมาพร้อมเครื่องมือจัดการอัปเดต (Update Manager) กับ Timeshift Backup ในตัว",
        student_use_cases: &["เริ่มต้นย้ายมาใช้งาน Linux ได้อย่างราบรื่นด้วยหน้าตาแบบ Windows ที่ไม่ต้องปรับตัวเยอะ", "ชุบชีวิตโน้ตบุ๊กหรือคอมพิวเตอร์สเปกประหยัดให้กลับมาลื่นไหลสำหรับเขียนโค้ดและเรียนออนไลน์", "ฝึกใช้คำสั่ง APT และ Linux Administration แบบเดียวกับ Ubuntu/Debian ใน VirtualBox หรือเครื่องจริง"],
        recommended_addons: &[
            RecommendedAddon { name: "Rufus / balenaEtcher", detail: "ใช้สร้าง Live USB Bootable Drive เพื่อทดลองเล่นหรือติดตั้งลงเครื่องจริง" },
            RecommendedAddon { name: "Timeshift (ติดมากับ Linux Mint)", detail: "สร้างจุดสำรองระบบ (System Snapshot) คล้าย System Restore ย้อนกลับได้ทันทีเมื่อตั้งค่าผิดพลาด" }
        ],
        accent_color: "#87CF3E",
        icon_key: ToolIconKey::Linuxmint,
        docs_url: "https://linuxmint-installation-guide.readthedocs.io/en/latest/",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://linuxmint.com/download.php",
                installer_label: "Linux Mint 22 Cinnamon Edition ISO (64-bit)",
                file_size: "2.9 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://linuxmint.com/download.php\"",
                requirements: "CPU 64-bit · RAM 2 GB+ (แนะนำ 4 GB+) · พื้นที่ 20 GB+ · USB 4–8 GB+",
                architecture_note: "ไฟล์ ISO ขนาดกะทัดรัดเพียง ~2.9 GB แนะนำรุ่น Cinnamon สำหรับเครื่องทั่วไป หรือ XFCE สำหรับเครื่องเก่ามาก",
            },
            macos: PlatformDownload {
                url: "https://linuxmint.com/download.php",
                installer_label: "Linux Mint 22 ISO (x86_64)",
                file_size: "2.9 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://linuxmint.com/download.php\"",
                requirements: "macOS + balenaEtcher (สร้าง USB ลงเครื่อง PC) หรือ VirtualBox (Intel)",
                architecture_note: "Linux Mint เป็นไฟล์ ISO แบบ x86_64 ใช้ balenaEtcher เขียนลง USB เพื่อนำไปลงเครื่อง PC หรือรันบน Intel VM",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "12–15 นาที",
                prerequisites: &["แฟลชไดรฟ์ 8 GB+ สำหรับสร้าง Live USB ด้วย Rufus หรือ VirtualBox สำหรับทำ VM"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลด Linux Mint Cinnamon ISO จากเว็บทางการ",
                        detail: "เปิดเว็บ linuxmint.com/download.php > เลือก Cinnamon Edition > เลือก Mirror ที่ใกล้ประเทศไทยเพื่อความเร็วสูงสุด",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เขียนไฟล์ ISO ลงแฟลชไดรฟ์ด้วย Rufus หรือแนบใน VirtualBox",
                        detail: "เปิด Rufus เลือกไฟล์ Linux Mint ISO ตั้ง Partition = GPT แล้วกด START จากนั้นบูตเข้า Live Desktop แล้วดับเบิลคลิกไอคอน \"Install Linux Mint\"",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: อัปเดตระบบและตั้งค่า Timeshift Snapshot",
                        detail: "หลังติดตั้งเสร็จ เปิด Welcome Screen เพื่อตั้งค่า Timeshift สำรองระบบและอัปเดตแพ็กเกจด้วย APT",
                        command: Some("sudo apt update && sudo apt upgrade -y"),
                        warning: None,
                    }
                ],
                verify_command: Some("cat /etc/linuxmint/info"),
                verify_expected: Some("แสดง RELEASE และ CODENAME ของ Linux Mint"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "15 นาที",
                prerequisites: &["ติดตั้ง balenaEtcher หรือ VirtualBox (Intel)"],
                steps: &[
                    InstallStep {
                        title: "แฟลช Linux Mint ISO ลง USB ด้วย balenaEtcher",
                        detail: "ดาวน์โหลดไฟล์ ISO จาก linuxmint.com/download.php แล้วใช้ balenaEtcher เขียนลงแฟลชไดรฟ์เพื่อนำไปบูตลงเครื่องแล็บ",
                        command: None,
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ติดตั้งโปรแกรมผ่าน Software Manager หรือคำสั่ง APT",
                description: "Linux Mint มีคลังโปรแกรม Software Manager ที่รองรับทั้งแพ็กเกจ APT และ Flatpak หรือจะลงผ่าน Terminal ด้วย apt ก็ได้",
                code_snippet: Some(OsPair { windows: "sudo apt install -y git curl build-essential neovim", macos: "sudo apt install -y git curl build-essential neovim" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "mint-apt",
                label: "อัปเดตระบบ Linux Mint ทั้งหมด (APT)",
                description: "อัปเดตรายการและแพ็กเกจทั้งหมดในเครื่อง",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo apt update && sudo apt upgrade -y", macos: "sudo apt update && sudo apt upgrade -y" },
            },
            ToolCommand {
                id: "mint-info",
                label: "ดูเวอร์ชันและรุ่นย่อยของ Linux Mint",
                description: "แสดงรายละเอียดรุ่น, Desktop Environment และรหัสเวอร์ชัน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "cat /etc/linuxmint/info", macos: "cat /etc/linuxmint/info" },
            },
            ToolCommand {
                id: "mint-term",
                label: "คีย์ลัดเปิด Terminal บน Linux Mint",
                description: "เปิดหน้าต่าง Terminal ทันทีจากหน้าจอ Desktop",
                group: CommandGroup::Shortcut,
                command: OsPair { windows: "Ctrl + Alt + T", macos: "Ctrl + Alt + T" },
            }
        ],
    },
    ITTool {
        id: "fedora",
        name: "Fedora Workstation",
        developer: "Fedora Project",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรี 100% / Open Source",
        install_complexity: InstallComplexity::Moderate,
        short_desc: "Linux สายนักพัฒนาและ DevOps ตระกูล Red Hat แพ็กเกจภาษาและ Kernel สดใหม่ เสถียรสูง พร้อม Podman และ SELinux ในตัว",
        overview: "Fedora Workstation คือ Linux ยอดนิยมสำหรับนักพัฒนาและนักศึกษาสายโปรแกรมมิ่ง (Linus Torvalds ใช้งานจริง) มาพร้อม Kernel และคอมไพเลอร์เวอร์ชันใหม่ล่าสุด เครื่องมือ Container (Podman/Toolbox) และคำสั่งตระกูล Red Hat (dnf, firewalld, SELinux) ซึ่งเป็นมาตรฐานเซิร์ฟเวอร์องค์กร",
        student_use_cases: &["ตั้งเครื่องพัฒนาซอฟต์แวร์เต็มรูปแบบด้วยแพ็กเกจ Python, Go, Rust, GCC และ Kernel เวอร์ชันใหม่ล่าสุด", "ฝึกใช้งานคำสั่งตระกูล Red Hat (dnf, SELinux, firewalld) เพื่อต่อยอดสู่ RHEL / Rocky Linux ในองค์กร", "ใช้ Podman และ Toolbox สร้าง Container แยกสภาพแวดล้อมแต่ละวิชาอย่างปลอดภัยแบบ Rootless"],
        recommended_addons: &[
            RecommendedAddon { name: "Rufus / balenaEtcher", detail: "ใช้เขียนไฟล์ Fedora ISO ลงแฟลชไดรฟ์อย่างถูกต้อง" }
        ],
        accent_color: "#3C6EB4",
        icon_key: ToolIconKey::Fedora,
        docs_url: "https://docs.fedoraproject.org/en-US/fedora/latest/",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://fedoraproject.org/workstation/download",
                installer_label: "Fedora Workstation Official ISO (x86_64)",
                file_size: "2.3 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://fedoraproject.org/workstation/download\"",
                requirements: "CPU 2 Core 64-bit · RAM 4 GB+ (แนะนำ 8 GB+) · SSD 30 GB+",
                architecture_note: "ไฟล์ ISO ขนาดกะทัดรัดและทำงานลื่นมากทั้งบนเครื่องจริง (ผ่าน Rufus) และ VirtualBox",
            },
            macos: PlatformDownload {
                url: "https://fedoraproject.org/workstation/download",
                installer_label: "Fedora Workstation ISO (aarch64 / x86_64)",
                file_size: "2.3 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://fedoraproject.org/workstation/download\"",
                requirements: "macOS + UTM (เลือกไฟล์ aarch64 สำหรับ Apple Silicon) หรือ balenaEtcher",
                architecture_note: "Fedora มีไฟล์ aarch64 อย่างเป็นทางการสำหรับรันแบบ Native เต็มสปีดบน Mac M1–M4 (UTM)",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–20 นาที",
                prerequisites: &["แฟลชไดรฟ์ 8 GB+ สำหรับสร้าง USB Boot ด้วย Rufus หรือติดตั้ง VirtualBox"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลด Fedora Workstation ISO จากเว็บทางการ",
                        detail: "เปิดเว็บ fedoraproject.org/workstation/download แล้วเลือกไฟล์ x86_64 Live ISO",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: เขียนลง USB ด้วย Rufus และติดตั้งลงเครื่อง/VM",
                        detail: "เปิด Rufus เลือกไฟล์ Fedora ISO > Partition = GPT > กด START > บูตจาก USB แล้วกด \"Install to Hard Drive\"",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: ลงชุดเครื่องมือนักพัฒนาครบเซ็ตด้วย dnf",
                        detail: "หลังติดตั้งเสร็จ เปิด Terminal แล้วอัปเดตระบบพร้อมลงชุด Development Tools",
                        command: Some("sudo dnf update -y && sudo dnf group install -y development-tools && sudo dnf install -y git neovim tmux podman"),
                        warning: None,
                    }
                ],
                verify_command: Some("cat /etc/os-release && gcc --version"),
                verify_expected: Some("แสดง Fedora Linux และเวอร์ชัน GCC ล่าสุดพร้อมใช้งาน"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "15 นาที",
                prerequisites: &["ติดตั้ง UTM (Apple Silicon) หรือ balenaEtcher"],
                steps: &[
                    InstallStep {
                        title: "ดาวน์โหลด Fedora ARM64 (aarch64) และติดตั้งใน UTM",
                        detail: "เลือกไฟล์ Fedora Workstation aarch64 > สร้าง Linux VM ใน UTM > ติดตั้งชุดพัฒนาด้วย dnf ได้ทันที",
                        command: Some("sudo dnf update -y && sudo dnf install -y git gcc-c++ neovim tmux podman"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "ใช้ Toolbox / Podman แยกสภาพแวดล้อมแต่ละวิชา",
                description: "Fedora มี Podman และ Toolbox ในตัว ช่วยสร้าง Container แยกเวอร์ชัน Python/Node/C++ ของแต่ละวิชาโดยไม่ทำให้ระบบหลักรก",
                code_snippet: Some(OsPair { windows: "toolbox create dev-env && toolbox enter dev-env", macos: "toolbox create dev-env && toolbox enter dev-env" }),
                tip: None,
            },
            GuideStep {
                title: "จัดการ Firewall และพอร์ตสำหรับ Dev Server (firewalld)",
                description: "ฝึกเปิด-ปิดพอร์ต 3000/8080/80 บน firewalld ซึ่งเป็นทักษะสำคัญของสาย Linux SysAdmin และ DevOps",
                code_snippet: Some(OsPair { windows: "sudo firewall-cmd --add-port=3000/tcp --permanent && sudo firewall-cmd --reload", macos: "sudo firewall-cmd --add-port=3000/tcp --permanent && sudo firewall-cmd --reload" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "fed-dnf",
                label: "อัปเดตระบบและลงแพ็กเกจ (Fedora dnf)",
                description: "คำสั่งจัดการแพ็กเกจมาตรฐานตระกูล Fedora / RHEL",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo dnf update -y && sudo dnf install -y git gcc-c++ python3", macos: "sudo dnf update -y && sudo dnf install -y git gcc-c++ python3" },
            },
            ToolCommand {
                id: "fed-podman",
                label: "รัน Container แบบไม่ต้องใช้ Root (Podman)",
                description: "ใช้งานคำสั่งเหมือน Docker ทุกประการแต่ปลอดภัยกว่าแบบ Rootless",
                group: CommandGroup::Cli,
                command: OsPair { windows: "podman run --rm -it alpine sh", macos: "podman run --rm -it alpine sh" },
            },
            ToolCommand {
                id: "fed-tmux",
                label: "เปิด Session Terminal หลายหน้าต่าง (tmux)",
                description: "แบ่งจอและรันงานค้างไว้เบื้องหลังสำหรับสาย Linux Developer",
                group: CommandGroup::Cli,
                command: OsPair { windows: "tmux new -s dev", macos: "tmux new -s dev" },
            }
        ],
    },
    ITTool {
        id: "arch-linux",
        name: "Arch Linux",
        developer: "Arch Linux",
        category: ToolCategoryId::OsBoot,
        category_label: "ระบบปฏิบัติการ & Boot",
        license: "ฟรี 100% / Open Source",
        install_complexity: InstallComplexity::Complex,
        short_desc: "Linux แบบ Rolling Release น้ำหนักเบา ปรับแต่งได้ทุกชิ้นส่วน เหมาะสำหรับฝึกเข้าใจโครงสร้าง Linux เชิงลึกด้วย pacman และ Arch Wiki",
        overview: "Arch Linux เป็น Linux ที่ยึดหลักเรียบง่ายและให้ผู้ใช้ควบคุมทุกอย่างตั้งแต่ Bootloader, Kernel, Network ไปจนถึง Desktop Environment (GNOME, KDE, Hyprland) พร้อมตัวจัดการแพ็กเกจ pacman ที่เร็วมากและคู่มือ Arch Wiki ที่ละเอียดที่สุดในโลก Linux ปัจจุบันมีสคริปต์ archinstall ในตัว ISO ช่วยติดตั้งง่ายขึ้นมาก",
        student_use_cases: &["ฝึกเข้าใจการทำงานของ Linux ตั้งแต่ระดับ Partition, Bootloader (GRUB/systemd-boot), systemd และ Display Server", "ปรับแต่งสภาพแวดล้อมเขียนโค้ด (Hyprland / i3 / KDE / Neovim) แบบน้ำหนักเบาและใช้แพ็กเกจใหม่ล่าสุดตลอดเวลา", "เรียนรู้การแก้ปัญหาและอ่านเอกสารทางเทคนิคจาก Arch Wiki ซึ่งเป็นคลังความรู้ Linux ระดับมาตรฐาน"],
        recommended_addons: &[
            RecommendedAddon { name: "Rufus / balenaEtcher", detail: "ใช้เขียนไฟล์ Arch Linux ISO (~1.1 GB) ลงแฟลชไดรฟ์เพื่อบูตติดตั้ง" },
            RecommendedAddon { name: "Oracle VirtualBox", detail: "แนะนำลองติดตั้ง Arch Linux ใน VirtualBox ก่อนลงเครื่องจริงเพื่อฝึกขั้นตอนได้อย่างปลอดภัย" }
        ],
        accent_color: "#1793D1",
        icon_key: ToolIconKey::Archlinux,
        docs_url: "https://wiki.archlinux.org/title/Installation_guide",
        manual_download_only: true,
        supported_os: None,
        downloads: PlatformMap {
            windows: PlatformDownload {
                url: "https://archlinux.org/download/",
                installer_label: "Arch Linux Official Monthly ISO (x86_64)",
                file_size: "1.1 GB",
                package_manager: PackageManager::Winget,
                cli_command: "Start-Process \"https://archlinux.org/download/\"",
                requirements: "CPU x86_64 · RAM 2 GB+ (แนะนำ 4 GB+) · พื้นที่ 20 GB+ · เชื่อมต่ออินเทอร์เน็ตระหว่างติดตั้ง",
                architecture_note: "ไฟล์ ISO มีขนาดเพียง ~1.1 GB มีคำสั่ง archinstall มาในตัว ช่วยติดตั้งแบบมีเมนูทีละขั้นตอนได้ง่าย",
            },
            macos: PlatformDownload {
                url: "https://archlinux.org/download/",
                installer_label: "Arch Linux Official ISO (x86_64)",
                file_size: "1.1 GB",
                package_manager: PackageManager::Brew,
                cli_command: "open \"https://archlinux.org/download/\"",
                requirements: "macOS + balenaEtcher หรือ VirtualBox (Intel) / UTM",
                architecture_note: "ใช้ balenaEtcher แฟลชลง USB หรือทดสอบติดตั้งใน VM (แนะนำเปิดโหมด UEFI ในการตั้งค่า VM)",
            },
        },
        detailed_install: PlatformMap {
            windows: DetailedInstallGuide {
                estimated_time: "15–25 นาที",
                prerequisites: &["ติดตั้ง VirtualBox (แนะนำสำหรับมือใหม่) หรือเตรียมแฟลชไดรฟ์ 4 GB+ เขียนด้วย Rufus", "ต้องมีการเชื่อมต่ออินเทอร์เน็ตระหว่างติดตั้งเพื่อดึงแพ็กเกจจาก Mirror"],
                steps: &[
                    InstallStep {
                        title: "ขั้นตอนที่ 1: ดาวน์โหลด Arch Linux ISO ล่าสุด",
                        detail: "เปิดเว็บ archlinux.org/download แล้วเลือก Mirror ในประเทศไทยหรือเอเชียเพื่อดาวน์โหลดไฟล์ .iso ประจำเดือนล่าสุด",
                        command: None,
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 2: บูตเข้าหน้าต่าง Live CLI และตรวจสอบอินเทอร์เน็ต",
                        detail: "หากใช้สาย LAN/VM จะเชื่อมเน็ตให้อัตโนมัติ (ทดสอบด้วย ping -c 3 archlinux.org) หากใช้ Wi-Fi ให้เชื่อมต่อผ่านคำสั่ง iwctl",
                        command: Some("ping -c 3 archlinux.org"),
                        warning: None,
                    },
                    InstallStep {
                        title: "ขั้นตอนที่ 3: รันตัวช่วยติดตั้ง archinstall",
                        detail: "พิมพ์ archinstall เพื่อเปิดเมนูเลือกดิสก์, Bootloader, ชื่อผู้ใช้, Desktop (GNOME/KDE/Hyprland) และแพ็กเกจพื้นฐาน (git, base-devel, neovim) แล้วกด Install",
                        command: Some("archinstall"),
                        warning: Some("หากติดตั้งบนเครื่องจริง ให้ตรวจสอบชื่อดิสก์ (/dev/nvme0n1 หรือ /dev/sda) ให้รอบคอบก่อนยืนยันแบ่งพาร์ทิชัน"),
                    }
                ],
                verify_command: Some("cat /etc/os-release && pacman --version"),
                verify_expected: Some("แสดง Arch Linux และเวอร์ชัน Pacman"),
                troubleshooting: &[],
            },
            macos: DetailedInstallGuide {
                estimated_time: "20 นาที",
                prerequisites: &["ติดตั้ง balenaEtcher หรือ VirtualBox (Intel) / UTM"],
                steps: &[
                    InstallStep {
                        title: "สร้าง USB ด้วย balenaEtcher หรือติดตั้งใน VM ด้วย archinstall",
                        detail: "ดาวน์โหลด ISO จาก archlinux.org/download > บูตเข้า Live Environment > รันคำสั่ง archinstall เพื่อเลือกชุด Desktop และแพ็กเกจพัฒนา",
                        command: Some("archinstall"),
                        warning: None,
                    }
                ],
                verify_command: None,
                verify_expected: None,
                troubleshooting: &[],
            },
        },
        guide_steps: &[
            GuideStep {
                title: "อัปเดตระบบและลงเครื่องมือเขียนโค้ดด้วย pacman",
                description: "Arch Linux ใช้ pacman เป็นตัวจัดการแพ็กเกจที่รวดเร็วมาก คำสั่ง -Syu ใช้ซิงก์ฐานข้อมูลและอัปเดตทั้งระบบ",
                code_snippet: Some(OsPair { windows: "sudo pacman -Syu && sudo pacman -S git base-devel neovim python nodejs", macos: "sudo pacman -Syu && sudo pacman -S git base-devel neovim python nodejs" }),
                tip: None,
            }
        ],
        commands: &[
            ToolCommand {
                id: "arch-pacman",
                label: "อัปเดตระบบทั้งหมด (pacman -Syu)",
                description: "ซิงก์คลังแพ็กเกจและอัปเกรดซอฟต์แวร์ทั้งระบบแบบ Rolling Release",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo pacman -Syu", macos: "sudo pacman -Syu" },
            },
            ToolCommand {
                id: "arch-install-pkg",
                label: "ติดตั้งแพ็กเกจใหม่ด้วย pacman -S",
                description: "ติดตั้งเครื่องมือพัฒนาพื้นฐานบน Arch Linux",
                group: CommandGroup::Cli,
                command: OsPair { windows: "sudo pacman -S git base-devel neovim tmux", macos: "sudo pacman -S git base-devel neovim tmux" },
            },
            ToolCommand {
                id: "arch-search",
                label: "ค้นหาแพ็กเกจในคลัง Arch (pacman -Ss)",
                description: "ค้นหาชื่อแพ็กเกจและคำอธิบายจากคลังทางการ",
                group: CommandGroup::Cli,
                command: OsPair { windows: "pacman -Ss docker", macos: "pacman -Ss docker" },
            },
            ToolCommand {
                id: "arch-guided",
                label: "เปิดเมนูติดตั้งอัตโนมัติใน Live ISO (archinstall)",
                description: "ตัวช่วยติดตั้ง Arch Linux แบบโต้ตอบทีละขั้นตอน",
                group: CommandGroup::Cli,
                command: OsPair { windows: "archinstall", macos: "archinstall" },
            }
        ],
    },
];

pub static SYSTEM_CHECK_PROBES: &[ToolDetectionProbeEntry] = &[
    ToolDetectionProbeEntry {
        id: "vscode",
        windows: WindowsProbe {
            commands: &["code"],
            paths: &["$env:LOCALAPPDATA\\Programs\\Microsoft VS Code\\Code.exe", "C:\\Program Files\\Microsoft VS Code\\Code.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(code --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["code"],
            apps: &["Visual Studio Code.app"],
            vbox_match: None,
            version_cmd: Some("code --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "git",
        windows: WindowsProbe {
            commands: &["git"],
            paths: &["C:\\Program Files\\Git\\cmd\\git.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(git --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["git"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("git --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "github-desktop",
        windows: WindowsProbe {
            commands: &["github"],
            paths: &["$env:LOCALAPPDATA\\GitHubDesktop\\GitHubDesktop.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["GitHub Desktop.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "intellij",
        windows: WindowsProbe {
            commands: &["idea64", "idea"],
            paths: &["C:\\Program Files\\JetBrains\\IntelliJ IDEA*\\bin\\idea64.exe", "$env:LOCALAPPDATA\\Programs\\IntelliJ IDEA*\\bin\\idea64.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["IntelliJ IDEA CE.app", "IntelliJ IDEA.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "pycharm",
        windows: WindowsProbe {
            commands: &["pycharm64", "pycharm"],
            paths: &["C:\\Program Files\\JetBrains\\PyCharm*\\bin\\pycharm64.exe", "$env:LOCALAPPDATA\\Programs\\PyCharm*\\bin\\pycharm64.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["PyCharm CE.app", "PyCharm.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "android-studio",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\Android\\Android Studio\\bin\\studio64.exe", "$env:LOCALAPPDATA\\Programs\\Android Studio\\bin\\studio64.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Android Studio.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "neovim",
        windows: WindowsProbe {
            commands: &["nvim"],
            paths: &[],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(nvim --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["nvim"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("nvim --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "nodejs",
        windows: WindowsProbe {
            commands: &["node"],
            paths: &["C:\\Program Files\\nodejs\\node.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(node -v 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["node"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("node -v 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "python",
        windows: WindowsProbe {
            commands: &["python", "py"],
            paths: &[
                "$env:LOCALAPPDATA\\Programs\\Python\\Python3*\\python.exe",
                "C:\\Program Files\\Python3*\\python.exe",
                "C:\\Python3*\\python.exe",
            ],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(python --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["python3"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("python3 --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "java",
        windows: WindowsProbe {
            commands: &["javac", "java"],
            paths: &[],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(java -version 2>&1 | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["javac", "java"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("java -version 2>&1 | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "flutter",
        windows: WindowsProbe {
            commands: &["flutter"],
            paths: &["C:\\src\\flutter\\bin\\flutter.bat", "C:\\flutter\\bin\\flutter.bat"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(flutter --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["flutter"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("flutter --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "go",
        windows: WindowsProbe {
            commands: &["go"],
            paths: &["C:\\Program Files\\Go\\bin\\go.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(go version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["go"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("go version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "postman",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Postman\\Postman.exe", "C:\\Program Files\\Postman\\Postman.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Postman.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "docker",
        windows: WindowsProbe {
            commands: &["docker"],
            paths: &["C:\\Program Files\\Docker\\Docker\\Docker Desktop.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(docker --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["docker"],
            apps: &["Docker.app"],
            vbox_match: None,
            version_cmd: Some("docker --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "dbeaver",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\DBeaver\\dbeaver.exe", "$env:LOCALAPPDATA\\DBeaver\\dbeaver.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["DBeaver.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "mysql-workbench",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\MySQL\\MySQL Workbench*\\MySQLWorkbench.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["MySQLWorkbench.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "postgresql",
        windows: WindowsProbe {
            commands: &["psql"],
            paths: &["C:\\Program Files\\PostgreSQL\\*\\bin\\psql.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(psql --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["psql"],
            apps: &["Postgres.app"],
            vbox_match: None,
            version_cmd: Some("psql --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "pgadmin",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\pgAdmin 4\\runtime\\pgAdmin4.exe", "$env:LOCALAPPDATA\\Programs\\pgAdmin 4\\runtime\\pgAdmin4.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["pgAdmin 4.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "mongodb",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\MongoDBCompass\\MongoDBCompass.exe", "C:\\Program Files\\MongoDB Compass\\MongoDBCompass.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["MongoDB Compass.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "xampp",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\xampp\\xampp-control.exe", "D:\\xampp\\xampp-control.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["XAMPP"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "redis",
        windows: WindowsProbe {
            commands: &["redis-cli"],
            paths: &["$env:LOCALAPPDATA\\Programs\\Redis Insight\\Redis Insight.exe", "C:\\Program Files\\Redis Insight\\Redis Insight.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &["redis-cli"],
            apps: &["Redis Insight.app", "RedisInsight.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "wireshark",
        windows: WindowsProbe {
            commands: &["tshark"],
            paths: &["C:\\Program Files\\Wireshark\\Wireshark.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &["tshark"],
            apps: &["Wireshark.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "nmap",
        windows: WindowsProbe {
            commands: &["nmap"],
            paths: &["C:\\Program Files (x86)\\Nmap\\nmap.exe", "C:\\Program Files\\Nmap\\nmap.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(nmap --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["nmap"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("nmap --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "burpsuite",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Programs\\BurpSuiteCommunity\\BurpSuiteCommunity.exe", "C:\\Program Files\\BurpSuiteCommunity\\BurpSuiteCommunity.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Burp Suite Community Edition.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "termius",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Programs\\Termius\\Termius.exe", "C:\\Program Files\\Termius\\Termius.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Termius.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "filezilla",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\FileZilla FTP Client\\filezilla.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["FileZilla.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "putty",
        windows: WindowsProbe {
            commands: &["putty"],
            paths: &["C:\\Program Files\\PuTTY\\putty.exe", "C:\\Program Files (x86)\\PuTTY\\putty.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &["putty"],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "wsl-ubuntu",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: Some("Ubuntu"),
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "multipass",
        windows: WindowsProbe {
            commands: &["multipass"],
            paths: &["C:\\Program Files\\Multipass\\bin\\multipass.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(multipass version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["multipass"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("multipass version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "virtualbox",
        windows: WindowsProbe {
            commands: &["VBoxManage"],
            paths: &["C:\\Program Files\\Oracle\\VirtualBox\\VirtualBox.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(VBoxManage --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["VBoxManage"],
            apps: &["VirtualBox.app"],
            vbox_match: None,
            version_cmd: Some("VBoxManage --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "kali-linux",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: Some("kali"),
            vbox_match: Some("kali"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["UTM.app"],
            vbox_match: Some("kali"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "anaconda",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:USERPROFILE\\anaconda3\\Scripts\\conda.exe", "C:\\ProgramData\\anaconda3\\Scripts\\conda.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(conda --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Anaconda-Navigator.app"],
            vbox_match: None,
            version_cmd: Some("conda --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "miniconda",
        windows: WindowsProbe {
            commands: &[],
            paths: &[
                "$env:USERPROFILE\\miniconda3\\Scripts\\conda.exe",
                "$env:LOCALAPPDATA\\miniconda3\\Scripts\\conda.exe",
                "C:\\ProgramData\\miniconda3\\Scripts\\conda.exe",
            ],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(conda --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["conda"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("conda --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "jupyter",
        windows: WindowsProbe {
            commands: &["jupyter"],
            paths: &[],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(jupyter --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["jupyter"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("jupyter --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "ollama",
        windows: WindowsProbe {
            commands: &["ollama"],
            paths: &["$env:LOCALAPPDATA\\Programs\\Ollama\\ollama app.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(ollama --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["ollama"],
            apps: &["Ollama.app"],
            vbox_match: None,
            version_cmd: Some("ollama --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "figma",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Figma\\Figma.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Figma.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "obsidian",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Obsidian\\Obsidian.exe", "$env:LOCALAPPDATA\\Programs\\obsidian\\Obsidian.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Obsidian.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "notion",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Programs\\Notion\\Notion.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Notion.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "blender",
        windows: WindowsProbe {
            commands: &["blender"],
            paths: &["C:\\Program Files\\Blender Foundation\\Blender*\\blender.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(blender --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["blender"],
            apps: &["Blender.app"],
            vbox_match: None,
            version_cmd: Some("blender --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "mysql-server",
        windows: WindowsProbe {
            commands: &["mysqld", "mysql"],
            paths: &["C:\\Program Files\\MySQL\\MySQL Server*\\bin\\mysqld.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(mysql --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["mysqld", "mysql"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("mysql --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "sqlite-browser",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\DB Browser for SQLite\\DB Browser for SQLite.exe", "C:\\Program Files (x86)\\DB Browser for SQLite\\DB Browser for SQLite.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["DB Browser for SQLite.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "laragon",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\laragon\\laragon.exe", "D:\\laragon\\laragon.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "laravel-herd",
        windows: WindowsProbe {
            commands: &["herd"],
            paths: &["$env:LOCALAPPDATA\\Programs\\Herd\\Herd.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &["herd"],
            apps: &["Herd.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "cpp-gcc",
        windows: WindowsProbe {
            commands: &["g++", "gcc"],
            paths: &["C:\\msys64\\ucrt64\\bin\\g++.exe", "C:\\MinGW\\bin\\g++.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(g++ --version 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["clang++", "g++"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("clang++ --version 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "dotnet-sdk",
        windows: WindowsProbe {
            commands: &["dotnet"],
            paths: &["C:\\Program Files\\dotnet\\dotnet.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(dotnet --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["dotnet"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("dotnet --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "visual-studio",
        windows: WindowsProbe {
            commands: &[],
            paths: &[
                "C:\\Program Files\\Microsoft Visual Studio\\*\\Community\\Common7\\IDE\\devenv.exe",
                "C:\\Program Files\\Microsoft Visual Studio\\*\\Professional\\Common7\\IDE\\devenv.exe",
                "C:\\Program Files\\Microsoft Visual Studio\\*\\Enterprise\\Common7\\IDE\\devenv.exe",
            ],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "rider",
        windows: WindowsProbe {
            commands: &["rider64", "rider"],
            paths: &["C:\\Program Files\\JetBrains\\JetBrains Rider*\\bin\\rider64.exe", "$env:LOCALAPPDATA\\Programs\\Rider*\\bin\\rider64.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Rider.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "cisco-packet-tracer",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\Cisco Packet Tracer*\\bin\\PacketTracer.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Cisco Packet Tracer 8.2.2", "Cisco Packet Tracer"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "drawio",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\draw.io\\draw.io.exe", "$env:LOCALAPPDATA\\Programs\\draw.io\\draw.io.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["draw.io.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "windows-terminal",
        windows: WindowsProbe {
            commands: &["wt"],
            paths: &[],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "iterm2",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["iTerm.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "cursor",
        windows: WindowsProbe {
            commands: &["cursor"],
            paths: &["$env:LOCALAPPDATA\\Programs\\cursor\\Cursor.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &["cursor"],
            apps: &["Cursor.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "bruno",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Programs\\bruno\\Bruno.exe", "C:\\Program Files\\Bruno\\Bruno.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Bruno.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "rufus",
        windows: WindowsProbe {
            commands: &["rufus"],
            paths: &["$env:LOCALAPPDATA\\Microsoft\\WinGet\\Links\\rufus.exe", "C:\\Program Files\\Rufus\\rufus.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "balena-etcher",
        windows: WindowsProbe {
            commands: &[],
            paths: &["$env:LOCALAPPDATA\\Programs\\balena-etcher\\balenaEtcher.exe", "C:\\Program Files\\balenaEtcher\\balenaEtcher.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["balenaEtcher.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "windows-11",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: Some("win11"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("win11"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "windows-10",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: Some("win10"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("win10"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "windows-server-2022",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: Some("2022"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("2022"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "windows-server-2025",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: Some("2025"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("2025"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "ubuntu-desktop",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: Some("ubuntu"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("ubuntu"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "linux-mint",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: None,
            vbox_match: Some("mint"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("mint"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "fedora",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: Some("Fedora"),
            vbox_match: Some("fedora"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("fedora"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "arch-linux",
        windows: WindowsProbe {
            commands: &[],
            paths: &[],
            wsl_distro: Some("Arch"),
            vbox_match: Some("arch"),
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: Some("arch"),
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "arduino-ide",
        windows: WindowsProbe {
            commands: &["arduino-ide"],
            paths: &["$env:LOCALAPPDATA\\Programs\\Arduino IDE\\Arduino IDE.exe", "C:\\Program Files\\Arduino IDE\\Arduino IDE.exe", "C:\\Program Files (x86)\\Arduino\\arduino.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["Arduino IDE.app", "Arduino.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "mariadb",
        windows: WindowsProbe {
            commands: &["mariadb", "mariadbd"],
            paths: &["C:\\Program Files\\MariaDB*\\bin\\mariadb.exe", "C:\\Program Files\\MariaDB*\\bin\\mysqld.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(mariadb --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["mariadb", "mariadbd"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("mariadb --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "vmware-workstation-pro",
        windows: WindowsProbe {
            commands: &["vmware", "vmrun"],
            paths: &["C:\\Program Files (x86)\\VMware\\VMware Workstation\\vmware.exe", "C:\\Program Files\\VMware\\VMware Workstation\\vmware.exe", "D:\\VMware Workstation\\vmware.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &[],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "rust",
        windows: WindowsProbe {
            commands: &["rustc", "cargo", "rustup"],
            paths: &["$env:USERPROFILE\\.cargo\\bin\\rustc.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(rustc --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["rustc", "cargo"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("rustc --version 2>/dev/null"),
        },
    },
    ToolDetectionProbeEntry {
        id: "r-lang",
        windows: WindowsProbe {
            commands: &["Rscript", "R"],
            paths: &["C:\\Program Files\\R\\R-*\\bin\\Rscript.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(Rscript --version 2>&1 | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["Rscript", "R"],
            apps: &["R.app"],
            vbox_match: None,
            version_cmd: Some("Rscript --version 2>&1 | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "rstudio",
        windows: WindowsProbe {
            commands: &[],
            paths: &["C:\\Program Files\\RStudio\\rstudio.exe", "$env:LOCALAPPDATA\\Programs\\RStudio\\rstudio.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: None,
        },
        macos: MacosProbe {
            commands: &[],
            apps: &["RStudio.app"],
            vbox_match: None,
            version_cmd: None,
        },
    },
    ToolDetectionProbeEntry {
        id: "php",
        windows: WindowsProbe {
            commands: &["php"],
            paths: &["$env:LOCALAPPDATA\\Microsoft\\WinGet\\Links\\php.exe", "C:\\php\\php.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(php -v 2>$null | Select-Object -First 1)"),
        },
        macos: MacosProbe {
            commands: &["php"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("php -v 2>/dev/null | head -n 1"),
        },
    },
    ToolDetectionProbeEntry {
        id: "bun",
        windows: WindowsProbe {
            commands: &["bun"],
            paths: &["$env:USERPROFILE\\.bun\\bin\\bun.exe"],
            wsl_distro: None,
            vbox_match: None,
            version_cmd: Some("(bun --version 2>$null)"),
        },
        macos: MacosProbe {
            commands: &["bun"],
            apps: &[],
            vbox_match: None,
            version_cmd: Some("bun --version 2>/dev/null"),
        },
    },
];

pub fn find_tool(id: &str) -> Option<&'static ITTool> {
    IT_TOOLS.iter().find(|tool| tool.id == id)
}

pub fn find_probe(id: &str) -> Option<&'static ToolDetectionProbeEntry> {
    SYSTEM_CHECK_PROBES.iter().find(|probe| probe.id == id)
}
