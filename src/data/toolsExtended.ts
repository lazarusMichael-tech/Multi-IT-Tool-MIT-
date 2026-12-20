import type { ITTool } from '../types/toolkit';

export const EXTENDED_TOOLS: ITTool[] = [
  // =========================================================================
  // 4. NETWORK & CYBERSECURITY (6 tools)
  // =========================================================================
  {
    id: 'wireshark',
    name: 'Wireshark',
    developer: 'Wireshark Foundation',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'เครื่องมือดักจับและวิเคราะห์แพ็กเก็ตเครือข่ายอันดับหนึ่งสำหรับวิชา Computer Networks',
    overview:
      'Wireshark คือ Network Protocol Analyzer ที่นักเรียน IT ใช้เรียนวิชา Computer Networks และ Cybersecurity มองเห็นขั้นตอน TCP 3-Way Handshake, DNS, HTTP และ ARP ได้ถึงระดับไบต์ แต่ต้องติดตั้งไดรเวอร์ดักจับแพ็กเก็ต (Npcap บน Windows / ChmodBPF บน macOS) ให้ถูกต้องจึงจะเห็นการ์ดแลนและ Wi-Fi',
    studentUseCases: [
      'วิเคราะห์ขั้นตอน TCP 3-Way Handshake (SYN, SYN-ACK, ACK) ในแล็บเครือข่าย',
      'กรองดูแพ็กเก็ต HTTP, DNS, ICMP (Ping) และตรวจสอบโครงสร้าง IP Header',
      'เปิดไฟล์ .pcap เพื่อทำโจทย์ CTF หรือวิเคราะห์ทราฟฟิกผิดปกติ',
    ],
    recommendedAddons: [
      { name: 'Npcap (Windows)', detail: 'ไดรเวอร์ดักจับแพ็กเก็ตที่ต้องติ๊กติดตั้งระหว่างลง Wireshark' },
      { name: 'ChmodBPF (macOS)', detail: 'แพ็กเกจตั้งสิทธิ์ดักจับแพ็กเก็ตบน macOS โดยไม่ต้องรันด้วย sudo' },
    ],
    accentColor: '#1679A7',
    iconKey: 'wireshark',
    docsUrl: 'https://www.wireshark.org/docs/',
    downloads: {
      windows: {
        url: 'https://www.wireshark.org/download.html',
        installerLabel: 'Windows x64 Installer (.exe)',
        fileSize: '86 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id WiresharkFoundation.Wireshark',
        requirements: 'Windows 10 / 11 (64-bit) พร้อมสิทธิ์ Admin เพื่อติดตั้ง Npcap',
        architectureNote: 'ต้องอนุญาตให้ติดตั้ง Npcap ระหว่างขั้นตอนติดตั้งมิฉะนั้นจะไม่เห็น Wi-Fi/Ethernet',
      },
      macos: {
        url: 'https://www.wireshark.org/download.html',
        installerLabel: 'macOS Arm64 / Intel (.dmg)',
        fileSize: '79 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask wireshark',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ต้องติดตั้ง Install ChmodBPF.pkg เพิ่มเพื่อให้ผู้ใช้ทั่วไปดักจับแพ็กเก็ตได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '6–10 นาที',
        prerequisites: ['สิทธิ์ Administrator บน Windows'],
        steps: [
          { title: 'ขั้นตอนที่ 1: รันตัวติดตั้ง Wireshark (.exe)', detail: 'กด Next ไปเรื่อยๆ จนถึงหน้า Install Npcap ให้ติ๊กถูกช่อง "Install Npcap" ไว้เสมอ', command: 'winget install -e --id WiresharkFoundation.Wireshark' },
          { title: 'ขั้นตอนที่ 2: ตั้งค่าหน้าต่างติดตั้ง Npcap (สำคัญมาก)', detail: 'เมื่อหน้าต่าง Npcap Setup เด้งขึ้น ให้ติ๊ก "Support raw 802.11 traffic" (หากต้องการดู Wi-Fi) และ "Install Npcap in WinPcap API-compatible Mode" แล้วกด Install', warning: 'หากกด Cancel หน้าต่าง Npcap โปรแกรม Wireshark จะไม่พบ Network Interface ใดเลย' },
          { title: 'ขั้นตอนที่ 3: เปิด Wireshark และตรวจสอบกราฟ Interface', detail: 'เปิดโปรแกรม หากเห็นเส้นกราฟสีดำขยับที่ Wi-Fi หรือ Ethernet แปลว่าดักจับแพ็กเก็ตได้สมบูรณ์' },
        ],
        verifyCommand: '"C:\\Program Files\\Wireshark\\tshark.exe" -D',
        verifyExpected: 'แสดงรายการ Network Interfaces เช่น Wi-Fi, Ethernet',
        troubleshooting: [
          { problem: 'เปิด Wireshark แล้วไม่เห็น Wi-Fi / Ethernet ว่างเปล่า', solution: 'ดาวน์โหลดและติดตั้ง Npcap ใหม่จาก npcap.com แล้วรีสตาร์ตเครื่อง 1 ครั้ง' },
        ],
      },
      macos: {
        estimatedTime: '6–10 นาที',
        prerequisites: ['รหัสผ่าน Admin ของเครื่อง Mac'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Wireshark พร้อม ChmodBPF', detail: 'หากติดตั้งด้วย Homebrew จะลง ChmodBPF ให้อัตโนมัติ แต่หากโหลดไฟล์ .dmg ให้ลาก Wireshark เข้า Applications แล้วดับเบิลคลิกไฟล์ "Install ChmodBPF.pkg" ที่อยู่ในไฟล์ .dmg ด้วย', command: 'brew install --cask wireshark' },
          { title: 'ขั้นตอนที่ 2: รีสตาร์ตหรือ Log out / Log in ใหม่', detail: 'เพื่อให้สิทธิ์กลุ่ม access_bpf มีผลกับบัญชีผู้ใช้ปัจจุบัน' },
          { title: 'ขั้นตอนที่ 3: ทดสอบจับแพ็กเก็ตบน en0 (Wi-Fi)', detail: 'เปิด Wireshark แล้วดับเบิลคลิกที่ Wi-Fi: en0 เพื่อเริ่มจับแพ็กเก็ต' },
        ],
        verifyCommand: 'ls -l /dev/bpf0',
        verifyExpected: 'แสดงสิทธิ์ crw-rw---- ที่กลุ่ม access_bpf อ่านได้',
        troubleshooting: [
          { problem: 'ขึ้น "You don\'t have permission to capture on that device"', solution: 'เปิดไฟล์ .dmg ของ Wireshark แล้วดับเบิลคลิกติดตั้ง Install ChmodBPF.pkg หรือรัน brew install --cask wireshark-chmodbpf จากนั้น Log out แล้วเข้าใหม่' },
        ],
      },
    },
    guideSteps: [
      { title: 'ใช้ Display Filter กรองเฉพาะโปรโตคอลที่สนใจ', description: 'พิมพ์เงื่อนไขในช่อง Filter ด้านบนเช่น http || dns แล้วกด Enter (แถบสีเขียวแปลว่าพิมพ์ถูก)' },
      { title: 'อ่านบทสนทนาด้วย Follow TCP Stream', description: 'คลิกขวาที่แพ็กเก็ต HTTP/TCP แล้วเลือก Follow > TCP Stream เพื่อดูข้อมูลที่รวมกันแล้วอ่านเข้าใจง่าย' },
    ],
    commands: [
      { id: 'ws-ip', label: 'กรองตามหมายเลข IP', description: 'แสดงเฉพาะแพ็กเก็ตที่สื่อสารกับ IP ที่ระบุ', group: 'config', command: { windows: 'ip.addr == 192.168.1.1', macos: 'ip.addr == 192.168.1.1' } },
      { id: 'ws-http', label: 'กรองเฉพาะ HTTP และ DNS', description: 'ดูการแปลงชื่อโดเมนและทราฟฟิกเว็บพร้อมกัน', group: 'config', command: { windows: 'http || dns', macos: 'http || dns' } },
      { id: 'ws-port', label: 'กรองตามพอร์ต TCP', description: 'ดูเฉพาะทราฟฟิกพอร์ต 443 หรือ 80', group: 'config', command: { windows: 'tcp.port == 443', macos: 'tcp.port == 443' } },
      { id: 'ws-syn', label: 'กรองเฉพาะแพ็กเก็ต TCP SYN', description: 'ตรวจจับจุดเริ่ม 3-Way Handshake', group: 'config', command: { windows: 'tcp.flags.syn == 1 && tcp.flags.ack == 0', macos: 'tcp.flags.syn == 1 && tcp.flags.ack == 0' } },
    ],
  },
  {
    id: 'nmap',
    name: 'Nmap',
    developer: 'Gordon Lyon (Insecure.org)',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'เครื่องมือสแกนพอร์ตและสำรวจอุปกรณ์ในเครือข่ายสำหรับห้องแล็บ Cybersecurity',
    overview:
      'Nmap (Network Mapper) คือเครื่องมือบรรทัดคำสั่งมาตรฐานสำหรับสำรวจอุปกรณ์ที่เชื่อมต่ออยู่ในวงแลน ตรวจสอบพอร์ตที่เปิดอยู่ และระบุเวอร์ชันของบริการเครือข่าย ใช้ในวิชา Network Security และ Ethical Hacking Lab',
    studentUseCases: [
      'ตรวจสอบว่าพอร์ตของเซิร์ฟเวอร์ที่ตั้งเอง (80, 443, 22, 3306) เปิดรับการเชื่อมต่อถูกต้อง',
      'ค้นหาหมายเลข IP ของอุปกรณ์ในวงแล็บ เช่น Raspberry Pi หรือ Virtual Machine',
      'ฝึกปฏิบัติการสแกนบนเครื่องจำลองที่ได้รับอนุญาต (Metasploitable / TryHackMe)',
    ],
    recommendedAddons: [
      { name: 'Zenmap', detail: 'หน้าตา GUI สำหรับผู้เริ่มต้นใช้งาน Nmap' },
    ],
    accentColor: '#1D4ED8',
    iconKey: 'nmap',
    docsUrl: 'https://nmap.org/book/man.html',
    downloads: {
      windows: {
        url: 'https://nmap.org/download.html#windows',
        installerLabel: 'Windows Installer + Zenmap (.exe)',
        fileSize: '29 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Insecure.Nmap',
        requirements: 'Windows 10 / 11 (พร้อม Npcap)',
        architectureNote: 'ควรสแกนเฉพาะเครื่องของตนเองหรือห้องแล็บที่ได้รับอนุญาตเท่านั้น',
      },
      macos: {
        url: 'https://nmap.org/download.html#macosx',
        installerLabel: 'macOS Installer (.dmg)',
        fileSize: '36 MB',
        packageManager: 'brew',
        cliCommand: 'brew install nmap',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'โหมดสแกนขั้นสูง (-sS, -O) ต้องใช้คำสั่ง sudo นำหน้า',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '4–6 นาที',
        prerequisites: ['สิทธิ์ Admin สำหรับลง Npcap'],
        steps: [
          { title: 'ติดตั้ง Nmap และ Npcap', detail: 'รันตัวติดตั้ง .exe หรือ winget และอนุญาตให้ติดตั้ง Npcap ระหว่างขั้นตอน', command: 'winget install -e --id Insecure.Nmap' },
          { title: 'ทดสอบสแกนเครื่องตัวเอง (localhost)', detail: 'เปิด PowerShell ใหม่แล้วรันคำสั่งทดสอบ', command: 'nmap 127.0.0.1' },
        ],
        verifyCommand: 'nmap --version',
        verifyExpected: 'Nmap version 7.9x',
      },
      macos: {
        estimatedTime: '3–5 นาที',
        prerequisites: ['Homebrew'],
        steps: [
          { title: 'ติดตั้ง Nmap ผ่าน Homebrew', detail: 'รันคำสั่งใน Terminal แล้วทดสอบทันที', command: 'brew install nmap' },
        ],
        verifyCommand: 'nmap --version',
        verifyExpected: 'Nmap version 7.9x',
      },
    },
    guideSteps: [
      { title: 'สแกนอย่างปลอดภัยเฉพาะในห้องแล็บ', description: 'เริ่มฝึกกับ 127.0.0.1 หรือเครื่อง VM ในวง Host-Only/NAT ของตัวเองเท่านั้น', tip: 'ห้ามสแกนเว็บไซต์หรือเครือข่ายภายนอกที่ไม่ได้รับอนุญาตเป็นอันขาด' },
    ],
    commands: [
      { id: 'nmap-sn', label: 'ค้นหาเครื่องออนไลน์ในวงแลน', description: 'ตรวจหา IP ที่เปิดอยู่โดยไม่ยิงสแกนพอร์ต', group: 'cli', command: { windows: 'nmap -sn 192.168.1.0/24', macos: 'nmap -sn 192.168.1.0/24' } },
      { id: 'nmap-sv', label: 'สแกนพอร์ตพร้อมระบุเวอร์ชัน Service', description: 'ตรวจสอบพอร์ตยอดนิยม 1,000 พอร์ต', group: 'cli', command: { windows: 'nmap -sV 127.0.0.1', macos: 'nmap -sV 127.0.0.1' } },
      { id: 'nmap-p', label: 'สแกนเฉพาะพอร์ตที่ระบุ', description: 'เช็กพอร์ต SSH, HTTP, HTTPS และ Dev', group: 'cli', command: { windows: 'nmap -p 22,80,443,3000 127.0.0.1', macos: 'nmap -p 22,80,443,3000 127.0.0.1' } },
      { id: 'nmap-f', label: 'สแกนด่วน 100 พอร์ตหลัก', description: 'ดูภาพรวมอย่างรวดเร็ว', group: 'cli', command: { windows: 'nmap -F 127.0.0.1', macos: 'nmap -F 127.0.0.1' } },
    ],
  },
  {
    id: 'burpsuite',
    name: 'Burp Suite Community',
    developer: 'PortSwigger',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรี (Community Edition)',
    installComplexity: 'complex',
    shortDesc: 'เครื่องมือดักจับและแก้ไข HTTP/HTTPS Request สำหรับเรียน Web Security & OWASP Top 10',
    overview:
      'Burp Suite Community คือเครื่องมือหลักในวิชา Web Application Security และ CTF ใช้ดักจับ (Intercept) และแก้ไข HTTP Request/Response ก่อนส่งถึงเซิร์ฟเวอร์ ขั้นตอนสำคัญคือการตั้งค่า Proxy 127.0.0.1:8080 และติดตั้งใบรับรอง PortSwigger CA Certificate เพื่อให้ดักจับเว็บ HTTPS ได้โดยไม่ติดหน้าเตือน SSL',
    studentUseCases: [
      'ฝึกวิเคราะห์ช่องโหว่ OWASP Top 10 (SQLi, XSS, IDOR) บน PortSwigger Web Security Academy หรือ DVWA',
      'ใช้ Repeater ส่งคำขอซ้ำเพื่อทดสอบการทำงานของ API และระบบ Authentication',
      'ใช้ Decoder เข้ารหัส/ถอดรหัส Base64, URL Encode และ JWT',
    ],
    recommendedAddons: [
      { name: 'FoxyProxy (Firefox/Chrome)', detail: 'ส่วนขยายสลับเปิด-ปิด Proxy 127.0.0.1:8080 ได้ในคลิกเดียว' },
    ],
    accentColor: '#FF6633',
    iconKey: 'burpsuite',
    docsUrl: 'https://portswigger.net/burp/documentation/desktop',
    downloads: {
      windows: {
        url: 'https://portswigger.net/burp/releases/community/latest',
        installerLabel: 'Windows x64 Installer (.exe)',
        fileSize: '340 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id PortSwigger.BurpSuite.Community',
        requirements: 'Windows 10 / 11 (64-bit), RAM แนะนำ 8 GB',
        architectureNote: 'มี Embedded Chromium Browser ในตัวที่ตั้งค่า Proxy และ Certificate ให้พร้อมแล้ว',
      },
      macos: {
        url: 'https://portswigger.net/burp/releases/community/latest',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '355 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask burp-suite',
        requirements: 'macOS 12 ขึ้นไป, RAM แนะนำ 8 GB',
        architectureNote: 'หากต้องการใช้กับ Firefox/Chrome ภายนอก ต้องติดตั้ง PortSwigger CA Certificate เพิ่ม',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'RAM อย่างน้อย 8 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Burp Suite Community', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget เมื่อเปิดแอปเลือก Temporary project > Use Burp defaults > Start Burp', command: 'winget install -e --id PortSwigger.BurpSuite.Community' },
          { title: 'ขั้นตอนที่ 2 (วิธีเร็วที่สุด): ใช้เบราว์เซอร์ในตัว Burp', detail: 'ไปที่แท็บ Proxy > Intercept > กดปุ่ม "Open browser" จะเปิด Chromium ที่เชื่อม Proxy และใบรับรอง HTTPS พร้อมดักจับทันทีโดยไม่ต้องตั้งค่าเพิ่ม' },
          { title: 'ขั้นตอนที่ 3 (กรณีใช้กับ Firefox ภายนอก): ตั้งค่า Proxy 127.0.0.1:8080', detail: 'ลงส่วนขยาย FoxyProxy บน Firefox > เพิ่ม Proxy แบบ HTTP Host 127.0.0.1 Port 8080 แล้วเปิดใช้งาน' },
          { title: 'ขั้นตอนที่ 4: ดาวน์โหลดและติดตั้ง PortSwigger CA Certificate', detail: 'ขณะเปิด Proxy ให้เข้าเว็บ http://burpsuite > คลิกมุมขวาบน "CA Certificate" เพื่อโหลดไฟล์ cacert.der จากนั้นใน Firefox ไปที่ Settings > Privacy & Security > View Certificates > Authorities > Import ไฟล์ cacert.der แล้วติ๊ก "Trust this CA to identify websites"', warning: 'หากไม่ Import CA Certificate เว็บ HTTPS ทั้งหมดจะขึ้นเตือน Potential Security Risk' },
        ],
        troubleshooting: [
          { problem: 'เปิดเว็บแล้วหมุนค้างไม่โหลดสักที', solution: 'ตรวจสอบแท็บ Proxy > Intercept ว่าปุ่ม Intercept is on ค้างอยู่หรือไม่ ให้กดเปลี่ยนเป็น Intercept is off เพื่อให้ทราฟฟิกวิ่งผ่านปกติ หรือกดปุ่ม Forward' },
          { problem: 'พอร์ต 8080 ชนกับโปรแกรมอื่น', solution: 'ไปที่ Proxy > Proxy settings > แก้ Listener เป็นพอร์ต 8081 แล้วปรับ FoxyProxy ให้ตรงกัน' },
        ],
      },
      macos: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'RAM อย่างน้อย 8 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Burp Suite Community', detail: 'ติดตั้งผ่าน Homebrew หรือไฟล์ .dmg', command: 'brew install --cask burp-suite' },
          { title: 'ขั้นตอนที่ 2: ทดสอบดักจับด้วย Embedded Browser', detail: 'เปิด Burp > Temporary project > แท็บ Proxy > Intercept > กดปุ่ม "Open browser" (วิธีนี้สะดวกที่สุดสำหรับแล็บในห้องเรียน)' },
          { title: 'ขั้นตอนที่ 3 (หากใช้กับ Firefox/Safari ภายนอก): นำเข้า CA Certificate', detail: 'ตั้ง Proxy 127.0.0.1:8080 > โหลดไฟล์จาก http://burpsuite > นำเข้าใน Firefox Authorities หรือดับเบิลคลิกเข้า Keychain Access ของ macOS แล้วตั้งค่า Trust เป็น Always Trust' },
        ],
      },
    },
    guideSteps: [
      { title: 'ส่ง Request ไปทดสอบซ้ำใน Repeater', description: 'คลิกขวาที่ Request ในหน้า HTTP History แล้วเลือก Send to Repeater เพื่อแก้พารามิเตอร์แล้วกด Send ดูผลตอบกลับซ้ำๆ ได้ทันที' },
    ],
    commands: [
      { id: 'bp-repeater', label: 'ส่ง Request ไปหน้า Repeater', description: 'คัดลอก HTTP Request ไปแก้ไขและส่งซ้ำ', group: 'shortcut', command: { windows: 'Ctrl + R', macos: 'Cmd + R' } },
      { id: 'bp-forward', label: 'ส่งต่อ Request ที่ดักไว้ (Forward)', description: 'ปล่อยแพ็กเก็ตที่ถูก Intercept ผ่านไป', group: 'shortcut', command: { windows: 'Ctrl + F', macos: 'Cmd + F' } },
      { id: 'bp-proxy', label: 'ค่า Proxy มาตรฐานของ Burp', description: 'IP และพอร์ตสำหรับตั้งในเบราว์เซอร์หรือ FoxyProxy', group: 'config', command: { windows: '127.0.0.1:8080 (โหลด Cert ที่ http://burpsuite)', macos: '127.0.0.1:8080 (โหลด Cert ที่ http://burpsuite)' } },
    ],
  },
  {
    id: 'termius',
    name: 'Termius (SSH Client)',
    developer: 'Termius Corp',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรีสำหรับนักศึกษา (GitHub Student Pack)',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมเชื่อมต่อ SSH และ SFTP หน้าตาสวยงาม บันทึกรายชื่อเซิร์ฟเวอร์และคีย์ได้ง่าย',
    overview:
      'Termius เป็น SSH และ SFTP Client สมัยใหม่ รองรับทั้ง Windows และ macOS ช่วยจัดการรายชื่อ Linux Server, Raspberry Pi หรือ Cloud VM พร้อมหน้าโอนย้ายไฟล์ SFTP แบบลากวางสองฝั่ง',
    studentUseCases: [
      'เชื่อมต่อ Linux Server และ Cloud VM ในวิชา Operating Systems และ Cloud Computing',
      'อัปโหลด/ดาวน์โหลดไฟล์ขึ้นเซิร์ฟเวอร์ผ่าน SFTP แบบลากวาง',
      'เก็บ Snippet คำสั่ง Linux และ SSH Key ไว้อย่างเป็นระเบียบ',
    ],
    recommendedAddons: [
      { name: 'GitHub Student Developer Pack', detail: 'รับ Termius Pro ฟรีตลอดช่วงเรียนด้วยอีเมลสถาบัน' },
    ],
    accentColor: '#1E293B',
    iconKey: 'termius',
    docsUrl: 'https://termius.com/documentation',
    downloads: {
      windows: {
        url: 'https://autoupdate.termius.com/windows/Termius.exe',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '128 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Termius.Termius',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ใช้งานร่วมกับ OpenSSH ของ Windows ได้สมบูรณ์',
      },
      macos: {
        url: 'https://autoupdate.termius.com/mac-arm64/Termius.dmg',
        installerLabel: 'macOS Installer (.dmg)',
        fileSize: '132 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask termius',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ซิงก์รายชื่อ Host ระหว่าง Windows และ macOS ได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['Windows 10/11 64-bit'],
        steps: [
          { title: 'ติดตั้ง Termius', detail: 'รันไฟล์ .exe หรือใช้ winget แล้วสร้าง Host แรกได้ทันที', command: 'winget install -e --id Termius.Termius' },
        ],
      },
      macos: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งเข้า Applications แล้วเปิดเชื่อมต่อ SSH ได้ทันที', command: 'brew install --cask termius' },
        ],
      },
    },
    guideSteps: [
      { title: 'สร้าง SSH Key แบบ Ed25519', description: 'สร้างคู่กุญแจเพื่อล็อกอินเซิร์ฟเวอร์อย่างปลอดภัยโดยไม่ต้องพิมพ์รหัสผ่าน', codeSnippet: { windows: 'ssh-keygen -t ed25519 -C "student@mit"', macos: 'ssh-keygen -t ed25519 -C "student@mit"' } },
    ],
    commands: [
      { id: 'ssh-conn', label: 'เชื่อมต่อ SSH พื้นฐาน', description: 'ล็อกอินเข้าเครื่อง Linux ด้วยชื่อผู้ใช้และ IP', group: 'cli', command: { windows: 'ssh ubuntu@192.168.1.50', macos: 'ssh ubuntu@192.168.1.50' } },
      { id: 'ssh-pem', label: 'เชื่อมต่อด้วยไฟล์ Key (.pem)', description: 'ใช้เชื่อมต่อ Cloud VM เช่น AWS EC2', group: 'cli', command: { windows: 'ssh -i key.pem ubuntu@server-ip', macos: 'chmod 400 key.pem && ssh -i key.pem ubuntu@server-ip' } },
      { id: 'ssh-scp', label: 'ส่งไฟล์ขึ้นเซิร์ฟเวอร์ด้วย SCP', description: 'คัดลอกไฟล์แบบเข้ารหัสผ่าน SSH', group: 'cli', command: { windows: 'scp app.zip ubuntu@192.168.1.50:/home/ubuntu/', macos: 'scp app.zip ubuntu@192.168.1.50:/home/ubuntu/' } },
      { id: 'ssh-tun', label: 'ทำ Port Forwarding เข้าฐานข้อมูล', description: 'เชื่อมพอร์ต 5432 ระยะไกลมาที่เครื่องเรา', group: 'cli', command: { windows: 'ssh -L 5432:localhost:5432 ubuntu@192.168.1.50', macos: 'ssh -L 5432:localhost:5432 ubuntu@192.168.1.50' } },
    ],
  },
  {
    id: 'filezilla',
    name: 'FileZilla Client',
    developer: 'Tim Kosse',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมรับ-ส่งไฟล์ขึ้น Web Hosting และ Linux Server ผ่าน FTP, FTPS และ SFTP',
    overview:
      'FileZilla Client เป็นโปรแกรมโอนย้ายไฟล์มาตรฐานสำหรับนักเรียน IT ใช้ส่งไฟล์เว็บ HTML/PHP ขึ้นโฮสติ้งของมหาวิทยาลัยหรือส่งงานขึ้นเซิร์ฟเวอร์ผ่านโปรโตคอล SFTP พอร์ต 22 ได้อย่างรวดเร็ว',
    studentUseCases: [
      'อัปโหลดไฟล์เว็บไซต์ขึ้น Hosting ส่งอาจารย์วิชา Web Programming',
      'เชื่อมต่อ SFTP พอร์ต 22 เพื่อดึงและส่งไฟล์บน Linux Server',
    ],
    recommendedAddons: [],
    accentColor: '#BF0000',
    iconKey: 'filezilla',
    docsUrl: 'https://wiki.filezilla-project.org/Documentation',
    downloads: {
      windows: {
        url: 'https://filezilla-project.org/download.php?type=client',
        installerLabel: 'Windows x64 Installer (.exe)',
        fileSize: '12 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id TimKosse.FileZilla.Client',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'แนะนำติดตั้งผ่าน winget เพื่อหลีกเลี่ยงโฆษณาแถมในหน้าตัวติดตั้งบางรุ่น',
      },
      macos: {
        url: 'https://filezilla-project.org/download.php?type=client',
        installerLabel: 'macOS (.tar.bz2)',
        fileSize: '18 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask filezilla',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ติดตั้งผ่าน Homebrew สะดวกและสะอาดที่สุด',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['Windows 10/11'],
        steps: [
          { title: 'ติดตั้งผ่าน winget', detail: 'รันคำสั่ง winget เพื่อติดตั้งแบบสะอาดไม่มีโปรแกรมแถม', command: 'winget install -e --id TimKosse.FileZilla.Client' },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew', detail: 'รันคำสั่งติดตั้งแล้วเปิดแอปจาก Applications', command: 'brew install --cask filezilla' },
        ],
      },
    },
    guideSteps: [
      { title: 'เชื่อมต่อ SFTP อย่างปลอดภัย', description: 'ใส่ Host เป็น sftp://your-server-ip, กรอก Username, Password และ Port 22 แล้วกด Quickconnect' },
    ],
    commands: [
      { id: 'fz-site', label: 'เปิด Site Manager', description: 'บันทึกข้อมูลเซิร์ฟเวอร์ที่เชื่อมต่อบ่อย', group: 'shortcut', command: { windows: 'Ctrl + S', macos: 'Cmd + S' } },
      { id: 'fz-refresh', label: 'รีเฟรชรายการไฟล์', description: 'อัปเดตรายชื่อไฟล์ทั้งสองฝั่ง', group: 'shortcut', command: { windows: 'F5', macos: 'Cmd + R' } },
    ],
  },
  {
    id: 'putty',
    name: 'PuTTY',
    developer: 'Simon Tatham',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'เครื่องมือเชื่อมต่อ SSH, Telnet และ Serial Console (Cisco Switch/Router) น้ำหนักเบา',
    overview:
      'PuTTY เป็นเครื่องมือคลาสสิกที่นักเรียนสาย Network ต้องมี เพราะนอกจากเชื่อมต่อ SSH แล้ว ยังรองรับการต่อสาย Console (Serial / COM Port) เพื่อตั้งค่าอุปกรณ์จริงอย่าง Cisco Router และ Switch ในห้องปฏิบัติการเครือข่าย',
    studentUseCases: [
      'เชื่อมต่อสาย Console (Serial COM Port) ตั้งค่า Cisco Switch และ Router ในแล็บ CCNA',
      'ใช้ PuTTYgen แปลงไฟล์คีย์ .pem เป็น .ppk เพื่อเชื่อมต่อเซิร์ฟเวอร์',
    ],
    recommendedAddons: [],
    accentColor: '#2563EB',
    iconKey: 'putty',
    docsUrl: 'https://www.chiark.greenend.org.uk/~sgtatham/putty/docs.html',
    downloads: {
      windows: {
        url: 'https://www.chiark.greenend.org.uk/~sgtatham/putty/latest.html',
        installerLabel: 'Windows 64-bit MSI (.msi)',
        fileSize: '3.8 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id PuTTY.PuTTY',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'มาพร้อมเครื่องมือ PuTTYgen และ PSCP ในชุดเดียว',
      },
      macos: {
        url: 'https://formulae.brew.sh/formula/putty',
        installerLabel: 'macOS CLI / ใช้คำสั่ง screen สำหรับ Serial',
        fileSize: '4 MB',
        packageManager: 'brew',
        cliCommand: 'brew install putty',
        requirements: 'macOS 12 ขึ้นไป (หรือใช้คำสั่ง screen ในตัว macOS สำหรับสาย Console)',
        architectureNote: 'บน macOS สามารถใช้คำสั่ง screen /dev/tty.usbserial* 9600 ต่อสาย Cisco Console ได้เลย',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['ไดรเวอร์สาย USB-to-Serial (กรณีต่อ Cisco Console)'],
        steps: [
          { title: 'ติดตั้ง PuTTY', detail: 'รันคำสั่ง winget หรือไฟล์ .msi', command: 'winget install -e --id PuTTY.PuTTY' },
          { title: 'ดูหมายเลข COM Port สำหรับสาย Console', detail: 'เปิด Device Manager > Ports (COM & LPT) เพื่อดูหมายเลข เช่น COM3 แล้วนำมากรอกในโหมด Serial ของ PuTTY (Speed 9600)' },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['Homebrew (หากต้องการเครื่องมือ puttygen)'],
        steps: [
          { title: 'ติดตั้ง putty CLI หรือใช้ screen ในตัว macOS', detail: 'ติดตั้งด้วย brew install putty สำหรับใช้งาน puttygen หรือใช้ screen ต่อสาย Console ได้ทันที', command: 'brew install putty' },
        ],
      },
    },
    guideSteps: [
      { title: 'ต่อสาย Console เข้า Cisco Router / Switch', description: 'เลือก Connection type เป็น Serial ตั้ง Speed เป็น 9600 แล้วกด Open จากนั้นกด Enter 1–2 ครั้ง' },
    ],
    commands: [
      { id: 'pt-serial', label: 'ต่อสาย Serial Console (9600 baud)', description: 'เชื่อมต่อ Cisco Console จาก Terminal', group: 'cli', command: { windows: 'putty.exe -serial COM3 -sercfg 9600,8,n,1,N', macos: 'screen /dev/tty.usbserial* 9600' } },
      { id: 'pt-lsdev', label: 'ค้นหาพอร์ต USB Serial ที่เสียบอยู่', description: 'ดูชื่ออุปกรณ์สาย Console ที่เชื่อมต่อ', group: 'cli', command: { windows: 'Get-CimInstance Win32_SerialPort | Select DeviceID,Description', macos: 'ls /dev/tty.usb*' } },
    ],
  },

  // =========================================================================
  // 5. VIRTUALIZATION & LINUX (4 tools)
  // =========================================================================
  {
    id: 'wsl-ubuntu',
    name: 'WSL 2 (Ubuntu)',
    developer: 'Microsoft & Canonical',
    category: 'virtualization-linux',
    categoryLabel: 'Virtualization & Linux',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    supportedOS: ['windows'],
    shortDesc: 'สภาพแวดล้อม Linux Ubuntu แท้บน Windows ผ่าน WSL 2 สำหรับเรียนวิชา OS, Bash, C/C++ และ Docker',
    overview:
      'WSL 2 (Windows Subsystem for Linux) ช่วยให้นักเรียน IT บน Windows รัน Linux Ubuntu แท้เคียงข้าง Windows ได้ลื่นไหลโดยไม่ต้องเปิด VM หนักเครื่อง ใช้ฝึกคำสั่ง Linux Shell, คอมไพล์ภาษา C/C++ ด้วย GCC และเป็นฐานรัน Docker Desktop ได้เต็มประสิทธิภาพ',
    studentUseCases: [
      'ฝึกคำสั่ง Linux Shell, Permissions (chmod/chown), Bash Script และ Cronjob ในวิชา OS',
      'คอมไพล์ภาษา C/C++ ด้วย GCC และ Makefile บนสภาพแวดล้อม Linux แท้',
      'เป็นฐานรัน Docker Desktop บน Windows ให้ทำงานเต็มประสิทธิภาพ',
    ],
    recommendedAddons: [
      { name: 'WSL Extension (VS Code)', detail: 'เปิดโค้ดที่อยู่ใน Ubuntu จาก VS Code บน Windows ได้อย่างไร้รอยต่อ' },
      { name: 'Canonical Multipass (หากใช้ macOS)', detail: 'ฝั่ง macOS สามารถเลือกใช้ Canonical Multipass แยกจากแค็ตตาล็อกเพื่อสร้าง Ubuntu VM ได้ทันที' },
    ],
    accentColor: '#E95420',
    iconKey: 'ubuntu',
    docsUrl: 'https://learn.microsoft.com/en-us/windows/wsl/install',
    downloads: {
      windows: {
        url: 'https://learn.microsoft.com/en-us/windows/wsl/install',
        installerLabel: 'Windows WSL 2 + Ubuntu LTS (PowerShell)',
        fileSize: '580 MB',
        packageManager: 'winget',
        cliCommand: 'wsl --install -d Ubuntu',
        requirements: 'Windows 10 (2004+) / Windows 11 64-bit, เปิด BIOS Virtualization',
        architectureNote: 'ติดตั้งผ่าน PowerShell (Run as Administrator) 1 คำสั่งแล้วรีสตาร์ตเครื่อง',
      },
      macos: {
        url: 'https://learn.microsoft.com/en-us/windows/wsl/install',
        installerLabel: 'รองรับเฉพาะ Windows (macOS ใช้ Multipass แทน)',
        fileSize: 'Windows Only',
        packageManager: 'brew',
        cliCommand: 'open "https://learn.microsoft.com/en-us/windows/wsl/install"',
        requirements: 'รองรับเฉพาะ Windows 10/11',
        architectureNote: 'WSL 2 เป็นฟีเจอร์เฉพาะของ Windows — หากใช้ macOS ให้เลือกโปรแกรม "Canonical Multipass" ในหมวดนี้แทน',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '10–15 นาที (รวมรีสตาร์ตเครื่อง)',
        prerequisites: [
          'Windows 10 เวอร์ชัน 2004 ขึ้นไป หรือ Windows 11',
          'เปิด Virtualization ใน BIOS (VT-x / AMD SVM)',
          'สิทธิ์ Administrator ใน PowerShell',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: รันคำสั่งติดตั้ง WSL 2 และ Ubuntu',
            detail: 'คลิกขวาเมนู Start > เลือก Terminal (Admin) หรือ PowerShell (Run as Administrator) แล้วรันคำสั่งด้านล่าง',
            command: 'wsl --install -d Ubuntu',
            warning: 'หลังคำสั่งจบ ต้องรีสตาร์ตเครื่องคอมพิวเตอร์ 1 ครั้งเพื่อให้ Virtual Machine Platform ทำงาน',
          },
          {
            title: 'ขั้นตอนที่ 2: ตั้งชื่อผู้ใช้และรหัสผ่าน Linux',
            detail: 'หลังรีสตาร์ต หน้าต่าง Ubuntu จะเปิดขึ้นเอง ให้ตั้ง username (ตัวพิมพ์เล็กไม่มีช่องว่าง) และ password (ตอนพิมพ์รหัสผ่านจะไม่ขึ้นตัวอักษรหรือจุด ซึ่งเป็นปกติของ Linux ให้พิมพ์จบแล้วกด Enter)',
          },
          {
            title: 'ขั้นตอนที่ 3: อัปเดตแพ็กเกจและลงเครื่องมือพื้นฐาน (GCC/Build Tools)',
            detail: 'อัปเดตคลังซอฟต์แวร์ Ubuntu เพื่อให้พร้อมสำหรับวิชา C/Linux',
            command: 'sudo apt update && sudo apt upgrade -y && sudo apt install -y build-essential git curl',
          },
          {
            title: 'ขั้นตอนที่ 4: การเข้าถึงไฟล์ระหว่าง Windows และ Ubuntu',
            detail: 'ไดรฟ์ C: ของ Windows อยู่ที่ /mnt/c ใน Ubuntu และหากต้องการเปิดโฟลเดอร์ Linux ใน Windows Explorer ให้พิมพ์ explorer.exe .',
          },
        ],
        verifyCommand: 'wsl -l -v',
        verifyExpected: 'แสดง Ubuntu สถานะ Running และ VERSION 2',
        troubleshooting: [
          { problem: 'ขึ้น Error 0x80370102 "Please enable the Virtual Machine Platform"', solution: 'เปิด BIOS ตั้งค่า Intel Virtualization Technology (VT-x) หรือ AMD SVM Mode เป็น Enabled แล้วบันทึกออก' },
          { problem: 'VERSION แสดงเป็น 1 แทนที่จะเป็น 2', solution: 'อัปเกรดเป็น WSL 2 ด้วยคำสั่ง wsl --set-version Ubuntu 2', command: 'wsl --set-version Ubuntu 2' },
        ],
      },
      macos: {
        estimatedTime: '—',
        prerequisites: ['WSL 2 รองรับเฉพาะระบบปฏิบัติการ Windows'],
        steps: [
          {
            title: 'คำแนะนำสำหรับผู้ใช้ macOS',
            detail: 'macOS มี Unix Terminal (zsh) ในตัวอยู่แล้ว หากต้องการเครื่อง Linux Ubuntu แท้สำหรับทำแล็บ ให้เลือกติดตั้ง "Canonical Multipass" ที่แยกอยู่ในแค็ตตาล็อกแทน',
          },
        ],
      },
    },
    guideSteps: [
      { title: 'เก็บไฟล์โค้ดไว้ใน Home ของ Linux (~/) เพื่อความเร็วสูงสุด', description: 'บน WSL 2 การวางโปรเจกต์ไว้ใน ~/projects จะคอมไพล์และรัน npm เร็วกว่าวางใน /mnt/c หลายเท่า' },
    ],
    commands: [
      { id: 'wsl-enter', label: 'เข้าสู่ Linux Ubuntu Shell', description: 'เปิดหน้าต่างคำสั่ง Ubuntu ทันที', group: 'cli', command: { windows: 'wsl -d Ubuntu', macos: 'wsl -d Ubuntu (เฉพาะ Windows)' } },
      { id: 'wsl-list', label: 'ดูสถานะเครื่อง Linux ที่ติดตั้ง', description: 'ตรวจสอบเวอร์ชันและสถานะ Running/Stopped', group: 'cli', command: { windows: 'wsl -l -v', macos: 'wsl -l -v (เฉพาะ Windows)' } },
      { id: 'wsl-stop', label: 'ปิดเครื่อง Linux เพื่อคืน RAM', description: 'หยุดการทำงานเมื่อไม่ได้ใช้งาน', group: 'cli', command: { windows: 'wsl --shutdown', macos: 'wsl --shutdown (เฉพาะ Windows)' } },
      { id: 'wsl-apt', label: 'อัปเดตแพ็กเกจภายใน Ubuntu', description: 'อัปเดตฐานข้อมูลและแพ็กเกจทั้งหมด', group: 'cli', command: { windows: 'sudo apt update && sudo apt upgrade -y', macos: 'sudo apt update && sudo apt upgrade -y' } },
    ],
  },
  {
    id: 'multipass',
    name: 'Canonical Multipass',
    developer: 'Canonical',
    category: 'virtualization-linux',
    categoryLabel: 'Virtualization & Linux',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'เครื่องมือสร้างและจัดการเครื่องจำลอง Ubuntu Linux VM น้ำหนักเบาผ่าน Terminal ในไม่กี่วินาที',
    overview:
      'Canonical Multipass ช่วยสร้างเครื่องจำลอง Ubuntu Server/Desktop VM ได้ทันทีจากคำสั่งเดียวทั้งบน macOS (Apple Silicon / Intel) และ Windows เหมาะมากสำหรับนักศึกษาที่ต้องการจำลองหลายเครื่อง Linux เพื่อฝึกวิชา System Admin, Docker, Kubernetes หรือ Ansible',
    studentUseCases: [
      'สร้าง Ubuntu VM สะอาดสำหรับทำแล็บวิชา Operating Systems และ Linux Server ภายใน 1 นาที',
      'จำลองหลาย Node พร้อมกันเพื่อฝึกเชื่อมต่อ SSH, ตั้งค่า Nginx Load Balancer หรือ Cluster',
      'ลบและสร้าง VM ใหม่ได้ง่ายมากเมื่อตั้งค่าระบบพลาดโดยไม่กระทบเครื่องหลัก',
    ],
    recommendedAddons: [
      { name: 'cloud-init', detail: 'เขียนไฟล์ YAML กำหนดให้ Multipass ติดตั้งแพ็กเกจอัตโนมัติทันทีที่เปิดเครื่อง VM' },
    ],
    accentColor: '#E95420',
    iconKey: 'multipass',
    docsUrl: 'https://canonical.com/multipass/docs',
    downloads: {
      windows: {
        url: 'https://canonical.com/multipass/install',
        installerLabel: 'Multipass Windows Installer (.exe)',
        fileSize: '120 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Canonical.Multipass',
        requirements: 'Windows 10/11 64-bit (รองรับ Hyper-V หรือ VirtualBox)',
        architectureNote: 'สร้างและจัดการ Ubuntu VM ได้จาก PowerShell ด้วยคำสั่ง multipass launch',
      },
      macos: {
        url: 'https://canonical.com/multipass/install',
        installerLabel: 'Canonical Multipass macOS (.pkg)',
        fileSize: '125 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask multipass',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'รัน Ubuntu ARM64 บน Mac M1–M4 ได้เร็วมากด้วย Apple Virtualization Framework',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['Windows 10/11 64-bit เปิด Virtualization (VT-x / AMD-V) ใน BIOS แล้ว'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง Canonical Multipass',
            detail: 'รันคำสั่ง winget ด้านล่าง (หรือดาวน์โหลดตัวติดตั้ง .exe จากเว็บไซต์ทางการ)',
            command: 'winget install -e --id Canonical.Multipass',
          },
          {
            title: 'ขั้นตอนที่ 2: สร้างและเข้าใช้งาน Ubuntu VM เครื่องแรก',
            detail: 'สร้างเครื่องจำลองชื่อ lab-ubuntu พร้อม RAM 2 GB และพื้นที่ 10 GB แล้วเปิด Shell เข้าใช้งานทันที',
            command: 'multipass launch --name lab-ubuntu --memory 2G --disk 10G\nmultipass shell lab-ubuntu',
          },
        ],
        verifyCommand: 'multipass version',
        verifyExpected: 'แสดง multipass 1.x และ multipassd 1.x',
      },
      macos: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'พื้นที่ว่าง 5 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Canonical Multipass ผ่าน Homebrew', detail: 'ติดตั้งเครื่องมือจำลอง Ubuntu VM น้ำหนักเบา', command: 'brew install --cask multipass' },
          { title: 'ขั้นตอนที่ 2: สร้างเครื่อง Ubuntu 24.04 LTS เครื่องแรก', detail: 'สร้างเครื่องจำลองชื่อ lab-ubuntu พร้อม RAM 2GB และพื้นที่ 10GB', command: 'multipass launch --name lab-ubuntu --memory 2G --disk 10G' },
          { title: 'ขั้นตอนที่ 3: เข้าใช้งาน Shell ของ Ubuntu', detail: 'เข้าสู่ Linux Terminal ได้ทันทีและติดตั้ง build-essential สำหรับเรียนวิชา OS', command: 'multipass shell lab-ubuntu' },
        ],
        verifyCommand: 'multipass list',
        verifyExpected: 'แสดง lab-ubuntu สถานะ Running พร้อม IP Address',
      },
    },
    guideSteps: [
      { title: 'แชร์โฟลเดอร์ระหว่างเครื่องหลักกับ Ubuntu VM', description: 'ใช้คำสั่ง multipass mount เพื่อแก้ไขโค้ดด้วย VS Code บนเครื่องหลักและรันใน VM ได้ทันที', codeSnippet: { windows: 'multipass mount . lab-ubuntu:/home/ubuntu/workspace', macos: 'multipass mount . lab-ubuntu:/home/ubuntu/workspace' } },
    ],
    commands: [
      { id: 'mp-launch', label: 'สร้างเครื่อง Ubuntu VM ใหม่', description: 'สร้าง VM ชื่อ lab-ubuntu พร้อมกำหนด RAM/Disk', group: 'cli', command: { windows: 'multipass launch --name lab-ubuntu --memory 2G --disk 10G', macos: 'multipass launch --name lab-ubuntu --memory 2G --disk 10G' } },
      { id: 'mp-shell', label: 'เข้าใช้งาน Shell ของ Ubuntu VM', description: 'เปิด Bash Terminal ภายใน VM ทันที', group: 'cli', command: { windows: 'multipass shell lab-ubuntu', macos: 'multipass shell lab-ubuntu' } },
      { id: 'mp-list', label: 'ดูรายชื่อและ IP ของ VM ทั้งหมด', description: 'ตรวจสอบสถานะ Running/Stopped และเลข IP', group: 'cli', command: { windows: 'multipass list', macos: 'multipass list' } },
      { id: 'mp-stop', label: 'หยุดการทำงาน VM เพื่อคืน RAM', description: 'สั่งปิดเครื่องจำลองเมื่อเลิกใช้งาน', group: 'cli', command: { windows: 'multipass stop lab-ubuntu', macos: 'multipass stop lab-ubuntu' } },
    ],
  },
  {
    id: 'virtualbox',
    name: 'Oracle VirtualBox',
    developer: 'Oracle',
    category: 'virtualization-linux',
    categoryLabel: 'Virtualization & Linux',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'โปรแกรมจำลองเครื่องคอมพิวเตอร์ (VM) สำหรับลง Windows Server, Ubuntu หรือ Kali Linux ทำแล็บ',
    overview:
      'VirtualBox คือ Hypervisor ฟรีที่เกือบทุกคณะไอทีใช้ในการสอนวิชา Operating Systems, System Administration และ Cybersecurity เพื่อสร้างห้องแล็บจำลองหลายเครื่องต่อวงเครือข่ายกันได้โดยไม่กระทบเครื่องหลัก แต่ต้องตั้งค่า Virtualization, Guest Additions และ Network Mode (NAT / Host-Only / Bridged) ให้ถูกต้อง',
    studentUseCases: [
      'ติดตั้ง Ubuntu Server, Windows Server หรือ Kali Linux เพื่อทำแล็บเครือข่าย',
      'ใช้ Snapshot บันทึกสถานะเครื่องก่อนทดลองตั้งค่า ถ้าระบบพังสามารถย้อนกลับได้ใน 5 วินาที',
      'จำลองเครื่องหลายตัวสื่อสารกันผ่าน Internal / NAT Network',
    ],
    recommendedAddons: [
      { name: 'VirtualBox Extension Pack', detail: 'เพิ่มการรองรับ USB 3.0 และ RDP (ต้องดาวน์โหลดให้ตรงเลขเวอร์ชันหลัก)' },
      { name: 'UTM (ทางเลือกสำหรับ Mac Apple Silicon)', detail: 'หากใช้ Mac M1–M4 แนะนำ UTM สำหรับรัน ARM Linux VM ได้ลื่นกว่ามาก' },
    ],
    accentColor: '#2F61B4',
    iconKey: 'virtualbox',
    docsUrl: 'https://www.virtualbox.org/manual/',
    downloads: {
      windows: {
        url: 'https://www.virtualbox.org/wiki/Downloads',
        installerLabel: 'Windows Hosts Installer (.exe)',
        fileSize: '108 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Oracle.VirtualBox',
        requirements: 'Windows 10/11 64-bit, เปิด BIOS VT-x/AMD-V, RAM แนะนำ 16 GB, พื้นที่ว่าง 30 GB+',
        architectureNote: 'ต้องมี Visual C++ Redistributable และระวังการชนกันกับ Windows Core Isolation / Hyper-V',
      },
      macos: {
        url: 'https://www.virtualbox.org/wiki/Downloads',
        installerLabel: 'macOS Intel / Apple Silicon (.dmg)',
        fileSize: '115 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask virtualbox',
        requirements: 'macOS 13 ขึ้นไป (หากใช้ Apple Silicon ต้องใช้ไฟล์ ISO แบบ ARM64 เท่านั้น)',
        architectureNote: 'Mac ชิป M1–M4 ใช้ VirtualBox 7.1+ (Apple Silicon) หรือ UTM ได้ลื่นกว่าสำหรับ ISO แบบ ARM64',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–20 นาที',
        prerequisites: [
          'เปิด Virtualization (Intel VT-x / AMD SVM) ใน BIOS',
          'ติดตั้ง Microsoft Visual C++ 2019–2022 Redistributable (x64)',
          'พื้นที่ว่างในดิสก์อย่างน้อย 30 GB สำหรับเก็บไฟล์ Virtual Disk (.vdi)',
        ],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Visual C++ Redistributable และ VirtualBox', detail: 'รันคำสั่งติดตั้งทั้ง 2 ตัว (ระหว่างติดตั้งอินเทอร์เน็ตอาจหลุดชั่วคราว 2–3 วินาทีเพื่อสร้าง Virtual Network Adapter)', command: 'winget install -e --id Microsoft.VCRedist.2015+.x64\nwinget install -e --id Oracle.VirtualBox' },
          { title: 'ขั้นตอนที่ 2: สร้าง VM เครื่องแรกและจัดสรรทรัพยากร', detail: 'กด New > เลือกไฟล์ ISO (เช่น Ubuntu) > แบ่ง RAM ไม่เกินครึ่งหนึ่งของเครื่องจริง (เช่น 4096 MB) และ CPU 2–4 Cores > สร้างดิสก์ขนาด 25–40 GB' },
          { title: 'ขั้นตอนที่ 3: ติดตั้ง Guest Additions เพื่อย่อขยายหน้าจอและคัดลอกข้อความข้ามเครื่อง', detail: 'เมื่อเปิด VM เข้า OS แล้ว ไปที่เมนูด้านบน Devices > Insert Guest Additions CD Image > รันตัวติดตั้งใน VM แล้วรีสตาร์ต VM จะสามารถเปิด Shared Clipboard (Bidirectional) ได้' },
        ],
        verifyCommand: '"C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe" --version',
        verifyExpected: 'แสดงเวอร์ชัน 7.1.x',
        troubleshooting: [
          { problem: 'VM ทำงานช้ามาก มีไอคอนรูปเต่าสีเขียว (🐢) มุมขวาล่าง', solution: 'เกิดจาก Hyper-V / Memory Integrity (Core Isolation) แย่งสิทธิ์ Virtualization ให้เปิด Windows Security > Device Security > Core Isolation > ปิด Memory Integrity ชั่วคราวแล้วรีสตาร์ตเครื่อง' },
          { problem: 'ตัวติดตั้งฟ้อง "Needs Microsoft Visual C++ 2019 Redistributable"', solution: 'ติดตั้ง Microsoft.VCRedist.2015+.x64 ก่อนแล้วรันตัวติดตั้ง VirtualBox ซ้ำอีกครั้ง' },
        ],
      },
      macos: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['macOS 13 ขึ้นไป', 'ดาวน์โหลดไฟล์ OS ISO ให้ตรงชิปเครื่อง (ARM64 สำหรับ M1–M4)'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง VirtualBox (หรือ UTM สำหรับ Apple Silicon)', detail: 'ติดตั้ง VirtualBox 7.1+ ผ่าน Homebrew หรือโหลด .dmg ที่ตรงชิปเครื่อง', command: 'brew install --cask virtualbox', warning: 'Mac ชิป M1–M4 ไม่สามารถรันไฟล์ ISO ของ Windows/Linux แบบ x86_64 บน VirtualBox ได้ตรงๆ ต้องใช้ ISO แบบ ARM64 (aarch64)' },
          { title: 'ขั้นตอนที่ 2: กดอนุญาต System Extension ใน macOS Settings', detail: 'หากการติดตั้งขึ้น Blocked ให้ไปที่ System Settings > Privacy & Security เลื่อนลงล่างสุดแล้วกด Allow ให้ Oracle America, Inc. จากนั้นติดตั้งซ้ำอีกครั้ง' },
        ],
        verifyCommand: 'VBoxManage --version',
        verifyExpected: '7.1.x',
      },
    },
    guideSteps: [
      { title: 'เข้าใจโหมด Network ที่ใช้บ่อยในห้องแล็บ', description: 'NAT = ออกเน็ตได้แต่เครื่องจริงยิงเข้าไม่ได้ | Bridged = ได้ IP วง Wi-Fi เดียวกับเครื่องจริง | Host-Only / NAT Network = เชื่อมหลาย VM คุยกันเองอย่างปลอดภัย' },
      { title: 'ใช้ Snapshot ก่อนเริ่มทำแล็บทุกครั้ง', description: 'กดคลิกขวาเครื่อง VM > Snapshots > Take เพื่อเก็บจุดเซฟก่อนแก้ไฟล์ระบบสำคัญ' },
    ],
    commands: [
      { id: 'vb-list', label: 'ดูรายชื่อ VM ทั้งหมดในเครื่อง', description: 'แสดงชื่อและ UUID ของเครื่องจำลองทั้งหมด', group: 'cli', command: { windows: '"C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe" list vms', macos: 'VBoxManage list vms' } },
      { id: 'vb-running', label: 'ดู VM ที่กำลังเปิดทำงานอยู่', description: 'ตรวจสอบเครื่องที่เปิดอยู่เบื้องหลัง', group: 'cli', command: { windows: '"C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe" list runningvms', macos: 'VBoxManage list runningvms' } },
      { id: 'vb-hostkey', label: 'ปลดเมาส์ออกจากหน้าต่าง VM (Host Key)', description: 'ดึงเคอร์เซอร์เมาส์กลับมายังเครื่องหลัก', group: 'shortcut', command: { windows: 'Right Ctrl', macos: 'Left Cmd' } },
    ],
  },
  {
    id: 'kali-linux',
    name: 'Kali Linux (VM Lab)',
    developer: 'OffSec',
    category: 'virtualization-linux',
    categoryLabel: 'Virtualization & Linux',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'ระบบปฏิบัติการ Linux เฉพาะทางสำหรับวิชา Cybersecurity, Pentest และแข่ง CTF (รวมเครื่องมือกว่าร้อยตัว)',
    overview:
      'Kali Linux คือ OS มาตรฐานสำหรับวิชา Ethical Hacking และ Cybersecurity มาพร้อมเครื่องมืออย่าง Nmap, Burp Suite, Metasploit, Wireshark, John the Ripper และ Gobuster วิธีติดตั้งที่เร็วและเสถียรที่สุดสำหรับนักเรียนคือการดาวน์โหลด Pre-built VM Image ไปเปิดใน VirtualBox หรือ UTM แทนการลงแบบ ISO ทีละขั้น',
    studentUseCases: [
      'ทำแล็บวิชา Ethical Hacking, Penetration Testing และ Computer Security',
      'ฝึกโจทย์ TryHackMe, Hack The Box และแข่ง CTF ในระดับมหาวิทยาลัย',
      'ทดลองโจมตีและป้องกันในวงเครือข่ายจำลองที่ปลอดภัย (Isolated Lab)',
    ],
    recommendedAddons: [
      { name: 'Oracle VirtualBox / UTM', detail: 'โปรแกรมจำลองเครื่องสำหรับเปิดไฟล์ Pre-built Kali VM' },
    ],
    accentColor: '#557C94',
    iconKey: 'kalilinux',
    docsUrl: 'https://www.kali.org/docs/',
    downloads: {
      windows: {
        url: 'https://www.kali.org/get-kali/#kali-virtual-machines',
        installerLabel: 'Kali Pre-built VirtualBox VM (.7z)',
        fileSize: '3.1 GB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id 7zip.7zip',
        requirements: 'VirtualBox 7+, 7-Zip (สำหรับแตกไฟล์ .7z), RAM 8–16 GB, พื้นที่ว่าง 25 GB+',
        architectureNote: 'เลือกดาวน์โหลดหมวด "Virtual Machines > VirtualBox 64-bit" ไม่ต้องลงจากไฟล์ ISO เอง',
      },
      macos: {
        url: 'https://www.kali.org/get-kali/#kali-virtual-machines',
        installerLabel: 'Kali Apple Silicon (UTM) / VirtualBox (.7z)',
        fileSize: '3.0 GB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask utm',
        requirements: 'UTM (สำหรับ Apple Silicon) หรือ VirtualBox, พื้นที่ว่าง 25 GB+',
        architectureNote: 'Mac ชิป M1–M4 เลือกไฟล์ Kali "Apple Silicon (ARM64)" เพื่อเปิดบน UTM ได้ลื่นมาก',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '20–30 นาที (รวมเวลาดาวน์โหลด 3 GB)',
        prerequisites: ['ติดตั้ง Oracle VirtualBox แล้ว', 'ติดตั้ง 7-Zip สำหรับแตกไฟล์ .7z', 'พื้นที่ว่างอย่างน้อย 25 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ Kali Pre-built VirtualBox VM', detail: 'เข้าหน้าดาวน์โหลดของ Kali > เลือกหมวด "Virtual Machines" > กดดาวน์โหลดช่อง VirtualBox (64-bit) จะได้ไฟล์นามสกุล .7z' },
          { title: 'ขั้นตอนที่ 2: แตกไฟล์ .7z และนำเข้า VirtualBox', detail: 'คลิกขวาไฟล์ .7z > 7-Zip > Extract Here จะได้โฟลเดอร์ที่มีไฟล์ .vbox และ .vdi จากนั้นดับเบิลคลิกไฟล์ .vbox เพื่อเพิ่มเข้า VirtualBox ทันที (ไม่ต้องสร้างเครื่องใหม่เอง)' },
          { title: 'ขั้นตอนที่ 3: ล็อกอินด้วยบัญชีเริ่มต้นและเปลี่ยนรหัสผ่านทันที', detail: 'กด Start เครื่อง VM ล็อกอินด้วย Username: kali / Password: kali จากนั้นเปิด Terminal แล้วเปลี่ยนรหัสผ่านใหม่เพื่อความปลอดภัย', command: 'passwd', warning: 'ควรเปลี่ยนรหัสผ่านเริ่มต้น kali/kali เสมอก่อนเชื่อมต่อเครือข่าย' },
          { title: 'ขั้นตอนที่ 4: อัปเดตเครื่องมือและสร้าง Snapshot เก็บไว้', detail: 'อัปเดตแพ็กเกจให้เป็นล่าสุด จากนั้นกด Take Snapshot ใน VirtualBox ไว้เป็นจุดสำรอง', command: 'sudo apt update && sudo apt full-upgrade -y' },
        ],
        verifyCommand: 'cat /etc/os-release',
        verifyExpected: 'PRETTY_NAME="Kali GNU/Linux Rolling"',
        troubleshooting: [
          { problem: 'Antivirus ของ Windows (Defender) แจ้งเตือนลบไฟล์ในโฟลเดอร์ Kali', solution: 'เป็นเรื่องปกติเพราะไฟล์ VM มีชุดเครื่องมือ Pentest ให้เพิ่มโฟลเดอร์ที่เก็บ Kali VM เข้า Exclusions ของ Windows Security (เฉพาะไฟล์แล็บของแท้จาก kali.org)' },
        ],
      },
      macos: {
        estimatedTime: '20–30 นาที',
        prerequisites: ['ติดตั้ง UTM (brew install --cask utm) สำหรับชิป Apple Silicon', 'พื้นที่ว่าง 25 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง UTM สำหรับ Apple Silicon', detail: 'UTM ใช้ Apple Virtualization Framework ทำให้รัน Kali ARM64 บน Mac M1–M4 เร็วเทียบเท่าเครื่องจริง', command: 'brew install --cask utm' },
          { title: 'ขั้นตอนที่ 2: โหลด Kali Installer หรือ Pre-built ARM64', detail: 'เข้า kali.org/get-kali เลือก Apple Silicon (ARM64) > สร้าง VM ใหม่ใน UTM แบบ Virtualize > Linux แล้วเลือกไฟล์ ISO/Image ที่โหลดมา' },
          { title: 'ขั้นตอนที่ 3: ล็อกอิน เปลี่ยนรหัสผ่าน และอัปเดตระบบ', detail: 'บัญชีเริ่มต้นคือ kali / kali ให้เปลี่ยนรหัสผ่านด้วย passwd และอัปเดตระบบทันที', command: 'passwd && sudo apt update && sudo apt full-upgrade -y' },
        ],
        verifyCommand: 'uname -a',
        verifyExpected: 'Linux kali ... aarch64 GNU/Linux',
      },
    },
    guideSteps: [
      { title: 'เชื่อมต่อ VPN เข้าแล็บ TryHackMe / Hack The Box', description: 'โหลดไฟล์ .ovpn จากเว็บฝึกซ้อมแล้วสั่งรัน OpenVPN ใน Terminal ของ Kali', codeSnippet: { windows: 'sudo openvpn student.ovpn', macos: 'sudo openvpn student.ovpn' } },
    ],
    commands: [
      { id: 'kali-upd', label: 'อัปเดตเครื่องมือทั้งหมดใน Kali', description: 'อัปเดตแพ็กเกจความปลอดภัยล่าสุด', group: 'cli', command: { windows: 'sudo apt update && sudo apt full-upgrade -y', macos: 'sudo apt update && sudo apt full-upgrade -y' } },
      { id: 'kali-vpn', label: 'เชื่อมต่อ OpenVPN สำหรับห้องแล็บ', description: 'เชื่อมวง VPN ของ TryHackMe / HTB', group: 'cli', command: { windows: 'sudo openvpn lab.ovpn', macos: 'sudo openvpn lab.ovpn' } },
      { id: 'kali-ip', label: 'เช็ก IP ของเครื่อง Kali (eth0 / tun0)', description: 'ดู IP ปัจจุบันสำหรับทำ Reverse Shell ในแล็บ', group: 'cli', command: { windows: 'ip -br addr', macos: 'ip -br addr' } },
    ],
  },

  // =========================================================================
  // 6. DATA SCIENCE & AI (4 tools)
  // =========================================================================
  {
    id: 'anaconda',
    name: 'Anaconda',
    developer: 'Anaconda Inc.',
    category: 'data-ai',
    categoryLabel: 'Data Science & AI',
    license: 'ฟรีสำหรับนักศึกษา / การศึกษา',
    installComplexity: 'complex',
    shortDesc: 'ชุดเครื่องมือ Python สำหรับ Data Science และ AI แบบครบเซ็ต พร้อม Anaconda Navigator GUI และไลบรารีหลักกว่า 250 ตัว',
    overview:
      'Anaconda Distribution มาพร้อมหน้าจอ GUI (Anaconda Navigator), JupyterLab, Spyder และแพ็กเกจวิทยาศาสตร์ข้อมูล (NumPy, Pandas, SciPy, Matplotlib, Scikit-learn) ครบชุดทันทีหลังติดตั้ง เหมาะสำหรับผู้เริ่มต้นสาย Data Science ที่อยากเปิดใช้งานผ่านหน้าต่าง GUI ได้ทันที',
    studentUseCases: [
      'เริ่มเรียนวิชา Data Science, สถิติ และ Machine Learning ได้ทันทีโดยมีแพ็กเกจหลักพร้อมใช้ในตัว',
      'จัดการ Python Environments ผ่านหน้าจอ GUI ของ Anaconda Navigator ได้โดยไม่ต้องพิมพ์คำสั่งทั้งหมด',
      'เปิดตัว JupyterLab และ Spyder จากหน้าหลักได้ในคลิกเดียว',
    ],
    recommendedAddons: [
      { name: 'Miniconda (ทางเลือกน้ำหนักเบา)', detail: 'หากพื้นที่ดิสก์จำกัดหรือชอบลงเฉพาะแพ็กเกจที่ใช้จริงผ่าน CLI ให้เลือก Miniconda ที่แยกอยู่ในแค็ตตาล็อก' },
    ],
    accentColor: '#44A833',
    iconKey: 'anaconda',
    docsUrl: 'https://docs.anaconda.com/',
    downloads: {
      windows: {
        url: 'https://www.anaconda.com/download',
        installerLabel: 'Anaconda Distribution Windows x64 (.exe)',
        fileSize: '950 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Anaconda.Anaconda3',
        requirements: 'Windows 10 / 11 (64-bit), พื้นที่ว่าง 5 GB+',
        architectureNote: 'แนะนำเลือก "Just Me" และใช้ Anaconda Navigator หรือ Anaconda Powershell Prompt',
      },
      macos: {
        url: 'https://www.anaconda.com/download',
        installerLabel: 'Anaconda Distribution macOS (.pkg)',
        fileSize: '900 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask anaconda',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel), พื้นที่ว่าง 5 GB+',
        architectureNote: 'มาพร้อม Anaconda Navigator สำหรับจัดการ Environment และเปิด JupyterLab ได้ทันที',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '10–15 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'พื้นที่ว่างอย่างน้อย 5 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Anaconda Distribution แบบ "Just Me"', detail: 'รันคำสั่ง winget หรือไฟล์ติดตั้ง .exe แนะนำเลือก Install for: Just Me เพื่อไม่ต้องใช้สิทธิ์ Admin', command: 'winget install -e --id Anaconda.Anaconda3' },
          { title: 'ขั้นตอนที่ 2: เปิด Anaconda Navigator หรือเชื่อม conda เข้า PowerShell', detail: 'เปิด "Anaconda Navigator" จาก Start Menu เพื่อใช้งานแบบ GUI หรือรัน conda init powershell ใน Anaconda Powershell Prompt', command: 'conda init powershell\nSet-ExecutionPolicy -Scope CurrentUser RemoteSigned' },
        ],
        verifyCommand: 'conda --version',
        verifyExpected: 'conda 24.x.x หรือสูงกว่า',
      },
      macos: {
        estimatedTime: '8–12 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'พื้นที่ว่างอย่างน้อย 5 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Anaconda ผ่าน Homebrew หรือ .pkg', detail: 'ติดตั้งชุดเต็มพร้อม Anaconda Navigator', command: 'brew install --cask anaconda' },
          { title: 'ขั้นตอนที่ 2: ผูกคำสั่ง conda เข้ากับ zsh Terminal', detail: 'รันคำสั่ง conda init zsh แล้วเปิด Terminal ใหม่', command: '/opt/homebrew/anaconda3/bin/conda init zsh && source ~/.zshrc' },
        ],
        verifyCommand: 'conda --version',
        verifyExpected: 'conda 24.x.x หรือสูงกว่า',
      },
    },
    guideSteps: [
      { title: 'สร้าง Environment แยกแต่ละวิชาใน Anaconda Navigator', description: 'ไปที่แถบ Environments > Create ตั้งชื่อเช่น ml-lab แล้วเลือกเวอร์ชัน Python เพื่อแยกไลบรารีแต่ละวิชาไม่ให้ตีกัน' },
    ],
    commands: [
      { id: 'ana-nav', label: 'เปิดหน้าจอ Anaconda Navigator', description: 'เปิด GUI จัดการ Environment และ JupyterLab', group: 'cli', command: { windows: 'anaconda-navigator', macos: 'anaconda-navigator' } },
      { id: 'ana-env', label: 'ดูรายการ Environment ทั้งหมด', description: 'ตรวจสอบสภาพแวดล้อม Python ใน Anaconda', group: 'cli', command: { windows: 'conda env list', macos: 'conda env list' } },
    ],
  },
  {
    id: 'miniconda',
    name: 'Miniconda',
    developer: 'Anaconda Inc.',
    category: 'data-ai',
    categoryLabel: 'Data Science & AI',
    license: 'ฟรีสำหรับนักศึกษา / การศึกษา',
    installComplexity: 'complex',
    shortDesc: 'ตัวจัดการสภาพแวดล้อม Python (conda) รุ่นน้ำหนักเบา ใช้พื้นที่น้อยกว่า Anaconda กว่า 10 เท่า เหมาะสำหรับสาย AI/ML',
    overview:
      'Miniconda คือรุ่นมินิมอลของ Anaconda ที่มีเฉพาะ Python และตัวจัดการสภาพแวดล้อม conda (ไม่มี GUI หนักเครื่อง) ช่วยแยกสภาพแวดล้อม Python ของแต่ละวิชา AI/ML เช่น PyTorch, TensorFlow หรือ OpenCV ได้อย่างสะอาดและประหยัดพื้นที่ดิสก์',
    studentUseCases: [
      'สร้าง Environment แยกสำหรับวิชา Data Mining, Machine Learning และ Deep Learning โดยไม่เปลืองพื้นที่ดิสก์',
      'ติดตั้ง Library ทางวิทยาศาสตร์ที่คอมไพล์ยาก (NumPy, SciPy, PyTorch, OpenCV) ได้โดยไม่ติด Error',
      'สลับเวอร์ชัน Python ต่างกันได้ในคำสั่งเดียว',
    ],
    recommendedAddons: [
      { name: 'VS Code Python Extension', detail: 'เลือก Miniconda Environment ได้ตรงจากแถบด้านล่างของ VS Code' },
    ],
    accentColor: '#44A833',
    iconKey: 'miniconda',
    docsUrl: 'https://docs.conda.io/projects/miniconda/en/latest/',
    downloads: {
      windows: {
        url: 'https://docs.anaconda.com/miniconda/',
        installerLabel: 'Miniconda Windows x64 (.exe)',
        fileSize: '82 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Anaconda.Miniconda3',
        requirements: 'Windows 10 / 11 (64-bit), พื้นที่ว่าง 1 GB+',
        architectureNote: 'แนะนำเลือก "Just Me" และอย่าติ๊ก Add to PATH แบบบังคับ ให้ใช้ conda init แทน',
      },
      macos: {
        url: 'https://docs.anaconda.com/miniconda/',
        installerLabel: 'Miniconda macOS Apple Silicon / Intel (.pkg)',
        fileSize: '78 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask miniconda',
        requirements: 'macOS 12 ขึ้นไป (Apple Silicon & Intel)',
        architectureNote: 'รองรับการเร่งความเร็ว GPU (MPS) บน PyTorch สำหรับ Mac Apple Silicon',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '6–10 นาที',
        prerequisites: ['Windows 10/11 64-bit', 'พื้นที่ว่างอย่างน้อย 1 GB'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Miniconda3 แบบ "Just Me"', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget แนะนำเลือก Install for: Just Me (ไม่ต้องใช้สิทธิ์ Admin และไม่ชนกับไฟล์ระบบ)', command: 'winget install -e --id Anaconda.Miniconda3' },
          { title: 'ขั้นตอนที่ 2: เปิด Anaconda Powershell Prompt แล้วสั่ง conda init', detail: 'ค้นหาคำว่า "Anaconda Powershell Prompt" ใน Start Menu เปิดขึ้นมาแล้วรันคำสั่งด้านล่าง เพื่อให้ใช้ conda ใน VS Code Terminal และ PowerShell ปกติได้', command: 'conda init powershell\nSet-ExecutionPolicy -Scope CurrentUser RemoteSigned' },
          { title: 'ขั้นตอนที่ 3: สร้าง Environment แยกสำหรับวิชา Data Science', detail: 'ปิดแล้วเปิด PowerShell ใหม่ (จะเห็นคำว่า (base) ด้านหน้า) แล้วสร้างสภาพแวดล้อมใหม่พร้อม pandas และ jupyter', command: 'conda create -n ds-lab python=3.11 numpy pandas matplotlib scikit-learn -y\nconda activate ds-lab' },
        ],
        verifyCommand: 'conda --version && conda env list',
        verifyExpected: 'conda 24.x.x และแสดงรายชื่อ env (base และ ds-lab)',
        troubleshooting: [
          { problem: 'พิมพ์ conda ใน VS Code Terminal แล้วขึ้น "conda is not recognized"', solution: 'เปิด Anaconda Powershell Prompt แล้วรัน conda init powershell จากนั้นรีสตาร์ต VS Code' },
          { problem: 'ไม่อยากให้ (base) เปิดอัตโนมัติทุกครั้งที่เปิด Terminal', solution: 'ปิด auto_activate_base เพื่อความเร็วตอนเปิด Terminal', command: 'conda config --set auto_activate_base false' },
        ],
      },
      macos: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ขั้นตอนที่ 1: ติดตั้ง Miniconda', detail: 'ติดตั้งผ่าน Homebrew หรือไฟล์ .pkg (เลือก Apple Silicon สำหรับ M1–M4)', command: 'brew install --cask miniconda' },
          { title: 'ขั้นตอนที่ 2: ผูกคำสั่ง conda เข้ากับ zsh Terminal', detail: 'รันคำสั่ง conda init zsh แล้วปิดเปิด Terminal ใหม่', command: '/opt/homebrew/Caskroom/miniconda/base/bin/conda init zsh && source ~/.zshrc' },
          { title: 'ขั้นตอนที่ 3: สร้าง Environment สำหรับวิชา AI/ML', detail: 'สร้างสภาพแวดล้อมแยกเพื่อไม่ให้แพ็กเกจชนกัน', command: 'conda create -n ds-lab python=3.11 numpy pandas matplotlib -y\nconda activate ds-lab' },
        ],
        verifyCommand: 'conda --version',
        verifyExpected: 'conda 24.x.x',
      },
    },
    guideSteps: [
      { title: 'ส่งออกสภาพแวดล้อมให้เพื่อนในทีม', description: 'สร้างไฟล์ environment.yml เพื่อบันทึกเวอร์ชันทุก Library ในโปรเจกต์ AI', codeSnippet: { windows: 'conda env export > environment.yml', macos: 'conda env export > environment.yml' } },
    ],
    commands: [
      { id: 'cd-create', label: 'สร้าง Conda Environment ใหม่', description: 'สร้างสภาพแวดล้อมแยกพร้อมระบุเวอร์ชัน Python', group: 'cli', command: { windows: 'conda create -n ai-lab python=3.11 -y', macos: 'conda create -n ai-lab python=3.11 -y' } },
      { id: 'cd-act', label: 'สลับเข้า Environment', description: 'เปิดใช้งานสภาพแวดล้อมที่สร้างไว้', group: 'cli', command: { windows: 'conda activate ai-lab', macos: 'conda activate ai-lab' } },
      { id: 'cd-deact', label: 'ออกจาก Environment ปัจจุบัน', description: 'กลับสู่สภาพแวดล้อมปกติ', group: 'cli', command: { windows: 'conda deactivate', macos: 'conda deactivate' } },
      { id: 'cd-list', label: 'ดูรายการ Environment ทั้งหมด', description: 'ตรวจสอบสภาพแวดล้อมที่มีในเครื่อง', group: 'cli', command: { windows: 'conda env list', macos: 'conda env list' } },
    ],
  },
  {
    id: 'jupyter',
    name: 'JupyterLab',
    developer: 'Project Jupyter',
    category: 'data-ai',
    categoryLabel: 'Data Science & AI',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'สมุดบันทึกโค้ดแบบ Interactive (.ipynb) รัน Python ทีละบล็อกพร้อมแสดงกราฟและตารางทันที',
    overview:
      'JupyterLab คือสภาพแวดล้อมยอดนิยมสำหรับวิชา Data Science, สถิติ และ Machine Learning ช่วยให้เขียนโค้ด Python คู่กับคำอธิบาย Markdown, สูตร LaTeX และพล็อตกราฟแสดงผลในหน้าเดียวกันได้ทันที',
    studentUseCases: [
      'ทำการบ้านและโปรเจกต์วิเคราะห์ข้อมูลส่งเป็นไฟล์ .ipynb',
      'ทดลองเทรนโมเดล Machine Learning และดูกราฟ Accuracy/Loss ทีละขั้นตอน',
    ],
    recommendedAddons: [
      { name: 'Jupyter Extension (VS Code)', detail: 'เปิดและรันไฟล์ .ipynb ได้โดยตรงภายในหน้าต่าง VS Code' },
    ],
    accentColor: '#F37626',
    iconKey: 'jupyter',
    docsUrl: 'https://jupyterlab.readthedocs.io/',
    downloads: {
      windows: {
        url: 'https://github.com/jupyterlab/jupyterlab-desktop/releases/latest',
        installerLabel: 'JupyterLab Desktop (.exe) / pip install',
        fileSize: '145 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id ProjectJupyter.JupyterLab',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ใช้แอป JupyterLab Desktop หรือติดตั้งผ่าน pip install jupyterlab ใน .venv ก็ได้',
      },
      macos: {
        url: 'https://github.com/jupyterlab/jupyterlab-desktop/releases/latest',
        installerLabel: 'JupyterLab Desktop (.dmg) / pip3 install',
        fileSize: '152 MB',
        packageManager: 'brew',
        cliCommand: 'brew install jupyterlab',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'รันผ่านคำสั่ง jupyter lab ใน Terminal เพื่อเปิดในเบราว์เซอร์ได้ทันที',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '4–6 นาที',
        prerequisites: ['Python 3 หรือ Miniconda'],
        steps: [
          { title: 'ติดตั้ง JupyterLab Desktop หรือผ่าน pip', detail: 'ติดตั้งเป็นแอป Desktop หรือรัน pip install jupyterlab ในสภาพแวดล้อมโปรเจกต์', command: 'pip install jupyterlab ipykernel' },
          { title: 'เพิ่ม Virtual Environment เข้าไปเป็น Kernel (กรณีใช้ .venv)', detail: 'เพื่อให้เลือกใช้ Library ของโปรเจกต์ใน Jupyter ได้', command: 'python -m ipykernel install --user --name=myenv' },
        ],
        verifyCommand: 'jupyter --version',
        verifyExpected: 'แสดงเวอร์ชัน jupyterlab และ ipykernel',
      },
      macos: {
        estimatedTime: '4–6 นาที',
        prerequisites: ['Python 3 หรือ Miniconda'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ pip3', detail: 'ติดตั้งแล้วสั่งเปิดหน้าเว็บ Notebook ด้วยคำสั่ง jupyter lab', command: 'brew install jupyterlab' },
        ],
        verifyCommand: 'jupyter --version',
        verifyExpected: 'jupyterlab 4.x',
      },
    },
    guideSteps: [
      { title: 'รันทีละ Cell อย่างรวดเร็ว', description: 'กด Shift + Enter เพื่อรันโค้ดในบล็อกปัจจุบันและเลื่อนลงบล็อกถัดไปอัตโนมัติ' },
    ],
    commands: [
      { id: 'jp-start', label: 'เปิดเซิร์ฟเวอร์ JupyterLab', description: 'เปิดหน้าจัดการ Notebook ในเบราว์เซอร์', group: 'cli', command: { windows: 'jupyter lab', macos: 'jupyter lab' } },
      { id: 'jp-run', label: 'รัน Cell ปัจจุบันและเลื่อนลง', description: 'คีย์ลัดหลักในการรันโค้ดทีละบล็อก', group: 'shortcut', command: { windows: 'Shift + Enter', macos: 'Shift + Enter' } },
      { id: 'jp-add', label: 'เพิ่ม Cell ใหม่ด้านล่าง (Command Mode)', description: 'กด Esc แล้วกด B เพื่อสร้างบล็อกโค้ดใหม่', group: 'shortcut', command: { windows: 'Esc แล้วกด B', macos: 'Esc แล้วกด B' } },
    ],
  },
  {
    id: 'ollama',
    name: 'Ollama (Local AI)',
    developer: 'Ollama Inc.',
    category: 'data-ai',
    categoryLabel: 'Data Science & AI',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'รันโมเดล AI (Llama, Qwen, Gemma, DeepSeek) แบบออฟไลน์ในเครื่อง พร้อม Local API ฟรี',
    overview:
      'Ollama ช่วยให้นักเรียน IT รันโมเดลภาษาขนาดใหญ่ (Open-Weights LLM) บนคอมพิวเตอร์ตัวเองได้แบบฟรีและออฟไลน์ มี REST API บนพอร์ต 11434 สำหรับนำไปทดลองเชื่อมต่อในโปรเจกต์ AI โดยไม่ต้องเสียค่า API',
    studentUseCases: [
      'ทดลองสร้างระบบ RAG, Chatbot หรือ Agent ในโปรเจกต์ AI โดยไม่ต้องใช้บัตรเครดิต',
      'ทดสอบความแตกต่างของโมเดล Open-Source เช่น Gemma, Llama 3.2 และ Qwen2.5-Coder',
    ],
    recommendedAddons: [
      { name: 'Open WebUI', detail: 'หน้าเว็บแชตสวยงามเชื่อมต่อกับ Ollama ผ่าน Docker' },
    ],
    accentColor: '#111827',
    iconKey: 'ollama',
    docsUrl: 'https://github.com/ollama/ollama/tree/main/docs',
    downloads: {
      windows: {
        url: 'https://ollama.com/download/windows',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '740 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Ollama.Ollama',
        requirements: 'Windows 10/11 64-bit, RAM แนะนำ 16 GB (มี GPU NVIDIA จะเร็วมาก)',
        architectureNote: 'รองรับการเร่งความเร็วผ่านการ์ดจอ NVIDIA CUDA อัตโนมัติ',
      },
      macos: {
        url: 'https://ollama.com/download/mac',
        installerLabel: 'macOS Universal (.zip)',
        fileSize: '185 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask ollama',
        requirements: 'macOS 12 ขึ้นไป (แนะนำ Apple Silicon RAM 16 GB+)',
        architectureNote: 'ใช้ Unified Memory + Metal GPU บนชิป M1–M4 ได้ลื่นมาก',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5–10 นาที (รวมเวลาโหลดโมเดลแรก)',
        prerequisites: ['RAM ขั้นต่ำ 8 GB (สำหรับโมเดลขนาด 3B–4B) หรือ 16 GB (สำหรับ 7B–8B)'],
        steps: [
          { title: 'ติดตั้ง Ollama', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget แอปจะรันไอคอนลามะอยู่ที่ System Tray', command: 'winget install -e --id Ollama.Ollama' },
          { title: 'ดาวน์โหลดและทดสอบโมเดลขนาดเบาเครื่องแรก', detail: 'เปิด PowerShell แล้วลองรันโมเดล Gemma 3 หรือ Llama 3.2 ขนาดเล็ก', command: 'ollama run gemma3:4b' },
        ],
        verifyCommand: 'ollama --version && ollama list',
        verifyExpected: 'แสดงเวอร์ชัน ollama และรายการโมเดลที่โหลดไว้',
      },
      macos: {
        estimatedTime: '5–10 นาที',
        prerequisites: ['macOS 12 ขึ้นไป', 'RAM อย่างน้อย 8–16 GB'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew และเปิดแอป Ollama', detail: 'ติดตั้งแล้วเปิดแอปจาก Applications เพื่อให้ Ollama Server ทำงานบน Menu Bar', command: 'brew install --cask ollama' },
          { title: 'ทดสอบรันโมเดลแรกใน Terminal', detail: 'ดาวน์โหลดและแชตกับโมเดลในเครื่องได้ทันที', command: 'ollama run gemma3:4b' },
        ],
        verifyCommand: 'ollama --version',
        verifyExpected: 'ollama version 0.x.x',
      },
    },
    guideSteps: [
      { title: 'เชื่อมต่อผ่าน Local REST API', description: 'ยิง POST ไปที่ http://localhost:11434/api/generate จาก Python หรือ Node.js ได้เลย' },
    ],
    commands: [
      { id: 'ol-run', label: 'ดาวน์โหลดและรันโมเดลใน Terminal', description: 'เริ่มแชตกับโมเดลในเครื่อง (พิมพ์ /bye เพื่อออก)', group: 'cli', command: { windows: 'ollama run gemma3:4b', macos: 'ollama run gemma3:4b' } },
      { id: 'ol-list', label: 'ดูโมเดลทั้งหมดที่โหลดไว้', description: 'เช็กชื่อและขนาดพื้นที่ของโมเดลในเครื่อง', group: 'cli', command: { windows: 'ollama list', macos: 'ollama list' } },
      { id: 'ol-rm', label: 'ลบโมเดลที่ไม่ใช้เพื่อคืนพื้นที่', description: 'ลบไฟล์โมเดลออกจากดิสก์', group: 'cli', command: { windows: 'ollama rm gemma3:4b', macos: 'ollama rm gemma3:4b' } },
    ],
  },

  // =========================================================================
  // 7. UI/UX, 3D & DOCS (4 tools)
  // =========================================================================
  {
    id: 'figma',
    name: 'Figma Desktop',
    developer: 'Figma Inc.',
    category: 'design-docs',
    categoryLabel: 'UI/UX, 3D & Docs',
    license: 'ฟรีสำหรับนักศึกษา (Education Plan)',
    installComplexity: 'easy',
    shortDesc: 'เครื่องมือออกแบบ UI/UX, Wireframe และ Prototype พร้อมทำ Flowchart ร่วมกับทีม',
    overview:
      'Figma Desktop คือมาตรฐานของการออกแบบหน้าจอเว็บไซต์และแอปพลิเคชัน นักเรียน IT ใช้สำหรับออกแบบ Mockup ก่อนลงมือเขียนโค้ดจริง รวมถึงใช้ FigJam วาดแผนภาพ Architecture, Use Case และ Flow ระบบร่วมกับเพื่อนแบบเรียลไทม์',
    studentUseCases: [
      'ออกแบบ Wireframe และ Prototype ส่งวิชา HCI และ Software Engineering',
      'ดูค่าสี ระยะห่าง และขนาดตัวอักษรเพื่อนำไปเขียน CSS / Tailwind ได้ตรงเป๊ะ',
      'ใช้ FigJam วาด System Flowchart และ Brainstorm งานกลุ่มพร้อมกัน',
    ],
    recommendedAddons: [
      { name: 'Lucide Icons Plugin', detail: 'ดึงไอคอนลายเส้นคมชัดเข้าสู่หน้าออกแบบได้ทันที' },
    ],
    accentColor: '#A259FF',
    iconKey: 'figma',
    docsUrl: 'https://help.figma.com/',
    downloads: {
      windows: {
        url: 'https://www.figma.com/download/desktop/win',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '112 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Figma.Figma',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'รองรับฟอนต์ภาษาไทยที่ติดตั้งในเครื่อง (Local Fonts) อัตโนมัติ',
      },
      macos: {
        url: 'https://www.figma.com/download/desktop/mac-arm',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '124 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask figma',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'ทำงานลื่นกว่าบนเบราว์เซอร์และสลับแท็บไฟล์ออกแบบได้เร็วกว่า',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['บัญชี Figma (แนะนำยืนยันสิทธิ์ฟรีที่ figma.com/education)'],
        steps: [
          { title: 'ติดตั้ง Figma Desktop', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget แล้วล็อกอินผ่านเบราว์เซอร์', command: 'winget install -e --id Figma.Figma' },
        ],
      },
      macos: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['บัญชี Figma'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งเข้า Applications แล้วล็อกอินใช้งานได้ทันที', command: 'brew install --cask figma' },
        ],
      },
    },
    guideSteps: [
      { title: 'ใช้ Auto Layout ออกแบบให้ตรงกับ CSS Flexbox', description: 'เลือกองค์ประกอบแล้วกด Shift + A เพื่อจัดระยะห่างและ Padding อัตโนมัติ' },
    ],
    commands: [
      { id: 'fg-frame', label: 'สร้าง Frame หน้าจอใหม่', description: 'เลือกขนาด Desktop / Mobile ทันที', group: 'shortcut', command: { windows: 'F', macos: 'F' } },
      { id: 'fg-auto', label: 'เพิ่ม Auto Layout', description: 'จัดกลุ่มองค์ประกอบแบบยืดหยุ่นเหมือน Flexbox', group: 'shortcut', command: { windows: 'Shift + A', macos: 'Shift + A' } },
      { id: 'fg-comp', label: 'สร้าง Component', description: 'สร้างแม่แบบปุ่มหรือการ์ดเพื่อนำกลับมาใช้ซ้ำ', group: 'shortcut', command: { windows: 'Ctrl + Alt + K', macos: 'Cmd + Option + K' } },
      { id: 'fg-act', label: 'เปิด Quick Actions / Plugin', description: 'ค้นหาคำสั่งหรือ Plugin ด่วน', group: 'shortcut', command: { windows: 'Ctrl + /', macos: 'Cmd + /' } },
    ],
  },
  {
    id: 'obsidian',
    name: 'Obsidian',
    developer: 'Dynalist Inc.',
    category: 'design-docs',
    categoryLabel: 'UI/UX, 3D & Docs',
    license: 'ฟรีสำหรับการใช้งานส่วนตัว',
    installComplexity: 'easy',
    shortDesc: 'แอปจดบันทึกด้วย Markdown เก็บโน้ตเรียน โค้ดสั้นๆ และเชื่อมโยงความรู้แบบกราฟ',
    overview:
      'Obsidian เก็บทุกโน้ตเป็นไฟล์ Markdown (.md) ในเครื่องของคุณเอง รองรับการแทรกบล็อกโค้ดแบบไฮไลต์สี, สูตรคณิตศาสตร์ LaTeX และแผนภาพ Mermaid เหมาะมากสำหรับสรุปเนื้อหาสอบและเก็บคลังคำสั่งส่วนตัว',
    studentUseCases: [
      'สรุปเลกเชอร์แต่ละวิชาพร้อมวาง Code Block ที่อ่านง่ายและคัดลอกใช้ต่อได้',
      'วาด Flowchart หรือ ER Diagram ด้วย Mermaid ในหน้าบันทึกเดียวกัน',
      'เก็บโน้ตคำสั่ง Linux, SQL และวิธีแก้บั๊กไว้ค้นหาภายหลัง',
    ],
    recommendedAddons: [
      { name: 'Excalidraw Plugin', detail: 'วาดไดอะแกรมและสเก็ตช์ระบบในโน้ตได้โดยตรง' },
      { name: 'Obsidian Git', detail: 'ซิงก์โน้ตเรียนทุกเครื่องฟรีผ่าน Private Repo บน GitHub' },
    ],
    accentColor: '#7C3AED',
    iconKey: 'obsidian',
    docsUrl: 'https://help.obsidian.md/',
    downloads: {
      windows: {
        url: 'https://obsidian.md/download',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '78 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Obsidian.Obsidian',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ไฟล์โน้ตทั้งหมดเป็น .md เปิดแก้ไขด้วย VS Code ได้ด้วย',
      },
      macos: {
        url: 'https://obsidian.md/download',
        installerLabel: 'macOS Universal (.dmg)',
        fileSize: '120 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask obsidian',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'เก็บ Vault บน iCloud Drive เพื่อซิงก์ข้าม Mac / iPad ฟรี',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['Windows 10/11'],
        steps: [
          { title: 'ติดตั้งและสร้าง Vault แรก', detail: 'ติดตั้งแล้วเลือก Create new vault ตั้งชื่อเช่น IT-Study-Notes', command: 'winget install -e --id Obsidian.Obsidian' },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งแล้วสร้าง Vault เก็บโน้ตได้ทันที', command: 'brew install --cask obsidian' },
        ],
      },
    },
    guideSteps: [
      { title: 'เชื่อมโน้ตที่เกี่ยวข้องด้วย [[WikiLink]]', description: 'พิมพ์ [[ชื่อโน้ต]] เพื่อลิงก์เนื้อหาแต่ละวิชาเข้าหากันแล้วเปิดดูใน Graph View' },
    ],
    commands: [
      { id: 'obs-open', label: 'เปิด Quick Switcher สลับโน้ต', description: 'ค้นหาและเปิดโน้ตทันที', group: 'shortcut', command: { windows: 'Ctrl + O', macos: 'Cmd + O' } },
      { id: 'obs-cmd', label: 'เปิด Command Palette', description: 'เรียกใช้คำสั่งทั้งหมด เช่น Export PDF', group: 'shortcut', command: { windows: 'Ctrl + P', macos: 'Cmd + P' } },
      { id: 'obs-mode', label: 'สลับโหมดแก้ไข / โหมดอ่าน', description: 'สลับดูหน้าตาเอกสารที่จัดรูปแบบแล้ว', group: 'shortcut', command: { windows: 'Ctrl + E', macos: 'Cmd + E' } },
      { id: 'obs-merm', label: 'สร้าง Flowchart ด้วย Mermaid', description: 'วางบล็อกนี้ในโน้ตเพื่อสร้างแผนภาพอัตโนมัติ', group: 'config', command: { windows: '```mermaid\ngraph LR\n  Client --> API --> DB\n```', macos: '```mermaid\ngraph LR\n  Client --> API --> DB\n```' } },
    ],
  },
  {
    id: 'notion',
    name: 'Notion Desktop',
    developer: 'Notion Labs',
    category: 'design-docs',
    categoryLabel: 'UI/UX, 3D & Docs',
    license: 'ฟรีสำหรับนักศึกษา (Plus Education)',
    installComplexity: 'easy',
    shortDesc: 'พื้นที่ทำงานรวมเอกสาร ตาราง Kanban แบ่งงานกลุ่ม และวางแผนโปรเจกต์จบ',
    overview:
      'Notion Desktop ช่วยให้นักเรียน IT จัดการตารางเรียน แบ่งหน้าที่งานกลุ่มแบบ Kanban Board เก็บเอกสารสเปกโปรเจกต์ และทำงานร่วมกับเพื่อนในทีมแบบเรียลไทม์ นักศึกษาใช้อีเมลสถาบันอัปเกรดเป็นแผน Plus ฟรี',
    studentUseCases: [
      'วางแผน Sprint และแบ่งงานในโปรเจกต์กลุ่มด้วยบอร์ด Kanban',
      'รวบรวมเอกสาร SRS, Meeting Notes และลิงก์สำคัญของโปรเจกต์จบไว้ในที่เดียว',
    ],
    recommendedAddons: [],
    accentColor: '#0F172A',
    iconKey: 'notion',
    docsUrl: 'https://www.notion.so/help',
    downloads: {
      windows: {
        url: 'https://www.notion.so/desktop',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '126 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Notion.Notion',
        requirements: 'Windows 10 / 11 (64-bit)',
        architectureNote: 'ใช้อีเมล .ac.th / .edu สมัครเพื่อปลดล็อกสิทธิ์ Education Plus ฟรี',
      },
      macos: {
        url: 'https://www.notion.so/desktop',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '142 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask notion',
        requirements: 'macOS 12 ขึ้นไป',
        architectureNote: 'รองรับแท็บหลายหน้าและแจ้งเตือนงานกลุ่มบน Desktop',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['บัญชี Notion'],
        steps: [
          { title: 'ติดตั้ง Notion Desktop', detail: 'รันตัวติดตั้ง .exe หรือใช้ winget แล้วล็อกอินบัญชี', command: 'winget install -e --id Notion.Notion' },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['บัญชี Notion'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'ติดตั้งเข้า Applications แล้วล็อกอินใช้งานได้ทันที', command: 'brew install --cask notion' },
        ],
      },
    },
    guideSteps: [
      { title: 'ใช้คำสั่ง / (Slash Command) สร้างทุกองค์ประกอบ', description: 'พิมพ์ /code เพื่อวางโค้ด, /table เพื่อสร้างตาราง หรือ /board เพื่อสร้างกระดานแบ่งงานกลุ่ม' },
    ],
    commands: [
      { id: 'nt-search', label: 'ค้นหาหน้าเอกสารทั้งหมด', description: 'กระโดดไปยังหน้าใดก็ได้ใน Workspace', group: 'shortcut', command: { windows: 'Ctrl + K', macos: 'Cmd + K' } },
      { id: 'nt-code', label: 'แทรกบล็อกโค้ดอย่างรวดเร็ว', description: 'พิมพ์ในหน้าเอกสารเพื่อสร้าง Code Block', group: 'config', command: { windows: '/code', macos: '/code' } },
      { id: 'nt-dark', label: 'สลับโหมดมืด/สว่างใน Notion', description: 'สลับธีมทันทีด้วยคีย์ลัด', group: 'shortcut', command: { windows: 'Ctrl + Shift + L', macos: 'Cmd + Shift + L' } },
    ],
  },
  {
    id: 'blender',
    name: 'Blender',
    developer: 'Blender Foundation',
    category: 'design-docs',
    categoryLabel: 'UI/UX, 3D & Docs',
    license: 'ฟรี / Open Source',
    installComplexity: 'moderate',
    shortDesc: 'โปรแกรมปั้นโมเดล 3D, แอนิเมชัน และสร้าง Asset สำหรับเกม Unity / Unreal / Three.js',
    overview:
      'Blender คือซอฟต์แวร์ 3D Open Source ระดับอุตสาหกรรมที่ใช้ฟรี 100% นักเรียน IT ใช้ในวิชา Computer Graphics, Game Development และสร้างโมเดล .glb/.gltf ไปแสดงผลบนเว็บไซต์ด้วย Three.js',
    studentUseCases: [
      'สร้างโมเดล 3D และส่งออกไฟล์ .glb สำหรับเกมและเว็บ 3D (Three.js)',
      'เรียนพื้นฐาน Modeling, UV Mapping, Lighting และ Rendering ในวิชา Computer Graphics',
    ],
    recommendedAddons: [
      { name: 'Node Wrangler (Built-in)', detail: 'เปิดใช้ใน Preferences > Add-ons เพื่อจัดการ Material Shader ได้เร็วขึ้นมาก' },
    ],
    accentColor: '#E87D0D',
    iconKey: 'blender',
    docsUrl: 'https://docs.blender.org/manual/en/latest/',
    downloads: {
      windows: {
        url: 'https://www.blender.org/download/',
        installerLabel: 'Windows Installer (.msi)',
        fileSize: '335 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id BlenderFoundation.Blender',
        requirements: 'Windows 10/11 64-bit, RAM แนะนำ 16 GB, การ์ดจอแยกจะเรนเดอร์เร็วมาก',
        architectureNote: 'อย่าลืมเปิดใช้ GPU Rendering (CUDA/OptiX/HIP) ใน Edit > Preferences > System',
      },
      macos: {
        url: 'https://www.blender.org/download/',
        installerLabel: 'macOS Apple Silicon / Intel (.dmg)',
        fileSize: '345 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask blender',
        requirements: 'macOS 12 ขึ้นไป (ชิป Apple Silicon รองรับ Metal GPU Rendering)',
        architectureNote: 'เปิดใช้ Metal ใน Preferences > System > Cycles Render Devices เพื่อให้เรนเดอร์ไวขึ้นมาก',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['อัปเดตไดรเวอร์การ์ดจอ (NVIDIA/AMD/Intel) ให้เป็นเวอร์ชันล่าสุด'],
        steps: [
          { title: 'ติดตั้ง Blender', detail: 'รันตัวติดตั้ง .msi หรือใช้ winget', command: 'winget install -e --id BlenderFoundation.Blender' },
          { title: 'เปิดใช้งาน GPU เร่งความเร็วเรนเดอร์', detail: 'เปิดแอป > Edit > Preferences > System > เลือก OptiX (สำหรับ NVIDIA RTX) หรือ CUDA/HIP แล้วติ๊กถูกที่การ์ดจอของคุณ' },
        ],
      },
      macos: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['macOS 12 ขึ้นไป'],
        steps: [
          { title: 'ติดตั้งผ่าน Homebrew หรือ .dmg', detail: 'เลือกเวอร์ชัน Apple Silicon (M1–M4) หรือ Intel ให้ตรงเครื่อง', command: 'brew install --cask blender' },
          { title: 'เปิดใช้งาน Metal GPU', detail: 'ไปที่ Blender > Settings > System > Cycles Render Devices > เลือกแท็บ Metal แล้วติ๊กถูกชิป Apple GPU' },
        ],
      },
    },
    guideSteps: [
      { title: 'ส่งออกโมเดล 3D สำหรับเว็บและเกม (.glb)', description: 'ไปที่ File > Export > glTF 2.0 (.glb/.gltf) ซึ่งเป็นฟอร์แมตมาตรฐานที่เบาและใช้กับ Three.js / Unity ได้ทันที' },
    ],
    commands: [
      { id: 'bl-grab', label: 'เลื่อนตำแหน่งวัตถุ (Grab/Move)', description: 'กด G ตามด้วย X, Y หรือ Z เพื่อล็อกแกน', group: 'shortcut', command: { windows: 'G (ตามด้วย X / Y / Z)', macos: 'G (ตามด้วย X / Y / Z)' } },
      { id: 'bl-rot', label: 'หมุนวัตถุ (Rotate)', description: 'กด R ตามด้วยแกนและองศา เช่น R Z 90', group: 'shortcut', command: { windows: 'R', macos: 'R' } },
      { id: 'bl-scale', label: 'ย่อ-ขยายวัตถุ (Scale)', description: 'ปรับขนาดโมเดลที่เลือก', group: 'shortcut', command: { windows: 'S', macos: 'S' } },
      { id: 'bl-tab', label: 'สลับ Object Mode / Edit Mode', description: 'เข้าแก้ไขจุด Vertex / Edge / Face', group: 'shortcut', command: { windows: 'Tab', macos: 'Tab' } },
    ],
  },
];
