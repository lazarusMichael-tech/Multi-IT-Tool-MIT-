import type { ITTool } from '../types/toolkit';

export const OS_BOOT_TOOLS: ITTool[] = [
  {
    id: 'rufus',
    name: 'Rufus',
    developer: 'Pete Batard',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรี / GPLv3 Open Source',
    installComplexity: 'moderate',
    supportedOS: ['windows'],
    shortDesc: 'โปรแกรมเขียนไฟล์ ISO (Windows 10, Windows 11, Windows Server, Linux) ลงแฟลชไดรฟ์บน Windows ขนาดเล็กและเร็วมาก',
    overview:
      'Rufus คือเครื่องมือมาตรฐานบน Windows สำหรับสร้าง Bootable USB Drive จากไฟล์ ISO ของระบบปฏิบัติการ รองรับทั้ง Partition แบบ GPT (UEFI) และ MBR (BIOS เก่า) พร้อมตรวจเช็กค่า Hash SHA-256 และตัวเลือกปรับแต่งตัวติดตั้ง Windows 11 ในตัว',
    studentUseCases: [
      'สร้างแฟลชไดรฟ์ตัวติดตั้ง Windows 11 หรือ Windows 10 สำหรับล้างเครื่องและลงระบบใหม่',
      'สร้าง USB Boot สำหรับ Windows Server เพื่อลงเครื่องแล็บหรือเครื่องเซิร์ฟเวอร์จริง',
      'สร้าง Live USB ของ Ubuntu, Linux Mint, Fedora หรือ Arch Linux เพื่อทดลองใช้หรือทำ Dual-Boot',
    ],
    recommendedAddons: [
      { name: 'แฟลชไดรฟ์ USB 3.0 ขนาด 8–16 GB ขึ้นไป', detail: 'ข้อมูลทั้งหมดในแฟลชไดรฟ์จะถูกลบระหว่างสร้างตัวบูต ควรสำรองไฟล์สำคัญออกก่อน' },
      { name: 'balenaEtcher (หากใช้ macOS)', detail: 'ฝั่ง macOS สามารถเลือกใช้ balenaEtcher ที่แยกอยู่ในหมวดนี้เพื่อแฟลช Linux ISO แทนได้' },
    ],
    accentColor: '#1D4ED8',
    iconKey: 'rufus',
    docsUrl: 'https://rufus.ie/en/',
    downloads: {
      windows: {
        url: 'https://rufus.ie/en/',
        installerLabel: 'Rufus Portable / Installer (.exe)',
        fileSize: '1.5 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Rufus.Rufus',
        requirements: 'Windows 10/11 · แฟลชไดรฟ์ว่าง 8 GB+',
        architectureNote: 'Rufus มีขนาดเล็กมาก (~1.5 MB) รันได้ทันทีโดยแทบไม่กินทรัพยากรเครื่อง',
      },
      macos: {
        url: 'https://rufus.ie/en/',
        installerLabel: 'รองรับเฉพาะ Windows (macOS ใช้ balenaEtcher แทน)',
        fileSize: 'Windows Only',
        packageManager: 'brew',
        cliCommand: 'open "https://rufus.ie/en/"',
        requirements: 'รองรับเฉพาะ Windows 10/11',
        architectureNote: 'Rufus พัฒนาสำหรับ Windows เท่านั้น — ฝั่ง macOS ให้เลือกใช้ "balenaEtcher" ที่แยกอยู่ในหมวดนี้แทน',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['เตรียมแฟลชไดรฟ์ขนาดอย่างน้อย 8 GB (Windows 11 แนะนำ 16 GB) ที่สำรองข้อมูลออกหมดแล้ว'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้งหรือดาวน์โหลด Rufus',
            detail: 'รันคำสั่ง winget หรือดาวน์โหลดไฟล์ .exe จาก rufus.ie แล้วเปิดใช้งาน (กด Yes เมื่อ Windows ถามสิทธิ์ UAC)',
            command: 'winget install -e --id Rufus.Rufus',
          },
          {
            title: 'ขั้นตอนที่ 2: เลือกแฟลชไดรฟ์และไฟล์ ISO ที่ดาวน์โหลดมา',
            detail: 'ช่อง Device: เลือกชื่อแฟลชไดรฟ์ให้ถูกต้อง > ช่อง Boot selection: กด SELECT แล้วเลือกไฟล์ .iso ที่ต้องการ',
            warning: 'ตรวจชื่อไดรฟ์ให้แน่ใจว่าเป็นแฟลชไดรฟ์ ไม่ใช่ External Harddisk เพราะข้อมูลในไดรฟ์ที่เลือกจะถูกลบทั้งหมด',
          },
          {
            title: 'ขั้นตอนที่ 3: ตั้งค่า Partition Scheme ให้ตรงกับเครื่องเป้าหมาย',
            detail: 'คอมพิวเตอร์ยุคใหม่เลือก Partition scheme = GPT และ Target system = UEFI (non CSM) ส่วนเครื่องเก่ามากที่ไม่มี UEFI ให้เลือก MBR',
          },
          {
            title: 'ขั้นตอนที่ 4: กด START และรอจนแถบสีเขียวขึ้น READY',
            detail: 'กด OK เมื่อถามยืนยัน รอ 3–8 นาทีจนขึ้นสถานะ READY จากนั้นกด CLOSE และ Eject USB อย่างปลอดภัย',
          },
        ],
        troubleshooting: [
          {
            problem: 'เปิดเครื่องแล้วไม่บูตเข้าแฟลชไดรฟ์',
            solution: 'รีสตาร์ทเครื่องแล้วกดปุ่ม Boot Menu รัวๆ (Dell/Lenovo: F12, HP: F9/Esc, ASUS: F8/Esc, Acer: F12, MSI: F11) แล้วเลือกชื่อ USB ที่ขึ้นต้นด้วย UEFI',
          },
          {
            problem: 'สร้าง USB Linux แล้วขึ้น Error ระหว่างบูต',
            solution: 'ให้ลองปิด Secure Boot ใน BIOS ชั่วคราว หรือลองเขียนไฟล์ ISO ใหม่ด้วยโหมด DD Image ใน Rufus',
          },
        ],
      },
      macos: {
        estimatedTime: '—',
        prerequisites: ['Rufus รองรับเฉพาะระบบปฏิบัติการ Windows'],
        steps: [
          {
            title: 'คำแนะนำสำหรับผู้ใช้ macOS',
            detail: 'Rufus ไม่มีเวอร์ชันสำหรับ macOS กรุณาเลือกติดตั้ง "balenaEtcher" ที่แยกอยู่ในหมวดระบบปฏิบัติการ & Boot แทน',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ตรวจสอบค่า SHA-256 ของไฟล์ ISO ก่อนเขียนลง USB',
        description: 'ใน Rufus กดปุ่มเครื่องหมายถูกสีน้ำเงินข้างช่อง SELECT หรือใช้คำสั่งใน PowerShell เพื่อยืนยันว่าไฟล์ ISO สมบูรณ์ไม่เสียหาย',
        codeSnippet: {
          windows: 'Get-FileHash .\\ubuntu-24.04-desktop-amd64.iso -Algorithm SHA256',
          macos: 'shasum -a 256 ~/Downloads/ubuntu-24.04-desktop-amd64.iso',
        },
      },
      {
        title: 'เข้า BIOS / Boot Menu เพื่อบูตจากแฟลชไดรฟ์',
        description: 'เสียบแฟลชไดรฟ์ > กด Restart เครื่อง > กดปุ่ม Boot Menu ตามยี่ห้อ (F12 / F8 / F9 / Esc) แล้วเลือกบูตจาก USB (UEFI)',
      },
    ],
    commands: [
      {
        id: 'rufus-hash',
        label: 'ตรวจความถูกต้องไฟล์ ISO (SHA-256)',
        description: 'เทียบค่า Hash กับหน้าเว็บทางการก่อนสร้าง USB Boot',
        group: 'cli',
        command: {
          windows: 'Get-FileHash .\\file.iso -Algorithm SHA256',
          macos: 'shasum -a 256 ./file.iso',
        },
      },
      {
        id: 'rufus-bootmenu',
        label: 'ปุ่มลัดเข้า Boot Menu ยอดนิยม',
        description: 'กดรัวๆ ทันทีหลังเปิดเครื่อง (ก่อนโลโก้ Windows ขึ้น)',
        group: 'shortcut',
        command: {
          windows: 'Dell/Acer/Lenovo: F12 | HP: F9 | ASUS: F8/Esc | MSI: F11',
          macos: 'Intel Mac: กด Option ค้าง | Apple Silicon: กดปุ่ม Power ค้างไว้',
        },
      },
      {
        id: 'rufus-uefi-reboot',
        label: 'รีสตาร์ทเข้าหน้า BIOS/UEFI จาก Windows โดยตรง',
        description: 'สั่งรีสตาร์ทเข้าหน้าตั้งค่า Firmware UEFI โดยไม่ต้องเดาปุ่มกด',
        group: 'cli',
        command: {
          windows: 'shutdown /r /fw /t 0',
          macos: 'shutdown /r /fw /t 0 (เฉพาะ Windows)',
        },
      },
    ],
  },
  {
    id: 'balena-etcher',
    name: 'balenaEtcher',
    developer: 'Balena',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรี / Apache-2.0 Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมเขียนไฟล์ OS Image (.iso / .img) ลงแฟลชไดรฟ์และ SD Card แบบ 3 ขั้นตอนพร้อมตรวจยืนยันอัตโนมัติ ทั้ง Windows และ macOS',
    overview:
      'balenaEtcher เป็นโปรแกรมแฟลชไฟล์ระบบปฏิบัติการ Linux และ Raspberry Pi OS ที่ใช้งานง่ายและปลอดภัยที่สุด (ป้องกันการเลือกฮาร์ดดิสก์หลักของเครื่องผิดพลาด) พร้อมตรวจทานข้อมูลหลังเขียนเสร็จอัตโนมัติ รองรับทั้ง Windows และ macOS',
    studentUseCases: [
      'สร้าง Live USB สำหรับ Ubuntu, Linux Mint, Fedora หรือ Arch Linux บน macOS และ Windows',
      'แฟลชไฟล์ระบบปฏิบัติการลง microSD Card สำหรับทำโปรเจกต์ IoT ด้วย Raspberry Pi',
      'ตรวจสอบความถูกต้องของข้อมูลหลังแฟลชอัตโนมัติ ลดปัญหาบูตไม่ติดจากแฟลชไดรฟ์เสีย',
    ],
    recommendedAddons: [
      { name: 'แฟลชไดรฟ์ USB 3.0 หรือ microSD Card 8–32 GB', detail: 'สำรองไฟล์สำคัญออกก่อนเริ่มแฟลช เพราะข้อมูลเดิมจะถูกลบทั้งหมด' },
    ],
    accentColor: '#4D942B',
    iconKey: 'balenaetcher',
    docsUrl: 'https://etcher.balena.io/',
    downloads: {
      windows: {
        url: 'https://etcher.balena.io/',
        installerLabel: 'balenaEtcher Windows Installer (.exe)',
        fileSize: '155 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Balena.Etcher',
        requirements: 'Windows 10/11 64-bit · แฟลชไดรฟ์หรือ SD Card',
        architectureNote: 'เหมาะมากสำหรับแฟลชไฟล์ Linux ISO และ Raspberry Pi OS (สำหรับ Windows ISO แนะนำใช้ Rufus)',
      },
      macos: {
        url: 'https://etcher.balena.io/',
        installerLabel: 'balenaEtcher macOS DMG / Homebrew Cask',
        fileSize: '140 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask balenaetcher',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'เครื่องมือแฟลช USB Linux และ SD Card ยอดนิยมบน macOS ใช้งานง่ายใน 3 คลิก',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['เตรียมแฟลชไดรฟ์หรือ SD Card ที่สำรองข้อมูลแล้ว'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง balenaEtcher',
            detail: 'รันคำสั่ง winget ด้านล่างหรือดาวน์โหลดไฟล์ .exe จาก etcher.balena.io',
            command: 'winget install -e --id Balena.Etcher',
          },
          {
            title: 'ขั้นตอนที่ 2: เลือกไฟล์ > เลือกไดรฟ์ > กด Flash',
            detail: 'เปิด balenaEtcher > Flash from file (เลือก .iso หรือ .img) > Select target (เลือก USB/SD Card) > กด Flash! และรอจนขึ้น Flash Complete',
          },
        ],
      },
      macos: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['เตรียมแฟลชไดรฟ์ว่าง 8 GB+ และไฟล์ Linux ISO หรือ .img'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง balenaEtcher ผ่าน Homebrew',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications',
            command: 'brew install --cask balenaetcher',
          },
          {
            title: 'ขั้นตอนที่ 2: เลือกไฟล์ ISO > เลือก USB > กด Flash',
            detail: 'เปิด balenaEtcher > Flash from file > Select target > กด Flash และใส่รหัสผ่าน Mac เพื่อเริ่มเขียนและตรวจสอบอัตโนมัติ',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ตรวจสอบดิสก์ภายนอกที่เสียบอยู่ก่อนแฟลช',
        description: 'ตรวจสอบรายชื่อ USB Drive ในเครื่องเพื่อความมั่นใจก่อนเลือกไดรฟ์เป้าหมาย',
        codeSnippet: {
          windows: 'Get-Disk | Where-Object BusType -eq "USB"',
          macos: 'diskutil list external',
        },
      },
    ],
    commands: [
      {
        id: 'etcher-disks',
        label: 'ตรวจสอบรายชื่อแฟลชไดรฟ์ / SD Card ที่เสียบอยู่',
        description: 'แสดงเฉพาะอุปกรณ์เก็บข้อมูลภายนอกเพื่อเช็กขนาดก่อนแฟลช',
        group: 'cli',
        command: {
          windows: 'Get-Disk | Where-Object BusType -eq "USB"',
          macos: 'diskutil list external',
        },
      },
      {
        id: 'etcher-hash',
        label: 'ตรวจค่า SHA-256 ของไฟล์ ISO ก่อนแฟลช',
        description: 'ยืนยันความสมบูรณ์ของไฟล์ระบบปฏิบัติการ',
        group: 'cli',
        command: {
          windows: 'Get-FileHash .\\linux.iso -Algorithm SHA256',
          macos: 'shasum -a 256 ./linux.iso',
        },
      },
    ],
  },
  {
    id: 'windows-11',
    name: 'Windows 11 ISO',
    developer: 'Microsoft',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ดาวน์โหลด ISO ฟรีจาก Microsoft (ใช้คู่กับ License แท้/สถาบัน)',
    installComplexity: 'complex',
    shortDesc: 'ไฟล์ติดตั้ง Windows 11 แท้จาก Microsoft พร้อมคู่มือทำ Clean Install ด้วย Rufus และคำสั่งซ่อมระบบ',
    overview:
      'ไฟล์ ISO ทางการของ Windows 11 จาก Microsoft สำหรับการติดตั้ง Windows 11 ใหม่แบบสะอาด (Clean Install) ด้วยแฟลชไดรฟ์ที่สร้างจาก Rufus หรือใช้ทำ Virtual Machine เพื่อฝึกวิชาดูแลระบบและเชื่อมต่อ Domain',
    studentUseCases: [
      'ล้างเครื่องและติดตั้ง Windows 11 ใหม่ด้วยตัวเองอย่างสะอาดและปลอดภัยจากมัลแวร์',
      'ฝึกแบ่งพาร์ทิชัน GPT/UEFI, ติดตั้งไดรเวอร์ และตั้งค่าความปลอดภัยพื้นฐาน',
      'ใช้ทำ Virtual Machine เพื่อฝึกซ่อมระบบ (sfc, DISM) และการเชื่อมต่อ Domain กับ Windows Server',
    ],
    recommendedAddons: [
      { name: 'Rufus', detail: 'ใช้เขียนไฟล์ Windows 11 ISO ลงแฟลชไดรฟ์ 8–16 GB เพื่อบูตลงเครื่องจริง' },
      { name: 'Azure Dev Tools for Teaching', detail: 'นักศึกษา IT หลายสถาบันสามารถรับ Product Key Windows แท้ฟรีผ่านอีเมลมหาวิทยาลัย' },
    ],
    accentColor: '#0078D4',
    iconKey: 'windows11',
    docsUrl: 'https://www.microsoft.com/en-us/software-download/windows11',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://www.microsoft.com/en-us/software-download/windows11',
        installerLabel: 'Windows 11 Official ISO / Media Creation Tool',
        fileSize: '5.5 GB – 6.2 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://www.microsoft.com/en-us/software-download/windows11"',
        requirements: 'CPU 64-bit 2 Core+ · RAM 4 GB+ (แนะนำ 8 GB+) · SSD 64 GB+ · UEFI + TPM 2.0',
        architectureNote: 'ในหน้าเว็บ Microsoft เลือกหัวข้อ "Download Windows 11 Disk Image (ISO) for x64 devices"',
      },
      macos: {
        url: 'https://www.microsoft.com/en-us/software-download/windows11',
        installerLabel: 'Windows 11 Official ISO (ARM64 / x64 สำหรับ VM)',
        fileSize: '5.5 GB – 6.2 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://www.microsoft.com/en-us/software-download/windows11"',
        requirements: 'macOS · ใช้คู่กับ UTM / Parallels / VMware Fusion',
        architectureNote: 'Mac Apple Silicon (M1–M4) แนะนำใช้ Windows 11 ARM64 บน UTM หรือ VMware Fusion',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '25–40 นาที',
        prerequisites: [
          'สำรองข้อมูลสำคัญทั้งหมดออกจากไดรฟ์ C: ลงฮาร์ดดิสก์ภายนอกหรือคลาวด์ก่อน',
          'เตรียมแฟลชไดรฟ์ USB ที่สร้างตัวบูตด้วย Rufus จากไฟล์ Windows 11 ISO แล้ว',
          'เตรียมไฟล์ไดรเวอร์ Wi-Fi ของรุ่นโน้ตบุ๊กเก็บไว้ในแฟลชไดรฟ์เผื่อต่อเน็ตตอนตั้งค่าครั้งแรกไม่ได้',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Windows 11 ISO แท้จาก Microsoft',
            detail: 'เปิดเว็บ microsoft.com/software-download/windows11 > เลือก "Download Windows 11 Disk Image (ISO)" > เลือก Windows 11 (multi-edition ISO) > เลือกภาษาแล้วกดดาวน์โหลด',
          },
          {
            title: 'ขั้นตอนที่ 2: เขียนไฟล์ ISO ลงแฟลชไดรฟ์ด้วย Rufus',
            detail: 'เปิด Rufus > เลือกแฟลชไดรฟ์ > เลือกไฟล์ Windows 11 ISO > ตั้ง Partition scheme = GPT (UEFI) > กด START รอจนขึ้น READY',
          },
          {
            title: 'ขั้นตอนที่ 3: บูตจาก USB และเลือกพาร์ทิชันติดตั้ง',
            detail: 'รีสตาร์ทเครื่องเข้า Boot Menu (F12/F9/F8) > เลือกบูตจาก UEFI USB > เลือก Custom: Install Windows only > เลือกลบเฉพาะพาร์ทิชันระบบเดิมแล้วกด Next',
            warning: 'ระวังอย่าลบพาร์ทิชันไดรฟ์ D: ที่เก็บข้อมูลงานไว้ (ดูจากขนาดพื้นที่ GB ให้แน่ใจก่อนกด Delete)',
          },
          {
            title: 'ขั้นตอนที่ 4: อัปเดต Windows Update และลงโปรแกรมผ่าน MIT',
            detail: 'เมื่อเข้าหน้า Desktop แล้ว เปิด Settings > Windows Update เพื่อดึงไดรเวอร์ทั้งหมด จากนั้นใช้ Multi IT Tool ลงโปรแกรมเรียนครบชุด',
          },
        ],
        verifyCommand: 'winver',
        verifyExpected: 'เปิดหน้าต่าง About Windows แสดง Windows 11',
        troubleshooting: [
          {
            problem: 'หน้าติดตั้ง Windows 11 มองไม่เห็น SSD (Intel Gen 11–14)',
            solution: 'ดาวน์โหลดไดรเวอร์ Intel RST (VMD) จากเว็บผู้ผลิตโน้ตบุ๊ก แตกไฟล์ใส่แฟลชไดรฟ์ แล้วกด "Load driver" ในหน้าเลือกไดรฟ์ติดตั้ง',
          },
        ],
      },
      macos: {
        estimatedTime: '20–30 นาที (ผ่าน VM)',
        prerequisites: ['ติดตั้ง UTM (Apple Silicon) หรือ VMware Fusion'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Windows 11 ISO จาก Microsoft',
            detail: 'เลือกไฟล์ ISO ให้ตรงกับสถาปัตยกรรม (ARM64 สำหรับ Mac M1–M4 หรือ x64 สำหรับ Intel Mac)',
          },
          {
            title: 'ขั้นตอนที่ 2: สร้าง VM ใหม่และแนบไฟล์ ISO',
            detail: 'เปิด UTM / VMware Fusion > Create New VM > เลือก Windows > แนบไฟล์ ISO > กำหนด RAM 4–8 GB และพื้นที่ดิสก์ 64 GB แล้วเริ่มติดตั้ง',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ตรวจสอบและซ่อมไฟล์ระบบ Windows 11 เมื่อเครื่องรวน',
        description: 'เปิด PowerShell แบบ Run as Administrator แล้วรันคำสั่ง DISM และ SFC เพื่อซ่อมไฟล์ระบบอัตโนมัติ',
        codeSnippet: {
          windows: 'DISM /Online /Cleanup-Image /RestoreHealth\nsfc /scannow',
          macos: '# ใช้คำสั่งนี้ภายในเครื่อง Windows 11 หรือ Windows VM\nsfc /scannow',
        },
      },
      {
        title: 'อัปเดตโปรแกรมทั้งหมดในเครื่องด้วยคำสั่งเดียว',
        description: 'ใช้ winget อัปเดตซอฟต์แวร์พื้นฐานทั้งหมดให้เป็นเวอร์ชันล่าสุด',
        codeSnippet: {
          windows: 'winget upgrade --all',
          macos: 'brew update && brew upgrade',
        },
      },
    ],
    commands: [
      {
        id: 'win11-sfc',
        label: 'สแกนและซ่อมไฟล์ระบบ Windows (SFC)',
        description: 'ตรวจซ่อมไฟล์ระบบที่เสียหาย (ต้องรันใน PowerShell Admin)',
        group: 'cli',
        command: { windows: 'sfc /scannow', macos: 'sfc /scannow (รันใน Windows VM)' },
      },
      {
        id: 'win11-ipconfig',
        label: 'ดูค่า IP / Gateway / DNS และล้าง DNS Cache',
        description: 'ตรวจสอบการ์ดเครือข่ายและล้างแคช DNS เมื่อเน็ตมีปัญหา',
        group: 'cli',
        command: { windows: 'ipconfig /all && ipconfig /flushdns', macos: 'ifconfig && sudo dscacheutil -flushcache' },
      },
      {
        id: 'win11-sysinfo',
        label: 'ดูสเปกเครื่องและเวอร์ชัน Windows 11 ละเอียด',
        description: 'แสดงรุ่น OS, Build, RAM และ BIOS',
        group: 'cli',
        command: { windows: 'systeminfo | findstr /B /C:"OS Name" /C:"OS Version"', macos: 'sw_vers' },
      },
      {
        id: 'win11-taskmgr',
        label: 'เปิด Task Manager ทันที',
        description: 'ตรวจสอบ CPU, RAM, Disk และปิดโปรแกรมที่ค้าง',
        group: 'shortcut',
        command: { windows: 'Ctrl + Shift + Esc', macos: 'Cmd + Option + Esc' },
      },
    ],
  },
  {
    id: 'windows-10',
    name: 'Windows 10 ISO',
    developer: 'Microsoft',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ดาวน์โหลด ISO ฟรีจาก Microsoft (ใช้คู่กับ License แท้/สถาบัน)',
    installComplexity: 'complex',
    shortDesc: 'ไฟล์ติดตั้ง Windows 10 แท้จาก Microsoft สำหรับเครื่องรุ่นเก่าที่ไม่มี TPM 2.0 และใช้ทำเครื่อง Client Lab ใน VirtualBox',
    overview:
      'ไฟล์ Windows 10 ISO ทางการจาก Microsoft เหมาะสำหรับเครื่องคอมพิวเตอร์รุ่นเก่าที่ไม่รองรับข้อกำหนด TPM 2.0 ของ Windows 11 หรือใช้สร้างเครื่องลูก (Windows Client VM) น้ำหนักเบาใน VirtualBox เพื่อฝึกเชื่อมต่อ Domain กับ Windows Server ในห้องแล็บ',
    studentUseCases: [
      'สร้างเครื่องลูก Windows 10 VM ใน VirtualBox (ใช้ RAM น้อยกว่า Win11) เพื่อฝึก Join Domain กับ Active Directory',
      'ลงระบบใหม่ให้คอมพิวเตอร์หรือโน้ตบุ๊กรุ่นเก่าที่ไม่มีชิป TPM 2.0',
      'ทดสอบความเข้ากันได้ของซอฟต์แวร์หรือโปรแกรมแล็บเฉพาะทางที่รองรับ Windows 10',
    ],
    recommendedAddons: [
      { name: 'Rufus', detail: 'ใช้เขียนไฟล์ Windows 10 ISO ลงแฟลชไดรฟ์ 8 GB รองรับทั้ง UEFI (GPT) และ Legacy BIOS (MBR)' },
      { name: 'Oracle VirtualBox', detail: 'เหมาะมากสำหรับจำลองเครื่องลูก Windows 10 คู่กับ Windows Server ในวง Internal Network' },
    ],
    accentColor: '#0078D7',
    iconKey: 'windows10',
    docsUrl: 'https://www.microsoft.com/en-us/software-download/windows10ISO',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://www.microsoft.com/en-us/software-download/windows10ISO',
        installerLabel: 'Windows 10 Official ISO / Media Creation Tool',
        fileSize: '5.1 GB – 5.7 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://www.microsoft.com/en-us/software-download/windows10ISO"',
        requirements: 'CPU 64-bit 1 GHz+ · RAM 2–4 GB+ · พื้นที่ 32 GB+ · ไม่บังคับ TPM 2.0',
        architectureNote: 'บน Windows ใช้ Media Creation Tool เลือก "Create installation media (ISO file)" เพื่อบันทึกเป็นไฟล์ .iso',
      },
      macos: {
        url: 'https://www.microsoft.com/en-us/software-download/windows10ISO',
        installerLabel: 'Windows 10 Official ISO (64-bit)',
        fileSize: '5.7 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://www.microsoft.com/en-us/software-download/windows10ISO"',
        requirements: 'macOS · ใช้คู่กับ VirtualBox (Intel) หรือ UTM',
        architectureNote: 'เมื่อเปิดลิงก์จาก macOS เว็บไซต์ Microsoft จะแสดงปุ่มดาวน์โหลดไฟล์ Windows 10 ISO โดยตรง',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '20–35 นาที',
        prerequisites: [
          'สำรองไฟล์สำคัญออกจากไดรฟ์ C: ก่อนลงเครื่องจริง หรือติดตั้ง VirtualBox หากทำเครื่องแล็บ VM',
          'แฟลชไดรฟ์ 8 GB+ (กรณีลงเครื่องจริงด้วย Rufus)',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลด Windows 10 ISO จากเว็บไซต์ Microsoft',
            detail: 'เปิดเว็บ microsoft.com/software-download/windows10ISO > ดาวน์โหลด Media Creation Tool > เลือก "Create installation media for another PC" > เลือกบันทึกเป็น "ISO file"',
          },
          {
            title: 'ขั้นตอนที่ 2: สร้าง USB Boot ด้วย Rufus หรือแนบใน VirtualBox',
            detail: 'หากลงเครื่องจริง เปิด Rufus เลือกไฟล์ Windows 10 ISO ตั้ง GPT (เครื่องใหม่) หรือ MBR (เครื่อง BIOS เก่า) แล้วกด START ส่วนใน VirtualBox สามารถแนบไฟล์ ISO เพื่อติดตั้งได้ทันที',
          },
          {
            title: 'ขั้นตอนที่ 3: ติดตั้ง Windows 10 และ Guest Additions (กรณี VM)',
            detail: 'เลือก Custom: Install Windows only > เมื่อติดตั้งเสร็จให้ลง VirtualBox Guest Additions เพื่อขยายหน้าจอเต็มจอและคัดลอกข้อความข้ามเครื่องได้',
          },
        ],
        verifyCommand: 'winver',
        verifyExpected: 'แสดงหน้าต่าง About Windows เวอร์ชัน Windows 10 22H2',
      },
      macos: {
        estimatedTime: '20–30 นาที',
        prerequisites: ['VirtualBox (Intel Mac) หรือ UTM'],
        steps: [
          {
            title: 'ดาวน์โหลดไฟล์ Windows 10 ISO โดยตรงและสร้าง VM',
            detail: 'เปิดลิงก์ดาวน์โหลดจาก Safari/Chrome บน macOS > เลือก Windows 10 (multi-edition ISO) > 64-bit Download > แนบเข้ากับ VM เพื่อติดตั้ง',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'เชื่อมต่อเครื่องลูก Windows 10 เข้า Domain ในแล็บ',
        description: 'ตั้งค่า DNS ของการ์ดแลนชี้ไปที่ IP ของ Windows Server (Domain Controller) แล้วเปิด System Properties > Change เพื่อ Join Domain',
        codeSnippet: {
          windows: 'Add-Computer -DomainName "lab.local" -Restart',
          macos: '# รันคำสั่งนี้ใน PowerShell Admin ภายใน Windows 10 VM\nAdd-Computer -DomainName "lab.local" -Restart',
        },
      },
    ],
    commands: [
      {
        id: 'win10-join',
        label: 'เชื่อมต่อเครื่องเข้า Domain (PowerShell Admin)',
        description: 'Join Domain เข้าหา Windows Server Active Directory ในแล็บ',
        group: 'cli',
        command: {
          windows: 'Add-Computer -DomainName "lab.local" -Restart',
          macos: 'Add-Computer -DomainName "lab.local" -Restart (ใน Windows VM)',
        },
      },
      {
        id: 'win10-net',
        label: 'เปิดหน้าตั้งค่าการ์ดเครือข่าย (Network Connections)',
        description: 'ตั้งค่า Static IP และ DNS ชี้หา Domain Controller อย่างรวดเร็ว',
        group: 'cli',
        command: { windows: 'ncpa.cpl', macos: 'ncpa.cpl (ใน Windows VM)' },
      },
      {
        id: 'win10-sfc',
        label: 'ซ่อมไฟล์ระบบ Windows 10 (SFC)',
        description: 'ตรวจสอบและซ่อมแซมไฟล์ระบบที่เสียหาย',
        group: 'cli',
        command: { windows: 'sfc /scannow', macos: 'sfc /scannow (ใน Windows VM)' },
      },
    ],
  },
  {
    id: 'windows-server-2022',
    name: 'Windows Server 2022',
    developer: 'Microsoft',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรีทดลองใช้งาน 180 วัน (Microsoft Evaluation Center)',
    installComplexity: 'complex',
    shortDesc: 'ระบบปฏิบัติการเซิร์ฟเวอร์ยอดนิยมในห้องแล็บมหาลัย สำหรับเรียน Active Directory (AD DS), DNS, DHCP, GPO และ IIS',
    overview:
      'Windows Server 2022 Evaluation ISO จาก Microsoft Evaluation Center ให้สิทธิ์นักเรียนดาวน์โหลดไปใช้ฝึกทำแล็บฟรี 180 วัน เป็นรุ่นมาตรฐานที่ตำราและใบงานวิชา System Administration ส่วนใหญ่อ้างอิง เหมาะสำหรับลงบน VirtualBox จำลองเครือข่ายองค์กร',
    studentUseCases: [
      'ฝึกตั้งค่า Active Directory Domain Services (AD DS) สร้าง User, OU และ Group Policy (GPO)',
      'ตั้งค่าเซิร์ฟเวอร์ DNS, DHCP, File Server (SMB Sharing) และ Web Server (IIS)',
      'ทำแล็บจำลองเครือข่ายองค์กร (Windows Server 2022 + Windows 10/11 Client) บน VirtualBox',
    ],
    recommendedAddons: [
      { name: 'Oracle VirtualBox', detail: 'แนะนำติดตั้ง Windows Server 2022 บน VirtualBox (RAM 4 GB, Disk 50 GB) เพื่อทำ Snapshot ย้อนกลับได้' },
      { name: 'Rufus', detail: 'ใช้เขียนไฟล์ ISO ลงแฟลชไดรฟ์หากต้องติดตั้งลงเครื่องเซิร์ฟเวอร์จริงในห้องแล็บ' },
    ],
    accentColor: '#0284C7',
    iconKey: 'windowsserver',
    docsUrl: 'https://learn.microsoft.com/en-us/windows-server/',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022',
        installerLabel: 'Windows Server 2022 Evaluation ISO (180-Day Lab)',
        fileSize: '4.9 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022"',
        requirements: 'CPU 64-bit รองรับ Virtualization · RAM 4 GB+ (สำหรับ VM) · พื้นที่ 45 GB+',
        architectureNote: 'ตอนติดตั้งให้เลือกเวอร์ชัน "Standard Evaluation (Desktop Experience)" หากต้องการหน้าจอ GUI Server Manager',
      },
      macos: {
        url: 'https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022',
        installerLabel: 'Windows Server 2022 Evaluation ISO (สำหรับ VM Lab)',
        fileSize: '4.9 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2022"',
        requirements: 'macOS + VirtualBox (Intel) หรือ UTM Emulation (Apple Silicon)',
        architectureNote: 'Windows Server 2022 เป็น x64 แนะนำรันบน Intel Mac หรือเครื่องแล็บ Windows เพื่อความเร็วสูงสุด',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '20–30 นาที',
        prerequisites: [
          'ติดตั้ง Oracle VirtualBox (หรือเตรียม USB Boot ด้วย Rufus สำหรับเครื่องจริง)',
          'เปิด Virtualization (VT-x / AMD-V) ใน BIOS แล้ว',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลด Windows Server 2022 ISO จาก Microsoft Evaluation Center',
            detail: 'เปิดลิงก์ทางการ > เลือก Download the ISO > กรอกข้อมูลพื้นฐาน > เลือกภาษา English (64-bit) เพื่อดาวน์โหลดไฟล์ .iso',
          },
          {
            title: 'ขั้นตอนที่ 2: สร้าง VM ใน VirtualBox และเลือก Desktop Experience',
            detail: 'ตั้งค่า VM: RAM 4096 MB, 2 vCPU, Disk 50 GB > แนบไฟล์ ISO > เลือก "Windows Server 2022 Standard Evaluation (Desktop Experience)" เพื่อได้หน้าต่าง GUI ครบถ้วน',
            warning: 'หากเผลอเลือกตัวที่ไม่มีคำว่า (Desktop Experience) จะได้โหมด Server Core ที่มีแต่หน้าจอดำ Command Prompt',
          },
          {
            title: 'ขั้นตอนที่ 3: ตั้งรหัสผ่าน Administrator และกำหนด Static IP ก่อนลง AD DS',
            detail: 'ตั้งรหัสผ่านซับซ้อน > เปิด Server Manager > Local Server > เปลี่ยน Computer Name (เช่น DC01) และตั้งค่า Static IP (เช่น 192.168.10.10/24)',
          },
          {
            title: 'ขั้นตอนที่ 4: ติดตั้ง Active Directory (AD DS) และ DNS',
            detail: 'ติดตั้ง Role ผ่าน Server Manager หรือรันคำสั่ง PowerShell ด้านล่าง',
            command: 'Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools',
          },
        ],
        verifyCommand: 'dcdiag /q',
        verifyExpected: 'ไม่มีข้อความ Error แสดงเมื่อ Promote เป็น Domain Controller สำเร็จ',
      },
      macos: {
        estimatedTime: '25–35 นาที',
        prerequisites: ['ติดตั้ง VirtualBox (Intel) หรือ UTM (Apple Silicon)'],
        steps: [
          {
            title: 'ดาวน์โหลด Evaluation ISO และติดตั้งใน VM',
            detail: 'โหลดไฟล์ ISO จาก Microsoft Evaluation Center > สร้าง VM กำหนด RAM 4 GB > เลือก Standard Evaluation (Desktop Experience) และตั้ง Static IP ในเครือข่าย VM',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ใช้เมนู sconfig เพื่อตั้งชื่อเครื่องและ IP อย่างรวดเร็ว',
        description: 'พิมพ์ sconfig ใน PowerShell เพื่อเปิดเมนูตัวเลขสำหรับตั้งชื่อเครื่อง, Static IP, Remote Desktop และ Windows Update',
        codeSnippet: {
          windows: 'sconfig',
          macos: 'sconfig  # รันใน Windows Server VM',
        },
      },
      {
        title: 'บังคับอัปเดต Group Policy (GPO) บนเครื่องลูกทันที',
        description: 'หลังแก้ไขนโยบาย GPO บน Server ให้สั่ง gpupdate /force บนเครื่องลูกเพื่อทดสอบผลลัพธ์ทันที',
        codeSnippet: {
          windows: 'gpupdate /force',
          macos: 'gpupdate /force  # รันใน Windows Client/Server VM',
        },
      },
    ],
    commands: [
      {
        id: 'ws22-adds',
        label: 'ติดตั้ง Role AD DS และ DNS ผ่าน PowerShell',
        description: 'ติดตั้งบริการ Domain Controller และเครื่องมือจัดการ',
        group: 'cli',
        command: {
          windows: 'Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools',
          macos: 'Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools',
        },
      },
      {
        id: 'ws22-gpo',
        label: 'บังคับอัปเดตนโยบาย Group Policy ทันที',
        description: 'อัปเดต GPO ทั้งฝั่ง Computer และ User',
        group: 'cli',
        command: { windows: 'gpupdate /force', macos: 'gpupdate /force' },
      },
      {
        id: 'ws22-dcdiag',
        label: 'ตรวจสุขภาพ Domain Controller และ DNS',
        description: 'ตรวจสอบข้อผิดพลาดของ Active Directory และ DNS',
        group: 'cli',
        command: { windows: 'dcdiag /test:dns', macos: 'dcdiag /test:dns' },
      },
      {
        id: 'ws22-sconfig',
        label: 'เปิดเมนูตั้งค่า Server พื้นฐาน (sconfig)',
        description: 'ตั้ง IP, Hostname, RDP และอัปเดตผ่านหน้าต่าง Console',
        group: 'config',
        command: { windows: 'sconfig', macos: 'sconfig' },
      },
    ],
  },
  {
    id: 'windows-server-2025',
    name: 'Windows Server 2025',
    developer: 'Microsoft',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรีทดลองใช้งาน 180 วัน (Microsoft Evaluation Center)',
    installComplexity: 'complex',
    shortDesc: 'Windows Server รุ่นล่าสุด พร้อม Active Directory ยุคใหม่ (32k page DB), SMB over QUIC, Hotpatching และ OpenSSH ในตัว',
    overview:
      'Windows Server 2025 คือระบบปฏิบัติการเซิร์ฟเวอร์รุ่นใหม่ล่าสุดจาก Microsoft ที่อัปเกรดความปลอดภัยของ Active Directory, เพิ่ม SMB over QUIC, รองรับ OpenSSH Server และ winget ในตัว เหมาะสำหรับนักเรียน IT ที่ต้องการทำโปรเจกต์จบหรือศึกษาเทคโนโลยีเซิร์ฟเวอร์องค์กรรุ่นล่าสุด',
    studentUseCases: [
      'ฝึกตั้งค่า Active Directory รุ่นใหม่, Kerberos PKINIT และ SMB over QUIC สำหรับเครือข่ายสมัยใหม่',
      'ทดลองจัดการเซิร์ฟเวอร์ผ่าน Windows Admin Center, OpenSSH และ PowerShell 7',
      'เตรียมความพร้อมสำหรับการดูแลโครงสร้างพื้นฐานเซิร์ฟเวอร์ยุคใหม่ในองค์กร',
    ],
    recommendedAddons: [
      { name: 'Oracle VirtualBox', detail: 'กำหนด RAM 4–8 GB และพื้นที่ดิสก์ 50 GB+ เพื่อทดลองฟีเจอร์ Windows Server 2025 ได้ลื่นไหล' },
      { name: 'Rufus', detail: 'ใช้เขียนไฟล์ ISO ลงแฟลชไดรฟ์ 16 GB สำหรับติดตั้งบนเครื่องเซิร์ฟเวอร์จริง' },
    ],
    accentColor: '#0369A1',
    iconKey: 'windowsserver',
    docsUrl: 'https://learn.microsoft.com/en-us/windows-server/get-started/whats-new-windows-server-2025',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025',
        installerLabel: 'Windows Server 2025 Evaluation ISO (180-Day Lab)',
        fileSize: '5.6 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025"',
        requirements: 'CPU 64-bit รองรับ Virtualization · RAM 4–8 GB · พื้นที่ 50 GB+',
        architectureNote: 'ตอนติดตั้งให้เลือก "Windows Server 2025 Standard Evaluation (Desktop Experience)" หากต้องการหน้าจอ GUI',
      },
      macos: {
        url: 'https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025',
        installerLabel: 'Windows Server 2025 Evaluation ISO (สำหรับ VM Lab)',
        fileSize: '5.6 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://www.microsoft.com/en-us/evalcenter/evaluate-windows-server-2025"',
        requirements: 'macOS + VirtualBox (Intel) หรือ UTM Emulation (Apple Silicon)',
        architectureNote: 'Windows Server 2025 Evaluation ISO เป็นไฟล์ 64-bit (x64) สำหรับรันทำแล็บใน VM',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '20–30 นาที',
        prerequisites: [
          'ติดตั้ง Oracle VirtualBox หรือเตรียมแฟลชไดรฟ์ 16 GB (สร้างด้วย Rufus)',
          'เปิด Virtualization (VT-x / AMD-V) ใน BIOS แล้ว',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลด Windows Server 2025 ISO จาก Microsoft Evaluation Center',
            detail: 'เปิดลิงก์ทางการ > เลือก Download the ISO > กรอกข้อมูลพื้นฐาน > ดาวน์โหลดไฟล์ 64-bit ISO',
          },
          {
            title: 'ขั้นตอนที่ 2: สร้าง VM และเลือก Standard Evaluation (Desktop Experience)',
            detail: 'ตั้งค่า VM: RAM 4096–8192 MB, 2+ vCPU, Disk 50 GB > เลือก Desktop Experience เพื่อใช้งาน GUI Server Manager และ winget',
            warning: 'หากเลือกตัวที่ไม่มี (Desktop Experience) จะได้หน้าต่าง Server Core แบบ Command-Line เท่านั้น',
          },
          {
            title: 'ขั้นตอนที่ 3: ตั้งชื่อเครื่อง, Static IP และติดตั้ง Role ที่ต้องการ',
            detail: 'ตั้งค่า Hostname และ Static IP แล้วติดตั้ง AD DS, DNS หรือเปิด OpenSSH Server ได้ทันที',
            command: 'Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools',
          },
        ],
        verifyCommand: 'systeminfo | findstr /B /C:"OS Name"',
        verifyExpected: 'แสดง Microsoft Windows Server 2025 Standard Evaluation',
      },
      macos: {
        estimatedTime: '25–35 นาที',
        prerequisites: ['ติดตั้ง VirtualBox (Intel) หรือ UTM'],
        steps: [
          {
            title: 'ดาวน์โหลด Windows Server 2025 Evaluation ISO และสร้าง VM',
            detail: 'โหลดไฟล์ ISO จาก Microsoft Evaluation Center > สร้าง VM กำหนด RAM 4–8 GB > เลือก Standard Evaluation (Desktop Experience)',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'เปิดใช้งาน OpenSSH Server ในตัวเพื่อรีโมตจัดการผ่าน SSH',
        description: 'Windows Server 2025 รองรับการเปิดใช้ OpenSSH Server ได้สะดวก สามารถรีโมตด้วย Termius หรือ Terminal ได้ทันที',
        codeSnippet: {
          windows: 'Start-Service sshd; Set-Service -Name sshd -StartupType Automatic',
          macos: '# รันใน PowerShell Admin บน Windows Server 2025 VM\nStart-Service sshd',
        },
      },
    ],
    commands: [
      {
        id: 'ws25-adds',
        label: 'ติดตั้ง Role AD DS และ DNS ผ่าน PowerShell',
        description: 'ติดตั้ง Active Directory Domain Services และ DNS Server',
        group: 'cli',
        command: {
          windows: 'Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools',
          macos: 'Install-WindowsFeature -Name AD-Domain-Services, DNS -IncludeManagementTools',
        },
      },
      {
        id: 'ws25-ssh',
        label: 'เปิดใช้งาน OpenSSH Server (sshd)',
        description: 'อนุญาตให้รีโมตเข้าจัดการ Windows Server 2025 ผ่าน SSH',
        group: 'cli',
        command: {
          windows: 'Start-Service sshd; Set-Service -Name sshd -StartupType Automatic',
          macos: 'Start-Service sshd (รันใน Windows Server 2025)',
        },
      },
      {
        id: 'ws25-sconfig',
        label: 'เปิดเมนูตั้งค่า Server พื้นฐาน (sconfig)',
        description: 'ตั้ง IP, Hostname, RDP และอัปเดตผ่าน Console',
        group: 'config',
        command: { windows: 'sconfig', macos: 'sconfig' },
      },
    ],
  },
  {
    id: 'ubuntu-desktop',
    name: 'Ubuntu Desktop',
    developer: 'Canonical',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรี 100% / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'ระบบปฏิบัติการ Linux Desktop ยอดนิยมอันดับหนึ่งของโลก ใช้งานง่าย รองรับฮาร์ดแวร์กว้าง และมีชุมชนขนาดใหญ่ที่สุด',
    overview:
      'Ubuntu Desktop (LTS) คือระบบปฏิบัติการ Linux มาตรฐานที่นักเรียน IT และนักพัฒนาทั่วโลกใช้มากที่สุด สามารถทดลองบูตแบบ Live USB ("Try Ubuntu") โดยไม่กระทบ Windows เดิม หรือติดตั้งลง VirtualBox / Dual-Boot เพื่อเรียนวิชา Operating Systems และ Linux Server',
    studentUseCases: [
      'ทดลองใช้งาน Linux แบบ "Try Ubuntu" ผ่าน Live USB ที่สร้างด้วย Rufus โดยยังไม่ต้องลงทับเครื่องจริง',
      'เรียนวิชา Operating Systems: ระบบไฟล์ Linux (/etc, /var, /home), สิทธิ์ chmod/chown และ Process',
      'ตั้งสภาพแวดล้อมพัฒนาเว็บ, Docker และ AI บน Linux Desktop แท้ด้วยแพ็กเกจ APT และ Snap',
    ],
    recommendedAddons: [
      { name: 'Rufus / balenaEtcher', detail: 'ใช้สร้าง Live USB Bootable Drive เพื่อลองเล่นหรือติดตั้งลงเครื่องจริง' },
    ],
    accentColor: '#E95420',
    iconKey: 'ubuntu',
    docsUrl: 'https://ubuntu.com/tutorials/install-ubuntu-desktop',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://ubuntu.com/download/desktop',
        installerLabel: 'Ubuntu 24.04 LTS Desktop ISO (64-bit)',
        fileSize: '5.8 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://ubuntu.com/download/desktop"',
        requirements: 'CPU 2 Core 64-bit · RAM 4 GB+ · พื้นที่ 25 GB+ · USB 8 GB+',
        architectureNote: 'สามารถลงใน VirtualBox หรือใช้ Rufus เขียนลงแฟลชไดรฟ์เพื่อทำ Live USB / Dual-Boot กับ Windows ได้',
      },
      macos: {
        url: 'https://ubuntu.com/download/desktop',
        installerLabel: 'Ubuntu LTS ISO (x64 / ARM64)',
        fileSize: '5.8 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://ubuntu.com/download/desktop"',
        requirements: 'macOS + UTM / VirtualBox หรือเขียน USB ด้วย balenaEtcher',
        architectureNote: 'สำหรับ Mac Apple Silicon (M1–M4) ให้ดาวน์โหลดไฟล์ Ubuntu ARM64 ไปลงใน UTM',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–20 นาที',
        prerequisites: ['แฟลชไดรฟ์ 8 GB+ สำหรับสร้าง Live USB ด้วย Rufus หรือติดตั้ง VirtualBox สำหรับลงใน VM'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Ubuntu รุ่น LTS (Long Term Support)',
            detail: 'เปิดเว็บ ubuntu.com/download/desktop แล้วกดดาวน์โหลดรุ่น LTS (เช่น 24.04 LTS) ซึ่งได้รับการอัปเดตความปลอดภัยยาวนาน 5 ปี',
          },
          {
            title: 'ขั้นตอนที่ 2: สร้าง Live USB ด้วย Rufus หรือแนบไฟล์ใน VirtualBox',
            detail: 'หากลงเครื่องจริง ใช้ Rufus เลือกไฟล์ ISO และ Partition = GPT แล้วกด START จากนั้นบูตจาก USB แล้วเลือก "Try or Install Ubuntu"',
          },
          {
            title: 'ขั้นตอนที่ 3: เลือกรูปแบบการติดตั้ง (Dual-Boot หรือ VM)',
            detail: 'หากต้องการใช้คู่กับ Windows เดิม เลือก "Install Ubuntu alongside Windows Boot Manager" หรือหากรันใน VirtualBox เลือก Erase disk ได้เลย',
            warning: 'หากทำ Dual-Boot บนเครื่องจริง ควรสำรองข้อมูลสำคัญบน Windows ไว้ก่อนทุกครั้ง',
          },
          {
            title: 'ขั้นตอนที่ 4: อัปเดตแพ็กเกจหลังติดตั้งเสร็จ',
            detail: 'เปิด Terminal (Ctrl + Alt + T) แล้วรันคำสั่งอัปเดตระบบให้เป็นปัจจุบัน',
            command: 'sudo apt update && sudo apt upgrade -y',
          },
        ],
        verifyCommand: 'lsb_release -a',
        verifyExpected: 'แสดง Distributor ID: Ubuntu และ Release 24.04',
      },
      macos: {
        estimatedTime: '15 นาที',
        prerequisites: ['ติดตั้ง UTM หรือ balenaEtcher'],
        steps: [
          {
            title: 'สร้าง Live USB ด้วย balenaEtcher หรือติดตั้งบน UTM',
            detail: 'เลือกไฟล์ Ubuntu ISO แฟลชลงแฟลชไดรฟ์เพื่อนำไปติดตั้งบนเครื่องแล็บ หรือเปิดสร้าง Linux VM ใน UTM ได้ทันที',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ทำความเข้าใจโครงสร้างโฟลเดอร์และคำสั่งจัดการไฟล์พื้นฐาน',
        description: 'ฝึกใช้คำสั่งนำทาง ดูไฟล์ เปลี่ยนสิทธิ์ และเช็กพื้นที่ดิสก์ ซึ่งเป็นพื้นฐานสำคัญของทุกสายงาน IT',
        codeSnippet: {
          windows: 'pwd && ls -la\nmkdir lab01 && cd lab01\nchmod +x script.sh',
          macos: 'pwd && ls -la\nmkdir lab01 && cd lab01\nchmod +x script.sh',
        },
      },
      {
        title: 'ติดตั้งโปรแกรมและจัดการ Service ด้วย apt และ systemctl',
        description: 'บน Ubuntu ใช้คำสั่ง apt เพื่อลงซอฟต์แวร์ และใช้ systemctl เพื่อสั่งเปิด-ปิดบริการต่างๆ เช่น Nginx หรือ SSH',
        codeSnippet: {
          windows: 'sudo apt install -y curl git htop nginx\nsudo systemctl status nginx',
          macos: 'sudo apt install -y curl git htop nginx\nsudo systemctl status nginx',
        },
      },
    ],
    commands: [
      {
        id: 'ub-apt',
        label: 'อัปเดตระบบและแพ็กเกจทั้งหมด (APT)',
        description: 'ดึงรายการแพ็กเกจล่าสุดและอัปเกรดซอฟต์แวร์ในเครื่อง',
        group: 'cli',
        command: {
          windows: 'sudo apt update && sudo apt upgrade -y',
          macos: 'sudo apt update && sudo apt upgrade -y',
        },
      },
      {
        id: 'ub-chmod',
        label: 'กำหนดสิทธิ์ไฟล์ (chmod / chown)',
        description: 'อนุญาตให้รันไฟล์สคริปต์ (755) หรือกำหนดสิทธิ์เจ้าของไฟล์',
        group: 'cli',
        command: {
          windows: 'chmod 755 script.sh && ls -l script.sh',
          macos: 'chmod 755 script.sh && ls -l script.sh',
        },
      },
      {
        id: 'ub-systemctl',
        label: 'ตรวจสอบและรีสตาร์ท Service (systemd)',
        description: 'เช็กสถานะหรือรีสตาร์ทบริการเช่น nginx, ssh, mysql',
        group: 'cli',
        command: {
          windows: 'sudo systemctl status ssh && sudo systemctl restart ssh',
          macos: 'sudo systemctl status ssh && sudo systemctl restart ssh',
        },
      },
      {
        id: 'ub-term',
        label: 'คีย์ลัดเปิด Terminal บน Ubuntu Desktop',
        description: 'เปิดหน้าต่าง Bash Terminal จากหน้าจอใดก็ได้',
        group: 'shortcut',
        command: { windows: 'Ctrl + Alt + T', macos: 'Ctrl + Alt + T' },
      },
    ],
  },
  {
    id: 'linux-mint',
    name: 'Linux Mint',
    developer: 'Linux Mint Team',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรี 100% / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'ระบบปฏิบัติการ Linux หน้าตาคุ้นเคยเหมือน Windows ใช้งานง่าย กินแรมน้อย เหมาะมากสำหรับมือใหม่และชุบชีวิตโน้ตบุ๊กเก่า',
    overview:
      'Linux Mint (รุ่น Cinnamon / XFCE) พัฒนาบนพื้นฐานของ Ubuntu LTS แต่ปรับหน้าตา Taskbar และ Start Menu ให้คุ้นเคยเหมือน Windows มากที่สุด กินทรัพยากรน้อย ไม่บังคับใช้ Snap และมาพร้อมเครื่องมือจัดการอัปเดต (Update Manager) กับ Timeshift Backup ในตัว',
    studentUseCases: [
      'เริ่มต้นย้ายมาใช้งาน Linux ได้อย่างราบรื่นด้วยหน้าตาแบบ Windows ที่ไม่ต้องปรับตัวเยอะ',
      'ชุบชีวิตโน้ตบุ๊กหรือคอมพิวเตอร์สเปกประหยัดให้กลับมาลื่นไหลสำหรับเขียนโค้ดและเรียนออนไลน์',
      'ฝึกใช้คำสั่ง APT และ Linux Administration แบบเดียวกับ Ubuntu/Debian ใน VirtualBox หรือเครื่องจริง',
    ],
    recommendedAddons: [
      { name: 'Rufus / balenaEtcher', detail: 'ใช้สร้าง Live USB Bootable Drive เพื่อทดลองเล่นหรือติดตั้งลงเครื่องจริง' },
      { name: 'Timeshift (ติดมากับ Linux Mint)', detail: 'สร้างจุดสำรองระบบ (System Snapshot) คล้าย System Restore ย้อนกลับได้ทันทีเมื่อตั้งค่าผิดพลาด' },
    ],
    accentColor: '#87CF3E',
    iconKey: 'linuxmint',
    docsUrl: 'https://linuxmint-installation-guide.readthedocs.io/en/latest/',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://linuxmint.com/download.php',
        installerLabel: 'Linux Mint 22 Cinnamon Edition ISO (64-bit)',
        fileSize: '2.9 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://linuxmint.com/download.php"',
        requirements: 'CPU 64-bit · RAM 2 GB+ (แนะนำ 4 GB+) · พื้นที่ 20 GB+ · USB 4–8 GB+',
        architectureNote: 'ไฟล์ ISO ขนาดกะทัดรัดเพียง ~2.9 GB แนะนำรุ่น Cinnamon สำหรับเครื่องทั่วไป หรือ XFCE สำหรับเครื่องเก่ามาก',
      },
      macos: {
        url: 'https://linuxmint.com/download.php',
        installerLabel: 'Linux Mint 22 ISO (x86_64)',
        fileSize: '2.9 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://linuxmint.com/download.php"',
        requirements: 'macOS + balenaEtcher (สร้าง USB ลงเครื่อง PC) หรือ VirtualBox (Intel)',
        architectureNote: 'Linux Mint เป็นไฟล์ ISO แบบ x86_64 ใช้ balenaEtcher เขียนลง USB เพื่อนำไปลงเครื่อง PC หรือรันบน Intel VM',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '12–15 นาที',
        prerequisites: ['แฟลชไดรฟ์ 8 GB+ สำหรับสร้าง Live USB ด้วย Rufus หรือ VirtualBox สำหรับทำ VM'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลด Linux Mint Cinnamon ISO จากเว็บทางการ',
            detail: 'เปิดเว็บ linuxmint.com/download.php > เลือก Cinnamon Edition > เลือก Mirror ที่ใกล้ประเทศไทยเพื่อความเร็วสูงสุด',
          },
          {
            title: 'ขั้นตอนที่ 2: เขียนไฟล์ ISO ลงแฟลชไดรฟ์ด้วย Rufus หรือแนบใน VirtualBox',
            detail: 'เปิด Rufus เลือกไฟล์ Linux Mint ISO ตั้ง Partition = GPT แล้วกด START จากนั้นบูตเข้า Live Desktop แล้วดับเบิลคลิกไอคอน "Install Linux Mint"',
          },
          {
            title: 'ขั้นตอนที่ 3: อัปเดตระบบและตั้งค่า Timeshift Snapshot',
            detail: 'หลังติดตั้งเสร็จ เปิด Welcome Screen เพื่อตั้งค่า Timeshift สำรองระบบและอัปเดตแพ็กเกจด้วย APT',
            command: 'sudo apt update && sudo apt upgrade -y',
          },
        ],
        verifyCommand: 'cat /etc/linuxmint/info',
        verifyExpected: 'แสดง RELEASE และ CODENAME ของ Linux Mint',
      },
      macos: {
        estimatedTime: '15 นาที',
        prerequisites: ['ติดตั้ง balenaEtcher หรือ VirtualBox (Intel)'],
        steps: [
          {
            title: 'แฟลช Linux Mint ISO ลง USB ด้วย balenaEtcher',
            detail: 'ดาวน์โหลดไฟล์ ISO จาก linuxmint.com/download.php แล้วใช้ balenaEtcher เขียนลงแฟลชไดรฟ์เพื่อนำไปบูตลงเครื่องแล็บ',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ติดตั้งโปรแกรมผ่าน Software Manager หรือคำสั่ง APT',
        description: 'Linux Mint มีคลังโปรแกรม Software Manager ที่รองรับทั้งแพ็กเกจ APT และ Flatpak หรือจะลงผ่าน Terminal ด้วย apt ก็ได้',
        codeSnippet: {
          windows: 'sudo apt install -y git curl build-essential neovim',
          macos: 'sudo apt install -y git curl build-essential neovim',
        },
      },
    ],
    commands: [
      {
        id: 'mint-apt',
        label: 'อัปเดตระบบ Linux Mint ทั้งหมด (APT)',
        description: 'อัปเดตรายการและแพ็กเกจทั้งหมดในเครื่อง',
        group: 'cli',
        command: {
          windows: 'sudo apt update && sudo apt upgrade -y',
          macos: 'sudo apt update && sudo apt upgrade -y',
        },
      },
      {
        id: 'mint-info',
        label: 'ดูเวอร์ชันและรุ่นย่อยของ Linux Mint',
        description: 'แสดงรายละเอียดรุ่น, Desktop Environment และรหัสเวอร์ชัน',
        group: 'cli',
        command: {
          windows: 'cat /etc/linuxmint/info',
          macos: 'cat /etc/linuxmint/info',
        },
      },
      {
        id: 'mint-term',
        label: 'คีย์ลัดเปิด Terminal บน Linux Mint',
        description: 'เปิดหน้าต่าง Terminal ทันทีจากหน้าจอ Desktop',
        group: 'shortcut',
        command: { windows: 'Ctrl + Alt + T', macos: 'Ctrl + Alt + T' },
      },
    ],
  },
  {
    id: 'fedora',
    name: 'Fedora Workstation',
    developer: 'Fedora Project',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรี 100% / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'Linux สายนักพัฒนาและ DevOps ตระกูล Red Hat แพ็กเกจภาษาและ Kernel สดใหม่ เสถียรสูง พร้อม Podman และ SELinux ในตัว',
    overview:
      'Fedora Workstation คือ Linux ยอดนิยมสำหรับนักพัฒนาและนักศึกษาสายโปรแกรมมิ่ง (Linus Torvalds ใช้งานจริง) มาพร้อม Kernel และคอมไพเลอร์เวอร์ชันใหม่ล่าสุด เครื่องมือ Container (Podman/Toolbox) และคำสั่งตระกูล Red Hat (dnf, firewalld, SELinux) ซึ่งเป็นมาตรฐานเซิร์ฟเวอร์องค์กร',
    studentUseCases: [
      'ตั้งเครื่องพัฒนาซอฟต์แวร์เต็มรูปแบบด้วยแพ็กเกจ Python, Go, Rust, GCC และ Kernel เวอร์ชันใหม่ล่าสุด',
      'ฝึกใช้งานคำสั่งตระกูล Red Hat (dnf, SELinux, firewalld) เพื่อต่อยอดสู่ RHEL / Rocky Linux ในองค์กร',
      'ใช้ Podman และ Toolbox สร้าง Container แยกสภาพแวดล้อมแต่ละวิชาอย่างปลอดภัยแบบ Rootless',
    ],
    recommendedAddons: [
      { name: 'Rufus / balenaEtcher', detail: 'ใช้เขียนไฟล์ Fedora ISO ลงแฟลชไดรฟ์อย่างถูกต้อง' },
    ],
    accentColor: '#3C6EB4',
    iconKey: 'fedora',
    docsUrl: 'https://docs.fedoraproject.org/en-US/fedora/latest/',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://fedoraproject.org/workstation/download',
        installerLabel: 'Fedora Workstation Official ISO (x86_64)',
        fileSize: '2.3 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://fedoraproject.org/workstation/download"',
        requirements: 'CPU 2 Core 64-bit · RAM 4 GB+ (แนะนำ 8 GB+) · SSD 30 GB+',
        architectureNote: 'ไฟล์ ISO ขนาดกะทัดรัดและทำงานลื่นมากทั้งบนเครื่องจริง (ผ่าน Rufus) และ VirtualBox',
      },
      macos: {
        url: 'https://fedoraproject.org/workstation/download',
        installerLabel: 'Fedora Workstation ISO (aarch64 / x86_64)',
        fileSize: '2.3 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://fedoraproject.org/workstation/download"',
        requirements: 'macOS + UTM (เลือกไฟล์ aarch64 สำหรับ Apple Silicon) หรือ balenaEtcher',
        architectureNote: 'Fedora มีไฟล์ aarch64 อย่างเป็นทางการสำหรับรันแบบ Native เต็มสปีดบน Mac M1–M4 (UTM)',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–20 นาที',
        prerequisites: ['แฟลชไดรฟ์ 8 GB+ สำหรับสร้าง USB Boot ด้วย Rufus หรือติดตั้ง VirtualBox'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลด Fedora Workstation ISO จากเว็บทางการ',
            detail: 'เปิดเว็บ fedoraproject.org/workstation/download แล้วเลือกไฟล์ x86_64 Live ISO',
          },
          {
            title: 'ขั้นตอนที่ 2: เขียนลง USB ด้วย Rufus และติดตั้งลงเครื่อง/VM',
            detail: 'เปิด Rufus เลือกไฟล์ Fedora ISO > Partition = GPT > กด START > บูตจาก USB แล้วกด "Install to Hard Drive"',
          },
          {
            title: 'ขั้นตอนที่ 3: ลงชุดเครื่องมือนักพัฒนาครบเซ็ตด้วย dnf',
            detail: 'หลังติดตั้งเสร็จ เปิด Terminal แล้วอัปเดตระบบพร้อมลงชุด Development Tools',
            command: 'sudo dnf update -y && sudo dnf group install -y development-tools && sudo dnf install -y git neovim tmux podman',
          },
        ],
        verifyCommand: 'cat /etc/os-release && gcc --version',
        verifyExpected: 'แสดง Fedora Linux และเวอร์ชัน GCC ล่าสุดพร้อมใช้งาน',
      },
      macos: {
        estimatedTime: '15 นาที',
        prerequisites: ['ติดตั้ง UTM (Apple Silicon) หรือ balenaEtcher'],
        steps: [
          {
            title: 'ดาวน์โหลด Fedora ARM64 (aarch64) และติดตั้งใน UTM',
            detail: 'เลือกไฟล์ Fedora Workstation aarch64 > สร้าง Linux VM ใน UTM > ติดตั้งชุดพัฒนาด้วย dnf ได้ทันที',
            command: 'sudo dnf update -y && sudo dnf install -y git gcc-c++ neovim tmux podman',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ใช้ Toolbox / Podman แยกสภาพแวดล้อมแต่ละวิชา',
        description: 'Fedora มี Podman และ Toolbox ในตัว ช่วยสร้าง Container แยกเวอร์ชัน Python/Node/C++ ของแต่ละวิชาโดยไม่ทำให้ระบบหลักรก',
        codeSnippet: {
          windows: 'toolbox create dev-env && toolbox enter dev-env',
          macos: 'toolbox create dev-env && toolbox enter dev-env',
        },
      },
      {
        title: 'จัดการ Firewall และพอร์ตสำหรับ Dev Server (firewalld)',
        description: 'ฝึกเปิด-ปิดพอร์ต 3000/8080/80 บน firewalld ซึ่งเป็นทักษะสำคัญของสาย Linux SysAdmin และ DevOps',
        codeSnippet: {
          windows: 'sudo firewall-cmd --add-port=3000/tcp --permanent && sudo firewall-cmd --reload',
          macos: 'sudo firewall-cmd --add-port=3000/tcp --permanent && sudo firewall-cmd --reload',
        },
      },
    ],
    commands: [
      {
        id: 'fed-dnf',
        label: 'อัปเดตระบบและลงแพ็กเกจ (Fedora dnf)',
        description: 'คำสั่งจัดการแพ็กเกจมาตรฐานตระกูล Fedora / RHEL',
        group: 'cli',
        command: {
          windows: 'sudo dnf update -y && sudo dnf install -y git gcc-c++ python3',
          macos: 'sudo dnf update -y && sudo dnf install -y git gcc-c++ python3',
        },
      },
      {
        id: 'fed-podman',
        label: 'รัน Container แบบไม่ต้องใช้ Root (Podman)',
        description: 'ใช้งานคำสั่งเหมือน Docker ทุกประการแต่ปลอดภัยกว่าแบบ Rootless',
        group: 'cli',
        command: {
          windows: 'podman run --rm -it alpine sh',
          macos: 'podman run --rm -it alpine sh',
        },
      },
      {
        id: 'fed-tmux',
        label: 'เปิด Session Terminal หลายหน้าต่าง (tmux)',
        description: 'แบ่งจอและรันงานค้างไว้เบื้องหลังสำหรับสาย Linux Developer',
        group: 'cli',
        command: {
          windows: 'tmux new -s dev',
          macos: 'tmux new -s dev',
        },
      },
    ],
  },
  {
    id: 'arch-linux',
    name: 'Arch Linux',
    developer: 'Arch Linux',
    category: 'os-boot',
    categoryLabel: 'ระบบปฏิบัติการ & Boot',
    license: 'ฟรี 100% / Open Source',
    installComplexity: 'complex',
    shortDesc: 'Linux แบบ Rolling Release น้ำหนักเบา ปรับแต่งได้ทุกชิ้นส่วน เหมาะสำหรับฝึกเข้าใจโครงสร้าง Linux เชิงลึกด้วย pacman และ Arch Wiki',
    overview:
      'Arch Linux เป็น Linux ที่ยึดหลักเรียบง่ายและให้ผู้ใช้ควบคุมทุกอย่างตั้งแต่ Bootloader, Kernel, Network ไปจนถึง Desktop Environment (GNOME, KDE, Hyprland) พร้อมตัวจัดการแพ็กเกจ pacman ที่เร็วมากและคู่มือ Arch Wiki ที่ละเอียดที่สุดในโลก Linux ปัจจุบันมีสคริปต์ archinstall ในตัว ISO ช่วยติดตั้งง่ายขึ้นมาก',
    studentUseCases: [
      'ฝึกเข้าใจการทำงานของ Linux ตั้งแต่ระดับ Partition, Bootloader (GRUB/systemd-boot), systemd และ Display Server',
      'ปรับแต่งสภาพแวดล้อมเขียนโค้ด (Hyprland / i3 / KDE / Neovim) แบบน้ำหนักเบาและใช้แพ็กเกจใหม่ล่าสุดตลอดเวลา',
      'เรียนรู้การแก้ปัญหาและอ่านเอกสารทางเทคนิคจาก Arch Wiki ซึ่งเป็นคลังความรู้ Linux ระดับมาตรฐาน',
    ],
    recommendedAddons: [
      { name: 'Rufus / balenaEtcher', detail: 'ใช้เขียนไฟล์ Arch Linux ISO (~1.1 GB) ลงแฟลชไดรฟ์เพื่อบูตติดตั้ง' },
      { name: 'Oracle VirtualBox', detail: 'แนะนำลองติดตั้ง Arch Linux ใน VirtualBox ก่อนลงเครื่องจริงเพื่อฝึกขั้นตอนได้อย่างปลอดภัย' },
    ],
    accentColor: '#1793D1',
    iconKey: 'archlinux',
    docsUrl: 'https://wiki.archlinux.org/title/Installation_guide',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://archlinux.org/download/',
        installerLabel: 'Arch Linux Official Monthly ISO (x86_64)',
        fileSize: '1.1 GB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://archlinux.org/download/"',
        requirements: 'CPU x86_64 · RAM 2 GB+ (แนะนำ 4 GB+) · พื้นที่ 20 GB+ · เชื่อมต่ออินเทอร์เน็ตระหว่างติดตั้ง',
        architectureNote: 'ไฟล์ ISO มีขนาดเพียง ~1.1 GB มีคำสั่ง archinstall มาในตัว ช่วยติดตั้งแบบมีเมนูทีละขั้นตอนได้ง่าย',
      },
      macos: {
        url: 'https://archlinux.org/download/',
        installerLabel: 'Arch Linux Official ISO (x86_64)',
        fileSize: '1.1 GB',
        packageManager: 'brew',
        cliCommand: 'open "https://archlinux.org/download/"',
        requirements: 'macOS + balenaEtcher หรือ VirtualBox (Intel) / UTM',
        architectureNote: 'ใช้ balenaEtcher แฟลชลง USB หรือทดสอบติดตั้งใน VM (แนะนำเปิดโหมด UEFI ในการตั้งค่า VM)',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–25 นาที',
        prerequisites: [
          'ติดตั้ง VirtualBox (แนะนำสำหรับมือใหม่) หรือเตรียมแฟลชไดรฟ์ 4 GB+ เขียนด้วย Rufus',
          'ต้องมีการเชื่อมต่ออินเทอร์เน็ตระหว่างติดตั้งเพื่อดึงแพ็กเกจจาก Mirror',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลด Arch Linux ISO ล่าสุด',
            detail: 'เปิดเว็บ archlinux.org/download แล้วเลือก Mirror ในประเทศไทยหรือเอเชียเพื่อดาวน์โหลดไฟล์ .iso ประจำเดือนล่าสุด',
          },
          {
            title: 'ขั้นตอนที่ 2: บูตเข้าหน้าต่าง Live CLI และตรวจสอบอินเทอร์เน็ต',
            detail: 'หากใช้สาย LAN/VM จะเชื่อมเน็ตให้อัตโนมัติ (ทดสอบด้วย ping -c 3 archlinux.org) หากใช้ Wi-Fi ให้เชื่อมต่อผ่านคำสั่ง iwctl',
            command: 'ping -c 3 archlinux.org',
          },
          {
            title: 'ขั้นตอนที่ 3: รันตัวช่วยติดตั้ง archinstall',
            detail: 'พิมพ์ archinstall เพื่อเปิดเมนูเลือกดิสก์, Bootloader, ชื่อผู้ใช้, Desktop (GNOME/KDE/Hyprland) และแพ็กเกจพื้นฐาน (git, base-devel, neovim) แล้วกด Install',
            command: 'archinstall',
            warning: 'หากติดตั้งบนเครื่องจริง ให้ตรวจสอบชื่อดิสก์ (/dev/nvme0n1 หรือ /dev/sda) ให้รอบคอบก่อนยืนยันแบ่งพาร์ทิชัน',
          },
        ],
        verifyCommand: 'cat /etc/os-release && pacman --version',
        verifyExpected: 'แสดง Arch Linux และเวอร์ชัน Pacman',
      },
      macos: {
        estimatedTime: '20 นาที',
        prerequisites: ['ติดตั้ง balenaEtcher หรือ VirtualBox (Intel) / UTM'],
        steps: [
          {
            title: 'สร้าง USB ด้วย balenaEtcher หรือติดตั้งใน VM ด้วย archinstall',
            detail: 'ดาวน์โหลด ISO จาก archlinux.org/download > บูตเข้า Live Environment > รันคำสั่ง archinstall เพื่อเลือกชุด Desktop และแพ็กเกจพัฒนา',
            command: 'archinstall',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'อัปเดตระบบและลงเครื่องมือเขียนโค้ดด้วย pacman',
        description: 'Arch Linux ใช้ pacman เป็นตัวจัดการแพ็กเกจที่รวดเร็วมาก คำสั่ง -Syu ใช้ซิงก์ฐานข้อมูลและอัปเดตทั้งระบบ',
        codeSnippet: {
          windows: 'sudo pacman -Syu && sudo pacman -S git base-devel neovim python nodejs',
          macos: 'sudo pacman -Syu && sudo pacman -S git base-devel neovim python nodejs',
        },
      },
    ],
    commands: [
      {
        id: 'arch-pacman',
        label: 'อัปเดตระบบทั้งหมด (pacman -Syu)',
        description: 'ซิงก์คลังแพ็กเกจและอัปเกรดซอฟต์แวร์ทั้งระบบแบบ Rolling Release',
        group: 'cli',
        command: {
          windows: 'sudo pacman -Syu',
          macos: 'sudo pacman -Syu',
        },
      },
      {
        id: 'arch-install-pkg',
        label: 'ติดตั้งแพ็กเกจใหม่ด้วย pacman -S',
        description: 'ติดตั้งเครื่องมือพัฒนาพื้นฐานบน Arch Linux',
        group: 'cli',
        command: {
          windows: 'sudo pacman -S git base-devel neovim tmux',
          macos: 'sudo pacman -S git base-devel neovim tmux',
        },
      },
      {
        id: 'arch-search',
        label: 'ค้นหาแพ็กเกจในคลัง Arch (pacman -Ss)',
        description: 'ค้นหาชื่อแพ็กเกจและคำอธิบายจากคลังทางการ',
        group: 'cli',
        command: {
          windows: 'pacman -Ss docker',
          macos: 'pacman -Ss docker',
        },
      },
      {
        id: 'arch-guided',
        label: 'เปิดเมนูติดตั้งอัตโนมัติใน Live ISO (archinstall)',
        description: 'ตัวช่วยติดตั้ง Arch Linux แบบโต้ตอบทีละขั้นตอน',
        group: 'cli',
        command: {
          windows: 'archinstall',
          macos: 'archinstall',
        },
      },
    ],
  },
];
