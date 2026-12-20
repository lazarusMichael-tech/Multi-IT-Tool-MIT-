import type { ITTool } from '../types/toolkit';

export const ADDITIONAL_TOOLS: ITTool[] = [
  {
    id: 'mysql-server',
    name: 'MySQL Community Server',
    developer: 'Oracle Corporation',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / GPL Open Source',
    installComplexity: 'complex',
    shortDesc: 'เซิร์ฟเวอร์ฐานข้อมูล MySQL แท้สำหรับเชื่อมต่อกับ MySQL Workbench, DBeaver, Spring Boot และ Node.js',
    overview:
      'MySQL Community Server คือตัวฐานข้อมูลจริงที่ทำงานอยู่เบื้องหลัง (พอร์ต 3306) ต่างจาก MySQL Workbench ที่เป็นเพียงหน้าจอจัดการ เหมาะสำหรับวิชา Database Design, Web Backend และระบบจริงที่ต้องการความเสถียรสูง',
    studentUseCases: [
      'รันฐานข้อมูล MySQL แท้คู่กับ MySQL Workbench หรือ DBeaver โดยไม่ต้องเปิด XAMPP',
      'เชื่อมต่อกับโปรเจกต์ Spring Boot (Java), Express/Prisma (Node.js) และ Laravel (PHP)',
      'ฝึกสร้าง User, กำหนดสิทธิ์ GRANT และสำรองข้อมูลด้วย mysqldump',
    ],
    recommendedAddons: [
      { name: 'MySQL Workbench', detail: 'หน้าจอ GUI สำหรับออกแบบ ER Diagram และเขียนคำสั่ง SQL' },
      { name: 'DBeaver Community', detail: 'โปรแกรมจัดการฐานข้อมูลที่ต่อได้ทั้ง MySQL, PostgreSQL และ SQLite' },
    ],
    accentColor: '#00758F',
    iconKey: 'mysql',
    docsUrl: 'https://dev.mysql.com/doc/refman/8.4/en/',
    downloads: {
      windows: {
        url: 'https://dev.mysql.com/downloads/mysql/',
        installerLabel: 'MySQL Installer / MSI (64-bit)',
        fileSize: '310 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Oracle.MySQL',
        requirements: 'Windows 10/11 64-bit · RAM 4 GB+',
        architectureNote: 'แนะนำตั้งค่าเป็น Windows Service (MySQL80/MySQL84) เพื่อให้เปิดเครื่องแล้วใช้งานได้ทันที',
      },
      macos: {
        url: 'https://dev.mysql.com/downloads/mysql/',
        installerLabel: 'macOS DMG / Homebrew',
        fileSize: '280 MB',
        packageManager: 'brew',
        cliCommand: 'brew install mysql',
        requirements: 'macOS 13+ · Apple Silicon & Intel',
        architectureNote: 'ติดตั้งผ่าน Homebrew จะจัดการ Start/Stop Service ด้วยคำสั่ง brew services ได้ง่ายกว่า',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '8–12 นาที',
        prerequisites: [
          'ตรวจสอบว่าไม่ได้เปิด MySQL ของ XAMPP ค้างอยู่ (เพื่อไม่ให้พอร์ต 3306 ชนกัน)',
          'เตรียมรหัสผ่านสำหรับบัญชี root ไว้จดบันทึก',
        ],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง MySQL Server ด้วย winget หรือตัวติดตั้ง MSI',
            detail: 'รันคำสั่ง winget ด้านล่าง หรือดาวน์โหลด MySQL Community Server MSI จากเว็บทางการแล้วเลือก Setup Type เป็น Typical',
            command: 'winget install -e --id Oracle.MySQL',
          },
          {
            title: 'ขั้นตอนที่ 2: รัน MySQL Configurator เพื่อกำหนดพอร์ตและรหัสผ่าน root',
            detail: 'เปิดโปรแกรม MySQL Configurator จาก Start Menu > เลือก Port 3306 > ตั้งรหัสผ่านบัญชี root > ติ๊ก "Configure MySQL Server as a Windows Service" แล้วกด Execute',
            warning: 'จำรหัสผ่าน root ให้แม่น เพราะต้องใช้ตอนเชื่อมต่อจาก MySQL Workbench และโค้ด Backend',
          },
          {
            title: 'ขั้นตอนที่ 3: เพิ่มโฟลเดอร์ bin เข้า PATH (เพื่อให้พิมพ์ mysql ใน Terminal ได้)',
            detail: 'เปิด Edit the system environment variables > Environment Variables > Path > เพิ่ม C:\\Program Files\\MySQL\\MySQL Server 8.4\\bin แล้วเปิด PowerShell ใหม่',
          },
        ],
        verifyCommand: 'mysql --version',
        verifyExpected: 'แสดง mysql Ver 8.4.x หรือ 8.0.x',
        troubleshooting: [
          {
            problem: 'Port 3306 ถูกใช้งานอยู่แล้ว (เชื่อมต่อไม่ได้)',
            solution: 'ปิด MySQL ใน XAMPP Control Panel หรือเปลี่ยนพอร์ตของตัวใดตัวหนึ่งเป็น 3307',
          },
          {
            problem: 'พิมพ์ mysql แล้วขึ้น not recognized',
            solution: 'ยังไม่ได้เพิ่มโฟลเดอร์ bin ของ MySQL ลงใน System PATH หรือยังไม่ได้ปิดแล้วเปิด PowerShell ใหม่',
          },
        ],
      },
      macos: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง MySQL ผ่าน Homebrew',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้ง MySQL Community Server เวอร์ชันเสถียร',
            command: 'brew install mysql',
          },
          {
            title: 'ขั้นตอนที่ 2: เปิด Service และตั้งรหัสผ่าน root',
            detail: 'สั่งให้ MySQL ทำงานเบื้องหลังอัตโนมัติ แล้วตั้งรหัสผ่านบัญชี root ด้วย mysql_secure_installation',
            command: 'brew services start mysql && mysql_secure_installation',
          },
        ],
        verifyCommand: 'mysql -u root -p -e "SELECT VERSION();"',
        verifyExpected: 'แสดงเลขเวอร์ชันของ MySQL Server เมื่อใส่รหัสผ่านถูกต้อง',
      },
    },
    guideSteps: [
      {
        title: 'เข้าสู่ระบบฐานข้อมูลผ่าน Terminal',
        description: 'ล็อกอินด้วยบัญชี root เพื่อเริ่มสร้างฐานข้อมูลและตาราง',
        codeSnippet: {
          windows: 'mysql -u root -p',
          macos: 'mysql -u root -p',
        },
      },
      {
        title: 'สร้างฐานข้อมูลและบัญชีผู้ใช้สำหรับโปรเจกต์',
        description: 'แยกบัญชีผู้ใช้สำหรับแต่ละโปรเจกต์แทนการใช้ root โดยตรงเพื่อความปลอดภัย',
        codeSnippet: {
          windows: "CREATE DATABASE student_db CHARACTER SET utf8mb4;\nCREATE USER 'dev'@'localhost' IDENTIFIED BY 'DevPass123!';\nGRANT ALL PRIVILEGES ON student_db.* TO 'dev'@'localhost';",
          macos: "CREATE DATABASE student_db CHARACTER SET utf8mb4;\nCREATE USER 'dev'@'localhost' IDENTIFIED BY 'DevPass123!';\nGRANT ALL PRIVILEGES ON student_db.* TO 'dev'@'localhost';",
        },
      },
    ],
    commands: [
      {
        id: 'mysql-login',
        label: 'ล็อกอินเข้า MySQL Shell',
        description: 'เชื่อมต่อฐานข้อมูลด้วยบัญชี root',
        group: 'cli',
        command: { windows: 'mysql -u root -p', macos: 'mysql -u root -p' },
      },
      {
        id: 'mysql-dump',
        label: 'สำรองฐานข้อมูลเป็นไฟล์ .sql',
        description: 'ส่งออกโครงสร้างและข้อมูลทั้งหมดเพื่อส่งงานหรือย้ายเครื่อง',
        group: 'cli',
        command: {
          windows: 'mysqldump -u root -p student_db > backup.sql',
          macos: 'mysqldump -u root -p student_db > backup.sql',
        },
      },
      {
        id: 'mysql-service',
        label: 'ตรวจสอบสถานะ Service MySQL',
        description: 'ดูว่าเซิร์ฟเวอร์ MySQL กำลังทำงานอยู่หรือไม่',
        group: 'config',
        command: {
          windows: 'Get-Service MySQL*',
          macos: 'brew services list | grep mysql',
        },
      },
    ],
  },
  {
    id: 'sqlite-browser',
    name: 'DB Browser for SQLite',
    developer: 'DB4S Contributors',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมเปิดดู แก้ไข และรัน SQL บนไฟล์ฐานข้อมูล .sqlite / .db แบบเบา ไม่ต้องลง Server',
    overview:
      'DB Browser for SQLite (DB4S) ช่วยให้นักเรียนเปิดไฟล์ฐานข้อมูล SQLite ที่สร้างจาก Python, Flutter, Android, Electron หรือ Prisma เพื่อตรวจดูข้อมูล แก้ไขแถว และนำเข้าไฟล์ CSV ได้ทันที',
    studentUseCases: [
      'ตรวจสอบข้อมูลในไฟล์ .db ของโปรเจกต์ Python (sqlite3 / Django / Flask)',
      'เปิดดูฐานข้อมูลออฟไลน์ของแอปมือถือ Flutter / Android',
      'นำเข้าไฟล์ Excel/CSV มาฝึกเขียนคำสั่ง SELECT, JOIN และ GROUP BY',
    ],
    recommendedAddons: [
      { name: 'SQLite3 CLI', detail: 'คำสั่ง sqlite3 ใน Terminal สำหรับสคริปต์อัตโนมัติ' },
    ],
    accentColor: '#003B57',
    iconKey: 'sqlite',
    docsUrl: 'https://sqlitebrowser.org/dl/',
    downloads: {
      windows: {
        url: 'https://sqlitebrowser.org/dl/',
        installerLabel: 'Windows Installer (.msi)',
        fileSize: '18 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id DBBrowserForSQLite.DBBrowserForSQLite',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'ขนาดเล็กมาก เปิดใช้งานได้ทันที ไม่ต้องรัน Service เบื้องหลัง',
      },
      macos: {
        url: 'https://sqlitebrowser.org/dl/',
        installerLabel: 'macOS Universal DMG / Homebrew',
        fileSize: '26 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask db-browser-for-sqlite',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'รองรับทั้งชิป Apple Silicon และ Intel ในตัวเดียว',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['ไม่มีเงื่อนไขเพิ่มเติม'],
        steps: [
          {
            title: 'ติดตั้งผ่าน winget หรือไฟล์ MSI',
            detail: 'รันคำสั่ง winget หรือดับเบิลคลิกไฟล์ติดตั้งแล้วกด Next จนเสร็จ',
            command: 'winget install -e --id DBBrowserForSQLite.DBBrowserForSQLite',
          },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว หรือดาวน์โหลดไฟล์ .dmg'],
        steps: [
          {
            title: 'ติดตั้งผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications',
            command: 'brew install --cask db-browser-for-sqlite',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'เปิดหรือสร้างไฟล์ฐานข้อมูล .db',
        description: 'กดปุ่ม "New Database" เพื่อสร้างไฟล์ใหม่ หรือลากไฟล์ .sqlite / .db มาวางในหน้าต่างโปรแกรมได้ทันที',
      },
      {
        title: 'กด Write Changes ทุกครั้งหลังแก้ไขข้อมูล',
        description: 'เมื่อเพิ่ม/แก้ไขข้อมูลในแท็บ Browse Data อย่าลืมกดปุ่ม "Write Changes" ด้านบนเพื่อบันทึกลงไฟล์จริง',
        tip: 'หากไม่กด Write Changes โปรแกรมภาษา Python หรือ Node.js จะยังมองไม่เห็นข้อมูลที่แก้ไว้',
      },
    ],
    commands: [
      {
        id: 'sqlite-exec',
        label: 'รันคำสั่ง SQL ในแท็บ Execute SQL',
        description: 'คีย์ลัดสำหรับรันคำสั่ง SQL ที่เขียนไว้ทันที',
        group: 'shortcut',
        command: { windows: 'Ctrl + Enter (หรือ F5)', macos: 'Cmd + Enter (หรือ F5)' },
      },
      {
        id: 'sqlite-save',
        label: 'บันทึกการเปลี่ยนแปลงลงไฟล์ (Write Changes)',
        description: 'บันทึกข้อมูลที่แก้ไขในหน้าจอ GUI ลงไฟล์ฐานข้อมูลจริง',
        group: 'shortcut',
        command: { windows: 'Ctrl + S', macos: 'Cmd + S' },
      },
    ],
  },
  {
    id: 'laragon',
    name: 'Laragon',
    developer: 'Le Ngoc Khoa (Laragon)',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี (เวอร์ชันเริ่มต้น / Education)',
    installComplexity: 'moderate',
    supportedOS: ['windows'],
    shortDesc: 'ตัวจำลองเซิร์ฟเวอร์ครบชุดสำหรับ Windows (PHP, MySQL, Nginx/Apache, Node.js) เบา เร็ว และไม่ค่อยชนพอร์ตแทน XAMPP',
    overview:
      'Laragon เป็นสภาพแวดล้อมพัฒนาเว็บฝั่ง Windows ที่ได้รับความนิยมสูงมากในกลุ่มนักพัฒนา PHP/Laravel และนักศึกษา IT เพราะกินแรมน้อยมาก สร้างโดเมนจำลอง (.test) ให้อัตโนมัติ และสลับเวอร์ชัน PHP/MySQL ได้ง่ายกว่า XAMPP',
    studentUseCases: [
      'รันโปรเจกต์ PHP, Laravel และ WordPress ด้วย URL สวยๆ เช่น http://myproject.test',
      'ใช้แทน XAMPP เมื่อเจอปัญหาพอร์ต Apache/MySQL ชนบ่อยบน Windows',
      'เปิดใช้งาน SSL (HTTPS) จำลองในเครื่องภายใน 1 คลิก',
    ],
    recommendedAddons: [
      { name: 'HeidiSQL (ติดมากับ Laragon)', detail: 'กดปุ่ม Database ใน Laragon เพื่อเปิดจัดการ MySQL ได้ทันที' },
      { name: 'Laravel Herd (หากใช้ macOS)', detail: 'ฝั่ง macOS เลือกใช้ Laravel Herd ที่แยกอยู่ในแค็ตตาล็อกแทนได้ทันที' },
    ],
    accentColor: '#0E83CD',
    iconKey: 'laragon',
    docsUrl: 'https://laragon.org/docs/',
    downloads: {
      windows: {
        url: 'https://laragon.org/download/',
        installerLabel: 'Laragon Full Installer (.exe)',
        fileSize: '175 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id LeNgocKhoa.Laragon',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'แนะนำติดตั้งไว้ที่ C:\\laragon (หลีกเลี่ยงโฟลเดอร์ที่มีช่องว่างหรือภาษาไทย)',
      },
      macos: {
        url: 'https://laragon.org/download/',
        installerLabel: 'รองรับเฉพาะ Windows (macOS ใช้ Laravel Herd แทน)',
        fileSize: 'Windows Only',
        packageManager: 'brew',
        cliCommand: 'open "https://laragon.org/download/"',
        requirements: 'รองรับเฉพาะ Windows 10/11',
        architectureNote: 'Laragon พัฒนาสำหรับ Windows เท่านั้น — ฝั่ง macOS ให้เลือกใช้ "Laravel Herd" ที่แยกอยู่ในแค็ตตาล็อกแทน',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '4 นาที',
        prerequisites: ['ปิด Apache/MySQL ของ XAMPP ก่อนเพื่อไม่ให้พอร์ต 80/3306 ชนกัน'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง Laragon ลงที่ C:\\laragon',
            detail: 'รันคำสั่ง winget หรือดาวน์โหลดตัวติดตั้ง Full Edition แล้วเลือกติ๊ก "Auto virtual hosts" เพื่อให้สร้างโดเมน .test อัตโนมัติ',
            command: 'winget install -e --id LeNgocKhoa.Laragon',
          },
          {
            title: 'ขั้นตอนที่ 2: กดปุ่ม Start All และทดสอบเปิดเว็บ',
            detail: 'เปิดโปรแกรม Laragon > กดปุ่ม Start All (กด Allow Firewall เมื่อ Windows ถาม) จากนั้นนำโฟลเดอร์โปรเจกต์ไปวางใน C:\\laragon\\www\\',
          },
        ],
        verifyCommand: 'php -v',
        verifyExpected: 'แสดง PHP 8.x เมื่อเปิดผ่าน Terminal ใน Laragon',
      },
      macos: {
        estimatedTime: '—',
        prerequisites: ['Laragon รองรับเฉพาะระบบปฏิบัติการ Windows'],
        steps: [
          {
            title: 'คำแนะนำสำหรับผู้ใช้ macOS',
            detail: 'Laragon ไม่มีเวอร์ชันสำหรับ macOS กรุณาเลือกติดตั้ง "Laravel Herd" ที่แยกอยู่ในหมวด Database & Backend แทน',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'สร้างโปรเจกต์ใหม่อย่างรวดเร็วด้วย Quick app',
        description: 'คลิกขวาที่หน้าต่าง Laragon > Quick app > เลือก Laravel, WordPress หรือ Blank Project ระบบจะสร้างโฟลเดอร์ ฐานข้อมูล และลิงก์ .test ให้เสร็จสรรพ',
      },
      {
        title: 'เปิด Terminal ที่มี PHP, Composer และ Node.js พร้อมใช้',
        description: 'กดปุ่ม Terminal บนหน้าต่าง Laragon เพื่อใช้งานคำสั่ง php, composer และ mysql โดยไม่ต้องตั้งค่า PATH เอง',
      },
    ],
    commands: [
      {
        id: 'laragon-www',
        label: 'เปิดโฟลเดอร์เก็บเว็บ (Document Root)',
        description: 'โฟลเดอร์สำหรับวางโค้ด PHP/Web เพื่อรันผ่านโดเมน .test',
        group: 'config',
        command: { windows: 'explorer C:\\laragon\\www', macos: 'explorer C:\\laragon\\www (เฉพาะ Windows)' },
      },
      {
        id: 'laragon-php-ver',
        label: 'เช็กเวอร์ชัน PHP และ Composer',
        description: 'ตรวจสอบเวอร์ชัน PHP และตัวจัดการแพ็กเกจที่พร้อมใช้งาน',
        group: 'cli',
        command: { windows: 'php -v && composer -V', macos: 'php -v && composer -V' },
      },
    ],
  },
  {
    id: 'laravel-herd',
    name: 'Laravel Herd',
    developer: 'Beyond Code & Laravel',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี (มีแพ็กเกจ Pro เพิ่มเติม)',
    installComplexity: 'easy',
    shortDesc: 'สภาพแวดล้อมพัฒนา PHP และ Laravel แบบ Native ที่เร็วที่สุด รองรับโดเมน .test อัตโนมัติทั้ง Windows และ macOS',
    overview:
      'Laravel Herd รวม PHP หลายเวอร์ชัน, Composer, Nginx และ Laravel CLI ไว้ในแอปเดียวที่เปิดแล้วใช้ได้ทันที ไม่ต้องตั้งค่าพอร์ตหรือ Virtual Host เอง พร้อมรองรับสลับเวอร์ชัน PHP ต่อโปรเจกต์ได้ในคลิกเดียว',
    studentUseCases: [
      'พัฒนาเว็บแอปพลิเคชันด้วย PHP และ Laravel พร้อมโดเมน http://project.test อัตโนมัติ',
      'สลับเวอร์ชัน PHP 8.2 / 8.3 / 8.4 ได้ทันทีโดยไม่ชนกับโปรเจกต์วิชาอื่น',
      'ใช้งาน PHP และ Composer ใน Terminal ได้ทันทีหลังติดตั้งโดยไม่ต้องตั้ง PATH เอง',
    ],
    recommendedAddons: [
      { name: 'DBeaver Community / TablePlus', detail: 'ใช้คู่กับ Herd เพื่อเชื่อมต่อและดูข้อมูลใน SQLite / MySQL / PostgreSQL' },
    ],
    accentColor: '#FF2D20',
    iconKey: 'laravel',
    docsUrl: 'https://herd.laravel.com/docs',
    downloads: {
      windows: {
        url: 'https://herd.laravel.com/windows',
        installerLabel: 'Laravel Herd Windows Installer (.exe)',
        fileSize: '98 MB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://herd.laravel.com/windows"',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'ดาวน์โหลดตัวติดตั้งทางการ (.exe) จาก herd.laravel.com/windows แล้วกดติดตั้งได้ทันที',
      },
      macos: {
        url: 'https://herd.laravel.com/',
        installerLabel: 'Laravel Herd macOS DMG / Homebrew Cask',
        fileSize: '95 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask herd',
        requirements: 'macOS 13+ · Apple Silicon & Intel',
        architectureNote: 'เป็นเครื่องมือพัฒนา PHP/Laravel ที่เร็วและเสถียรที่สุดบน macOS',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3 นาที',
        prerequisites: ['ปิด Apache/Nginx ที่ใช้พอร์ต 80 อยู่ก่อน'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดและติดตั้ง Laravel Herd สำหรับ Windows',
            detail: 'เปิดเว็บ herd.laravel.com/windows แล้วดาวน์โหลดไฟล์ .exe มาติดตั้ง เมื่อเปิดแอปครั้งแรก Herd จะตั้งค่า PHP, Composer และ Nginx ให้ครบอัตโนมัติ',
          },
          {
            title: 'ขั้นตอนที่ 2: วางโปรเจกต์ในโฟลเดอร์ Herd และเปิดเว็บ .test',
            detail: 'นำโฟลเดอร์โปรเจกต์ไปวางใน %USERPROFILE%\\Herd แล้วเปิดเบราว์เซอร์ไปที่ http://<ชื่อโฟลเดอร์>.test',
          },
        ],
        verifyCommand: 'herd --version && php -v',
        verifyExpected: 'แสดงเวอร์ชัน Herd และ PHP 8.x',
      },
      macos: {
        estimatedTime: '3 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ติดตั้ง Laravel Herd ผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างแล้วเปิดแอป Herd เพื่อเปิดใช้งาน PHP, Composer และโดเมน .test อัตโนมัติ',
            command: 'brew install --cask herd',
          },
        ],
        verifyCommand: 'herd --version && php -v',
        verifyExpected: 'แสดงเวอร์ชัน Herd และ PHP 8.x',
      },
    },
    guideSteps: [
      {
        title: 'สร้างโปรเจกต์ Laravel ใหม่ภายในไม่กี่วินาที',
        description: 'เข้าไปที่โฟลเดอร์ Herd แล้วใช้คำสั่ง laravel new เพื่อขึ้นโครงโปรเจกต์พร้อมเปิดดูที่ http://my-app.test ได้ทันที',
        codeSnippet: {
          windows: 'cd $env:USERPROFILE\\Herd && laravel new my-app',
          macos: 'cd ~/Herd && laravel new my-app',
        },
      },
    ],
    commands: [
      {
        id: 'herd-park',
        label: 'เพิ่มโฟลเดอร์ปัจจุบันให้รองรับโดเมน .test',
        description: 'ทุกโฟลเดอร์ย่อยในตำแหน่งนี้จะเข้าผ่าน http://<folder>.test ได้ทันที',
        group: 'cli',
        command: { windows: 'herd park', macos: 'herd park' },
      },
      {
        id: 'herd-php',
        label: 'เช็กเวอร์ชัน PHP และรายชื่อไซต์ทั้งหมด',
        description: 'ตรวจสอบเวอร์ชัน PHP ที่กำลังใช้งานและโดเมน .test ทั้งหมด',
        group: 'cli',
        command: { windows: 'herd parked && php -v', macos: 'herd parked && php -v' },
      },
    ],
  },
  {
    id: 'cpp-gcc',
    name: 'C / C++ (MSYS2 MinGW-w64 / GCC)',
    developer: 'MSYS2 & GNU Project',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / Open Source',
    installComplexity: 'complex',
    shortDesc: 'คอมไพเลอร์ภาษา C และ C++ มาตรฐาน (gcc, g++, gdb) สำหรับวิชาพื้นฐาน Programming และ Data Structures',
    overview:
      'นักศึกษา IT และวิทยาการคอมพิวเตอร์ปี 1 เกือบทุกสถาบันต้องเรียนเขียนโปรแกรมภาษา C/C++ ด้วย GCC หรือ Clang โดยบน Windows แนะนำติดตั้งผ่าน MSYS2 (UCRT64) ซึ่งเป็นวิธีทางการที่ VS Code แนะนำอย่างเป็นทางการ',
    studentUseCases: [
      'คอมไพล์และรันโค้ดวิชา Computer Programming (ภาษา C) และ Data Structures (C++)',
      'ใช้คู่กับ VS Code และส่วนขยาย C/C++ เพื่อกด Debug ดูค่าตัวแปรและ Pointer ทีละบรรทัด',
      'ฝึกโจทย์ Competitive Programming (POSN / LeetCode / Codeforces) ด้วย g++ มาตรฐาน C++20',
    ],
    recommendedAddons: [
      { name: 'C/C++ Extension Pack (VS Code)', detail: 'ช่วยให้ VS Code เติมโค้ด ตรวจ Error และสั่ง Debug ด้วย gdb ได้อัตโนมัติ' },
      { name: 'Code Runner (VS Code)', detail: 'กดปุ่ม Play มุมขวาบนเพื่อคอมไพล์และรันไฟล์ C/C++ อย่างรวดเร็ว' },
    ],
    accentColor: '#00599C',
    iconKey: 'cplusplus',
    docsUrl: 'https://code.visualstudio.com/docs/cpp/config-mingw',
    downloads: {
      windows: {
        url: 'https://www.msys2.org/',
        installerLabel: 'MSYS2 Installer (.exe)',
        fileSize: '95 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id MSYS2.MSYS2',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'หลังลง MSYS2 ต้องรันคำสั่ง pacman เพื่อติดตั้งแพ็กเกจ gcc/g++ และเพิ่ม C:\\msys64\\ucrt64\\bin เข้า PATH',
      },
      macos: {
        url: 'https://developer.apple.com/xcode/resources/',
        installerLabel: 'Xcode Command Line Tools / Homebrew GCC',
        fileSize: '450 MB',
        packageManager: 'brew',
        cliCommand: 'brew install gcc',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'macOS มี clang++ จาก xcode-select --install หรือจะลง GNU GCC เพิ่มผ่าน Homebrew ก็ได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '8–12 นาที',
        prerequisites: ['เชื่อมต่ออินเทอร์เน็ตสำหรับโหลดแพ็กเกจ toolchain ผ่าน pacman'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง MSYS2',
            detail: 'รันคำสั่ง winget หรือดาวน์โหลดตัวติดตั้งจาก msys2.org แล้วติดตั้งไว้ที่ C:\\msys64',
            command: 'winget install -e --id MSYS2.MSYS2',
          },
          {
            title: 'ขั้นตอนที่ 2: ติดตั้ง MinGW-w64 GCC/G++ และ GDB ภายในหน้าต่าง MSYS2 UCRT64',
            detail: 'เปิดโปรแกรม "MSYS2 UCRT64" จาก Start Menu แล้ววางคำสั่งด้านล่าง กด Enter ยืนยัน (กด Y เมื่อถาม)',
            command: 'pacman -S --needed base-devel mingw-w64-ucrt-x86_64-toolchain',
          },
          {
            title: 'ขั้นตอนที่ 3: เพิ่ม C:\\msys64\\ucrt64\\bin เข้า Windows PATH',
            detail: 'ค้นหา "Edit environment variables for your account" > เลือก Path > Edit > New > พิมพ์ C:\\msys64\\ucrt64\\bin แล้วกด OK จากนั้นปิดแล้วเปิด PowerShell / VS Code ใหม่',
            warning: 'หากลืมเพิ่ม PATH พิมพ์ g++ ใน VS Code จะขึ้นว่าไม่พบคำสั่ง',
          },
        ],
        verifyCommand: 'g++ --version && gcc --version',
        verifyExpected: 'แสดง g++ (Rev..., Built by MSYS2 project) 14.x',
        troubleshooting: [
          {
            problem: 'ไฟล์โค้ด .exe รันแล้วหน้าต่างดำปิดหายไปทันที',
            solution: 'ให้รันผ่าน Terminal ของ VS Code (./main.exe) แทนการดับเบิลคลิกไฟล์ .exe โดยตรง',
          },
        ],
      },
      macos: {
        estimatedTime: '5 นาที',
        prerequisites: ['มีสิทธิ์ผู้ดูแลระบบบน macOS'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ติดตั้ง Xcode Command Line Tools (ได้ทั้ง clang, clang++, make)',
            detail: 'เปิด Terminal แล้วรันคำสั่งด้านล่างเพื่อดาวน์โหลดคอมไพเลอร์มาตรฐานของ macOS',
            command: 'xcode-select --install',
          },
          {
            title: 'ขั้นตอนที่ 2 (ทางเลือก): ติดตั้ง GNU GCC เพิ่มเติมผ่าน Homebrew',
            detail: 'หากวิชาเรียนต้องการฟีเจอร์เฉพาะของ GNU g++ (เช่น bits/stdc++.h) ให้ติดตั้ง gcc ผ่าน Homebrew',
            command: 'brew install gcc',
          },
        ],
        verifyCommand: 'clang++ --version',
        verifyExpected: 'แสดง Apple clang version ...',
      },
    },
    guideSteps: [
      {
        title: 'คอมไพล์และรันโปรแกรมภาษา C++ แรกของคุณ',
        description: 'สร้างไฟล์ main.cpp แล้วสั่งคอมไพล์เป็นไฟล์รันด้วย g++ พร้อมเปิดการแจ้งเตือนจุดผิดพลาด (-Wall)',
        codeSnippet: {
          windows: 'g++ -std=c++20 -Wall main.cpp -o main.exe && .\\main.exe',
          macos: 'clang++ -std=c++20 -Wall main.cpp -o main && ./main',
        },
      },
      {
        title: 'คอมไพล์ภาษา C ด้วย gcc',
        description: 'สำหรับวิชาภาษา C พื้นฐาน ให้ใช้คำสั่ง gcc แทน g++',
        codeSnippet: {
          windows: 'gcc -Wall hello.c -o hello.exe && .\\hello.exe',
          macos: 'clang -Wall hello.c -o hello && ./hello',
        },
      },
    ],
    commands: [
      {
        id: 'cpp-compile',
        label: 'คอมไพล์ C++ (มาตรฐาน C++20)',
        description: 'คอมไพล์ไฟล์โค้ด C++ พร้อมเปิดคำเตือนโค้ดทั้งหมด',
        group: 'cli',
        command: {
          windows: 'g++ -std=c++20 -Wall main.cpp -o main.exe',
          macos: 'clang++ -std=c++20 -Wall main.cpp -o main',
        },
      },
      {
        id: 'cpp-debug',
        label: 'คอมไพล์พร้อมข้อมูล Debug (-g)',
        description: 'ใส่ Debug Symbols เพื่อใช้ร่วมกับ gdb หรือ VS Code Debugger',
        group: 'cli',
        command: {
          windows: 'g++ -g main.cpp -o main.exe && gdb .\\main.exe',
          macos: 'clang++ -g main.cpp -o main && lldb ./main',
        },
      },
    ],
  },
  {
    id: 'dotnet-sdk',
    name: '.NET SDK (C#)',
    developer: 'Microsoft',
    category: 'web-runtime',
    categoryLabel: 'Web, Mobile & Languages',
    license: 'ฟรี / MIT Open Source',
    installComplexity: 'easy',
    shortDesc: 'ชุดพัฒนาภาษา C# และ .NET สำหรับวิชา OOP, เว็บ ASP.NET Core และงานสร้างเกมด้วย Unity',
    overview:
      '.NET SDK (เวอร์ชัน LTS) รวมทั้ง Runtime และ CLI สำหรับสร้าง รัน และทดสอบโปรเจกต์ภาษา C# ได้ครบทั้งบน Windows และ macOS ใช้งานได้ดีทั้งกับ VS Code และ Visual Studio Community',
    studentUseCases: [
      'เรียนวิชา Object-Oriented Programming (OOP) ด้วยภาษา C#',
      'สร้าง REST API และเว็บแอปพลิเคชันด้วย ASP.NET Core',
      'เขียนสคริปต์ C# และเชื่อมต่อเครื่องมือสำหรับสร้างเกมบน Unity',
    ],
    recommendedAddons: [
      { name: 'C# Dev Kit (VS Code)', detail: 'เติมโค้ด รัน Test และจัดการ Solution C# บน VS Code ได้สะดวก' },
      { name: 'Visual Studio Community', detail: 'IDE เต็มรูปแบบสำหรับ Windows Forms, WPF และ ASP.NET' },
    ],
    accentColor: '#512BD4',
    iconKey: 'dotnet',
    docsUrl: 'https://learn.microsoft.com/en-us/dotnet/',
    downloads: {
      windows: {
        url: 'https://dotnet.microsoft.com/en-us/download',
        installerLabel: '.NET 8 LTS SDK Installer (.exe)',
        fileSize: '215 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Microsoft.DotNet.SDK.8',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'รองรับ x64 และ ARM64 ติดตั้งแล้วเรียกคำสั่ง dotnet ใน Terminal ได้ทันที',
      },
      macos: {
        url: 'https://dotnet.microsoft.com/en-us/download',
        installerLabel: 'macOS PKG / Homebrew Cask',
        fileSize: '210 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask dotnet-sdk',
        requirements: 'macOS 13+ · Apple Silicon & Intel',
        architectureNote: 'Homebrew จะเลือกชุด SDK ที่ตรงกับชิป Apple Silicon หรือ Intel ให้อัตโนมัติ',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '3–4 นาที',
        prerequisites: ['ไม่มีเงื่อนไขเพิ่มเติม'],
        steps: [
          {
            title: 'ติดตั้ง .NET 8 LTS SDK',
            detail: 'รันคำสั่ง winget ด้านล่างแล้วปิด-เปิด Terminal ใหม่',
            command: 'winget install -e --id Microsoft.DotNet.SDK.8',
          },
        ],
        verifyCommand: 'dotnet --version',
        verifyExpected: 'แสดง 8.0.xxx หรือสูงกว่า',
      },
      macos: {
        estimatedTime: '3–4 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ติดตั้ง .NET SDK ผ่าน Homebrew',
            detail: 'รันคำสั่งด้านล่างแล้วเปิด Terminal ใหม่เพื่อตรวจสอบเวอร์ชัน',
            command: 'brew install --cask dotnet-sdk',
          },
        ],
        verifyCommand: 'dotnet --version',
        verifyExpected: 'แสดง 8.0.xxx หรือ 9.0.xxx',
      },
    },
    guideSteps: [
      {
        title: 'สร้างและรันโปรเจกต์ C# แรกใน 2 คำสั่ง',
        description: 'สร้างแอป Console ด้วย dotnet CLI แล้วสั่งรันได้ทันที',
        codeSnippet: {
          windows: 'dotnet new console -n HelloCSharp && cd HelloCSharp && dotnet run',
          macos: 'dotnet new console -n HelloCSharp && cd HelloCSharp && dotnet run',
        },
      },
    ],
    commands: [
      {
        id: 'dotnet-new',
        label: 'สร้างโปรเจกต์เว็บ API (ASP.NET Core)',
        description: 'ขึ้นโครงสร้าง Web API ภาษา C# พร้อมรัน',
        group: 'cli',
        command: {
          windows: 'dotnet new webapi -n MyApi',
          macos: 'dotnet new webapi -n MyApi',
        },
      },
      {
        id: 'dotnet-watch',
        label: 'รันแบบ Hot Reload (dotnet watch)',
        description: 'รีโหลดแอปอัตโนมัติทุกครั้งที่แก้โค้ดและกด Save',
        group: 'cli',
        command: { windows: 'dotnet watch run', macos: 'dotnet watch run' },
      },
    ],
  },
  {
    id: 'visual-studio',
    name: 'Visual Studio Community',
    developer: 'Microsoft',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรีสำหรับนักเรียนและบุคคลทั่วไป',
    installComplexity: 'complex',
    supportedOS: ['windows'],
    shortDesc: 'IDE ระดับโปรบน Windows สำหรับพัฒนา C#, C++, Windows Forms, ASP.NET และทำเกม Unity (แยกกับ VS Code)',
    overview:
      'Visual Studio Community เป็น IDE เต็มรูปแบบสำหรับ Windows (ต่างจาก Visual Studio Code ที่เป็น Editor น้ำหนักเบา) มีตัวออกแบบหน้าจอแบบลากวาง (WinForms/WPF), Debugger เชิงลึก และคอมไพเลอร์ C++/C# ในตัว',
    studentUseCases: [
      'สร้างแอปหน้าต่าง Windows Forms / WPF ส่งอาจารย์วิชา C# Programming',
      'พัฒนาและ Debug โปรเจกต์ภาษา C/C++ ขนาดใหญ่และเกม Unity / Unreal Engine',
      'พัฒนาเว็บองค์กรด้วย ASP.NET Core พร้อมเชื่อมต่อ SQL Server ในหน้าจอเดียว',
    ],
    recommendedAddons: [
      { name: 'Workload: .NET desktop development', detail: 'ติ๊กเลือกใน Visual Studio Installer เพื่อสร้างแอป C# WinForms/WPF' },
      { name: 'Workload: Desktop development with C++', detail: 'ติ๊กเลือกหากเรียนภาษา C++ หรือพัฒนาเกม Unreal Engine' },
    ],
    accentColor: '#5C2D91',
    iconKey: 'visualstudio',
    docsUrl: 'https://learn.microsoft.com/en-us/visualstudio/',
    downloads: {
      windows: {
        url: 'https://visualstudio.microsoft.com/vs/community/',
        installerLabel: 'Visual Studio 2022 Community Installer (.exe)',
        fileSize: '4.5 GB+ (ตาม Workload)',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Microsoft.VisualStudio.2022.Community',
        requirements: 'Windows 10/11 64-bit · RAM 8–16 GB · พื้นที่ว่าง 15 GB+',
        architectureNote: 'ต้องเลือก Workload ที่ต้องการในหน้า Visual Studio Installer (อย่าติ๊กทุกอันเพราะกินพื้นที่มาก)',
      },
      macos: {
        url: 'https://visualstudio.microsoft.com/vs/community/',
        installerLabel: 'รองรับเฉพาะ Windows (macOS ใช้ JetBrains Rider แทน)',
        fileSize: 'Windows Only',
        packageManager: 'brew',
        cliCommand: 'open "https://visualstudio.microsoft.com/vs/community/"',
        requirements: 'รองรับเฉพาะ Windows 10/11',
        architectureNote: 'Microsoft ยุติ Visual Studio for Mac แล้ว — ฝั่ง macOS เลือกติดตั้ง "JetBrains Rider" ที่แยกอยู่ในแค็ตตาล็อกแทนได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '15–25 นาที',
        prerequisites: ['พื้นที่ว่างในไดรฟ์ C: อย่างน้อย 15–20 GB', 'อินเทอร์เน็ตความเร็วสูง'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดและเปิด Visual Studio Installer',
            detail: 'รันคำสั่ง winget หรือเปิดไฟล์ติดตั้งจากเว็บไซต์ทางการ รอหน้าต่างเลือก Workloads ปรากฏขึ้น',
            command: 'winget install -e --id Microsoft.VisualStudio.2022.Community',
          },
          {
            title: 'ขั้นตอนที่ 2: เลือกเฉพาะ Workload ที่เรียนจริง',
            detail: 'ติ๊กเลือก ".NET desktop development" (สำหรับ C# WinForms) และ/หรือ "Desktop development with C++" แล้วกด Install',
            warning: 'หลีกเลี่ยงการติ๊กครบทุกช่อง เพราะขนาดติดตั้งจะพุ่งเกิน 50 GB',
          },
        ],
      },
      macos: {
        estimatedTime: '—',
        prerequisites: ['Visual Studio Community รองรับเฉพาะระบบปฏิบัติการ Windows'],
        steps: [
          {
            title: 'คำแนะนำสำหรับผู้ใช้ macOS',
            detail: 'Visual Studio for Mac ถูกยุติการพัฒนาแล้ว กรุณาเลือกติดตั้ง "JetBrains Rider" ที่แยกอยู่ในหมวด Code & IDE แทน',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'สร้างโปรเจกต์ใหม่แบบมีหน้าต่าง GUI',
        description: 'เปิด Visual Studio > Create a new project > ค้นหา "Windows Forms App" (C#) เพื่อเริ่มออกแบบหน้าจอแบบลากวางปุ่มและกล่องข้อความ',
      },
      {
        title: 'ตั้ง Breakpoint เพื่อไล่หาบั๊กทีละบรรทัด',
        description: 'คลิกหน้าเลขบรรทัดให้ขึ้นจุดสีแดงแล้วกด F5 เพื่อรันโปรแกรมแบบ Debug และส่องค่าตัวแปรแบบเรียลไทม์',
      },
    ],
    commands: [
      {
        id: 'vs-debug',
        label: 'เริ่มรันพร้อม Debug',
        description: 'คอมไพล์และรันโปรเจกต์พร้อมหยุดตาม Breakpoint',
        group: 'shortcut',
        command: { windows: 'F5', macos: 'F5 (เฉพาะ Windows)' },
      },
      {
        id: 'vs-format',
        label: 'จัดหน้าโค้ดอัตโนมัติทั้งไฟล์',
        description: 'จัดย่อหน้าและช่องว่างให้เป็นระเบียบทันที',
        group: 'shortcut',
        command: { windows: 'Ctrl + K, Ctrl + D', macos: 'Ctrl + K, Ctrl + D (เฉพาะ Windows)' },
      },
    ],
  },
  {
    id: 'rider',
    name: 'JetBrains Rider',
    developer: 'JetBrains',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรีสำหรับนักศึกษาและงาน Non-Commercial',
    installComplexity: 'moderate',
    shortDesc: 'IDE ข้ามแพลตฟอร์มระดับโปรสำหรับพัฒนา C#, .NET, ASP.NET Core และเกม Unity / Unreal Engine ทั้ง Windows และ macOS',
    overview:
      'JetBrains Rider คือ .NET IDE ความเร็วสูงที่ทำงานได้เหมือนกันทั้งบน Windows และ macOS มีฟีเจอร์ Refactor โค้ดอัจฉริยะ, Debugger ในตัว และรองรับโปรเจกต์ Unity / Godot / ASP.NET Core อย่างสมบูรณ์ พร้อมสิทธิ์ใช้งานฟรีสำหรับนักศึกษาและงานที่ไม่แสวงหากำไร',
    studentUseCases: [
      'พัฒนาโปรเจกต์ภาษา C# และ ASP.NET Core บน macOS หรือ Windows ด้วยความเร็วสูง',
      'เขียนสคริปต์ C# และ Debug เกม Unity / Unreal Engine ได้แม่นยำพร้อมแนะนำ Best Practice',
      'ใช้เครื่องมือ Refactor และ Unit Test Runner แบบครบวงจรในหน้าต่างเดียว',
    ],
    recommendedAddons: [
      { name: '.NET SDK (C#)', detail: 'ติดตั้ง .NET SDK ควบคู่เพื่อให้คอมไพล์และรันโปรเจกต์ C# ใน Rider ได้ทันที' },
    ],
    accentColor: '#C90F5E',
    iconKey: 'rider',
    docsUrl: 'https://www.jetbrains.com/help/rider/',
    downloads: {
      windows: {
        url: 'https://www.jetbrains.com/rider/download/',
        installerLabel: 'JetBrains Rider Windows Installer (.exe)',
        fileSize: '950 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id JetBrains.Rider',
        requirements: 'Windows 10/11 64-bit · RAM 8 GB+ · .NET SDK',
        architectureNote: 'ใช้งานฟรีสำหรับงานเรียนและ Non-Commercial หรือสมัคร JetBrains Student License ฟรีด้วยอีเมลสถาบัน',
      },
      macos: {
        url: 'https://www.jetbrains.com/rider/download/',
        installerLabel: 'JetBrains Rider macOS DMG / Homebrew Cask',
        fileSize: '980 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask rider',
        requirements: 'macOS 13+ · Apple Silicon & Intel · .NET SDK',
        architectureNote: 'เป็นตัวเลือกอันดับหนึ่งแทน Visual Studio for Mac สำหรับพัฒนา C#/.NET และ Unity บน macOS',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['ติดตั้ง .NET SDK (C#) แล้ว'],
        steps: [
          {
            title: 'ติดตั้ง JetBrains Rider ผ่าน winget หรือเว็บไซต์ทางการ',
            detail: 'รันคำสั่งด้านล่างแล้วเปิด Rider เลือกลงชื่อเข้าใช้ด้วยบัญชี JetBrains (เลือกสิทธิ์ Non-Commercial / Student ฟรี)',
            command: 'winget install -e --id JetBrains.Rider',
          },
        ],
      },
      macos: {
        estimatedTime: '5–8 นาที',
        prerequisites: ['ติดตั้ง .NET SDK แล้ว'],
        steps: [
          {
            title: 'ติดตั้ง JetBrains Rider ผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications และเปิดใช้งานสิทธิ์ฟรีสำหรับนักเรียน/Non-Commercial',
            command: 'brew install --cask rider',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ค้นหาทุกไฟล์ คลาส และคำสั่งด้วย Search Everywhere',
        description: 'กดปุ่ม Shift สองครั้งติดกันเพื่อค้นหาไฟล์ เมธอด หรือการตั้งค่าได้จากทุกจุดในโปรเจกต์',
      },
      {
        title: 'จัดรูปโค้ดและตรวจ Refactor อัตโนมัติ',
        description: 'กด Alt + Enter บนจุดที่ Rider ขีดเส้นเตือนเพื่อแก้ปัญหาหรือ Refactor โค้ดให้สะอาดขึ้นทันที',
      },
    ],
    commands: [
      {
        id: 'rider-search',
        label: 'ค้นหาทุกอย่างในโปรเจกต์ (Search Everywhere)',
        description: 'เปิดหน้าต่างค้นหาไฟล์ คลาส เมธอด และคำสั่งทั้งหมด',
        group: 'shortcut',
        command: { windows: 'Shift + Shift', macos: 'Shift + Shift' },
      },
      {
        id: 'rider-format',
        label: 'จัดหน้าโค้ดอัตโนมัติ (Reformat Code)',
        description: 'จัดย่อหน้าและสไตล์โค้ด C# ให้เป็นระเบียบทั้งไฟล์',
        group: 'shortcut',
        command: { windows: 'Ctrl + Alt + L', macos: 'Cmd + Option + L' },
      },
      {
        id: 'rider-debug',
        label: 'รันโปรเจกต์พร้อม Debugger',
        description: 'เริ่มรันและหยุดตาม Breakpoint ที่ตั้งไว้',
        group: 'shortcut',
        command: { windows: 'Alt + Shift + F9', macos: 'Cmd + D' },
      },
    ],
  },
  {
    id: 'cisco-packet-tracer',
    name: 'Cisco Packet Tracer',
    developer: 'Cisco Networking Academy',
    category: 'network-security',
    categoryLabel: 'Network & Cybersecurity',
    license: 'ฟรี (ลงทะเบียนบัญชี Cisco NetAcad ฟรี)',
    installComplexity: 'moderate',
    shortDesc: 'โปรแกรมจำลองเครือข่าย Router, Switch, VLAN, Routing และ IoT ตัวหลักของวิชา Computer Network',
    overview:
      'Cisco Packet Tracer คือโปรแกรมจำลองระบบเครือข่ายมาตรฐานที่เกือบทุกสถาบันใช้เรียนวิชา Computer Networks และเตรียมสอบ CCNA ช่วยให้นักเรียนฝึกต่อสาย LAN, ตั้งค่า VLAN, OSPF, DHCP และพิมพ์คำสั่ง Cisco IOS โดยไม่ต้องมีอุปกรณ์จริง',
    studentUseCases: [
      'ออกแบบและจำลองเครือข่ายองค์กร (Router, Switch, PC, Server, Wi-Fi)',
      'ฝึกตั้งค่า VLAN, Trunking, Inter-VLAN Routing, RIP/OSPF และ ACL',
      'ดูการเดินทางของแพ็กเก็ตใน Simulation Mode เพื่อเข้าใจ TCP/IP, ARP และ ICMP',
    ],
    recommendedAddons: [
      { name: 'บัญชี Cisco Skills for All / NetAcad', detail: 'ต้องใช้ล็อกอินครั้งแรกเมื่อเปิดโปรแกรม (สมัครฟรีด้วยอีเมลปกติหรืออีเมลสถาบัน)' },
    ],
    accentColor: '#1BA0D7',
    iconKey: 'cisco',
    docsUrl: 'https://www.netacad.com/resources/lab-downloads',
    manualDownloadOnly: true,
    downloads: {
      windows: {
        url: 'https://www.netacad.com/resources/lab-downloads',
        installerLabel: 'Official Portal Download (.exe 64-bit)',
        fileSize: '235 MB',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://www.netacad.com/resources/lab-downloads"',
        requirements: 'Windows 10/11 64-bit · RAM 4 GB+',
        architectureNote: 'Cisco กำหนดให้ดาวน์โหลดผ่านเว็บ NetAcad (ล็อกอินฟรี) จึงไม่สามารถโหลดตรงผ่าน winget ได้',
      },
      macos: {
        url: 'https://www.netacad.com/resources/lab-downloads',
        installerLabel: 'Official Portal Download (.dmg)',
        fileSize: '250 MB',
        packageManager: 'brew',
        cliCommand: 'open "https://www.netacad.com/resources/lab-downloads"',
        requirements: 'macOS 12+ · Apple Silicon (Rosetta 2) & Intel',
        architectureNote: 'บน Mac Apple Silicon หากระบบถามให้ติดตั้ง Rosetta 2 ให้กด Install เพื่อรันโปรแกรมได้ลื่นไหล',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '6–8 นาที',
        prerequisites: ['สมัครบัญชีฟรีที่ netacad.com (ใช้เวลา 1 นาที)'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: เข้าเว็บ Cisco NetAcad และดาวน์โหลดตัวติดตั้ง',
            detail: 'ล็อกอินบัญชี Cisco Skills for All / NetAcad > ไปที่หน้า Resources > Lab Downloads > เลือก Cisco Packet Tracer (Windows 64-bit)',
          },
          {
            title: 'ขั้นตอนที่ 2: ติดตั้งโปรแกรมและล็อกอินครั้งแรก',
            detail: 'ดับเบิลคลิกไฟล์ .exe กด Next จนจบ จากนั้นเปิดโปรแกรมและติ๊ก "Keep me logged in" ก่อนกดเข้าสู่ระบบด้วยบัญชี NetAcad',
          },
        ],
      },
      macos: {
        estimatedTime: '6–8 นาที',
        prerequisites: ['สมัครบัญชีฟรีที่ netacad.com'],
        steps: [
          {
            title: 'ขั้นตอนที่ 1: ดาวน์โหลดไฟล์ .dmg จาก Cisco NetAcad',
            detail: 'ล็อกอินหน้า Lab Downloads แล้วเลือกเวอร์ชัน macOS',
          },
          {
            title: 'ขั้นตอนที่ 2: ลากลง Applications และล็อกอินเข้าใช้งาน',
            detail: 'เปิดไฟล์ .dmg ลากเข้า Applications แล้วเปิดแอปเพื่อล็อกอินบัญชี NetAcad (ติ๊ก Keep me logged in)',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'วางอุปกรณ์และเลือกสายสัญญาณให้ถูกประเภท',
        description: 'ลาก Router/Switch และ PC จากแถบล่างมาวาง จากนั้นใช้สาย Copper Straight-Through (PC–Switch) หรือกดสายรูปสายฟ้าเพื่อให้เลือกอัตโนมัติ',
      },
      {
        title: 'เข้าไปตั้งค่า Router/Switch ผ่านแท็บ CLI',
        description: 'คลิกที่ตัว Router/Switch > แท็บ CLI > พิมพ์ enable และ configure terminal เพื่อเริ่มตั้ง IP, Hostname และ VLAN',
        codeSnippet: {
          windows: 'enable\nconfigure terminal\nhostname SW1\ninterface vlan 1\nip address 192.168.1.2 255.255.255.0\nno shutdown',
          macos: 'enable\nconfigure terminal\nhostname SW1\ninterface vlan 1\nip address 192.168.1.2 255.255.255.0\nno shutdown',
        },
      },
    ],
    commands: [
      {
        id: 'cisco-conf-t',
        label: 'เข้าโหมดตั้งค่า Global Configuration',
        description: 'คำสั่งพื้นฐาน Cisco IOS สำหรับเริ่มตั้งค่าอุปกรณ์',
        group: 'cli',
        command: { windows: 'enable -> configure terminal', macos: 'enable -> configure terminal' },
      },
      {
        id: 'cisco-show-ip',
        label: 'ตรวจสอบสถานะพอร์ตและ IP ทั้งหมด',
        description: 'ดูว่าพอร์ตไหน Up/Down และตั้ง IP ถูกต้องหรือไม่',
        group: 'cli',
        command: { windows: 'show ip interface brief', macos: 'show ip interface brief' },
      },
      {
        id: 'cisco-save',
        label: 'บันทึกค่า Config ลงหน่วยความจำถาวร',
        description: 'ป้องกันค่าที่ตั้งไว้หายเมื่อปิด-เปิด Router/Switch ใหม่',
        group: 'cli',
        command: { windows: 'copy running-config startup-config', macos: 'copy running-config startup-config' },
      },
    ],
  },
  {
    id: 'drawio',
    name: 'draw.io Desktop (diagrams.net)',
    developer: 'JGraph Ltd',
    category: 'design-docs',
    categoryLabel: 'UI/UX, 3D & Docs',
    license: 'ฟรี 100% / Apache-2.0 Open Source',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมวาด Flowchart, ER Diagram, UML, Use Case และ Network Topology แบบออฟไลน์ฟรี ไม่ติดลายน้ำ',
    overview:
      'draw.io Desktop คือโปรแกรมคู่ใจนักเรียน IT สำหรับวาดแผนภาพทุกประเภทส่งรายงานและโปรเจกต์จบ ทำงานแบบออฟไลน์ได้ 100% ปลอดภัยต่อไฟล์งาน และส่งออกเป็น PNG/SVG/PDF ความคมชัดสูงได้ฟรี',
    studentUseCases: [
      'วาด Flowchart และ Algorithm ส่งวิชา Computer Programming',
      'วาด ER Diagram, Data Flow Diagram (DFD) และ UML (Use Case, Class, Sequence)',
      'วาดแผนผังระบบ Network Topology และ Cloud Architecture (AWS/Azure/GCP)',
    ],
    recommendedAddons: [
      { name: 'Draw.io Integration (VS Code)', detail: 'เปิดและแก้ไขไฟล์ .drawio ได้โดยตรงใน VS Code พร้อมเก็บบน GitHub' },
    ],
    accentColor: '#F08705',
    iconKey: 'drawio',
    docsUrl: 'https://www.drawio.com/doc/',
    downloads: {
      windows: {
        url: 'https://github.com/jgraph/drawio-desktop/releases',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '92 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id JGraph.Draw',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'ทำงานออฟไลน์สมบูรณ์ ไม่มีโฆษณา และไม่จำกัดจำนวนแผนภาพ',
      },
      macos: {
        url: 'https://github.com/jgraph/drawio-desktop/releases',
        installerLabel: 'macOS Universal DMG / Homebrew',
        fileSize: '120 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask drawio',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'รองรับทั้ง Apple Silicon และ Intel ในตัวเดียว',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['ไม่มีเงื่อนไขเพิ่มเติม'],
        steps: [
          {
            title: 'ติดตั้งด้วย winget หรือไฟล์ติดตั้งจาก GitHub Releases',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลงเครื่องทันที',
            command: 'winget install -e --id JGraph.Draw',
          },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ติดตั้งผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications',
            command: 'brew install --cask drawio',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'เปิดชุดสัญลักษณ์เพิ่มเติม (UML, Entity Relation, Cisco)',
        description: 'กดปุ่ม "+ More Shapes" มุมซ้ายล่าง แล้วติ๊กเลือก Entity Relation, UML หรือ Networking เพื่อเพิ่มไอคอนเฉพาะทาง',
      },
      {
        title: 'ส่งออกเป็นไฟล์ PNG แบบฝังต้นฉบับ (.drawio.png)',
        description: 'เลือก File > Export as > PNG แล้วติ๊ก "Include a copy of my diagram" เพื่อให้ไฟล์ภาพเปิดกลับมาแก้ไขใน draw.io ภายหลังได้ด้วย',
      },
    ],
    commands: [
      {
        id: 'drawio-dup',
        label: 'ทำซ้ำกล่องข้อความหรือสัญลักษณ์ (Duplicate)',
        description: 'คัดลอกและวางองค์ประกอบในคลิกเดียว',
        group: 'shortcut',
        command: { windows: 'Ctrl + D', macos: 'Cmd + D' },
      },
      {
        id: 'drawio-group',
        label: 'รวมกลุ่ม / แยกกลุ่มวัตถุ',
        description: 'จัดกลุ่มหลายสัญลักษณ์ให้เลื่อนไปพร้อมกัน',
        group: 'shortcut',
        command: { windows: 'Ctrl + G / Ctrl + Shift + U', macos: 'Cmd + G / Cmd + Shift + U' },
      },
    ],
  },
  {
    id: 'windows-terminal',
    name: 'Windows Terminal',
    developer: 'Microsoft',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / MIT Open Source',
    installComplexity: 'easy',
    supportedOS: ['windows'],
    shortDesc: 'หน้าต่าง Terminal สมัยใหม่สำหรับ Windows รองรับหลายแท็บ แบ่งจอ Split Pane และเปิด PowerShell/WSL/Git Bash รวมในที่เดียว',
    overview:
      'Windows Terminal ยกระดับการทำงานใน Command Line บน Windows ให้เปิด PowerShell, Command Prompt, Git Bash, WSL Ubuntu และ SSH หลายแท็บพร้อมแบ่งหน้าจอซ้าย-ขวาได้ในหน้าต่างเดียว แทนหน้าต่าง CMD แบบเก่า',
    studentUseCases: [
      'เปิดแท็บ PowerShell, Git Bash และ WSL Ubuntu พร้อมกันในหน้าต่างเดียว',
      'แบ่งหน้าจอ Split Pane ซ้ายรัน Backend Server ขวารัน Frontend หรือดู Log',
      'คัดลอกและวางคำสั่งได้สะดวก รองรับ Emoji และฟอนต์ Nerd Font คมชัด',
    ],
    recommendedAddons: [
      { name: 'Oh My Posh', detail: 'ตกแต่ง Prompt ใน PowerShell ให้แสดงชื่อ Git Branch และเวอร์ชันภาษาอัตโนมัติ' },
      { name: 'JetBrainsMono Nerd Font', detail: 'ฟอนต์สำหรับเขียนโค้ดและ Terminal ที่รองรับไอคอน Git ครบถ้วน' },
    ],
    accentColor: '#334155',
    iconKey: 'terminal',
    docsUrl: 'https://learn.microsoft.com/en-us/windows/terminal/',
    downloads: {
      windows: {
        url: 'https://github.com/microsoft/terminal/releases',
        installerLabel: 'Microsoft Store / winget',
        fileSize: '38 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Microsoft.WindowsTerminal',
        requirements: 'Windows 10 (2004+) / Windows 11',
        architectureNote: 'Windows 11 มีติดเครื่องมาแล้ว แต่สามารถสั่ง winget เพื่ออัปเดตเวอร์ชันล่าสุดได้',
      },
      macos: {
        url: 'https://learn.microsoft.com/en-us/windows/terminal/',
        installerLabel: 'รองรับเฉพาะ Windows (macOS ใช้ iTerm2 แทน)',
        fileSize: 'Windows Only',
        packageManager: 'brew',
        cliCommand: 'open "https://learn.microsoft.com/en-us/windows/terminal/"',
        requirements: 'รองรับเฉพาะ Windows 10/11',
        architectureNote: 'Windows Terminal รองรับเฉพาะ Windows — ฝั่ง macOS ให้เลือกใช้ "iTerm2" ที่แยกอยู่ในหมวดนี้แทน',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['Windows 10/11'],
        steps: [
          {
            title: 'ติดตั้งหรืออัปเดต Windows Terminal',
            detail: 'รันคำสั่ง winget ด้านล่าง แล้วพิมพ์ wt ในช่องค้นหาเพื่อเปิดใช้งาน',
            command: 'winget install -e --id Microsoft.WindowsTerminal',
          },
        ],
        verifyCommand: 'wt --version',
        verifyExpected: 'เปิดหรือแสดงเวอร์ชัน Windows Terminal',
      },
      macos: {
        estimatedTime: '—',
        prerequisites: ['Windows Terminal รองรับเฉพาะระบบปฏิบัติการ Windows'],
        steps: [
          {
            title: 'คำแนะนำสำหรับผู้ใช้ macOS',
            detail: 'สำหรับผู้ใช้ macOS กรุณาเลือกติดตั้ง "iTerm2" ที่แยกอยู่ในหมวด Code & IDE แทน',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'แบ่งหน้าจอ Terminal ซ้าย-ขวา (Split Pane)',
        description: 'กด Alt + Shift + + เพื่อแบ่งหน้าจอรันเซิร์ฟเวอร์และพิมพ์คำสั่ง Git ไปพร้อมกันโดยไม่ต้องสลับหน้าต่าง',
      },
      {
        title: 'ตั้งค่า Default Profile เป็น PowerShell หรือ WSL Ubuntu',
        description: 'กด Settings (Ctrl + ,) เพื่อเลือก Shell เริ่มต้นและธีมสีที่สบายตา',
      },
    ],
    commands: [
      {
        id: 'term-newtab',
        label: 'เปิดแท็บ Terminal ใหม่',
        description: 'เพิ่มแท็บใหม่ทันทีในหน้าต่างเดิม',
        group: 'shortcut',
        command: { windows: 'Ctrl + Shift + T', macos: 'Ctrl + Shift + T (เฉพาะ Windows)' },
      },
      {
        id: 'term-split',
        label: 'แบ่งหน้าจอแนวตั้ง (Split Vertical)',
        description: 'แบ่งช่อง Terminal เป็นสองฝั่งซ้าย-ขวา',
        group: 'shortcut',
        command: { windows: 'Alt + Shift + +', macos: 'Alt + Shift + + (เฉพาะ Windows)' },
      },
      {
        id: 'term-close',
        label: 'ปิดช่อง Terminal ที่ใช้งานอยู่',
        description: 'ปิดเฉพาะ Pane หรือแท็บปัจจุบัน',
        group: 'shortcut',
        command: { windows: 'Ctrl + Shift + W', macos: 'Ctrl + Shift + W (เฉพาะ Windows)' },
      },
    ],
  },
  {
    id: 'iterm2',
    name: 'iTerm2',
    developer: 'George Nachman',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี / GPLv2 Open Source',
    installComplexity: 'easy',
    supportedOS: ['macos'],
    shortDesc: 'Terminal ยอดนิยมอันดับหนึ่งสำหรับ macOS รองรับ Split Pane, Hotkey Window, ค้นหาข้อความ และปรับแต่งสีโค้ดครบครัน',
    overview:
      'iTerm2 คือแอป Terminal ตัวแทน Terminal เดิมของ macOS ที่นักพัฒนาและนักศึกษาสาย IT นิยมใช้มากที่สุด มีระบบแบ่งหน้าจอหลายช่อง, ประวัติ Clipboard, ค้นหา Output ย้อนหลัง และทำงานร่วมกับ Oh My Zsh ได้อย่างลงตัว',
    studentUseCases: [
      'แบ่งหน้าจอหลาย Pane เพื่อรัน Backend, Frontend และดู Log พร้อมกันบน macOS',
      'ตั้งปุ่ม Hotkey Window ให้เลื่อน Terminal ลงมาจากขอบจอได้ทุกเมื่อที่ต้องการ',
      'เชื่อมต่อ SSH เข้าเซิร์ฟเวอร์แล็บและบันทึก Profile สีแยกตามเครื่องได้ง่าย',
    ],
    recommendedAddons: [
      { name: 'Oh My Zsh + Powerlevel10k', detail: 'ตกแต่ง zsh prompt ให้แสดงชื่อ Git Branch, สถานะโค้ด และเวลาประมวลผล' },
      { name: 'JetBrainsMono Nerd Font', detail: 'ฟอนต์คมชัดรองรับไอคอน Git และสัญลักษณ์สำหรับ Terminal' },
    ],
    accentColor: '#0F172A',
    iconKey: 'iterm2',
    docsUrl: 'https://iterm2.com/documentation.html',
    downloads: {
      windows: {
        url: 'https://iterm2.com/',
        installerLabel: 'รองรับเฉพาะ macOS (Windows ใช้ Windows Terminal แทน)',
        fileSize: 'macOS Only',
        packageManager: 'winget',
        cliCommand: 'Start-Process "https://iterm2.com/"',
        requirements: 'รองรับเฉพาะ macOS 12+',
        architectureNote: 'iTerm2 พัฒนาเฉพาะสำหรับ macOS — ฝั่ง Windows ให้เลือกใช้ "Windows Terminal" ที่แยกอยู่ในหมวดนี้แทน',
      },
      macos: {
        url: 'https://iterm2.com/',
        installerLabel: 'iTerm2 macOS ZIP / Homebrew Cask',
        fileSize: '34 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask iterm2',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'ติดตั้งลง Applications แล้วตั้งค่าเป็น Terminal หลักสำหรับเขียนโค้ดบน Mac ได้ทันที',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '—',
        prerequisites: ['iTerm2 รองรับเฉพาะระบบปฏิบัติการ macOS'],
        steps: [
          {
            title: 'คำแนะนำสำหรับผู้ใช้ Windows',
            detail: 'iTerm2 เป็นโปรแกรมเฉพาะของ macOS สำหรับผู้ใช้ Windows กรุณาเลือกติดตั้ง "Windows Terminal" ที่แยกอยู่ในหมวด Code & IDE แทน',
          },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว หรือดาวน์โหลดจาก iterm2.com'],
        steps: [
          {
            title: 'ติดตั้ง iTerm2 ผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลงโฟลเดอร์ Applications',
            command: 'brew install --cask iterm2',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'แบ่งหน้าจอแนวตั้งและแนวนอนในพริบตา',
        description: 'กด Cmd + D เพื่อแบ่งซ้าย-ขวา หรือ Cmd + Shift + D เพื่อแบ่งบน-ล่าง และใช้ Cmd + [ หรือ ] เพื่อสลับช่อง',
      },
      {
        title: 'เปิด Natural Text Editing สำหรับการเลื่อนเคอร์เซอร์',
        description: 'ไปที่ Settings > Profiles > Keys > Key Mappings > Presets... เลือก Natural Text Editing เพื่อให้กด Option + ลูกศรเลื่อนทีละคำได้',
      },
    ],
    commands: [
      {
        id: 'iterm-newtab',
        label: 'เปิดแท็บ Terminal ใหม่',
        description: 'เพิ่มแท็บใหม่ทันทีในหน้าต่าง iTerm2',
        group: 'shortcut',
        command: { windows: 'Cmd + T (เฉพาะ macOS)', macos: 'Cmd + T' },
      },
      {
        id: 'iterm-split',
        label: 'แบ่งหน้าจอแนวตั้ง / แนวนอน',
        description: 'แบ่งช่อง Terminal เป็นหลายฝั่งพร้อมกัน',
        group: 'shortcut',
        command: { windows: 'Cmd + D / Cmd + Shift + D (เฉพาะ macOS)', macos: 'Cmd + D / Cmd + Shift + D' },
      },
      {
        id: 'iterm-close',
        label: 'ปิดช่องหรือแท็บปัจจุบัน',
        description: 'ปิดเฉพาะ Pane หรือแท็บที่กำลังใช้งาน',
        group: 'shortcut',
        command: { windows: 'Cmd + W (เฉพาะ macOS)', macos: 'Cmd + W' },
      },
    ],
  },
  {
    id: 'cursor',
    name: 'Cursor (AI Code Editor)',
    developer: 'Anysphere',
    category: 'code-ide',
    categoryLabel: 'Code & IDE',
    license: 'ฟรี (Hobby Tier) / มีแพ็กเกจ Pro',
    installComplexity: 'easy',
    shortDesc: 'โปรแกรมเขียนโค้ดยุคใหม่ที่ต่อยอดจาก VS Code พร้อมผู้ช่วย AI ช่วยอธิบายโค้ด แก้บั๊ก และ Refactor ในตัว',
    overview:
      'Cursor พัฒนาบนพื้นฐานของ VS Code จึงนำเข้า Extension, Theme และคีย์ลัดจาก VS Code เดิมได้ในคลิกเดียว พร้อมเครื่องมือ AI ที่ช่วยอธิบายโค้ดที่ซับซ้อน ช่วยหาสาเหตุ Error และเขียน Unit Test ได้เร็วขึ้น',
    studentUseCases: [
      'นำเข้า Extension และตั้งค่าทั้งหมดจาก VS Code มาใช้ต่อได้ทันที',
      'ใช้ AI Chat ช่วยอธิบายโค้ดที่ไม่เข้าใจและช่วยวิเคราะห์ Stack Trace เวลาเกิดบั๊ก',
      'ฝึกใช้ AI-assisted Coding อย่างมีหลักการควบคู่กับการอ่านและตรวจทานโค้ดเอง',
    ],
    recommendedAddons: [
      { name: 'VS Code Extensions Import', detail: 'ตอนเปิด Cursor ครั้งแรก สามารถกด Import การตั้งค่าจาก VS Code ได้ทันที' },
    ],
    accentColor: '#0F172A',
    iconKey: 'cursor',
    docsUrl: 'https://docs.cursor.com/',
    downloads: {
      windows: {
        url: 'https://www.cursor.com/downloads',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '125 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Anysphere.Cursor',
        requirements: 'Windows 10/11 64-bit · RAM 8 GB+',
        architectureNote: 'รองรับคำสั่ง cursor . ใน Terminal เช่นเดียวกับ code . ของ VS Code',
      },
      macos: {
        url: 'https://www.cursor.com/downloads',
        installerLabel: 'macOS Universal DMG / Homebrew',
        fileSize: '150 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask cursor',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'สามารถสั่ง Install "cursor" command ใน Command Palette เพื่อเปิดจาก Terminal ได้',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['ไม่มีเงื่อนไขเพิ่มเติม'],
        steps: [
          {
            title: 'ติดตั้งผ่าน winget หรือดาวน์โหลดจากเว็บไซต์ทางการ',
            detail: 'รันคำสั่งด้านล่าง เมื่อเปิดครั้งแรกเลือก Import Extensions จาก VS Code ได้ทันที',
            command: 'winget install -e --id Anysphere.Cursor',
          },
        ],
      },
      macos: {
        estimatedTime: '2–3 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ติดตั้งผ่าน Homebrew Cask',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications',
            command: 'brew install --cask cursor',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'ใช้ Inline Edit (Ctrl+K / Cmd+K) เพื่อแก้โค้ดเฉพาะจุด',
        description: 'คลุมดำโค้ดส่วนที่ต้องการแล้วกดคีย์ลัดเพื่อสั่งอธิบาย ปรับโครงสร้าง หรือเพิ่มคอมเมนต์',
      },
      {
        title: 'ตรวจทาน Diff ทุกครั้งก่อนกด Accept',
        description: 'เพื่อการเรียนรู้ที่แท้จริง ควรอ่านโค้ดที่ AI เสนอและทำความเข้าใจทุกบรรทัดก่อนนำไปใช้งานจริง',
      },
    ],
    commands: [
      {
        id: 'cursor-inline',
        label: 'เปิดคำสั่งแก้ไขโค้ดเฉพาะจุด (Inline Edit)',
        description: 'สั่งแก้หรือสร้างโค้ดตรงบรรทัดที่เลือกอยู่',
        group: 'shortcut',
        command: { windows: 'Ctrl + K', macos: 'Cmd + K' },
      },
      {
        id: 'cursor-chat',
        label: 'เปิดหน้าต่าง AI Chat / Agent',
        description: 'ถามคำถามหรือให้ช่วยวิเคราะห์บั๊กทั้งโปรเจกต์',
        group: 'shortcut',
        command: { windows: 'Ctrl + L', macos: 'Cmd + L' },
      },
    ],
  },
  {
    id: 'bruno',
    name: 'Bruno (Offline API Client)',
    developer: 'Bruno Team',
    category: 'database-devops',
    categoryLabel: 'Database & Backend',
    license: 'ฟรี / MIT Open Source',
    installComplexity: 'easy',
    shortDesc: 'เครื่องมือทดสอบ REST & GraphQL API แบบออฟไลน์ ไม่บังคับล็อกอิน เก็บ Collection ร่วมกับ Git ได้',
    overview:
      'Bruno เป็นทางเลือกสมัยใหม่แทน Postman ที่เน้นความเร็ว เบาเครื่อง และความเป็นส่วนตัว ไม่บังคับสมัครบัญชีคลาวด์ และบันทึกคำสั่งทดสอบ API เป็นไฟล์ข้อความ (.bru) ลงในโฟลเดอร์โปรเจกต์เพื่อแชร์กับเพื่อนผ่าน GitHub ได้ทันที',
    studentUseCases: [
      'ทดสอบ GET / POST / PUT / DELETE API ในโปรเจกต์เว็บโดยไม่ต้องล็อกอินบัญชีคลาวด์',
      'เก็บไฟล์ API Collection ไว้ใน Repository GitHub เดียวกับโค้ด Backend เพื่อให้เพื่อนร่วมทีมรันได้ทันที',
      'นำเข้าไฟล์ Collection เดิมจาก Postman หรือ OpenAPI/Swagger มาใช้งานต่อได้',
    ],
    recommendedAddons: [
      { name: 'Bruno CLI (@usebruno/cli)', detail: 'รันชุดทดสอบ API อัตโนมัติใน Terminal หรือ CI/CD ได้ฟรี' },
    ],
    accentColor: '#D97706',
    iconKey: 'bruno',
    docsUrl: 'https://docs.usebruno.com/',
    downloads: {
      windows: {
        url: 'https://www.usebruno.com/downloads',
        installerLabel: 'Windows Installer (.exe)',
        fileSize: '82 MB',
        packageManager: 'winget',
        cliCommand: 'winget install -e --id Bruno.Bruno',
        requirements: 'Windows 10/11 64-bit',
        architectureNote: 'ทำงานแบบ Local-First 100% ไม่ซิงก์ Token หรือรหัสผ่าน API ขึ้นคลาวด์',
      },
      macos: {
        url: 'https://www.usebruno.com/downloads',
        installerLabel: 'macOS DMG / Homebrew Cask',
        fileSize: '94 MB',
        packageManager: 'brew',
        cliCommand: 'brew install --cask bruno',
        requirements: 'macOS 12+ · Apple Silicon & Intel',
        architectureNote: 'รองรับ Apple Silicon แบบ Native เปิดใช้งานเร็วมาก',
      },
    },
    detailedInstall: {
      windows: {
        estimatedTime: '2 นาที',
        prerequisites: ['ไม่มีเงื่อนไขเพิ่มเติม'],
        steps: [
          {
            title: 'ติดตั้ง Bruno ผ่าน winget',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งและเริ่มใช้งานแบบไม่ต้องสมัครสมาชิก',
            command: 'winget install -e --id Bruno.Bruno',
          },
        ],
      },
      macos: {
        estimatedTime: '2 นาที',
        prerequisites: ['ติดตั้ง Homebrew แล้ว'],
        steps: [
          {
            title: 'ติดตั้ง Bruno ผ่าน Homebrew',
            detail: 'รันคำสั่งด้านล่างเพื่อติดตั้งลง Applications',
            command: 'brew install --cask bruno',
          },
        ],
      },
    },
    guideSteps: [
      {
        title: 'สร้าง Collection เก็บไว้ในโฟลเดอร์โปรเจกต์',
        description: 'กด Create Collection แล้วเลือกโฟลเดอร์ชื่อ api-tests ในโปรเจกต์ของคุณ เพื่อให้ git commit แชร์ให้เพื่อนร่วมทีมได้ทันที',
      },
      {
        title: 'นำเข้างานเก่าจาก Postman',
        description: 'กด Import Collection > เลือก Postman Collection (.json) เพื่อย้ายงานเดิมมาใช้แบบออฟไลน์ได้ภายในไม่กี่วินาที',
      },
    ],
    commands: [
      {
        id: 'bruno-send',
        label: 'ส่งคำขอ API (Send Request)',
        description: 'ยิงทดสอบ API ที่เลือกอยู่ทันที',
        group: 'shortcut',
        command: { windows: 'Ctrl + Enter', macos: 'Cmd + Enter' },
      },
      {
        id: 'bruno-save',
        label: 'บันทึกไฟล์ Request (.bru)',
        description: 'บันทึกการเปลี่ยนแปลงลงไฟล์ข้อความในเครื่อง',
        group: 'shortcut',
        command: { windows: 'Ctrl + S', macos: 'Cmd + S' },
      },
    ],
  },
];
