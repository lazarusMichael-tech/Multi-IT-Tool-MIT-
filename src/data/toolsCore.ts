import type { ITTool } from '../types/toolkit';

export const CORE_TOOLS: ITTool[] = [
  // =========================================================================
  // 1. CODE & IDE (7 tools)
  // =========================================================================
  {
    id: 'vscode',
    name: 'Visual Studio Code',
    developer: 'Microsoft',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมเขียนโค้ดยอดนิยม น้ำหนักเบา รองรับทุกภาษาพร้อมระบบ Extension ครบครัน',
    overview:
      'Visual Studio Code (VS Code) คือ Code Editor หลักที่นักเรียน IT และนักพัฒนาทั่วโลกใช้เขียนโปรแกรม ตั้งแต่ HTML/CSS, JavaScript, Python, Java ไปจนถึง C/C++ มี Terminal ในตัว, ระบบช่วยเติมโค้ดอัตโนมัติ และทำงานร่วมกับ Git ได้ทันที',
    studentUseCases: [
      'เขียนโค้ดส่งงานทุกวิชา ตั้งแต่พื้นฐานเขียนโปรแกรมจนถึงโปรเจกต์จบ',
      'ใช้ Live Server รันหน้าเว็บแบบเห็นผลทันทีขณะแก้ไขโค้ด',
      'เชื่อมต่อแก้ไขโค้ดบนเซิร์ฟเวอร์ผ่าน Remote - SSH ในวิชา Linux/Server',
    ],
    recommendedAddons: [
      { name: 'Prettier - Code formatter', detail: 'จัดระเบียบโค้ดให้อ่านง่ายอัตโนมัติทุกครั้งที่กดบันทึก' },
      { name: 'ESLint', detail: 'ช่วยตรวจสอบข้อผิดพลาดของโค้ด JavaScript และ TypeScript' },
      { name: 'GitLens', detail: 'ดูประวัติการแก้โค้ดแต่ละบรรทัดและผู้แก้ไขได้อย่างละเอียด' },
      { name: 'Live Server', detail: 'เปิดหน้าเว็บจำลองบน Localhost พร้อมรีเฟรชอัตโนมัติ' },
    ],
    accentColor: '#007ACC',
    iconKey: 'vscode',
    docsUrl: 'https://code.visualstudio.com/docs',
    downloads: {
      windows: {
        url: 'https://code.visualstudio.com/sha/download?build=stable&os=win32-x64-user',
        installerLabel: 'Windows User Installer (.exe 64-bit)',
        fileSize: '96 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Microsoft.VisualStudioCode',
        requirements: 'Windows 10 / 11 (64-bit), RAM ขั้นต่ำ 4 GB',
        architectureNote: 'แนะนำ User Installer ไม่ต้องใช้สิทธิ์ Admin และอัปเดตอัตโนมัติได้',
      },
      macos: {
        url: 'https://code.visualstudio.com/sha/download?build=stable&os=darwin-universal',
        installerLabel: 'macOS Universal (.zip)',
        fileSize: '215 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask visual-studio-code',
        requirements: 'macOS 12 Monterey ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'ไฟล์ Universal ทำงานได้ทั้งชิป M1/M2/M3/M4 และ Intel',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'พื้นที่ว่างอย่างน้อย 500 MB'],
        steps: [
          {
            title: 'ดาวน์โหลดและเปิดไฟล์ User Installer (.exe)',
            detail: 'กดปุ่มดาวน์โหลดด้านบนหรือใช้คำสั่ง winget ใน PowerShell แล้วกด Next ตามขั้นตอน',
            command: 'winget install -e --id Microsoft.VisualStudioCode',
          },
          {
            title: 'ติ๊กตัวเลือกสำคัญในหน้า Select Additional Tasks',
            detail:
              'ติ๊กถูกครบทั้ง "Add Open with Code action to Windows Explorer", "Register Code as an editor" และ "Add to PATH (requires shell restart)"',
            warning: 'อย่าลืมติ๊ก Add to PATH เพื่อให้พิมพ์คำสั่ง code . ใน Terminal ได้',
          },
          {
            title: 'ปิดและเปิด Terminal ใหม่เพื่อทดสอบคำสั่ง',
            detail: 'หลังติดตั้งเสร็จ ปิด PowerShell เดิมแล้วเปิดใหม่ จากนั้นทดสอบเวอร์ชัน',
          },
        ],
        verifyCommand: 'code --version',
        verifyExpected: 'แสดงเลขเวอร์ชัน VS Code 3 บรรทัด (เช่น 1.95.x)',
        troubleshooting: [
          {
            problem: 'พิมพ์ code . แล้วขึ้น "code is not recognized"',
            solution: 'ปิดแล้วเปิด Terminal ใหม่ หรือเพิ่มโฟลเดอร์ bin ของ VS Code เข้า User PATH',
            command: '$env:Path += ";$env:LOCALAPPDATA\\Programs\\Microsoft VS Code\\bin"',
          },
        ],
      },
      macos: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'พื้นที่ว่างอย่างน้อย 600 MB'],
        steps: [
          {
            title: 'ติดตั้งผ่าน Homebrew หรือแตกไฟล์ .zip',
            detail: 'หากดาวน์โหลดไฟล์ .zip ให้แตกไฟล์แล้วลาก Visual Studio Code.app เข้าโฟลเดอร์ Applications (ห้ามเปิดรันจาก Downloads ตรงๆ)',
            command: 'brew install --cask visual-studio-code',
          },
          {
            title: 'เปิดใช้งานคำสั่ง code ใน Terminal',
            detail:
              'เปิดแอป VS Code แล้วกด Cmd + Shift + P พิมพ์คำว่า "shell command" แล้วเลือก Shell Command: Install \'code\' command in PATH',
          },
        ],
        verifyCommand: 'code --version',
        verifyExpected: 'แสดงเลขเวอร์ชัน VS Code และสถาปัตยกรรม arm64/x64',
      },
    },
    guideSteps: [
      {
        title: 'เปิดโปรเจกต์จาก Terminal ด้วยคำสั่ง code .',
        description: 'เข้าไปยังโฟลเดอร์งานแล้วพิมพ์ code . เพื่อเปิดทั้งโปรเจกต์ใน VS Code ทันที',
        codeSnippet: { windows: 'cd my-project && code .', macos: 'cd my-project && code .' },
      },
      {
        title: 'ตั้งค่า Auto Save และ Format on Save',
        description: 'เปิด Settings แล้วเปิด Auto Save (afterDelay) และ Format On Save เพื่อกันลืมเซฟและจัดโค้ดอัตโนมัติ',
      },
      {
        title: 'ใช้งาน Integrated Terminal ด้านล่าง',
        description: 'กดคีย์ลัดเพื่อเปิด Terminal ในหน้าต่างเดียวกัน ไม่ต้องสลับแอปไปมา',
        codeSnippet: { windows: 'Ctrl + `', macos: 'Control + `' },
      },
    ],
    commands: [
      { id: 'vscode-open', label: 'เปิดโฟลเดอร์ปัจจุบันใน VS Code', description: 'เปิดโปรเจกต์จากตำแหน่งปัจจุบันผ่าน Terminal', group: 'cli', command: { windows: 'code .', macos: 'code .' } },
      { id: 'vscode-ext', label: 'ติดตั้ง Extension ผ่าน CLI', description: 'ติดตั้ง Prettier ทันทีจาก Terminal', group: 'cli', command: { windows: 'code --install-extension esbenp.prettier-vscode', macos: 'code --install-extension esbenp.prettier-vscode' } },
      { id: 'vscode-palette', label: 'เปิด Command Palette', description: 'ค้นหาและเรียกใช้ทุกคำสั่งของโปรแกรม', group: 'shortcut', command: { windows: 'Ctrl + Shift + P', macos: 'Cmd + Shift + P' } },
      { id: 'vscode-quick', label: 'ค้นหาและเปิดไฟล์อย่างรวดเร็ว', description: 'กระโดดไปยังไฟล์ที่ต้องการในโปรเจกต์ทันที', group: 'shortcut', command: { windows: 'Ctrl + P', macos: 'Cmd + P' } },
      { id: 'vscode-multi', label: 'เลือกคำซ้ำเพื่อแก้พร้อมกัน', description: 'ไฮไลต์ตัวแปรแล้วกดซ้ำเพื่อแก้ทุกจุดพร้อมกัน', group: 'shortcut', command: { windows: 'Ctrl + D', macos: 'Cmd + D' } },
      { id: 'vscode-fmt', label: 'จัดระเบียบโค้ดทั้งไฟล์', description: 'จัดย่อหน้าและช่องว่างให้สวยงาม', group: 'shortcut', command: { windows: 'Shift + Alt + F', macos: 'Shift + Option + F' } },
    ],
  },
  {
    id: 'git',
    name: 'Git',
    developer: 'Software Freedom Conservancy',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'ระบบจัดการเวอร์ชันโค้ดมาตรฐานสำหรับการทำงานกลุ่มและส่งงานผ่าน GitHub',
    overview:
      'Git คือ Version Control System ที่จำเป็นที่สุดสำหรับนักเรียน IT ใช้บันทึกประวัติการแก้ไขโค้ด ย้อนกลับเมื่อโค้ดพัง และทำงานกลุ่มผ่าน GitHub/GitLab ได้อย่างเป็นระบบ',
    studentUseCases: [
      'สำรองโค้ดโปรเจกต์ขึ้น GitHub ไม่ต้องกลัวไฟล์หายก่อนพรีเซนต์',
      'แบ่งหน้าที่ทำงานกลุ่มด้วย Branch และรวมงานด้วย Pull Request',
      'สร้าง Portfolio โค้ดสาธารณะสำหรับสมัครฝึกงานสหกิจศึกษา',
    ],
    recommendedAddons: [
      { name: 'GitHub CLI (gh)', detail: 'สร้าง Repo และจัดการ Pull Request จาก Terminal โดยตรง' },
      { name: 'Git Graph', detail: 'ดูแผนภาพ Branch และ Commit ใน VS Code ได้ชัดเจน' },
    ],
    accentColor: '#F05032',
    iconKey: 'git',
    docsUrl: 'https://git-scm.com/doc',
    downloads: {
      windows: {
        url: 'https://git-scm.com/download/win',
        installerLabel: 'Git for Windows + Git Bash (.exe)',
        fileSize: '65 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Git.Git',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'มาพร้อม Git Bash ให้รันคำสั่ง Linux พื้นฐานบน Windows ได้',
      },
      macos: {
        url: 'https://git-scm.com/download/mac',
        installerLabel: 'Homebrew / Xcode Command Line Tools',
        fileSize: '42 MB',
        packageManager: 'brew',
        cliCommand: 'brew install git',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'สามารถติดตั้งได้ทั้งผ่าน Homebrew หรือรัน xcode-select --install',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['Windows 10/11'],
        steps: [
          { title: 'ติดตั้ง Git for Windows', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget แนะนำเลือก Default Editor เป็น Visual Studio Code และ Default Branch เป็น main', command: 'winget install -e --id Git.Git' },
          { title: 'ตั้งค่าชื่อและอีเมลผู้ใช้ครั้งแรก', detail: 'เปิด PowerShell หรือ Git Bash แล้วตั้งค่าตัวตนให้ตรงกับบัญชี GitHub', command: 'git config --global user.name "Your Name"\ngit config --global user.email "you@student.ac.th"' },
          { title: 'กำหนด Branch เริ่มต้นเป็น main', detail: 'ตั้งค่ามาตรฐานเดียวกับ GitHub เพื่อลดความสับสน', command: 'git config --global init.defaultBranch main' },
        ],
        verifyCommand: 'git --version && git config --list',
        verifyExpected: 'แสดงเวอร์ชัน git และชื่อ user.name / user.email ที่ตั้งไว้',
      },
      macos: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'Homebrew (แนะนำ)'],
        steps: [
          { title: 'ติดตั้ง Xcode Command Line Tools หรือผ่าน Homebrew', detail: 'พิมพ์คำสั่งใน Terminal เพื่อติดตั้ง Git เวอร์ชันล่าสุด', command: 'brew install git' },
          { title: 'ตั้งค่าชื่อ อีเมล และ Branch เริ่มต้น', detail: 'กำหนดตัวตนก่อนทำการ Commit ครั้งแรก', command: 'git config --global user.name "Your Name"\ngit config --global user.email "you@student.ac.th"\ngit config --global init.defaultBranch main' },
        ],
        verifyCommand: 'git --version',
        verifyExpected: 'git version 2.4x.x',
      },
    },
    guideSteps: [
      { title: 'เริ่มต้นและเชื่อมโปรเจกต์กับ GitHub', description: 'สร้าง Repo บน GitHub แล้วใช้ git clone เพื่อดึงมาทำงานในเครื่อง', codeSnippet: { windows: 'git clone https://github.com/user/repo.git', macos: 'git clone https://github.com/user/repo.git' } },
      { title: 'บันทึกการแก้ไขและอัปโหลดขึ้น GitHub', description: 'ใช้ลำดับคำสั่ง status -> add -> commit -> push ทุกครั้งที่ทำงานเสร็จแต่ละส่วน', tip: 'สร้างไฟล์ .gitignore เสมอเพื่อไม่ให้อัปโหลด node_modules หรือไฟล์รหัสผ่าน .env' },
    ],
    commands: [
      { id: 'git-init', label: 'เริ่มต้น Git ในโฟลเดอร์ใหม่', description: 'สร้าง .git เพื่อติดตามประวัติไฟล์', group: 'cli', command: { windows: 'git init', macos: 'git init' } },
      { id: 'git-status', label: 'ตรวจสอบสถานะไฟล์ที่แก้', description: 'ดูไฟล์ที่ถูกแก้ไขหรือรอการ Commit', group: 'cli', command: { windows: 'git status', macos: 'git status' } },
      { id: 'git-commit', label: 'Stage และ Commit โค้ด', description: 'บันทึกเวอร์ชันพร้อมข้อความอธิบาย', group: 'cli', command: { windows: 'git add . && git commit -m "feat: add login"', macos: 'git add . && git commit -m "feat: add login"' } },
      { id: 'git-branch', label: 'สร้างและสลับไปยัง Branch ใหม่', description: 'แยกสาขางานใหม่โดยไม่กระทบโค้ดหลัก', group: 'cli', command: { windows: 'git checkout -b feature/ui', macos: 'git checkout -b feature/ui' } },
      { id: 'git-push', label: 'ส่งโค้ดขึ้น GitHub', description: 'อัปโหลด Commit ขึ้น Remote Repository', group: 'cli', command: { windows: 'git push -u origin main', macos: 'git push -u origin main' } },
      { id: 'git-log', label: 'ดูประวัติ Commit แบบกราฟย่อ', description: 'ดูเส้น Branch และประวัติแบบอ่านง่าย', group: 'cli', command: { windows: 'git log --oneline --graph --all', macos: 'git log --oneline --graph --all' } },
    ],
  },
  {
    id: 'github-desktop',
    name: 'GitHub Desktop',
    developer: 'GitHub',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'แอปจัดการ Git แบบหน้าตา GUI ใช้งานง่าย เหมาะสำหรับมือใหม่ที่ยังไม่คล่อง Terminal',
    overview:
      'GitHub Desktop ช่วยให้นักศึกษาปี 1–2 สามารถ Clone, Commit, สลับ Branch และแก้ Conflict ของโค้ดได้แบบเห็นภาพชัดเจนโดยไม่ต้องจำคำสั่ง Git ทั้งหมดตั้งแต่แรก',
    studentUseCases: [
      'ดูความแตกต่างของโค้ดแต่ละบรรทัด (Diff) แบบสีเขียว-แดงก่อนกด Commit',
      'แก้ Merge Conflict ในงานกลุ่มได้ง่ายโดยเปิดไฟล์ใน VS Code ทันที',
      'ส่งโค้ดขึ้น GitHub ได้โดยไม่ต้องตั้งค่า Personal Access Token เอง',
    ],
    recommendedAddons: [
      { name: 'GitHub Student Developer Pack', detail: 'ใช้เมลสถาบันรับสิทธิประโยชน์ Copilot, JetBrains และ Domain ฟรี' },
    ],
    accentColor: '#24292F',
    iconKey: 'github',
    docsUrl: 'https://docs.github.com/en/desktop',
    downloads: {
      windows: {
        url: 'https://desktop.github.com/download/',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '142 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id GitHub.GitHubDesktop',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ล็อกอินผ่านเบราว์เซอร์เชื่อมต่อบัญชี GitHub อัตโนมัติ',
      },
      macos: {
        url: 'https://desktop.github.com/download/',
        installerLabel: 'macOS Apple Silicon / Intel (.zip)',
        fileSize: '150 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask github',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ลากไฟล์เข้า Applications แล้วเปิดล็อกอิน GitHub ได้ทันที',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['บัญชี GitHub (github.com)'],
        steps: [
          { title: 'ติดตั้งโปรแกรม', detail: 'รันตัวติดตั้ง .exe หรือติดตั้งผ่าน winget โปรแกรมจะเปิดขึ้นมาทันที', command: 'winget install -e --id GitHub.GitHubDesktop' },
          { title: 'เชื่อมต่อบัญชี GitHub', detail: 'กด Sign in to GitHub.com แล้วกด Authorize ในเบราว์เซอร์ เพื่อยืนยันตัวตนอัตโนมัติ' },
          { title: 'เลือก External Editor เป็น VS Code', detail: 'ไปที่ File > Options > Integrations แล้วเลือก Visual Studio Code' },
        ],
      },
      macos: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['บัญชี GitHub (github.com)'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือไฟล์ดาวน์โหลด', detail: 'ติดตั้งแล้วลากเข้าโฟลเดอร์ Applications', command: 'brew install --cask github' },
          { title: 'เชื่อมต่อบัญชีและเลือก VS Code', detail: 'กด Sign in to GitHub.com แล้วตั้ง External Editor ใน Settings > Integrations' },
        ],
      },
    },
    guideSteps: [
      { title: 'Clone โปรเจกต์จาก GitHub', description: 'กด File > Clone Repository เลือกชื่อ Repo ที่ต้องการแล้วเลือกโฟลเดอร์เก็บงาน' },
      { title: 'Commit และ Push', description: 'ตรวจดูไฟล์ที่แก้ด้านซ้าย ใส่ข้อความ Summary แล้วกด Commit to main ตามด้วย Push origin ด้านบน' },
    ],
    commands: [
      { id: 'ghd-open-vscode', label: 'เปิดโปรเจกต์ปัจจุบันใน VS Code', description: 'สลับไปแก้โค้ดใน Editor ที่ตั้งไว้ทันที', group: 'shortcut', command: { windows: 'Ctrl + Shift + A', macos: 'Cmd + Shift + A' } },
      { id: 'ghd-term', label: 'เปิด Terminal ในโฟลเดอร์โปรเจกต์', description: 'เปิด PowerShell / Terminal ที่ตำแหน่ง Repo ทันที', group: 'shortcut', command: { windows: 'Ctrl + `', macos: 'Control + `' } },
      { id: 'ghd-push', label: 'Push โค้ดขึ้น GitHub', description: 'ส่ง Commit ล่าสุดขึ้นเซิร์ฟเวอร์', group: 'shortcut', command: { windows: 'Ctrl + P', macos: 'Cmd + P' } },
      { id: 'ghd-pull', label: 'Pull โค้ดล่าสุดจากทีม', description: 'ดึงโค้ดที่เพื่อนอัปเดตลงเครื่อง', group: 'shortcut', command: { windows: 'Ctrl + Shift + P', macos: 'Cmd + Shift + P' } },
    ],
  },
  {
    id: 'intellij',
    name: 'IntelliJ IDEA Community',
    developer: 'JetBrains',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'IDE ระดับมืออาชีพสำหรับเรียนวิชา Java OOP, Data Structures และ Kotlin',
    overview:
      'IntelliJ IDEA Community Edition คือ IDE ที่ช่วยให้นักเรียน IT เขียนภาษา Java และ Kotlin ได้เร็วและแม่นยำ มีระบบตรวจสอบโค้ดอัจฉริยะ, Refactor และ Visual Debugger ที่ไล่ดูค่าตัวแปรทีละขั้นได้ง่าย',
    studentUseCases: [
      'เรียนวิชา Object-Oriented Programming (OOP) และ Data Structures ด้วย Java',
      'ใช้ Debugger ตั้ง Breakpoint ไล่ดูการทำงานของ Loop และ Object ในหน่วยความจำ',
      'จัดการโปรเจกต์ Maven / Gradle อัตโนมัติโดยไม่ต้องตั้ง Classpath เอง',
    ],
    recommendedAddons: [
      { name: 'JetBrains Student License', detail: 'ใช้อีเมลสถาบันสมัครรับ IntelliJ IDEA Ultimate (รองรับ Spring Boot) ฟรี' },
      { name: 'Rainbow Brackets', detail: 'แยกสีวงเล็บแต่ละชั้นช่วยให้ไล่โค้ดซ้อนกันง่ายขึ้น' },
    ],
    accentColor: '#FE315D',
    iconKey: 'intellij',
    docsUrl: 'https://www.jetbrains.com/idea/documentation/',
    downloads: {
      windows: {
        url: 'https://www.jetbrains.com/idea/download/?section=windows',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '690 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id JetBrains.IntelliJIDEA.Community',
        requirements: 'Windows 10 / 11 (64-bit), RAM แนะนำ 8 GB ขึ้นไป',
        architectureNote: 'สามารถดาวน์โหลด JDK 21 จากในหน้า New Project ได้เลย',
      },
      macos: {
        url: 'https://www.jetbrains.com/idea/download/?section=mac',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '740 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask intellij-idea-ce',
        requirements: 'macOS 12 ขึ้นไป, RAM แนะนำ 8 GB ขึ้นไป',
        architectureNote: 'เลือกไฟล์ Apple Silicon (M1–M4) หรือติดตั้งผ่าน Homebrew',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '8–12 นาที',
        prerequisites: ['RAM อย่างน้อย 8 GB', 'พื้นที่ว่าง 3.5 GB (รวม JDK)'],
        steps: [
          { title: 'ติดตั้ง IntelliJ IDEA Community', detail: 'รันตัวติดตั้ง .exe แล้วติ๊กช่อง Add "bin" folder to the PATH และ Add "Open Folder as Project"', command: 'winget install -e --id JetBrains.IntelliJIDEA.Community' },
          { title: 'ดาวน์โหลด JDK 21 LTS ภายในโปรแกรม', detail: 'เปิดโปรแกรม > กด New Project > ตรงช่อง JDK เลือก Download JDK > เลือกเวอร์ชัน 21 (Eclipse Temurin / Oracle OpenJDK) แล้วกด Download' },
          { title: 'ทดสอบสร้างและรัน Main.java', detail: 'สร้างโปรเจกต์เปล่าแล้วกดปุ่มสามเหลี่ยมสีเขียวเพื่อยืนยันว่าคอมไพล์และรันได้ปกติ' },
        ],
        troubleshooting: [
          { problem: 'กดรันแล้วขึ้น "JDK is not specified"', solution: 'ไปที่ File > Project Structure > Project > เลือก SDK เป็น JDK 21 ที่ดาวน์โหลดไว้ แล้วกด Apply' },
        ],
      },
      macos: {
        estimatedTime: '8–12 นาที',
        prerequisites: ['RAM อย่างน้อย 8 GB', 'พื้นที่ว่าง 3.5 GB'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือไฟล์ .dmg', detail: 'เลือกเวอร์ชันให้ตรงกับชิป Apple Silicon หรือ Intel', command: 'brew install --cask intellij-idea-ce' },
          { title: 'ดาวน์โหลด JDK 21 ในหน้า New Project', detail: 'คลิกช่อง JDK > Download JDK > เลือกเวอร์ชัน 21 (aarch64 สำหรับชิป M-Series)' },
        ],
      },
    },
    guideSteps: [
      { title: 'ใช้ Live Templates ลดการพิมพ์ซ้ำ', description: 'พิมพ์ psvm แล้วกด Tab เพื่อสร้าง main() และพิมพ์ sout แล้วกด Tab เพื่อสร้าง System.out.println()' },
      { title: 'ฝึกใช้ Breakpoint และ Debug Mode', description: 'คลิกที่เลขบรรทัดให้ขึ้นจุดแดง แล้วกดรูปแมลง (Debug) เพื่อตรวจสอบค่าตัวแปรทีละขั้น' },
    ],
    commands: [
      { id: 'idea-search', label: 'ค้นหาทุกอย่าง (Search Everywhere)', description: 'ค้นหาไฟล์ คลาส เมธอด หรือตั้งค่าในหน้าต่างเดียว', group: 'shortcut', command: { windows: 'กด Shift สองครั้ง', macos: 'กด Shift สองครั้ง' } },
      { id: 'idea-fix', label: 'แก้โค้ดและ Import อัตโนมัติ', description: 'แสดงคำแนะนำแก้ Error และ Import คลาสทันที', group: 'shortcut', command: { windows: 'Alt + Enter', macos: 'Option + Enter' } },
      { id: 'idea-gen', label: 'สร้าง Constructor / Getter / Setter', description: 'สร้างเมธอดมาตรฐานสำหรับคลาส Java OOP ทันที', group: 'shortcut', command: { windows: 'Alt + Insert', macos: 'Cmd + N' } },
      { id: 'idea-fmt', label: 'จัดระเบียบโค้ดทั้งไฟล์', description: 'จัดย่อหน้าตามมาตรฐาน Java Code Style', group: 'shortcut', command: { windows: 'Ctrl + Alt + L', macos: 'Cmd + Option + L' } },
      { id: 'idea-run', label: 'รันคลาสปัจจุบัน', description: 'คอมไพล์และรันไฟล์ที่เปิดอยู่', group: 'shortcut', command: { windows: 'Ctrl + Shift + F10', macos: 'Control + Shift + R' } },
    ],
  },
  {
    id: 'pycharm',
    name: 'PyCharm Community',
    developer: 'JetBrains',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'IDE เฉพาะทางสำหรับ Python พร้อมจัดการ Virtual Environment และ Debugger อัตโนมัติ',
    overview:
      'PyCharm Community Edition ออกแบบมาเพื่อเขียน Python โดยเฉพาะ ช่วยสร้าง Virtual Environment (.venv) อัตโนมัติทุกโปรเจกต์ ตรวจสอบ Type และ Error ก่อนรัน และดูตารางตัวแปรขณะ Debug ได้สะดวกมาก',
    studentUseCases: [
      'เขียนโปรเจกต์ Python ขนาดกลางถึงใหญ่โดยไม่ต้องตั้งค่า Extension เอง',
      'ติดตั้งแพ็กเกจ pip ผ่านหน้าจอ Python Packages โดยไม่ต้องจำคำสั่ง',
      'ใช้วิเคราะห์โครงสร้างข้อมูลและไล่บั๊กในวิชา Algorithms & Data Science',
    ],
    recommendedAddons: [
      { name: 'JetBrains Education License', detail: 'รับ PyCharm Professional ฟรี (รองรับ Jupyter Notebook, Django และ SQL)' },
    ],
    accentColor: '#21D789',
    iconKey: 'pycharm',
    docsUrl: 'https://www.jetbrains.com/pycharm/documentation/',
    downloads: {
      windows: {
        url: 'https://www.jetbrains.com/pycharm/download/?section=windows',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '490 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id JetBrains.PyCharm.Community',
        requirements: 'Windows 10 / 11 (64-bit), RAM 8 GB, ติดตั้ง Python 3 แล้ว',
        architectureNote: 'ควรติดตั้ง Python 3 ก่อนเพื่อให้ PyCharm ตรวจจับ Base Interpreter อัตโนมัติ',
      },
      macos: {
        url: 'https://www.jetbrains.com/pycharm/download/?section=mac',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '540 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask pycharm-ce',
        requirements: 'macOS 12 ขึ้นไป, RAM 8 GB',
        architectureNote: 'รองรับชิป Apple Silicon เต็มรูปแบบ ทำงานเร็วและประหยัดแบตเตอรี่',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '6–10 นาที',
        prerequisites: ['ติดตั้ง Python 3 แล้ว', 'RAM อย่างน้อย 8 GB'],
        steps: [
          { title: 'ติดตั้ง PyCharm Community', detail: 'รันตัวติดตั้งหรือติดตั้งด้วย winget', command: 'winget install -e --id JetBrains.PyCharm.Community' },
          { title: 'ตั้งค่า Python Interpreter ในโปรเจกต์แรก', detail: 'กด New Project > เลือก Interpreter type เป็น Project venv > ตรวจสอบช่อง Base Python ให้ชี้ไปที่ Python 3.12' },
        ],
        troubleshooting: [
          { problem: 'ขึ้น "No Python interpreter configured"', solution: 'ไปที่ File > Settings > Project > Python Interpreter > Add Interpreter > Add Local Interpreter แล้วเลือกไฟล์ python.exe' },
        ],
      },
      macos: {
        estimatedTime: '6–10 นาที',
        prerequisites: ['ติดตั้ง Python 3 (python3) แล้ว', 'RAM อย่างน้อย 8 GB'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งแอปเข้าโฟลเดอร์ Applications', command: 'brew install --cask pycharm-ce' },
          { title: 'เลือก Base Interpreter เป็น python3', detail: 'เมื่อสร้าง New Project เลือก venv ที่อ้างอิงจาก /opt/homebrew/bin/python3' },
        ],
      },
    },
    guideSteps: [
      { title: 'ติดตั้ง Library ผ่านแท็บ Python Packages', description: 'คลิกแท็บ Python Packages ด้านล่างซ้าย แล้วพิมพ์ชื่อแพ็กเกจเช่น numpy, pandas แล้วกด Install' },
      { title: 'รันและ Debug ทีละบรรทัด', description: 'คลิกขวาที่ไฟล์ .py แล้วเลือก Run หรือ Debug เพื่อดูค่าตัวแปรทั้งหมดแบบเรียลไทม์' },
    ],
    commands: [
      { id: 'pyc-run', label: 'รันสคริปต์ Python ปัจจุบัน', description: 'สั่งรันไฟล์ที่เปิดอยู่ทันที', group: 'shortcut', command: { windows: 'Ctrl + Shift + F10', macos: 'Control + Shift + R' } },
      { id: 'pyc-fmt', label: 'จัดระเบียบโค้ดตาม PEP 8', description: 'จัดช่องว่างและบรรทัดตามมาตรฐาน Python', group: 'shortcut', command: { windows: 'Ctrl + Alt + L', macos: 'Cmd + Option + L' } },
      { id: 'pyc-fix', label: 'แก้ Import / Quick Fix', description: 'เติมคำสั่ง import ที่ขาดอัตโนมัติ', group: 'shortcut', command: { windows: 'Alt + Enter', macos: 'Option + Enter' } },
    ],
  },
  {
    id: 'android-studio',
    name: 'Android Studio',
    developer: 'Google',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'IDE ทางการสำหรับพัฒนาแอป Android (Kotlin/Java) และจำเป็นสำหรับทำแอป Flutter',
    overview:
      'Android Studio คือชุดเครื่องมือครบวงจรจาก Google ที่รวม Code Editor, Android SDK, Gradle และ Android Emulator (มือถือจำลอง) การติดตั้งมีหลายขั้นตอนทั้งการโหลด SDK, ตั้งค่า Virtualization และตัวแปรระบบ ANDROID_HOME',
    studentUseCases: [
      'พัฒนาแอป Android ด้วย Kotlin, Jetpack Compose หรือ Java ในวิชา Mobile App',
      'ติดตั้ง Android SDK และ Emulator สำหรับรันและทดสอบแอป Flutter / React Native',
      'ใช้ Logcat และ Layout Inspector ตรวจสอบบั๊กและประสิทธิภาพของแอปบนมือถือจริง',
    ],
    recommendedAddons: [
      { name: 'Flutter & Dart Plugin', detail: 'ติดตั้งจากหน้า Plugins เพื่อพัฒนาและ Debug แอป Flutter ได้ทันที' },
    ],
    accentColor: '#3DDC84',
    iconKey: 'androidstudio',
    docsUrl: 'https://developer.android.com/studio/intro',
    downloads: {
      windows: {
        url: 'https://developer.android.com/studio',
        installerLabel: 'Windows Installer (.exe 64-bit)',
        fileSize: '1.1 GB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Google.AndroidStudio',
        requirements: 'Windows 10/11 64-bit, RAM แนะนำ 16 GB (ขั้นต่ำ 8 GB), พื้นที่ว่าง SSD 15 GB+',
        architectureNote: 'ต้องเปิด CPU Virtualization (VT-x / AMD-V) ใน BIOS เพื่อให้เปิด Emulator ลื่นไหล',
      },
      macos: {
        url: 'https://developer.android.com/studio',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '1.2 GB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask android-studio',
        requirements: 'macOS 13 ขึ้นไป, RAM แนะนำ 16 GB (ขั้นต่ำ 8 GB), พื้นที่ว่าง 15 GB+',
        architectureNote: 'ชิป Apple Silicon ต้องเลือก System Image ของ Emulator แบบ arm64-v8a เท่านั้น',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '20–35 นาที (ขึ้นอยู่กับความเร็วอินเทอร์เน็ต)',
        prerequisites: [
          'พื้นที่ว่างบนไดรฟ์ C: อย่างน้อย 15 GB (สำหรับ IDE + SDK + Emulator Image)',
          'เปิด Virtualization (Intel VT-x หรือ AMD SVM) ใน BIOS (เช็กได้ใน Task Manager > Performance > CPU > Virtualization: Enabled)',
          'ชื่อโฟลเดอร์ User ของ Windows ไม่ควรมีภาษาไทยหรือช่องว่าง (ป้องกัน Gradle error)',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง Android Studio ตัวหลัก',
            detail: 'ดาวน์โหลดและรันไฟล์ .exe (หรือใช้ winget) ในหน้า Choose Components ให้ติ๊ก Android Virtual Device ไว้ด้วย แล้วกด Next จนเสร็จ',
            command: 'winget install -e --id Google.AndroidStudio',
          },
          {
            title: 'ขั้นตอนที่ 2: ดาวน์โหลด Android SDK ผ่าน Setup Wizard',
            detail: 'เปิดแอปครั้งแรก เลือก Standard Installation เพื่อดาวน์โหลด Android SDK, Build-Tools และ Emulator ล่าสุด กด Accept ใบอนุญาตทั้งหมด (รอโหลดประมาณ 2–4 GB)',
          },
          {
            title: 'ขั้นตอนที่ 3: ติดตั้ง Android SDK Command-line Tools (สำคัญมากสำหรับ Flutter)',
            detail: 'ไปที่ More Actions > SDK Manager > แท็บ SDK Tools > ติ๊กถูกช่อง "Android SDK Command-line Tools (latest)" และ "Google USB Driver" แล้วกด Apply',
            warning: 'หากไม่ติ๊ก Command-line Tools คำสั่ง flutter doctor จะฟ้อง Error ทันที',
          },
          {
            title: 'ขั้นตอนที่ 4: ตั้งค่าตัวแปรระบบ ANDROID_HOME และ PATH',
            detail: 'ค้นหา "Edit the system environment variables" > Environment Variables > เพิ่ม User Variable ชื่อ ANDROID_HOME ค่าคือ %LOCALAPPDATA%\\Android\\Sdk จากนั้นเพิ่ม %ANDROID_HOME%\\platform-tools เข้าไปใน Path',
            command: '[System.Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LOCALAPPDATA\\Android\\Sdk", "User")',
          },
          {
            title: 'ขั้นตอนที่ 5: สร้างมือถือจำลอง (AVD Emulator)',
            detail: 'ไปที่ Device Manager > Create Virtual Device > เลือกรุ่น Pixel 7 > เลือก System Image (API 34/35 แบบ x86_64) กดดาวน์โหลดแล้วกด Finish',
          },
        ],
        verifyCommand: 'adb --version',
        verifyExpected: 'แสดง Android Debug Bridge version 1.0.xx แปลว่า SDK และ PATH พร้อมใช้งานแล้ว',
        troubleshooting: [
          {
            problem: 'เปิด Emulator ไม่ขึ้น ฟ้อง "Intel HAXM / Hypervisor is required"',
            solution: 'เปิด Windows Features (ค้นหา Turn Windows features on or off) แล้วติ๊กเปิด "Windows Hypervisor Platform" จากนั้นรีสตาร์ตเครื่อง และตรวจว่า BIOS เปิด Virtualization แล้ว',
          },
          {
            problem: 'Build Gradle ล้มเหลวเพราะชื่อ User Windows เป็นภาษาไทย',
            solution: 'ย้ายโฟลเดอร์ Android SDK ไปไว้ที่ C:\\Android\\Sdk และตั้งตัวแปร GRADLE_USER_HOME = C:\\.gradle แทน',
          },
        ],
      },
      macos: {
        estimatedTime: '20–30 นาที',
        prerequisites: [
          'พื้นที่ว่างอย่างน้อย 15 GB และ RAM แนะนำ 16 GB',
          'macOS 13 Ventura ขึ้นไป',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง Android Studio',
            detail: 'ติดตั้งผ่าน Homebrew (เลือกสถาปัตยกรรมให้อัตโนมัติ) หรือโหลดไฟล์ .dmg สำหรับ Apple Silicon / Intel แล้วลากเข้า Applications',
            command: 'brew install --cask android-studio',
          },
          {
            title: 'ขั้นตอนที่ 2: โหลด SDK และ Command-line Tools',
            detail: 'เปิดแอปครั้งแรกทำตาม Setup Wizard แบบ Standard จากนั้นไปที่ Settings > Languages & Frameworks > Android SDK > แท็บ SDK Tools > ติ๊ก "Android SDK Command-line Tools (latest)" แล้วกด Apply',
          },
          {
            title: 'ขั้นตอนที่ 3: เพิ่ม ANDROID_HOME และ platform-tools ลงใน ~/.zshrc',
            detail: 'รันคำสั่งด้านล่างใน Terminal เพื่อให้เรียกใช้ adb และ sdkmanager จากทุกที่ได้',
            command: 'echo \'export ANDROID_HOME=$HOME/Library/Android/sdk\' >> ~/.zshrc\necho \'export PATH=$PATH:$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools\' >> ~/.zshrc\nsource ~/.zshrc',
          },
          {
            title: 'ขั้นตอนที่ 4: สร้าง Android Emulator สำหรับ Mac',
            detail: 'เปิด Device Manager > Create Device > เลือก Pixel 7 > หากใช้ชิป M1–M4 ให้เลือก System Image ที่มีคำว่า arm64-v8a เท่านั้น (จะเร็วกว่า x86 มาก)',
          },
        ],
        verifyCommand: 'adb --version',
        verifyExpected: 'แสดง Android Debug Bridge version และตำแหน่ง ~/Library/Android/sdk/platform-tools/adb',
        troubleshooting: [
          {
            problem: 'Emulator ช้ามากหรือเปิดไม่ขึ้นบน Mac ชิป M1/M2/M3/M4',
            solution: 'ลบ AVD เดิมที่เป็น x86_64 ออก แล้วสร้างใหม่โดยเลือก System Image แบบ arm64-v8a เท่านั้น',
          },
        ],
      },
    },
    guideSteps: [
      { title: 'ต่อมือถือ Android จริงเพื่อทดสอบแทน Emulator', description: 'เปิด Developer Options บนมือถือ (แตะ Build Number 7 ครั้ง) แล้วเปิด USB Debugging จะช่วยประหยัด RAM คอมพิวเตอร์ได้มาก' },
      { title: 'ใช้ Logcat ดู Error ขณะแอปรัน', description: 'เปิดแท็บ Logcat ด้านล่างแล้วกรองระดับ Error เพื่อดู Stack Trace ทันทีเมื่อแอปเด้งปิด' },
    ],
    commands: [
      { id: 'as-adb-devices', label: 'ดูรายการมือถือและ Emulator ที่เชื่อมต่อ', description: 'ตรวจสอบว่าเครื่องมองเห็นอุปกรณ์ Android แล้วหรือยัง', group: 'cli', command: { windows: 'adb devices', macos: 'adb devices' } },
      { id: 'as-adb-install', label: 'ติดตั้งไฟล์ APK ลงมือถือผ่านสาย USB', description: 'ส่งไฟล์ .apk ไปติดตั้งบนเครื่องทดสอบทันที', group: 'cli', command: { windows: 'adb install app-debug.apk', macos: 'adb install app-debug.apk' } },
      { id: 'as-logcat', label: 'ดู Log ของแอปแบบเรียลไทม์', description: 'แสดง Log เฉพาะ Error จากอุปกรณ์ Android', group: 'cli', command: { windows: 'adb logcat *:E', macos: 'adb logcat *:E' } },
      { id: 'as-fmt', label: 'จัดระเบียบโค้ด Kotlin / XML', description: 'จัดรูปแบบไฟล์โค้ดและ Layout XML อัตโนมัติ', group: 'shortcut', command: { windows: 'Ctrl + Alt + L', macos: 'Cmd + Option + L' } },
    ],
  },
  {
    id: 'neovim',
    name: 'Neovim',
    developer: 'Neovim Contributors',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'Terminal Code Editor ความเร็วสูง ปรับแต่งด้วย Lua เหมาะสำหรับสาย Linux & DevOps',
    overview:
      'Neovim คือ Code Editor บน Terminal ที่พัฒนามาจาก Vim ทำงานเร็วมาก ใช้ RAM น้อยนิด และปรับแต่งให้มี LSP, Fuzzy Finder และ Git ได้ครบเหมือน IDE ผ่านภาษา Lua เหมาะมากเมื่อต้องเข้าไปแก้โค้ดบน Linux Server ผ่าน SSH',
    studentUseCases: [
      'แก้ไขไฟล์คอนฟิก Nginx, Docker และโค้ดบนเซิร์ฟเวอร์ Linux ผ่าน SSH อย่างรวดเร็ว',
      'ฝึกใช้คีย์บอร์ดเขียนโค้ดโดยไม่ต้องละมือไปจับเมาส์ (Vim Motions)',
      'เรียนรู้การปรับแต่งสภาพแวดล้อมนักพัฒนาด้วย Lua และ plugin manager (lazy.nvim)',
    ],
    recommendedAddons: [
      { name: 'kickstart.nvim', detail: 'ไฟล์ตั้งค่าเริ่มต้นแบบอ่านง่ายสำหรับมือใหม่พร้อม LSP และ Telescope' },
      { name: 'JetBrainsMono Nerd Font', detail: 'ฟอนต์ที่มีไอคอนไฟล์และ Git เพื่อให้หน้าตา Neovim แสดงผลสวยงามไม่เป็นสี่เหลี่ยม' },
    ],
    accentColor: '#57A143',
    iconKey: 'neovim',
    docsUrl: 'https://neovim.io/doc/',
    downloads: {
      windows: {
        url: 'https://github.com/neovim/neovim/releases/latest',
        installerLabel: 'Windows Installer (.msi)',
        fileSize: '32 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Neovim.Neovim',
        requirements: 'Windows Terminal, Git, C Compiler (GCC/LLVM), Nerd Font',
        architectureNote: 'ต้องติดตั้ง ripgrep และ compiler เพิ่มเพื่อให้ plugin อย่าง Telescope และ Treesitter ทำงานได้',
      },
      macos: {
        url: 'https://github.com/neovim/neovim/releases/latest',
        installerLabel: 'macOS Homebrew',
        fileSize: '28 MB',
        packageManager: 'brew',
        cliCommand: 'brew install neovim',
        requirements: 'macOS 12 ขึ้นไป, Xcode CLT, Nerd Font (เช่น iTerm2 / Warp / Ghostty)',
        architectureNote: 'แนะนำติดตั้งคู่กับ ripgrep และ fd ผ่าน Homebrew',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–20 นาที',
        prerequisites: ['Windows Terminal (โหลดจาก Microsoft Store)', 'Git for Windows', 'ฟอนต์ Nerd Font (เช่น JetBrainsMono Nerd Font)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Neovim และเครื่องมือเสริม (ripgrep, fd, zig/gcc)', detail: 'รันคำสั่ง winget เพื่อติดตั้งตัวหลักและเครื่องมือค้นหาที่ปลั๊กอินจำเป็นต้องใช้', command: 'winget install -e --id Neovim.Neovim\nwinget install -e --id BurntSushi.ripgrep.MSVC\nwinget install -e --id sharkdp.fd' },
          { title: 'ขั้นตอนที่ 2: ติดตั้งและตั้งค่า Nerd Font ใน Windows Terminal', detail: 'โหลด JetBrainsMono Nerd Font จาก nerdfonts.com แตกไฟล์แล้วคลิกขวา Install จากนั้นไปที่ Settings ของ Windows Terminal > Profiles > Appearance > Font face เลือก JetBrainsMono Nerd Font' },
          { title: 'ขั้นตอนที่ 3: ติดตั้งชุดตั้งค่าเริ่มต้น kickstart.nvim', detail: 'โคลนคอนฟิกลงใน %LOCALAPPDATA%\\nvim เพื่อให้มี LSP, Autocomplete และค้นหาไฟล์พร้อมใช้ทันที', command: 'git clone https://github.com/nvim-lua/kickstart.nvim.git "$env:LOCALAPPDATA\\nvim"' },
          { title: 'ขั้นตอนที่ 4: เปิด nvim ครั้งแรกเพื่อดาวน์โหลดปลั๊กอินอัตโนมัติ', detail: 'พิมพ์ nvim ใน PowerShell แล้วรอ lazy.nvim ติดตั้งปลั๊กอินจนเสร็จ จากนั้นรัน :checkhealth เพื่อตรวจสอบความสมบูรณ์', command: 'nvim' },
        ],
        verifyCommand: 'nvim --version',
        verifyExpected: 'NVIM v0.10.x พร้อม LuaJIT',
        troubleshooting: [
          { problem: 'ไอคอนไฟล์ขึ้นเป็นช่องสี่เหลี่ยม (▯)', solution: 'ยังไม่ได้ตั้งค่าฟอนต์เป็น Nerd Font ในการตั้งค่าของ Windows Terminal' },
          { problem: 'Treesitter คอมไพล์ไม่ผ่าน ฟ้อง "No C compiler found"', solution: 'ติดตั้ง LLVM หรือ MinGW GCC ผ่าน winget install LLVM.LLVM แล้วเปิด Terminal ใหม่' },
        ],
      },
      macos: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['Homebrew', 'Xcode Command Line Tools (xcode-select --install)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Neovim, ripgrep, fd และ Nerd Font', detail: 'ติดตั้งครบทั้งชุดในครั้งเดียวผ่าน Homebrew', command: 'brew install neovim ripgrep fd\nbrew install --cask font-jetbrains-mono-nerd-font' },
          { title: 'ขั้นตอนที่ 2: เปลี่ยนฟอนต์ใน Terminal / iTerm2', detail: 'เปิด Settings ของแอป Terminal เลือกฟอนต์เป็น JetBrainsMono Nerd Font ขนาด 14px' },
          { title: 'ขั้นตอนที่ 3: ติดตั้งชุดคอนฟิก kickstart.nvim', detail: 'โคลนไฟล์ตั้งค่าไปที่ ~/.config/nvim แล้วเปิด nvim ให้ lazy.nvim โหลดปลั๊กอินอัตโนมัติ', command: 'git clone https://github.com/nvim-lua/kickstart.nvim.git ~/.config/nvim && nvim' },
        ],
        verifyCommand: 'nvim --version',
        verifyExpected: 'NVIM v0.10.x',
      },
    },
    guideSteps: [
      { title: 'เข้าใจโหมดหลักของ Neovim', description: 'กด i เพื่อเข้า Insert Mode (พิมพ์โค้ด), กด Esc เพื่อกลับ Normal Mode (สั่งงาน/เคลื่อนที่), พิมพ์ : เพื่อเข้า Command Mode' },
      { title: 'ตรวจสอบสุขภาพคอนฟิกด้วย :checkhealth', description: 'พิมพ์ :checkhealth ใน Neovim เพื่อดูว่าขาด Dependency ตัวไหนบ้าง' },
    ],
    commands: [
      { id: 'nvim-save-quit', label: 'บันทึกไฟล์และออก', description: 'พิมพ์ใน Normal Mode เพื่อเซฟและปิดไฟล์', group: 'config', command: { windows: ':wq', macos: ':wq' } },
      { id: 'nvim-force-quit', label: 'ออกโดยไม่บันทึก', description: 'ปิดไฟล์ทันทีเมื่อแก้ไขพลาดและไม่อยากเซฟ', group: 'config', command: { windows: ':q!', macos: ':q!' } },
      { id: 'nvim-health', label: 'ตรวจสอบความพร้อมของระบบ', description: 'ตรวจหา Dependency ที่ขาดใน Neovim', group: 'config', command: { windows: ':checkhealth', macos: ':checkhealth' } },
      { id: 'nvim-mason', label: 'เปิดหน้าจัดการ LSP (Mason)', description: 'ติดตั้ง Language Server สำหรับ Python, TS, Go', group: 'config', command: { windows: ':Mason', macos: ':Mason' } },
    ],
  },

  // =========================================================================
  // 2. WEB, MOBILE & LANGUAGES (6 tools)
  // =========================================================================
  {
    id: 'nodejs',
    name: 'Node.js (LTS)',
    developer: 'OpenJS Foundation',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'Runtime สำหรับรัน JavaScript ฝั่งเซิร์ฟเวอร์ พร้อม npm สำหรับพัฒนาเว็บยุคใหม่',
    overview:
      'Node.js คือสภาพแวดล้อมสำหรับรัน JavaScript นอกเบราว์เซอร์ มาพร้อมตัวจัดการแพ็กเกจ npm เป็นพื้นฐานสำคัญสำหรับการเรียน React, Next.js, Vue, Express และสร้าง REST API',
    studentUseCases: [
      'รันโปรเจกต์ Frontend สมัยใหม่ เช่น React, Vite, Next.js และ Tailwind CSS',
      'สร้าง Backend API ด้วย Express หรือ NestJS เชื่อมต่อฐานข้อมูล',
      'ติดตั้งเครื่องมือ CLI สำหรับนักพัฒนาเว็บผ่าน npm หรือ npx',
    ],
    recommendedAddons: [
      { name: 'pnpm', detail: 'ตัวจัดการแพ็กเกจที่เร็วกว่า npm และประหยัดพื้นที่ดิสก์มาก' },
      { name: 'fnm / nvm', detail: 'สลับเวอร์ชัน Node.js หลายเวอร์ชันในเครื่องเดียวได้อย่างง่ายดาย' },
    ],
    accentColor: '#339933',
    iconKey: 'nodejs',
    docsUrl: 'https://nodejs.org/en/docs',
    downloads: {
      windows: {
        url: 'https://nodejs.org/en/download',
        installerLabel: 'Windows LTS Installer (.msi)',
        fileSize: '31 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id OpenJS.NodeJS.LTS',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'แนะนำรุ่น LTS (Long-Term Support) เสมอเพื่อความเสถียรกับทุก Library',
      },
      macos: {
        url: 'https://nodejs.org/en/download',
        installerLabel: 'macOS LTS Installer (.pkg)',
        fileSize: '45 MB',
        packageManager: 'brew',
        cliCommand: 'brew install node@22',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'หากต้องทำหลายโปรเจกต์ แนะนำติดตั้ง nvm ควบคู่ไปด้วย',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้ง Node.js รุ่น LTS', detail: 'โหลดไฟล์ .msi รุ่น LTS หรือติดตั้งผ่าน winget แล้วกด Next จนเสร็จ (ไม่ต้องติ๊ก Chocolatey ในหน้าสุดท้ายก็ได้)', command: 'winget install -e --id OpenJS.NodeJS.LTS' },
          { title: 'ปลดล็อก PowerShell Execution Policy (แก้ปัญหา npm รันไม่ได้)', detail: 'เปิด PowerShell แล้วรันคำสั่งด้านล่างเพื่ออนุญาตให้รันสคริปต์ npm.ps1 ของผู้ใช้ปัจจุบัน', command: 'Set-ExecutionPolicy -Scope CurrentUser RemoteSigned' },
        ],
        verifyCommand: 'node -v && npm -v',
        verifyExpected: 'v22.x.x และ 10.x.x',
        troubleshooting: [
          { problem: 'รัน npm แล้วขึ้น "running scripts is disabled on this system"', solution: 'เปิด PowerShell แล้วรันคำสั่งปลดล็อกสิทธิ์ระดับ CurrentUser', command: 'Set-ExecutionPolicy -Scope CurrentUser RemoteSigned' },
        ],
      },
      macos: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้ง Node.js LTS ผ่าน Homebrew หรือไฟล์ .pkg', detail: 'รันคำสั่ง brew หรือดับเบิลคลิกไฟล์ .pkg', command: 'brew install node@22' },
          { title: 'เพิ่ม PATH หากติดตั้งแบบเวอร์ชันเจาะจง (node@22)', detail: 'หากพิมพ์ node -v แล้วไม่พบ ให้เพิ่มบรรทัด export ลงใน ~/.zshrc', command: 'echo \'export PATH="/opt/homebrew/opt/node@22/bin:$PATH"\' >> ~/.zshrc && source ~/.zshrc' },
        ],
        verifyCommand: 'node -v && npm -v',
        verifyExpected: 'v22.x.x และ 10.x.x',
      },
    },
    guideSteps: [
      { title: 'สร้างเว็บโปรเจกต์แรกด้วย Vite', description: 'สร้างเทมเพลต React + TypeScript พร้อมใช้งานทันที', codeSnippet: { windows: 'npm create vite@latest my-web-app', macos: 'npm create vite@latest my-web-app' } },
      { title: 'ติดตั้ง Library หลังโคลนโปรเจกต์', description: 'ทุกครั้งที่ git clone โปรเจกต์เพื่อนมา ให้รัน npm install ก่อนสั่ง npm run dev เสมอ' },
    ],
    commands: [
      { id: 'node-init', label: 'สร้าง package.json เริ่มต้น', description: 'เริ่มโปรเจกต์ Node.js ใหม่', group: 'cli', command: { windows: 'npm init -y', macos: 'npm init -y' } },
      { id: 'node-install', label: 'ติดตั้ง Library ทั้งหมด', description: 'โหลดแพ็กเกจทั้งหมดจาก package.json', group: 'cli', command: { windows: 'npm install', macos: 'npm install' } },
      { id: 'node-dev', label: 'รันเซิร์ฟเวอร์พัฒนา', description: 'เริ่มรันแอปตามสคริปต์ dev', group: 'cli', command: { windows: 'npm run dev', macos: 'npm run dev' } },
      { id: 'node-watch', label: 'รัน JS พร้อมรีสตาร์ตอัตโนมัติ', description: 'สั่งรันไฟล์ server.js พร้อม Watch mode', group: 'cli', command: { windows: 'node --watch server.js', macos: 'node --watch server.js' } },
    ],
  },
  {
    id: 'python',
    name: 'Python 3',
    developer: 'Python Software Foundation',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'ภาษาเขียนโปรแกรมที่เรียนง่ายที่สุด ใช้ทั้งพื้นฐาน Programming, Data Science และ AI',
    overview:
      'Python เป็นภาษาหลักสำหรับนักเรียน IT ในวิชาพื้นฐานการเขียนโปรแกรม, Data Science, Machine Learning, Automation และงาน Cybersecurity Script ด้วยไวยากรณ์ที่อ่านเข้าใจง่ายและมี Library มหาศาลบน PyPI',
    studentUseCases: [
      'เขียนโปรแกรมวิชา Introduction to Programming และ Algorithms',
      'วิเคราะห์ข้อมูลและสร้างโมเดล Machine Learning ด้วย pandas, NumPy และ scikit-learn',
      'เขียนสคริปต์ Automation หรือทำเว็บ Backend ด้วย FastAPI / Flask',
    ],
    recommendedAddons: [
      { name: 'uv', detail: 'ตัวจัดการ Python package และ Virtual Environment ที่เร็วมาก' },
    ],
    accentColor: '#3776AB',
    iconKey: 'python',
    docsUrl: 'https://docs.python.org/3/',
    downloads: {
      windows: {
        url: 'https://www.python.org/downloads/windows/',
        installerLabel: 'Windows Installer (.exe 64-bit)',
        fileSize: '26 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Python.Python.3.12',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'สำคัญมาก: ต้องติ๊กช่อง "Add python.exe to PATH" ในหน้าแรกของตัวติดตั้ง',
      },
      macos: {
        url: 'https://www.python.org/downloads/macos/',
        installerLabel: 'macOS Universal2 Installer (.pkg)',
        fileSize: '44 MB',
        packageManager: 'brew',
        cliCommand: 'brew install python@3.12',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'บน macOS ควรเรียกใช้ด้วยคำสั่ง python3 และ pip3 เสมอ',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้ง Python 3.12 และติ๊ก Add to PATH', detail: 'หากใช้ไฟล์ .exe หน้าแรกด้านล่างสุดต้องติ๊ก "Add python.exe to PATH" ก่อนกด Install Now', command: 'winget install -e --id Python.Python.3.12', warning: 'หากลืมติ๊ก Add to PATH จะพิมพ์ python ใน Terminal ไม่ได้' },
          { title: 'ปิด App Execution Aliases ที่ชนกัน (หากจำเป็น)', detail: 'หากพิมพ์ python แล้วเด้งไป Microsoft Store ให้เปิด Settings > Apps > Advanced app settings > App execution aliases แล้วปิดสวิตช์ python.exe / python3.exe' },
        ],
        verifyCommand: 'python --version && pip --version',
        verifyExpected: 'Python 3.12.x และ pip 24.x',
        troubleshooting: [
          { problem: 'พิมพ์ python แล้วเปิดหน้า Microsoft Store แทน', solution: 'ปิด App Execution Aliases ของ python.exe ใน Windows Settings แล้วเปิด Terminal ใหม่' },
        ],
      },
      macos: {
        estimatedTime: '5 นาที',
        prerequisites: ['Homebrew (แนะนำ)'],
        steps: [
          { title: 'ติดตั้ง Python 3.12 ผ่าน Homebrew', detail: 'รันคำสั่ง brew install python@3.12 ใน Terminal', command: 'brew install python@3.12' },
          { title: 'ใช้งานผ่านคำสั่ง python3 และ .venv เสมอ', detail: 'Python บน macOS รุ่นใหม่ป้องกันการลงแพ็กเกจปนกับระบบ (externally-managed-environment) จึงควรสร้าง .venv ทุกโปรเจกต์', command: 'python3 -m venv .venv && source .venv/bin/activate' },
        ],
        verifyCommand: 'python3 --version && pip3 --version',
        verifyExpected: 'Python 3.12.x',
        troubleshooting: [
          { problem: 'รัน pip3 install แล้วขึ้น "error: externally-managed-environment"', solution: 'สร้าง Virtual Environment ก่อนลงแพ็กเกจด้วย python3 -m venv .venv แล้ว source .venv/bin/activate' },
        ],
      },
    },
    guideSteps: [
      { title: 'สร้าง Virtual Environment แยกแต่ละวิชา', description: 'ฝึกสร้าง .venv ทุกครั้งเพื่อไม่ให้ Library ของแต่ละวิชาตีกัน', codeSnippet: { windows: 'python -m venv .venv\n.venv\\Scripts\\Activate.ps1', macos: 'python3 -m venv .venv\nsource .venv/bin/activate' } },
      { title: 'ส่งออกรายการแพ็กเกจก่อนส่งงาน', description: 'สร้างไฟล์ requirements.txt เพื่อให้อาจารย์หรือเพื่อนรันตามได้ทันที', codeSnippet: { windows: 'pip freeze > requirements.txt', macos: 'pip3 freeze > requirements.txt' } },
    ],
    commands: [
      { id: 'py-run', label: 'รันไฟล์ Python', description: 'ประมวลผลสคริปต์ .py', group: 'cli', command: { windows: 'python main.py', macos: 'python3 main.py' } },
      { id: 'py-venv', label: 'สร้าง Virtual Environment', description: 'สร้างสภาพแวดล้อมแยกเฉพาะโปรเจกต์', group: 'config', command: { windows: 'python -m venv .venv', macos: 'python3 -m venv .venv' } },
      { id: 'py-act', label: 'เปิดใช้งาน .venv', description: 'สลับเข้าใช้ Python ในโปรเจกต์', group: 'config', command: { windows: '.venv\\Scripts\\Activate.ps1', macos: 'source .venv/bin/activate' } },
      { id: 'py-req', label: 'ติดตั้งจาก requirements.txt', description: 'ติดตั้งแพ็กเกจทั้งหมดในคำสั่งเดียว', group: 'cli', command: { windows: 'pip install -r requirements.txt', macos: 'pip3 install -r requirements.txt' } },
      { id: 'py-http', label: 'เปิดเว็บเซิร์ฟเวอร์ชั่วคราว', description: 'รัน HTTP Server พอร์ต 8000 ในโฟลเดอร์ปัจจุบัน', group: 'cli', command: { windows: 'python -m http.server 8000', macos: 'python3 -m http.server 8000' } },
    ],
  },
  {
    id: 'java',
    name: 'OpenJDK (Java 21 LTS)',
    developer: 'Eclipse Adoptium (Temurin)',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'ชุดพัฒนา Java รุ่นมาตรฐาน LTS พร้อมคอมไพเลอร์ javac สำหรับวิชา OOP, Spring Boot และ Android',
    overview:
      'OpenJDK (Eclipse Temurin 21 LTS) คือชุดเครื่องมือหลักสำหรับคอมไพล์และรันโปรแกรมภาษา Java โดยนักเรียน IT มักติดปัญหาการตั้งค่าตัวแปร JAVA_HOME และ PATH เพื่อให้เครื่องมืออย่าง Maven, Gradle และ VS Code หา Java เจอ',
    studentUseCases: [
      'คอมไพล์และรันโค้ด Java จาก Terminal ด้วย javac และ java ในวิชา OOP',
      'เป็นพื้นฐานสำคัญสำหรับ Spring Boot, Android Studio, Gradle และ Apache Maven',
      'ทำข้อสอบปฏิบัติการที่จำกัดให้คอมไพล์ผ่าน Command Line โดยไม่ใช้ IDE',
    ],
    recommendedAddons: [
      { name: 'Extension Pack for Java (VS Code)', detail: 'เขียนและ Debug ภาษา Java บน VS Code ได้สะดวก' },
      { name: 'Apache Maven', detail: 'ตัวจัดการ Dependency และ Build โปรเจกต์ Java' },
    ],
    accentColor: '#EA2D2E',
    iconKey: 'java',
    docsUrl: 'https://adoptium.net/installation/',
    downloads: {
      windows: {
        url: 'https://adoptium.net/temurin/releases/?os=windows&arch=x64&version=21',
        installerLabel: 'Temurin 21 LTS Installer (.msi)',
        fileSize: '192 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id EclipseAdoptium.Temurin.21.JDK',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'แนะนำติ๊กตั้งค่า JAVA_HOME ในหน้า Custom Setup ของไฟล์ .msi',
      },
      macos: {
        url: 'https://adoptium.net/temurin/releases/?os=mac&version=21',
        installerLabel: 'Temurin 21 LTS Installer (.pkg)',
        fileSize: '198 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask temurin@21',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'ติดตั้งผ่าน Homebrew จะวางไว้ที่ /Library/Java/JavaVirtualMachines อัตโนมัติ',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '8–12 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'สิทธิ์ Administrator สำหรับตั้งค่า System Environment Variable'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง Eclipse Temurin 21 JDK',
            detail: 'ดาวน์โหลดไฟล์ .msi หรือรันคำสั่ง winget หากใช้ .msi ในหน้า Custom Setup ให้คลิกที่ "Set JAVA_HOME variable" แล้วเปลี่ยนเป็น "Will be installed on local hard drive"',
            command: 'winget install -e --id EclipseAdoptium.Temurin.21.JDK',
          },
          {
            title: 'ขั้นตอนที่ 2: ตรวจสอบและตั้งค่า JAVA_HOME ด้วยตนเอง (หากไม่ได้ติ๊ก)',
            detail: 'เปิด Start ค้นหา "Edit the system environment variables" > Environment Variables > กด New ใน System variables ตั้งชื่อ JAVA_HOME และใส่พาธโฟลเดอร์ JDK (เช่น C:\\Program Files\\Eclipse Adoptium\\jdk-21.0.x-hotspot)',
          },
          {
            title: 'ขั้นตอนที่ 3: เพิ่ม %JAVA_HOME%\\bin ลงในตัวแปร Path',
            detail: 'ดับเบิลคลิกตัวแปร Path ใน System variables > กด New > พิมพ์ %JAVA_HOME%\\bin แล้วเลื่อนขึ้นบนสุด กด OK ทั้งหมดแล้วเปิด PowerShell ใหม่',
          },
          {
            title: 'ขั้นตอนที่ 4: ทดสอบทั้ง java และ javac',
            detail: 'ตรวจสอบว่าเครื่องรู้จักทั้ง Runtime (java) และ Compiler (javac)',
            command: 'java -version && javac -version && echo $env:JAVA_HOME',
          },
        ],
        verifyCommand: 'javac -version',
        verifyExpected: 'javac 21.0.x (แสดงว่ามีชุด JDK ครบ ไม่ใช่แค่ JRE)',
        troubleshooting: [
          { problem: 'รัน java ได้ แต่รัน javac ไม่ได้', solution: 'เครื่องลงไว้แค่ JRE ไม่ใช่ JDK หรือ Path ยังชี้ไปที่โฟลเดอร์ Java เก่า ให้เลื่อน %JAVA_HOME%\\bin ขึ้นบนสุดใน Path' },
        ],
      },
      macos: {
        estimatedTime: '6–10 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'Homebrew (แนะนำ)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Temurin 21 JDK', detail: 'ติดตั้งผ่าน Homebrew Cask หรือไฟล์ .pkg', command: 'brew install --cask temurin@21' },
          { title: 'ขั้นตอนที่ 2: ตั้งค่า JAVA_HOME ใน ~/.zshrc แบบไดนามิก', detail: 'ใช้คำสั่ง /usr/libexec/java_home เพื่อให้ระบบชี้ไปยัง Java 21 เสมอแม้มีการอัปเดตเวอร์ชันย่อย', command: 'echo \'export JAVA_HOME=$(/usr/libexec/java_home -v 21)\' >> ~/.zshrc\necho \'export PATH="$JAVA_HOME/bin:$PATH"\' >> ~/.zshrc\nsource ~/.zshrc' },
          { title: 'ขั้นตอนที่ 3: ทดสอบ java, javac และ JAVA_HOME', detail: 'เปิด Terminal ใหม่แล้วรันคำสั่งตรวจสอบ', command: 'java -version && javac -version && echo $JAVA_HOME' },
        ],
        verifyCommand: 'javac -version',
        verifyExpected: 'javac 21.0.x',
        troubleshooting: [
          { problem: 'ขึ้นข้อความ "Unable to locate a Java Runtime"', solution: 'ตรวจสอบรายชื่อ JDK ที่ติดตั้งด้วยคำสั่ง /usr/libexec/java_home -V แล้วปรับเลขเวอร์ชันใน ~/.zshrc ให้ตรงกัน' },
        ],
      },
    },
    guideSteps: [
      { title: 'คอมไพล์และรันไฟล์ Java จาก Terminal', description: 'ใช้ javac เพื่อแปลง .java เป็น .class แล้วสั่งรันด้วย java ตามด้วยชื่อคลาส (ไม่ต้องใส่ .class)', codeSnippet: { windows: 'javac Hello.java && java Hello', macos: 'javac Hello.java && java Hello' } },
      { title: 'รันไฟล์เดียวแบบไม่ต้องคอมไพล์แยก (Java 11+)', description: 'สามารถสั่ง java Hello.java ได้ทันทีสำหรับโค้ดไฟล์เดียว' },
    ],
    commands: [
      { id: 'java-compile', label: 'คอมไพล์ไฟล์ Java เป็น Bytecode', description: 'สร้างไฟล์ .class จากซอร์สโค้ด', group: 'cli', command: { windows: 'javac Main.java', macos: 'javac Main.java' } },
      { id: 'java-run', label: 'รันโปรแกรม Java', description: 'รันเมธอด main ของคลาส', group: 'cli', command: { windows: 'java Main', macos: 'java Main' } },
      { id: 'java-jar', label: 'รันไฟล์แพ็กเกจ .jar', description: 'รันแอปพลิเคชัน Java หรือ Spring Boot ที่ Build แล้ว', group: 'cli', command: { windows: 'java -jar app.jar', macos: 'java -jar app.jar' } },
      { id: 'java-home', label: 'ตรวจสอบตำแหน่ง JAVA_HOME', description: 'ดูพาธ JDK ที่ระบบกำลังใช้งานอยู่', group: 'config', command: { windows: 'echo $env:JAVA_HOME', macos: '/usr/libexec/java_home -V' } },
    ],
  },
  {
    id: 'flutter',
    name: 'Flutter SDK',
    developer: 'Google',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'Framework พัฒนาแอปมือถือ iOS, Android และเว็บจากโค้ด Dart ชุดเดียว (Cross-Platform)',
    overview:
      'Flutter คือเครื่องมือยอดนิยมที่สุดสำหรับโปรเจกต์จบและวิชา Mobile Application Development เพราะเขียนโค้ดภาษา Dart ชุดเดียวสร้างได้ทั้งแอป Android, iOS และ Web แต่การติดตั้งครั้งแรกต้องเชื่อมต่อกับ Android Studio (และ Xcode/CocoaPods บน macOS) ให้ครบทุกจุดผ่าน flutter doctor',
    studentUseCases: [
      'พัฒนาแอปมือถือ Cross-Platform ส่งโปรเจกต์วิชา Mobile App และโปรเจกต์จบ',
      'ใช้ Hot Reload แก้ไขหน้าตา UI แล้วเห็นผลบนมือถือภายในไม่ถึง 1 วินาที',
      'เชื่อมต่อ Firebase หรือ REST API เพื่อสร้างแอปใช้งานจริงได้รวดเร็ว',
    ],
    recommendedAddons: [
      { name: 'Flutter & Dart Extension (VS Code)', detail: 'ช่วยสร้างโปรเจกต์, Hot Reload และเลือกอุปกรณ์จำลองจากแถบด้านล่าง' },
    ],
    accentColor: '#02569B',
    iconKey: 'flutter',
    docsUrl: 'https://docs.flutter.dev/get-started/install',
    downloads: {
      windows: {
        url: 'https://docs.flutter.dev/get-started/install/windows/mobile',
        installerLabel: 'Windows Flutter SDK (.zip)',
        fileSize: '980 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Google.Flutter',
        requirements: 'Windows 10/11 64-bit, Git, Android Studio + Command-line Tools, พื้นที่ว่าง 10 GB+',
        architectureNote: 'ควรวางโฟลเดอร์ SDK ที่ C:\\src\\flutter (ห้ามวางใน C:\\Program Files\\ หรือโฟลเดอร์ชื่อไทย)',
      },
      macos: {
        url: 'https://docs.flutter.dev/get-started/install/macos/mobile',
        installerLabel: 'macOS Apple Silicon / Intel (.zip)',
        fileSize: '1.1 GB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask flutter',
        requirements: 'macOS 13+, Xcode (สำหรับ iOS), CocoaPods, Android Studio (สำหรับ Android)',
        architectureNote: 'macOS สามารถทดสอบได้ทั้ง iOS Simulator และ Android Emulator ในเครื่องเดียว',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '25–40 นาที',
        prerequisites: [
          'ติดตั้ง Git for Windows แล้ว',
          'ติดตั้ง Android Studio พร้อม Android SDK Command-line Tools แล้ว',
          'เปิด Developer Mode ของ Windows (Settings > System > For developers > Developer Mode: On)',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดและวาง Flutter SDK ในพาธที่สะอาด',
            detail: 'แตกไฟล์ zip ไปไว้ที่ C:\\src\\flutter (ห้ามมีช่องว่างหรืออักษรไทย) หรือติดตั้งผ่าน winget',
            command: 'winget install -e --id Google.Flutter',
            warning: 'ห้ามวางใน C:\\Program Files\\ เพราะจะติดปัญหาสิทธิ์การเขียนไฟล์',
          },
          {
            title: 'ขั้นตอนที่ 2: เพิ่มโฟลเดอร์ flutter\\bin เข้า User PATH',
            detail: 'เปิด Edit environment variables for your account > ดับเบิลคลิก Path > กด New > ใส่ C:\\src\\flutter\\bin แล้วกด OK และเปิด PowerShell ใหม่',
          },
          {
            title: 'ขั้นตอนที่ 3: ยอมรับ Android Licenses ทั้งหมด',
            detail: 'รันคำสั่งด้านล่างแล้วพิมพ์ y กด Enter ทุกคำถามจนครบ',
            command: 'flutter doctor --android-licenses',
          },
          {
            title: 'ขั้นตอนที่ 4: รัน flutter doctor เพื่อตรวจเช็กความสมบูรณ์',
            detail: 'ตรวจสอบให้เครื่องหมายถูกสีเขียวขึ้นครบที่ Flutter, Chrome และ Android toolchain',
            command: 'flutter doctor -v',
          },
        ],
        verifyCommand: 'flutter doctor',
        verifyExpected: '[✓] Flutter และ [✓] Android toolchain แสดงเครื่องหมายถูกครบถ้วน',
        troubleshooting: [
          { problem: 'flutter doctor ฟ้อง "cmdline-tools component is missing"', solution: 'เปิด Android Studio > SDK Manager > SDK Tools > ติ๊กติดตั้ง Android SDK Command-line Tools (latest) แล้วรัน flutter doctor --android-licenses ใหม่' },
          { problem: 'รันบน Windows Desktop ไม่ได้ ฟ้อง Visual Studio', solution: 'หากทำแค่มือถือ Android/Web สามารถข้ามข้อเตือน Visual Studio ได้เลย หรือติดตั้ง Visual Studio Build Tools (Desktop development with C++) หากต้องการ Build แอป .exe' },
        ],
      },
      macos: {
        estimatedTime: '25–45 นาที (รวมโหลด Xcode)',
        prerequisites: [
          'ติดตั้ง Xcode จาก App Store (สำหรับรันบน iOS Simulator)',
          'ติดตั้ง Android Studio (สำหรับรันบน Android Emulator)',
          'ติดตั้ง Homebrew',
        ],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Flutter SDK และ CocoaPods', detail: 'ติดตั้งผ่าน Homebrew ในคำสั่งเดียว', command: 'brew install --cask flutter && brew install cocoapods' },
          { title: 'ขั้นตอนที่ 2: ตั้งค่า Xcode Command-line Tools และยอมรับ License', detail: 'จำเป็นสำหรับการรัน iOS Simulator บน Mac', command: 'sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer\nsudo xcodebuild -runFirstLaunch\nsudo xcodebuild -license accept' },
          { title: 'ขั้นตอนที่ 3: ยอมรับ Android Licenses', detail: 'รันคำสั่งแล้วพิมพ์ y ทุกข้อเพื่อเชื่อมกับ Android Studio', command: 'flutter doctor --android-licenses' },
          { title: 'ขั้นตอนที่ 4: ตรวจเช็กทุก Toolchain ด้วย flutter doctor', detail: 'ตรวจสอบให้ Flutter, Xcode, CocoaPods และ Android toolchain เป็นสีเขียว', command: 'flutter doctor -v' },
        ],
        verifyCommand: 'flutter doctor',
        verifyExpected: '[✓] Flutter, [✓] Xcode, [✓] Android toolchain พร้อมใช้งาน',
        troubleshooting: [
          { problem: 'CocoaPods ขึ้น Error ตอนรัน iOS บน Apple Silicon', solution: 'ติดตั้ง CocoaPods ผ่าน Homebrew (brew install cocoapods) แทน gem install เดิมของ macOS' },
        ],
      },
    },
    guideSteps: [
      { title: 'สร้างโปรเจกต์ Flutter แรก', description: 'สร้างแอปตัวอย่างแล้วรันบน Emulator หรือ Chrome ได้ทันที', codeSnippet: { windows: 'flutter create my_app && cd my_app && flutter run', macos: 'flutter create my_app && cd my_app && flutter run' } },
      { title: 'ใช้ Hot Reload ขณะรัน', description: 'กดปุ่ม r ใน Terminal เพื่อรีโหลด UI ทันทีโดยไม่เสีย State ของแอป' },
    ],
    commands: [
      { id: 'fl-doctor', label: 'ตรวจสอบสภาพแวดล้อม Flutter ทั้งระบบ', description: 'เช็กว่าขาด SDK, License หรือเครื่องมือใดบ้าง', group: 'cli', command: { windows: 'flutter doctor -v', macos: 'flutter doctor -v' } },
      { id: 'fl-create', label: 'สร้างโปรเจกต์ Flutter ใหม่', description: 'สร้างโครงสร้างโปรเจกต์พร้อมไฟล์ตัวอย่าง', group: 'cli', command: { windows: 'flutter create student_app', macos: 'flutter create student_app' } },
      { id: 'fl-pubget', label: 'ดาวน์โหลดแพ็กเกจจาก pubspec.yaml', description: 'ติดตั้ง Library ทั้งหมดที่ประกาศไว้ในโปรเจกต์', group: 'cli', command: { windows: 'flutter pub get', macos: 'flutter pub get' } },
      { id: 'fl-apk', label: 'สร้างไฟล์ติดตั้ง Android (.apk)', description: 'Build ไฟล์ Release APK สำหรับนำไปติดตั้งบนมือถือจริง', group: 'cli', command: { windows: 'flutter build apk --release', macos: 'flutter build apk --release' } },
    ],
  },
  {
    id: 'go',
    name: 'Go (Golang)',
    developer: 'Google',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'ภาษาสมัยใหม่ประสิทธิภาพสูงสำหรับสร้าง Backend API, Microservices และเครื่องมือ CLI',
    overview:
      'Go (Golang) เป็นภาษาที่กำลังได้รับความนิยมสูงมากในบริษัทเทคไทยและต่างประเทศ เพราะคอมไพล์เร็ว โค้ดอ่านง่าย จัดการ Concurrency (Goroutines) ได้ยอดเยี่ยม และ Build เป็นไฟล์ไบนารีเดียวส่งขึ้นเซิร์ฟเวอร์ได้ทันที',
    studentUseCases: [
      'สร้าง REST API ความเร็วสูงด้วย Fiber, Gin หรือ net/http มาตรฐาน',
      'เรียนเรื่อง Concurrency, Channels และระบบ Microservices',
      'สร้างเครื่องมือ CLI หรือ Network Utility ที่ทำงานได้เร็วมาก',
    ],
    recommendedAddons: [
      { name: 'Go Extension (VS Code)', detail: 'รองรับ gopls, Auto-Import และรัน Unit Test ในหน้าโค้ด' },
    ],
    accentColor: '#00ADD8',
    iconKey: 'go',
    docsUrl: 'https://go.dev/doc/',
    downloads: {
      windows: {
        url: 'https://go.dev/dl/',
        installerLabel: 'Windows Installer (.msi)',
        fileSize: '74 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id GoLang.Go',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ตัวติดตั้งจะเพิ่ม C:\\Program Files\\Go\\bin เข้า PATH อัตโนมัติ',
      },
      macos: {
        url: 'https://go.dev/dl/',
        installerLabel: 'macOS Apple Silicon / Intel (.pkg)',
        fileSize: '72 MB',
        packageManager: 'brew',
        cliCommand: 'brew install go',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ควรเพิ่ม ~/go/bin เข้า PATH เพื่อให้เรียกใช้เครื่องมือที่ลงผ่าน go install ได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '4–5 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้ง Go SDK', detail: 'รันตัวติดตั้ง .msi หรือใช้ winget แล้วปิดเปิด Terminal ใหม่', command: 'winget install -e --id GoLang.Go' },
          { title: 'ตรวจสอบ GOPATH และเวอร์ชัน', detail: 'ยืนยันว่าคำสั่ง go พร้อมทำงาน', command: 'go version && go env GOPATH' },
        ],
        verifyCommand: 'go version',
        verifyExpected: 'go version go1.23.x windows/amd64',
      },
      macos: {
        estimatedTime: '4–5 นาที',
        prerequisites: ['Homebrew (แนะนำ)'],
        steps: [
          { title: 'ติดตั้ง Go ผ่าน Homebrew', detail: 'ติดตั้งเวอร์ชันล่าสุดอัตโนมัติ', command: 'brew install go' },
          { title: 'เพิ่ม ~/go/bin ลงใน PATH', detail: 'เพื่อให้เรียกใช้เครื่องมือ CLI ที่ติดตั้งด้วย go install ได้', command: 'echo \'export PATH="$PATH:$(go env GOPATH)/bin"\' >> ~/.zshrc && source ~/.zshrc' },
        ],
        verifyCommand: 'go version',
        verifyExpected: 'go version go1.23.x darwin/arm64',
      },
    },
    guideSteps: [
      { title: 'สร้าง Module ใหม่', description: 'เริ่มโปรเจกต์ด้วย go mod init เพื่อจัดการแพ็กเกจทั้งหมด', codeSnippet: { windows: 'go mod init example.com/api && go run .', macos: 'go mod init example.com/api && go run .' } },
    ],
    commands: [
      { id: 'go-init', label: 'สร้าง Go Module ใหม่', description: 'สร้างไฟล์ go.mod สำหรับโปรเจกต์', group: 'cli', command: { windows: 'go mod init myapp', macos: 'go mod init myapp' } },
      { id: 'go-run', label: 'รันโปรแกรม Go ทันที', description: 'คอมไพล์และรันไฟล์ main.go', group: 'cli', command: { windows: 'go run .', macos: 'go run .' } },
      { id: 'go-tidy', label: 'จัดระเบียบ Dependency', description: 'ดาวน์โหลดแพ็กเกจที่ขาดและลบแพ็กเกจที่ไม่ใช้', group: 'cli', command: { windows: 'go mod tidy', macos: 'go mod tidy' } },
      { id: 'go-test', label: 'รัน Unit Test ทั้งโปรเจกต์', description: 'ทดสอบไฟล์ *_test.go ทุกแพ็กเกจ', group: 'cli', command: { windows: 'go test -v ./...', macos: 'go test -v ./...' } },
    ],
  },
  {
    id: 'postman',
    name: 'Postman',
    developer: 'Postman Inc.',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี (Free Tier)',
    installComplexity: 'easy',
    shortDesc: 'เครื่องมือทดสอบ REST API ส่ง Request GET/POST/PUT/DELETE และดู JSON Response',
    overview:
      'Postman ช่วยให้นักเรียน IT ทดสอบระบบ Backend API ที่พัฒนาขึ้นเองหรือเชื่อมต่อ API ภายนอกได้โดยไม่ต้องสร้างหน้า Frontend ก่อน สามารถบันทึก Collection แชร์ให้เพื่อนในทีมและตั้งค่าตัวแปร Environment ได้สะดวก',
    studentUseCases: [
      'ทดสอบ Endpoint ล็อกอิน สมัครสมาชิก และ CRUD ในวิชา Web Programming',
      'ส่ง JWT Bearer Token ใน Header เพื่อตรวจสอบระบบ Authentication',
      'ส่งออกเอกสาร API Documentation แนบในเล่มรายงานโปรเจกต์',
    ],
    recommendedAddons: [
      { name: 'Lightweight API Client', detail: 'ใช้งานยิง API แบบไม่ต้องล็อกอินบัญชีสำหรับทดสอบรวดเร็ว' },
    ],
    accentColor: '#FF6C37',
    iconKey: 'postman',
    docsUrl: 'https://learning.postman.com/docs/introduction/overview/',
    downloads: {
      windows: {
        url: 'https://dl.pstmn.io/download/latest/win64',
        installerLabel: 'Windows 64-bit (.exe)',
        fileSize: '158 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Postman.Postman',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'รองรับการทดสอบทั้ง localhost และเซิร์ฟเวอร์ออนไลน์',
      },
      macos: {
        url: 'https://dl.pstmn.io/download/latest/osx_arm64',
        installerLabel: 'macOS Apple Silicon / Intel (.zip)',
        fileSize: '162 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask postman',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ติดตั้งผ่าน Homebrew จะเลือกเวอร์ชันที่ตรงกับชิปเครื่องให้อัตโนมัติ',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้งและเปิดใช้งาน', detail: 'รันตัวติดตั้ง .exe หรือ winget สามารถกด "Continue with Lightweight API Client" หากยังไม่ต้องการล็อกอิน', command: 'winget install -e --id Postman.Postman' },
        ],
      },
      macos: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .zip', detail: 'ติดตั้งเข้า Applications แล้วเปิดใช้งานได้ทันที', command: 'brew install --cask postman' },
        ],
      },
    },
    guideSteps: [
      { title: 'ส่งข้อมูลแบบ JSON ในเมธอด POST', description: 'เลือกแท็บ Body > raw > เปลี่ยนชนิดเป็น JSON แล้วกรอกข้อมูลออบเจกต์ที่ต้องการส่ง' },
      { title: 'ตั้งตัวแปร Environment', description: 'สร้างตัวแปร {{baseUrl}} = http://localhost:3000 เพื่อไม่ต้องพิมพ์ URL ซ้ำทุกเส้น' },
    ],
    commands: [
      { id: 'pm-tab', label: 'เปิดแท็บ Request ใหม่', description: 'สร้างหน้ายิง API ใหม่', group: 'shortcut', command: { windows: 'Ctrl + T', macos: 'Cmd + T' } },
      { id: 'pm-send', label: 'ส่ง API Request ทันที', description: 'ส่งคำขอโดยไม่ต้องคลิกปุ่ม Send', group: 'shortcut', command: { windows: 'Ctrl + Enter', macos: 'Cmd + Enter' } },
      { id: 'pm-save', label: 'บันทึก Request', description: 'เซฟคำขอลง Collection', group: 'shortcut', command: { windows: 'Ctrl + S', macos: 'Cmd + S' } },
      { id: 'pm-curl', label: 'ทดสอบ GET API ด้วย curl', description: 'ยิงทดสอบ API จาก Terminal โดยตรง', group: 'cli', command: { windows: 'curl.exe -i http://localhost:3000/api/health', macos: 'curl -i http://localhost:3000/api/health' } },
    ],
  },

  // =========================================================================
  // 3. DATABASE & BACKEND (7 tools)
  // =========================================================================
  {
    id: 'docker',
    name: 'Docker Desktop',
    developer: 'Docker Inc.',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรีสำหรับนักศึกษา / ส่วนบุคคล',
    installComplexity: 'complex',
    shortDesc: 'จำลอง Container สำหรับรันฐานข้อมูลและเซิร์ฟเวอร์ให้เหมือนกันทุกเครื่อง',
    overview:
      'Docker ช่วยแพ็กแอปพลิเคชันและฐานข้อมูล (PostgreSQL, MySQL, Redis, MongoDB) ให้อยู่ใน Container ทำให้แก้ปัญหา "เครื่องเรารันได้ แต่เครื่องเพื่อนรันไม่ได้" แต่บน Windows จำเป็นต้องตั้งค่า WSL 2 และ BIOS Virtualization ให้ถูกต้องก่อน',
    studentUseCases: [
      'รันฐานข้อมูล PostgreSQL, MySQL หรือ Redis ด้วยคำสั่งเดียวโดยไม่ต้องลงโปรแกรมหนักเครื่อง',
      'ใช้ Docker Compose รัน Frontend + Backend + Database พร้อมกันทั้งระบบ',
      'ฝึกทักษะ DevOps และ Deployment ที่บริษัทไอทีต้องการ',
    ],
    recommendedAddons: [
      { name: 'Docker Extension (VS Code)', detail: 'ดู Container, Logs และเปิด Shell ได้จากใน VS Code' },
    ],
    accentColor: '#2496ED',
    iconKey: 'docker',
    docsUrl: 'https://docs.docker.com/get-started/',
    downloads: {
      windows: {
        url: 'https://desktop.docker.com/win/main/amd64/Docker%20Desktop%20Installer.exe',
        installerLabel: 'Windows WSL2 Installer (.exe)',
        fileSize: '520 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Docker.DockerDesktop',
        requirements: 'Windows 10/11 64-bit, เปิด BIOS Virtualization + WSL 2, RAM แนะนำ 8–16 GB',
        architectureNote: 'ต้องติดตั้งและอัปเดต WSL 2 ก่อนเปิด Docker Desktop มิฉะนั้น Engine จะไม่เริ่มทำงาน',
      },
      macos: {
        url: 'https://desktop.docker.com/mac/main/arm64/Docker.dmg',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '590 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask docker',
        requirements: 'macOS 13 Ventura ขึ้นไป, RAM แนะนำ 8–16 GB',
        architectureNote: 'เปิดใช้ Rosetta for x86/amd64 emulation ใน Settings เพื่อให้รัน Image เก่าบนชิป M1–M4 ได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–25 นาที (ต้องรีสตาร์ตเครื่อง 1 ครั้ง)',
        prerequisites: [
          'เปิด Hardware Virtualization (Intel VT-x / AMD SVM) ใน BIOS (ตรวจดูที่ Task Manager > Performance > CPU)',
          'Windows 10 เวอร์ชัน 2004+ หรือ Windows 11 64-bit',
          'RAM อย่างน้อย 8 GB (แนะนำ 16 GB)',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: เปิดใช้งานและอัปเดต WSL 2 ก่อนลง Docker',
            detail: 'คลิกขวาเปิด PowerShell แบบ Run as Administrator แล้วรันคำสั่งติดตั้ง WSL 2 จากนั้นรีสตาร์ตเครื่อง 1 ครั้ง',
            command: 'wsl --install --no-distribution\nwsl --update\nwsl --set-default-version 2',
            warning: 'หากไม่รีสตาร์ตเครื่องหลังเปิด WSL 2 ตัว Docker Desktop จะขึ้น Error "WSL 2 installation is incomplete"',
          },
          {
            title: 'ขั้นตอนที่ 2: ติดตั้ง Docker Desktop',
            detail: 'รันไฟล์ Docker Desktop Installer.exe หรือใช้ winget และติ๊กช่อง "Use WSL 2 instead of Hyper-V (recommended)" ไว้เสมอ',
            command: 'winget install -e --id Docker.DockerDesktop',
          },
          {
            title: 'ขั้นตอนที่ 3: เปิดแอป Docker Desktop และรอ Engine พร้อมทำงาน',
            detail: 'เปิดแอป กด Accept ข้อตกลง (สามารถกด Skip sign in ได้) แล้วรอจนแถบมุมซ้ายล่างขึ้นสถานะ Engine running สีเขียว',
          },
          {
            title: 'ขั้นตอนที่ 4: ทดสอบรัน Container แรก',
            detail: 'เปิด PowerShell แล้วรัน hello-world เพื่อยืนยันว่าดึง Image และสร้าง Container ได้สมบูรณ์',
            command: 'docker run --rm hello-world',
          },
        ],
        verifyCommand: 'docker --version && docker compose version',
        verifyExpected: 'แสดงเวอร์ชัน Docker และ Docker Compose v2.x',
        troubleshooting: [
          { problem: 'ขึ้น "Docker Desktop stopped" หรือ "WSL 2 kernel update required"', solution: 'เปิด PowerShell (Admin) แล้วรัน wsl --update จากนั้นรีสตาร์ตเครื่องและเปิด Docker Desktop ใหม่', command: 'wsl --update' },
          { problem: 'Docker กิน RAM มากเกินไป (vmmemwsl สูง)', solution: 'สร้างไฟล์ %USERPROFILE%\\.wslconfig แล้วกำหนด [wsl2] memory=4GB เพื่อจำกัด RAM สูงสุดของ WSL 2' },
        ],
      },
      macos: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['macOS 13 ขึ้นไป', 'RAM อย่างน้อย 8 GB', 'ติดตั้ง Rosetta 2 (สำหรับ Apple Silicon)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Rosetta 2 (สำหรับชิป M1–M4)', detail: 'ช่วยให้รัน Docker Image ที่สร้างมาสำหรับ x86_64 ได้ไม่ติด Error', command: 'softwareupdate --install-rosetta --agree-to-license' },
          { title: 'ขั้นตอนที่ 2: ติดตั้ง Docker Desktop', detail: 'ติดตั้งผ่าน Homebrew หรือลาก Docker.app จาก .dmg เข้า Applications', command: 'brew install --cask docker' },
          { title: 'ขั้นตอนที่ 3: เปิดแอปและตั้งค่า VirtioFS + Rosetta', detail: 'เปิดแอป Docker จาก Applications กดอนุญาต Privileged Access จากนั้นไปที่ Settings > General > ติ๊ก "Use Rosetta for x86_64/amd64 emulation on Apple Silicon"' },
          { title: 'ขั้นตอนที่ 4: ทดสอบผ่าน Terminal', detail: 'รัน hello-world เพื่อยืนยันว่า Docker Daemon ทำงานปกติ', command: 'docker run --rm hello-world' },
        ],
        verifyCommand: 'docker --version && docker ps',
        verifyExpected: 'แสดงเวอร์ชัน Docker และหัวตาราง CONTAINER ID โดยไม่ Error',
        troubleshooting: [
          { problem: 'ขึ้น "Cannot connect to the Docker daemon"', solution: 'เปิดแอป Docker Desktop จาก Applications ก่อนใช้งานทุกครั้ง และรอจนไอคอนรูปปลาวาฬบน Menu Bar หยุดขยับ' },
        ],
      },
    },
    guideSteps: [
      { title: 'รันฐานข้อมูล PostgreSQL ใน 1 คำสั่ง', description: 'ไม่ต้องลงโปรแกรมฐานข้อมูลให้รกเครื่อง สั่งรันและลบออกได้สะอาด', codeSnippet: { windows: 'docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16', macos: 'docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16' } },
      { title: 'ใช้ Docker Compose สำหรับโปรเจกต์กลุ่ม', description: 'สร้างไฟล์ compose.yml แล้วสั่ง docker compose up -d เพื่อให้ทุกคนมีฐานข้อมูลและพอร์ตเหมือนกันเป๊ะ' },
    ],
    commands: [
      { id: 'dk-ps', label: 'ดู Container ทั้งหมด', description: 'ดูชื่อ พอร์ต และสถานะของทุก Container', group: 'cli', command: { windows: 'docker ps -a', macos: 'docker ps -a' } },
      { id: 'dk-pg', label: 'รัน PostgreSQL 16 ทันที', description: 'เปิดฐานข้อมูลพอร์ต 5432 พร้อมรหัสผ่าน student', group: 'cli', command: { windows: 'docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16', macos: 'docker run -d --name pg-lab -e POSTGRES_PASSWORD=student -p 5432:5432 postgres:16' } },
      { id: 'dk-up', label: 'รันโปรเจกต์ด้วย Docker Compose', description: 'Build และรันทุก Service ใน compose.yml', group: 'cli', command: { windows: 'docker compose up -d --build', macos: 'docker compose up -d --build' } },
      { id: 'dk-down', label: 'หยุดและลบ Container ของโปรเจกต์', description: 'คืนหน่วยความจำ RAM เมื่อเลิกใช้งาน', group: 'cli', command: { windows: 'docker compose down', macos: 'docker compose down' } },
      { id: 'dk-logs', label: 'ดู Log แบบเรียลไทม์', description: 'ตรวจสอบ Error ภายใน Container', group: 'cli', command: { windows: 'docker logs -f pg-lab', macos: 'docker logs -f pg-lab' } },
    ],
  },
  {
    id: 'dbeaver',
    name: 'DBeaver Community',
    developer: 'DBeaver Corp',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมจัดการฐานข้อมูลครอบจักรวาล เชื่อมต่อได้ทั้ง MySQL, PostgreSQL, SQLite และ MariaDB',
    overview:
      'DBeaver Community เชื่อมต่อฐานข้อมูลได้แทบทุกชนิดในแอปเดียว มีระบบโหลด JDBC Driver อัตโนมัติ และสร้างแผนภาพ ER Diagram จากตารางจริงเพื่อนำไปใส่รายงานวิชา Database ได้ทันที',
    studentUseCases: [
      'เขียนและรันคำสั่ง SQL Query ในวิชา Database Management Systems',
      'สร้าง ER Diagram จากตารางจริงเพื่อตรวจสอบความสัมพันธ์ Primary/Foreign Key',
      'นำเข้า/ส่งออกข้อมูลตารางเป็นไฟล์ CSV หรือ SQL Dump',
    ],
    recommendedAddons: [
      { name: 'Auto Driver Download', detail: 'โหลด JDBC Driver อัตโนมัติเมื่อกดเชื่อมต่อฐานข้อมูลครั้งแรก' },
    ],
    accentColor: '#382923',
    iconKey: 'dbeaver',
    docsUrl: 'https://dbeaver.com/docs/dbeaver/',
    downloads: {
      windows: {
        url: 'https://dbeaver.io/files/dbeaver-ce-latest-x86_64-setup.exe',
        installerLabel: 'Windows Installer (.exe 64-bit)',
        fileSize: '115 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id dbeaver.dbeaver',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'มี Java Runtime ในตัว ไม่ต้องลง Java แยก',
      },
      macos: {
        url: 'https://dbeaver.io/files/dbeaver-ce-latest-macos-aarch64.dmg',
        installerLabel: 'macOS Installer (.dmg)',
        fileSize: '124 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask dbeaver-community',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'ติดตั้งผ่าน Homebrew จะเลือกสถาปัตยกรรมให้อัตโนมัติ',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้ง DBeaver Community', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget กด Next จนจบ', command: 'winget install -e --id dbeaver.dbeaver' },
          { title: 'ดาวน์โหลด Driver ตอนเชื่อมต่อครั้งแรก', detail: 'กดปุ่มปลั๊กไฟ (+) เลือก MySQL หรือ PostgreSQL แล้วกด Test Connection > กด Download Driver เมื่อหน้าต่างเด้งขึ้น' },
        ],
        troubleshooting: [
          { problem: 'เชื่อม MySQL 8 แล้วขึ้น "Public Key Retrieval is not allowed"', solution: 'ไปที่แท็บ Driver Properties ของการเชื่อมต่อนั้น เปลี่ยน allowPublicKeyRetrieval เป็น true และ useSSL เป็น false' },
        ],
      },
      macos: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งเข้า Applications แล้วเปิดเชื่อมต่อฐานข้อมูลได้ทันที', command: 'brew install --cask dbeaver-community' },
        ],
      },
    },
    guideSteps: [
      { title: 'สร้าง ER Diagram อัตโนมัติ', description: 'ดับเบิลคลิกที่ชื่อ Schema ด้านซ้ายแล้วเปิดแท็บ ER Diagram เพื่อดูและส่งออกรูปแผนภาพความสัมพันธ์ตาราง' },
    ],
    commands: [
      { id: 'db-exec', label: 'รัน SQL เฉพาะบรรทัดที่เลือก', description: 'ประมวลผลคำสั่งที่เคอร์เซอร์วางอยู่', group: 'shortcut', command: { windows: 'Ctrl + Enter', macos: 'Cmd + Enter' } },
      { id: 'db-script', label: 'รันสคริปต์ SQL ทั้งหน้า', description: 'รันทุกคำสั่งในแท็บปัจจุบัน', group: 'shortcut', command: { windows: 'Alt + X', macos: 'Option + X' } },
      { id: 'db-fmt', label: 'จัดรูปแบบ SQL', description: 'จัดย่อหน้าคำสั่ง SQL ให้อ่านง่าย', group: 'shortcut', command: { windows: 'Ctrl + Shift + F', macos: 'Cmd + Shift + F' } },
    ],
  },
  {
    id: 'mysql-workbench',
    name: 'MySQL Workbench',
    developer: 'Oracle',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'เครื่องมือออกแบบ EER Model และจัดการฐานข้อมูล MySQL ยอดนิยมในห้องเรียน',
    overview:
      'MySQL Workbench เป็นเครื่องมือทางการจาก MySQL ที่หลายมหาวิทยาลัยใช้สอนในวิชาฐานข้อมูล จุดเด่นคือลากวางสร้าง EER Diagram แล้วแปลงเป็นสคริปต์ SQL สร้างตารางจริงได้ทันที (Forward Engineer)',
    studentUseCases: [
      'ออกแบบ EER Diagram ตามโจทย์การบ้านและโปรเจกต์วิชา Database',
      'ใช้ Forward Engineering แปลงแผนภาพเป็นตาราง MySQL จริงอัตโนมัติ',
      'สำรองและนำเข้าฐานข้อมูล (Data Export / Import)',
    ],
    recommendedAddons: [
      { name: 'MySQL Server / XAMPP / Docker', detail: 'Workbench เป็นเพียงหน้าจอควบคุม ต้องมี MySQL Server รันอยู่เพื่อเชื่อมต่อ' },
    ],
    accentColor: '#00758F',
    iconKey: 'mysql',
    docsUrl: 'https://dev.mysql.com/doc/workbench/en/',
    downloads: {
      windows: {
        url: 'https://dev.mysql.com/downloads/workbench/',
        installerLabel: 'Windows Installer (.msi)',
        fileSize: '42 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Oracle.MySQLWorkbench',
        requirements: 'Windows 10/11 (64-bit) และ Microsoft Visual C++ 2019+ Redistributable',
        architectureNote: 'เชื่อมต่อกับ MySQL ใน XAMPP หรือ Docker พอร์ต 3306 ได้ทันที',
      },
      macos: {
        url: 'https://dev.mysql.com/downloads/workbench/',
        installerLabel: 'macOS Installer (.dmg)',
        fileSize: '128 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask mysqlworkbench',
        requirements: 'macOS 13 ขึ้นไป',
        architectureNote: 'รองรับทั้ง Apple Silicon และ Intel',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['Visual C++ Redistributable 2015–2022 (x64)', 'มี MySQL Server รันอยู่ (เช่น XAMPP หรือ Docker)'],
        steps: [
          { title: 'ติดตั้ง Visual C++ Redistributable (หากยังไม่มี)', detail: 'ตัวติดตั้ง Workbench จะบังคับให้มี VC++ Redistributable ก่อนเสมอ', command: 'winget install -e --id Microsoft.VCRedist.2015+.x64' },
          { title: 'ติดตั้ง MySQL Workbench', detail: 'ติดตั้งผ่าน winget หรือไฟล์ .msi', command: 'winget install -e --id Oracle.MySQLWorkbench' },
          { title: 'สร้าง Connection เข้า MySQL Localhost', detail: 'กด + ข้าง MySQL Connections กรอก Hostname 127.0.0.1 พอร์ต 3306 Username root แล้วกด Test Connection' },
        ],
      },
      macos: {
        estimatedTime: '5 นาที',
        prerequisites: ['macOS 13 ขึ้นไป', 'มี MySQL Server รันอยู่ (brew services start mysql หรือ Docker)'],
        steps: [
          { title: 'ติดตั้ง MySQL Workbench', detail: 'ติดตั้งผ่าน Homebrew หรือไฟล์ .dmg', command: 'brew install --cask mysqlworkbench' },
        ],
      },
    },
    guideSteps: [
      { title: 'ออกแบบ EER Diagram และแปลงเป็นตารางจริง', description: 'ไปที่ File > New Model > Add Diagram ลากวางตารางและความสัมพันธ์ แล้วกด Database > Forward Engineer' },
    ],
    commands: [
      { id: 'mysql-exec', label: 'รัน SQL ที่เลือก', description: 'รันคำสั่ง SQL เฉพาะจุดที่วางเคอร์เซอร์', group: 'shortcut', command: { windows: 'Ctrl + Enter', macos: 'Cmd + Enter' } },
      { id: 'mysql-all', label: 'รัน SQL ทั้งแท็บ', description: 'รันสคริปต์ทั้งหมดในหน้า', group: 'shortcut', command: { windows: 'Ctrl + Shift + Enter', macos: 'Cmd + Shift + Enter' } },
      { id: 'mysql-cli', label: 'เข้าใช้งาน MySQL ผ่าน Terminal', description: 'ล็อกอินเข้า MySQL Shell', group: 'cli', command: { windows: 'mysql -u root -p', macos: 'mysql -u root -p' } },
      { id: 'mysql-dump', label: 'สำรองฐานข้อมูลเป็นไฟล์ .sql', description: 'ส่งออกฐานข้อมูลเก็บไว้สำรอง', group: 'cli', command: { windows: 'mysqldump -u root -p school_db > backup.sql', macos: 'mysqldump -u root -p school_db > backup.sql' } },
    ],
  },
  {
    id: 'postgresql',
    name: 'PostgreSQL',
    developer: 'PostgreSQL Global Development Group',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'ฐานข้อมูลเชิงสัมพันธ์ (RDBMS) ยอดนิยมอันดับหนึ่งของนักพัฒนาเว็บยุคใหม่ รองรับ SQL, JSONB และ pgvector',
    overview:
      'PostgreSQL คือฐานข้อมูล Open Source ประสิทธิภาพสูงที่รองรับทั้ง SQL มาตรฐาน, JSONB และ Vector Search (pgvector) การติดตั้งบนเครื่องต้องตั้งรหัสผ่าน Superuser (postgres), พอร์ต 5432, เพิ่มคำสั่ง psql เข้า PATH และจัดการ Background Service ให้เรียบร้อย',
    studentUseCases: [
      'เป็นฐานข้อมูลหลักสำหรับโปรเจกต์ Next.js, Prisma, Drizzle, FastAPI และ Spring Boot',
      'เรียนวิชา Database ขั้นสูงเรื่อง Indexing, Transactions, Views และ Stored Procedures',
      'ใช้งานร่วมกับ pgAdmin 4 หรือ DBeaver เพื่อจัดการตารางและทดสอบ Query',
    ],
    recommendedAddons: [
      { name: 'pgAdmin 4', detail: 'โปรแกรม GUI ทางการสำหรับบริหารจัดการฐานข้อมูล PostgreSQL (แยกติดตั้งอิสระได้ในแค็ตตาล็อก)' },
    ],
    accentColor: '#336791',
    iconKey: 'postgresql',
    docsUrl: 'https://www.postgresql.org/docs/',
    downloads: {
      windows: {
        url: 'https://www.enterprisedb.com/downloads/postgres-postgresql-downloads',
        installerLabel: 'Windows EDB Installer + pgAdmin 4 (.exe)',
        fileSize: '365 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id PostgreSQL.PostgreSQL.16',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'จดจำรหัสผ่านของ user "postgres" ที่ตั้งระหว่างติดตั้งไว้ให้ดี (ห้ามลืม!)',
      },
      macos: {
        url: 'https://postgresapp.com/',
        installerLabel: 'Postgres.app / Homebrew postgresql@16',
        fileSize: '185 MB',
        packageManager: 'brew',
        cliCommand: 'brew install postgresql@16',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'บน macOS สามารถใช้ Postgres.app (คลิกเปิด/ปิดง่าย) หรือ Homebrew Service ก็ได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'พอร์ต 5432 ว่าง (ไม่มี Postgres เวอร์ชันเก่าชนกัน)'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง PostgreSQL 16 พร้อม pgAdmin 4',
            detail: 'เปิดไฟล์ตัวติดตั้ง EDB (.exe) เลือก Components ให้ครบทั้ง PostgreSQL Server, pgAdmin 4 และ Command Line Tools (ยกเลิก Stack Builder ในหน้าสุดท้ายได้)',
            command: 'winget install -e --id PostgreSQL.PostgreSQL.16',
          },
          {
            title: 'ขั้นตอนที่ 2: ตั้งรหัสผ่าน Superuser (postgres) และพอร์ต 5432',
            detail: 'กรอกรหัสผ่านที่จำง่ายสำหรับใช้เรียนในเครื่อง (เช่น student1234) และคงค่าพอร์ตไว้ที่ 5432 จากนั้นเลือก Locale เป็น Default locale',
            warning: 'จดรหัสผ่านนี้ไว้ทันที เพราะจะใช้ใน Connection String (DATABASE_URL) ทุกโปรเจกต์',
          },
          {
            title: 'ขั้นตอนที่ 3: เพิ่มโฟลเดอร์ bin เข้า PATH เพื่อใช้คำสั่ง psql',
            detail: 'เพิ่ม C:\\Program Files\\PostgreSQL\\16\\bin ลงใน System Environment Variables > Path แล้วเปิด PowerShell ใหม่',
          },
          {
            title: 'ขั้นตอนที่ 4: ทดสอบเชื่อมต่อผ่าน psql',
            detail: 'รันคำสั่งด้านล่างแล้วกรอกรหัสผ่านที่ตั้งไว้ หากขึ้น postgres=# แปลว่าสำเร็จ',
            command: 'psql -U postgres -h localhost -p 5432',
          },
        ],
        verifyCommand: 'psql --version',
        verifyExpected: 'psql (PostgreSQL) 16.x',
        troubleshooting: [
          { problem: 'พิมพ์ psql แล้วขึ้น "not recognized"', solution: 'เพิ่ม C:\\Program Files\\PostgreSQL\\16\\bin ลงใน System Path แล้วปิดเปิด Terminal ใหม่' },
          { problem: 'เชื่อมต่อไม่ได้ ขึ้น "connection refused on port 5432"', solution: 'เปิดแอป Services ของ Windows ค้นหา postgresql-x64-16 แล้วคลิกขวาเลือก Start' },
        ],
      },
      macos: {
        estimatedTime: '8–12 นาที',
        prerequisites: ['Homebrew (แนะนำ)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง PostgreSQL 16 และสั่งเริ่มทำงานเบื้องหลัง', detail: 'ติดตั้งและสั่งให้ Service เริ่มทำงานอัตโนมัติทุกครั้งที่เปิดเครื่อง', command: 'brew install postgresql@16\nbrew services start postgresql@16' },
          { title: 'ขั้นตอนที่ 2: เพิ่มคำสั่ง psql เข้า PATH ใน ~/.zshrc', detail: 'เนื่องจากเป็นเวอร์ชันเจาะจง (@16) ต้องเพิ่มพาธเข้า zsh ก่อน', command: 'echo \'export PATH="/opt/homebrew/opt/postgresql@16/bin:$PATH"\' >> ~/.zshrc\nsource ~/.zshrc' },
          { title: 'ขั้นตอนที่ 3: สร้างฐานข้อมูลเริ่มต้นและติดตั้ง pgAdmin 4 (ทางเลือก)', detail: 'สร้างฐานข้อมูลชื่อเดียวกับผู้ใช้ macOS เพื่อเข้าใช้งานได้ทันที', command: 'createdb $(whoami) && brew install --cask pgadmin4' },
        ],
        verifyCommand: 'psql --version && pg_isready',
        verifyExpected: 'psql 16.x และ /tmp:5432 - accepting connections',
        troubleshooting: [
          { problem: 'ขึ้น error "role postgres does not exist"', solution: 'บน macOS (Homebrew) user เริ่มต้นคือชื่อเครื่องของคุณเอง หากต้องการสร้าง user postgres ให้รัน createuser -s postgres', command: 'createuser -s postgres' },
        ],
      },
    },
    guideSteps: [
      { title: 'รูปแบบ Connection String สำหรับ Backend', description: 'ใช้รูปแบบ URL นี้ใส่ในไฟล์ .env ของโปรเจกต์ Node.js / Prisma / Python', codeSnippet: { windows: 'DATABASE_URL="postgresql://postgres:student1234@localhost:5432/mydb"', macos: 'DATABASE_URL="postgresql://postgres@localhost:5432/mydb"' } },
    ],
    commands: [
      { id: 'pg-login', label: 'ล็อกอินเข้า PostgreSQL CLI', description: 'เข้าสู่หน้าต่างคำสั่ง psql', group: 'cli', command: { windows: 'psql -U postgres', macos: 'psql -U postgres' } },
      { id: 'pg-list', label: 'ดูรายชื่อฐานข้อมูลทั้งหมด (ใน psql)', description: 'แสดง Database ทั้งหมดที่มีอยู่', group: 'config', command: { windows: '\\l', macos: '\\l' } },
      { id: 'pg-tables', label: 'ดูรายชื่อตารางทั้งหมด (ใน psql)', description: 'แสดงตารางในฐานข้อมูลที่เชื่อมต่ออยู่', group: 'config', command: { windows: '\\dt', macos: '\\dt' } },
      { id: 'pg-dump', label: 'สำรองฐานข้อมูลเป็นไฟล์ .sql', description: 'ส่งออกข้อมูลทั้งหมดด้วย pg_dump', group: 'cli', command: { windows: 'pg_dump -U postgres mydb > backup.sql', macos: 'pg_dump mydb > backup.sql' } },
    ],
  },
  {
    id: 'pgadmin',
    name: 'pgAdmin 4',
    developer: 'The pgAdmin Development Team',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรม GUI อย่างเป็นทางการสำหรับบริหารจัดการฐานข้อมูล PostgreSQL ดูตาราง วาด ERD และรัน SQL Query',
    overview:
      'pgAdmin 4 คือเครื่องมือจัดการฐานข้อมูล PostgreSQL แบบหน้าจอ Graphic ยอดนิยม ช่วยให้สร้าง Database, Table, ดูกราฟการทำงานของเซิร์ฟเวอร์, สร้าง ER Diagram อัตโนมัติ และสำรอง/กู้คืนไฟล์ SQL ได้ง่ายโดยไม่ต้องจำคำสั่ง psql ทั้งหมด',
    studentUseCases: [
      'เชื่อมต่อกับ PostgreSQL บนเครื่องตัวเอง, Docker หรือ Cloud (Supabase / Neon) เพื่อดูและแก้ข้อมูลในตาราง',
      'ใช้ ERD Tool สร้างแผนภาพความสัมพันธ์ตารางส่งงานวิชา Database Systems',
      'รันคำสั่ง SQL พร้อมดู Execution Plan (EXPLAIN ANALYZE) เพื่อฝึกทำ Indexing',
    ],
    recommendedAddons: [
      { name: 'PostgreSQL', detail: 'ติดตั้ง PostgreSQL Server ก่อนหากต้องการเชื่อมฐานข้อมูลในเครื่องตัวเอง' },
    ],
    accentColor: '#336791',
    iconKey: 'pgadmin',
    docsUrl: 'https://www.pgadmin.org/docs/',
    downloads: {
      windows: {
        url: 'https://www.pgadmin.org/download/pgadmin-4-windows/',
        installerLabel: 'pgAdmin 4 Windows Installer (.exe)',
        fileSize: '215 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id PostgreSQL.pgAdmin',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ติดตั้งแยกเดี่ยวได้โดยไม่ต้องลง PostgreSQL Server ซ้ำ',
      },
      macos: {
        url: 'https://www.pgadmin.org/download/pgadmin-4-macos/',
        installerLabel: 'pgAdmin 4 macOS DMG / Homebrew Cask',
        fileSize: '240 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask pgadmin4',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'ติดตั้งลง Applications แล้วเชื่อมต่อกับ PostgreSQL ในเครื่องหรือ Docker ได้ทันที',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3–4 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง pgAdmin 4 ผ่าน winget หรือไฟล์ .exe',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้ง pgAdmin 4 แยกเดี่ยวลงในเครื่อง',
            command: 'winget install -e --id PostgreSQL.pgAdmin',
          },
          {
            title: 'ขั้นตอนที่ 2: ตั้ง Master Password และเพิ่ม Server Connection',
            detail: 'เปิด pgAdmin 4 > ตั้ง Master Password > คลิกขวา Servers > Register > Server ใส่ Host = localhost, Port = 5432, Username = postgres',
          },
        ],
      },
      macos: {
        estimatedTime: '3 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ติดตั้ง pgAdmin 4 ผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างแล้วเปิด pgAdmin 4 จากโฟลเดอร์ Applications',
            command: 'brew install --cask pgadmin4',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'เปิด Query Tool เพื่อเขียนและรันคำสั่ง SQL',
        description: 'คลิกขวาที่ชื่อฐานข้อมูล > เลือก Query Tool > พิมพ์คำสั่ง SQL แล้วกด F5 เพื่อรันทันที',
      },
      {
        title: 'สร้าง ER Diagram อัตโนมัติจากตารางที่มีอยู่',
        description: 'คลิกขวาที่ชื่อ Database > เลือก ERD For Database เพื่อดูแผนภาพความสัมพันธ์ PK/FK และส่งออกเป็นรูปภาพ',
      },
    ],
    commands: [
      {
        id: 'pgadmin-run',
        label: 'รันคำสั่ง SQL ใน Query Tool',
        description: 'รันคำสั่ง SQL ทั้งหมดหรือเฉพาะส่วนที่คลุมดำไว้',
        group: 'shortcut',
        command: { windows: 'F5', macos: 'F5 (หรือ Fn + F5)' },
      },
      {
        id: 'pgadmin-explain',
        label: 'วิเคราะห์ความเร็ว Query (Explain Analyze)',
        description: 'ดูแผนการทำงานของ PostgreSQL เพื่อปรับปรุง Index',
        group: 'shortcut',
        command: { windows: 'Shift + F7', macos: 'Shift + F7' },
      },
    ],
  },
  {
    id: 'mongodb',
    name: 'MongoDB Compass',
    developer: 'MongoDB Inc.',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี',
    installComplexity: 'moderate',
    shortDesc: 'โปรแกรม GUI จัดการฐานข้อมูล NoSQL (MongoDB) ดูข้อมูล JSON Document และรัน Aggregation',
    overview:
      'MongoDB Compass คือหน้าต่างจัดการฐานข้อมูล NoSQL สำหรับวิชา Web Stack (MERN / MEVN) เชื่อมต่อได้ทั้งฐานข้อมูลในเครื่องและคลาวด์ฟรี MongoDB Atlas พร้อมตัวช่วยสร้าง Query และดูโครงสร้าง Schema อัตโนมัติ',
    studentUseCases: [
      'ตรวจสอบและแก้ไขข้อมูล Document แบบ JSON ในโปรเจกต์ MERN Stack',
      'เชื่อมต่อฐานข้อมูลฟรีบน MongoDB Atlas โดยไม่ต้องลง Server หนักเครื่อง',
      'สร้าง Index และทดสอบ Aggregation Pipeline แบบเห็นผลทันที',
    ],
    recommendedAddons: [
      { name: 'MongoDB Atlas (Free M0)', detail: 'ฐานข้อมูลคลาวด์ฟรี 512 MB สำหรับโปรเจกต์นักศึกษา' },
    ],
    accentColor: '#47A248',
    iconKey: 'mongodb',
    docsUrl: 'https://www.mongodb.com/docs/compass/current/',
    downloads: {
      windows: {
        url: 'https://www.mongodb.com/try/download/compass',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '155 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id MongoDB.Compass.Full',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'แนะนำใช้คู่กับ MongoDB Atlas หรือรัน MongoDB ผ่าน Docker',
      },
      macos: {
        url: 'https://www.mongodb.com/try/download/compass',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '165 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask mongodb-compass',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'รองรับชิป Apple Silicon และมี mongosh ฝังอยู่ด้านล่างของแอป',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '4–6 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้ง MongoDB Compass', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget', command: 'winget install -e --id MongoDB.Compass.Full' },
          { title: 'เชื่อมต่อกับ MongoDB Atlas หรือ Local Docker', detail: 'วาง URI เช่น mongodb://localhost:27017 หรือ mongodb+srv://... จาก Atlas แล้วกด Connect' },
        ],
        troubleshooting: [
          { problem: 'เชื่อม Atlas ไม่ได้ ฟ้อง "IP not whitelisted"', solution: 'เข้าไปที่หน้าเว็บ MongoDB Atlas > Network Access > Add IP Address > เลือก Allow Access From Anywhere (0.0.0.0/0) สำหรับช่วงพัฒนา' },
        ],
      },
      macos: {
        estimatedTime: '4–6 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งเข้า Applications แล้ววาง Connection String เพื่อเชื่อมต่อได้ทันที', command: 'brew install --cask mongodb-compass' },
        ],
      },
    },
    guideSteps: [
      { title: 'รัน MongoDB Local เร็วๆ ด้วย Docker', description: 'หากต้องการฐานข้อมูลออฟไลน์ในเครื่อง สั่งรัน Container ใน 1 คำสั่ง', codeSnippet: { windows: 'docker run -d --name mongo-lab -p 27017:27017 mongo:7', macos: 'docker run -d --name mongo-lab -p 27017:27017 mongo:7' } },
    ],
    commands: [
      { id: 'mg-find', label: 'ค้นหา Document ด้วยเงื่อนไข (Filter)', description: 'วางในช่อง Filter ของ Compass', group: 'config', command: { windows: '{ "role": "student", "year": { "$gte": 2 } }', macos: '{ "role": "student", "year": { "$gte": 2 } }' } },
      { id: 'mg-shell', label: 'เปิด MongoDB Shell ภายในแอป', description: 'สลับเปิดหน้าต่าง mongosh ด้านล่าง', group: 'cli', command: { windows: 'show dbs; use school_db; db.users.find().pretty()', macos: 'show dbs; use school_db; db.users.find().pretty()' } },
    ],
  },
  {
    id: 'xampp',
    name: 'XAMPP',
    developer: 'Apache Friends',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'ชุดจำลองเว็บเซิร์ฟเวอร์ครบชุด (Apache + MariaDB/MySQL + PHP + phpMyAdmin) สำหรับเรียนเว็บ PHP',
    overview:
      'XAMPP คือเครื่องมือคู่บุญของวิชา Web Programming (PHP & MySQL) ในมหาวิทยาลัยไทย รวม Apache, MariaDB และ phpMyAdmin ไว้ครบในตัวเดียว แต่บน Windows มักเจอบ่อยเรื่องพอร์ต 80/443 หรือพอร์ต 3306 ชนกับโปรแกรมอื่นจนกด Start ไม่ติด',
    studentUseCases: [
      'เขียนเว็บ PHP เชื่อมต่อฐานข้อมูล MySQL/MariaDB ในวิชา Web Development',
      'จัดการฐานข้อมูลผ่านหน้าเว็บ http://localhost/phpmyadmin ได้ทันที',
      'จำลองการทำงานของ WordPress หรือระบบร้านค้าออนไลน์บนเครื่องตัวเอง',
    ],
    recommendedAddons: [
      { name: 'PHP Intelephense (VS Code)', detail: 'ช่วยเติมโค้ดและตรวจเช็ก Syntax ภาษา PHP ใน VS Code' },
    ],
    accentColor: '#FB7A24',
    iconKey: 'xampp',
    docsUrl: 'https://www.apachefriends.org/faq_windows.html',
    downloads: {
      windows: {
        url: 'https://www.apachefriends.org/download.html',
        installerLabel: 'Windows Installer (.exe PHP 8.2)',
        fileSize: '150 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id ApacheFriends.Xampp.8.2',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ติดตั้งไว้ที่ C:\\xampp เท่านั้น (ห้ามย้ายเข้า C:\\Program Files\\ เพื่อเลี่ยงปัญหา UAC)',
      },
      macos: {
        url: 'https://www.apachefriends.org/download.html',
        installerLabel: 'macOS Installer (.dmg)',
        fileSize: '162 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask xampp',
        requirements: 'macOS 12 ขึ้นไป (หากใช้ Apple Silicon ต้องติดตั้ง Rosetta 2)',
        architectureNote: 'โฟลเดอร์วางไฟล์เว็บอยู่ที่ /Applications/XAMPP/xamppfiles/htdocs',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'ปิดโปรแกรมที่ใช้พอร์ต 80 หรือ 3306 ชนอยู่ (เช่น MySQL Server แยก)'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้งไว้ที่ C:\\xampp',
            detail: 'เปิดไฟล์ติดตั้ง .exe หากขึ้นหน้าต่างเตือน UAC ให้กด OK และเลือกโฟลเดอร์ติดตั้งเป็น C:\\xampp (ค่าเริ่มต้น) เสมอ',
            command: 'winget install -e --id ApacheFriends.Xampp.8.2',
            warning: 'ห้ามติดตั้งใน C:\\Program Files\\ เพราะจะติดสิทธิ์การเขียนไฟล์คอนฟิก',
          },
          {
            title: 'ขั้นตอนที่ 2: เปิด XAMPP Control Panel แบบ Run as Administrator',
            detail: 'คลิกขวาไอคอน XAMPP Control Panel > Run as Administrator แล้วกดปุ่ม Start ที่แถว Apache และ MySQL จนพื้นหลังชื่อเปลี่ยนเป็นสีเขียว',
          },
          {
            title: 'ขั้นตอนที่ 3: ทดสอบหน้าแรกและ phpMyAdmin',
            detail: 'เปิดเบราว์เซอร์ไปที่ http://localhost/dashboard และ http://localhost/phpmyadmin เพื่อยืนยันว่าทั้ง Apache และ MySQL ทำงานสมบูรณ์',
          },
          {
            title: 'ขั้นตอนที่ 4: ตำแหน่งเก็บไฟล์โค้ด PHP',
            detail: 'สร้างโฟลเดอร์โปรเจกต์ไว้ใน C:\\xampp\\htdocs\\myproject แล้วเปิดดูผ่าน http://localhost/myproject',
          },
        ],
        verifyCommand: 'C:\\xampp\\php\\php.exe -v',
        verifyExpected: 'PHP 8.2.x (cli)',
        troubleshooting: [
          {
            problem: 'กด Start ที่ Apache ไม่ติด ขึ้นตัวแดง "Port 80 in use"',
            solution: 'คลิกปุ่ม Config ที่แถว Apache > เลือก httpd.conf > ค้นหา Listen 80 เปลี่ยนเป็น Listen 8080 และ ServerName localhost:8080 แล้วกด Save จากนั้นเข้าเว็บผ่าน http://localhost:8080 แทน',
          },
          {
            problem: 'กด Start ที่ MySQL ไม่ติด ขึ้น "MySQL shutdown unexpectedly" หรือ Port 3306 ชน',
            solution: '1) เช็กว่ามี MySQL Service อื่นรันอยู่หรือไม่ หรือ 2) หากไฟล์ฐานข้อมูลพัง ให้สำรองโฟลเดอร์ C:\\xampp\\mysql\\data แล้วคัดลอกไฟล์จาก C:\\xampp\\mysql\\backup (ยกเว้น ibdata1) มาทับแทน',
          },
        ],
      },
      macos: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'Rosetta 2 (สำหรับ Apple Silicon)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Rosetta 2 (สำหรับ Mac ชิป M1–M4)', detail: 'XAMPP บน Mac ยังรันผ่านสถาปัตยกรรม Intel จึงต้องมี Rosetta 2 ก่อน', command: 'softwareupdate --install-rosetta --agree-to-license' },
          { title: 'ขั้นตอนที่ 2: ติดตั้ง XAMPP', detail: 'ติดตั้งผ่าน Homebrew หรือเปิดไฟล์ .dmg แล้วดับเบิลคลิกตัวติดตั้ง', command: 'brew install --cask xampp' },
          { title: 'ขั้นตอนที่ 3: เปิด Manager-OSX และตั้งสิทธิ์โฟลเดอร์ htdocs', detail: 'เปิดแอป manager-osx > แท็บ Manage Servers > กด Start ที่ Apache และ MySQL Database หากสร้างไฟล์ใน htdocs ไม่ได้ให้ปลดล็อกสิทธิ์เขียนด้วยคำสั่งด้านล่าง', command: 'sudo chmod -R 777 /Applications/XAMPP/xamppfiles/htdocs' },
        ],
        verifyCommand: '/Applications/XAMPP/xamppfiles/bin/php -v',
        verifyExpected: 'PHP 8.2.x',
        troubleshooting: [
          { problem: 'แก้ไฟล์ในโฟลเดอร์ htdocs ไม่ได้ ขึ้น Permission Denied', solution: 'รัน sudo chown -R $(whoami) /Applications/XAMPP/xamppfiles/htdocs เพื่อให้สิทธิ์เจ้าของโฟลเดอร์แก่ผู้ใช้ปัจจุบัน', command: 'sudo chown -R $(whoami) /Applications/XAMPP/xamppfiles/htdocs' },
        ],
      },
    },
    guideSteps: [
      { title: 'สร้างฐานข้อมูลใน phpMyAdmin', description: 'เข้า http://localhost/phpmyadmin > คลิก New ด้านซ้าย > ตั้งชื่อฐานข้อมูลและเลือก Collation เป็น utf8mb4_unicode_ci เพื่อรองรับภาษาไทยสมบูรณ์' },
    ],
    commands: [
      { id: 'xmp-php', label: 'ตรวจเวอร์ชัน PHP ของ XAMPP', description: 'เช็กเวอร์ชัน PHP จาก Terminal', group: 'cli', command: { windows: 'C:\\xampp\\php\\php.exe -v', macos: '/Applications/XAMPP/xamppfiles/bin/php -v' } },
      { id: 'xmp-mysql', label: 'เข้า MySQL CLI ของ XAMPP', description: 'ล็อกอิน MySQL พื้นฐาน (รหัสผ่านว่าง)', group: 'cli', command: { windows: 'C:\\xampp\\mysql\\bin\\mysql.exe -u root', macos: '/Applications/XAMPP/xamppfiles/bin/mysql -u root' } },
      { id: 'xmp-port', label: 'เช็กโปรแกรมที่แย่งพอร์ต 80 / 3306', description: 'ตรวจสอบ PID ของโปรแกรมที่ยึดพอร์ตอยู่', group: 'config', command: { windows: 'netstat -ano | findstr :3306', macos: 'lsof -i :3306' } },
    ],
  },
  {
    id: 'redis',
    name: 'Redis Insight',
    developer: 'Redis Ltd.',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี',
    installComplexity: 'moderate',
    shortDesc: 'เครื่องมือ GUI ดูข้อมูล Cache, Key-Value และทดสอบคำสั่ง Redis แบบเรียลไทม์',
    overview:
      'Redis Insight ช่วยให้นักเรียน IT มองเห็นโครงสร้าง Key-Value, TTL (เวลาหมดอายุของแคช) และ Session ที่เก็บใน Redis ได้อย่างชัดเจน พร้อม Profiler ตรวจสอบคำสั่งที่ยิงเข้ามาแบบเรียลไทม์',
    studentUseCases: [
      'ตรวจสอบ Session, Rate Limiter และ API Cache ในโปรเจกต์ Backend',
      'ฝึกใช้คำสั่ง Redis (SET, GET, HSET, LPUSH) ผ่าน Workbench ในตัวแอป',
    ],
    recommendedAddons: [
      { name: 'Redis Container (Docker)', detail: 'รัน Redis Server ในเครื่องได้ทันทีใน 1 คำสั่งโดยไม่ต้องคอมไพล์บน Windows' },
    ],
    accentColor: '#DC382D',
    iconKey: 'redis',
    docsUrl: 'https://redis.io/docs/latest/operate/redisinsight/',
    downloads: {
      windows: {
        url: 'https://redis.io/insight/',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '118 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Redis.RedisInsight',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'สำหรับตัว Redis Server บน Windows แนะนำรันผ่าน Docker หรือ WSL 2',
      },
      macos: {
        url: 'https://redis.io/insight/',
        installerLabel: 'macOS Installer (.dmg)',
        fileSize: '126 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask redis-insight',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ติดตั้งตัว Redis Server เพิ่มได้ง่ายๆ ด้วย brew install redis',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5 นาที',
        prerequisites: ['Docker Desktop (สำหรับรัน Redis Server บน Windows)'],
        steps: [
          { title: 'ติดตั้ง Redis Insight', detail: 'ติดตั้งหน้าจอ GUI ผ่าน winget หรือ .exe', command: 'winget install -e --id Redis.RedisInsight' },
          { title: 'เปิด Redis Server ด้วย Docker', detail: 'รัน Redis พอร์ต 6379 แล้วเชื่อมต่อจาก Redis Insight ที่ 127.0.0.1:6379', command: 'docker run -d --name redis-lab -p 6379:6379 redis:7' },
        ],
      },
      macos: {
        estimatedTime: '5 นาที',
        prerequisites: ['Homebrew'],
        steps: [
          { title: 'ติดตั้ง Redis Server และ Redis Insight', detail: 'ติดตั้งครบทั้ง Server และ GUI พร้อมสั่งเริ่มทำงาน', command: 'brew install redis && brew services start redis\nbrew install --cask redis-insight' },
        ],
        verifyCommand: 'redis-cli ping',
        verifyExpected: 'PONG',
      },
    },
    guideSteps: [
      { title: 'เชื่อมต่อและดู Key ทั้งหมด', description: 'กด Add Redis Database ใส่ Host 127.0.0.1 พอร์ต 6379 แล้วดู Key และเวลา TTL ได้ทันที' },
    ],
    commands: [
      { id: 'rd-ping', label: 'ทดสอบการเชื่อมต่อ Redis', description: 'ตรวจสอบว่า Redis Server ตอบสนองปกติ', group: 'cli', command: { windows: 'docker exec -it redis-lab redis-cli ping', macos: 'redis-cli ping' } },
      { id: 'rd-set', label: 'บันทึกค่า Cache พร้อมตั้งเวลาหมดอายุ', description: 'เก็บค่าพร้อม TTL 60 วินาที', group: 'config', command: { windows: 'SET session:101 "active" EX 60', macos: 'SET session:101 "active" EX 60' } },
      { id: 'rd-keys', label: 'ดูรายการ Key ทั้งหมด', description: 'ตรวจสอบ Key ที่มีอยู่ในฐานข้อมูลทดสอบ', group: 'config', command: { windows: 'KEYS *', macos: 'KEYS *' } },
    ],
  },
];
