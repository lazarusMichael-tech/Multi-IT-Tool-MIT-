import type { CategoryMeta, InstallComplexity, StarterPack } from '../types/toolkit';

export const CATEGORIES: CategoryMeta[] = [
  { id: 'all', label: 'โปรแกรมทั้งหมด' },
  { id: 'code-ide', label: 'Code & IDE' },
  { id: 'web-runtime', label: 'Web, Mobile & Languages' },
  { id: 'database-devops', label: 'Database & Backend' },
  { id: 'network-security', label: 'Network & Cybersecurity' },
  { id: 'virtualization-linux', label: 'Virtualization & Linux' },
  { id: 'os-boot', label: 'ระบบปฏิบัติการ & Boot' },
  { id: 'data-ai', label: 'Data Science & AI' },
  { id: 'design-docs', label: 'UI/UX, 3D & Docs' },
  { id: 'favorites', label: 'รายการที่บันทึกไว้' },
];

export const COMPLEXITY_META: Record<
  InstallComplexity,
  { label: string; shortLabel: string; description: string }
> = {
  easy: {
    label: 'ติดตั้งง่าย',
    shortLabel: 'ติดตั้งง่าย',
    description: 'กดติดตั้งแล้วใช้งานได้ทันที ไม่ต้องตั้งค่าตัวแปรระบบเพิ่ม',
  },
  moderate: {
    label: 'ตั้งค่าพื้นฐานเพิ่มเติม',
    shortLabel: 'ตั้งค่าเพิ่มเล็กน้อย',
    description: 'ควรตรวจสอบ PATH, Driver หรือเชื่อมต่อ Service หลังติดตั้ง',
  },
  complex: {
    label: 'ติดตั้งซับซ้อน (มีคู่มือละเอียด)',
    shortLabel: 'ติดตั้งซับซ้อน',
    description: 'มีหลายขั้นตอน เช่น ตั้งค่า PATH, BIOS Virtualization, SDK หรือใบรับรอง SSL',
  },
};

export const STARTER_PACKS: StarterPack[] = [
  {
    id: 'year1-essentials',
    name: 'ชุดนักศึกษา IT ปี 1',
    subtitle: 'เขียนโค้ดพื้นฐาน ส่งงาน GitHub และจดสรุปวิชาเรียน',
    toolIds: ['vscode', 'git', 'github-desktop', 'python', 'obsidian'],
  },
  {
    id: 'fullstack-web',
    name: 'ชุด Web Full-Stack',
    subtitle: 'ครบจบสำหรับพัฒนาเว็บ API, Docker และฐานข้อมูล',
    toolIds: ['vscode', 'git', 'nodejs', 'postman', 'docker', 'dbeaver', 'postgresql'],
  },
  {
    id: 'mobile-java',
    name: 'ชุด Mobile & Java OOP',
    subtitle: 'เรียน Java, Android Studio และพัฒนาแอปมือถือ Flutter',
    toolIds: ['intellij', 'java', 'android-studio', 'flutter', 'vscode'],
  },
  {
    id: 'network-cyber',
    name: 'ชุด Network & Cyber Lab',
    subtitle: 'ดักจับแพ็กเก็ต สแกนพอร์ต ทดสอบเว็บ และทำ Lab บน VM',
    toolIds: ['wireshark', 'nmap', 'burpsuite', 'termius', 'virtualbox'],
  },
  {
    id: 'data-ai',
    name: 'ชุด Data Science & AI',
    subtitle: 'วิเคราะห์ข้อมูล รัน Notebook และทดสอบ Local AI ในเครื่อง',
    toolIds: ['python', 'anaconda', 'jupyter', 'pycharm', 'ollama'],
  },
  {
    id: 'os-boot-lab',
    name: 'ชุดลง OS & ทำแล็บ Server',
    subtitle: 'สร้าง USB Boot ด้วย Rufus จำลอง VM และฝึกดูแลระบบปฏิบัติการ',
    toolIds: ['rufus', 'virtualbox', 'windows-terminal', 'putty'],
  },
];
