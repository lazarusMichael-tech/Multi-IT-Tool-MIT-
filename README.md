# Multi IT Tool (MIT)

ศูนย์รวมเครื่องมือ คู่มือติดตั้งละเอียด และระบบติดตั้ง/อัปเดต/ถอนการติดตั้งอัตโนมัติสำหรับนักศึกษาสายไอที (Windows & macOS) พัฒนาด้วย **Full-Stack Rust** (`mit-core` + **Leptos 0.7 WASM** + **Tauri v2**)

---

## ความสามารถหลัก

- **คลังโปรแกรมสำหรับนักศึกษา IT 71 รายการ** ครอบคลุม Code & IDE, Web/Mobile/Languages, Database & Backend, Network & Cybersecurity, Virtualization & Linux, OS & Boot, Data Science & AI และ UI/UX/3D/Docs
- **ติดตั้ง / อัปเดต / ถอนการติดตั้งอัตโนมัติ (Native Desktop)** ผ่าน `winget`, `wsl` (Windows) และ `Homebrew` (macOS) พร้อมคิวแบบ Sequential FIFO (รันทีละ 1 Process ป้องกันไฟล์และตัวติดตั้งชนกัน) และแสดงแถบความคืบหน้าแบบเรียลไทม์
- **System Check & Environment Doctor (Read-Only)** สแกนตรวจโปรแกรมและเวอร์ชันที่ติดตั้งแล้วในเครื่อง ตรวจเช็กอัปเดต และตรวจสุขภาพสภาพแวดล้อมพื้นฐาน (`winget`/`brew`, Git config, `JAVA_HOME`, พอร์ตชนกัน, WSL/Xcode CLT)
- **Batch Script & Custom Lab Packs** สร้างสคริปต์ `.ps1` / `.sh` สำหรับติดตั้งเป็นชุด พร้อม Starter Packs ตามสายการเรียน และรองรับการ Export/Import โปรไฟล์ `.mitpack.json`
- **คู่มือติดตั้งละเอียด & คำสั่งที่ใช้บ่อย** แยกตาม Windows และ macOS พร้อมปุ่มคัดลอกคำสั่งและวิธีแก้ปัญหาที่พบบ่อย (Troubleshooting)

---

## สถาปัตยกรรมความปลอดภัยและความเป็นส่วนตัว

- **No Arbitrary Shell Execution**: Backend Rust เรียกเฉพาะคำสั่งระบบ (`winget`, `brew`, `wsl`) โดยตรงด้วย `Command::new(bin)` และรายการอาร์กิวเมนต์คงที่ ไม่ผ่าน `cmd`, `powershell`, `sh` หรือ `bash`
- **Strict Catalog Allowlist**: ตรวจสอบ `tool_id` ทุกคำสั่งด้วย `^[a-z0-9][a-z0-9-]{0,63}$` และจับคู่กับตาราง Allowlist (`INSTALL_SPECS`, `TOOL_PROBES`, `CLEANUP_SPECS`) เท่านั้น
- **Explicit Consent & Legal Compliance**: การติดตั้งทุกครั้งต้องยืนยันผ่าน `InstallConsentModal` (พร้อมข้อตกลงการใช้งานเพื่อการศึกษาตาม พ.ร.บ. คอมพิวเตอร์ฯ สำหรับเครื่องมือสาย Cybersecurity) และการถอนการติดตั้งต้องยืนยันผ่าน `UninstallConfirmModal` โดยปกป้องไฟล์ผู้ใช้ (`.ssh`, `.gnupg`, `.gitconfig`, `Documents`, ฐานข้อมูล, VM, โมเดล AI)
- **Offline-First & PDPA**: ไม่เก็บข้อมูลส่วนบุคคล ไม่ต้องล็อกอิน และไม่ส่ง Telemetry ใดๆ ออกไปยังเซิร์ฟเวอร์ภายนอก

---

## โครงสร้างโปรเจกต์

```text
├── crates/
│   ├── mit-core/          # Pure Rust domain logic, 71-tool catalog, queue, parser, compliance & tests
│   └── mit-ui/            # Leptos 0.7 CSR WebAssembly UI + Tauri IPC bridge
├── src-tauri/             # Tauri v2 native desktop backend (scanner, installer, uninstaller, doctor, security)
├── src/                   # Vite entry (bootstrap.js, Tailwind v4 styles.css)
├── public/                # Static icons, devicons SVG, zero-FOUC theme-init.js
└── scripts/               # WASM & Tauri release build helpers
```

---

## คำสั่งสำหรับพัฒนาและบิลด์

### สิ่งที่ต้องติดตั้งล่วงหน้า
- [Rust Toolchain (`rustup`)](https://www.rust-lang.org/tools/install) (รองรับ target `wasm32-unknown-unknown`)
- [Node.js LTS](https://nodejs.org/) (สำหรับ Vite + Tailwind CSS v4 และ `@tauri-apps/cli`)

### คำสั่งใช้งาน
```bash
# ติดตั้งเครื่องมือ dev (Vite + Tailwind + Tauri CLI)
npm install

# รันเฉพาะหน้าเว็บในเบราว์เซอร์ (http://localhost:1420)
npm run dev

# รันแอป Desktop แบบเต็มรูปแบบ (Tauri v2 + WASM)
npm run desktop:dev

# ตรวจโค้ดด้วย Clippy (-D warnings) และ Rust check
npm run lint

# รันชุด Unit Tests ทั้ง Workspace และ Tauri Backend
npm test

# บิลด์ตัวติดตั้ง Desktop (Release)
npm run desktop:win    # Windows NSIS (.exe)
npm run desktop:msix   # Windows MSIX (.msix สำหรับ Microsoft Store — ต้องบิลด์ desktop:win ก่อน)
npm run desktop:mac    # macOS (.dmg / .app)
```

---

## การเผยแพร่และข้อกำหนดร้านค้า (Distribution & Store Notes)

- **Microsoft Store (Windows — MSIX)**: แนะนำให้ส่งเป็นไฟล์ **`.msix` (`runFullTrust`)** เพราะ Microsoft จะ **re-sign ให้อัตโนมัติฟรี** หลังผ่านการตรวจสอบและไม่ติดคำเตือน SmartScreen
  - จองชื่อแอปใน [Microsoft Partner Center](https://partner.microsoft.com/dashboard) (เลือก **MSIX or PWA app**) แล้วคัดลอกค่า 3 ตัวจาก **Product management → Product identity** มาใส่เป็น GitHub Repository Secrets (หรือ Environment Variables เมื่อรัน `npm run desktop:msix`):
    - `MSIX_IDENTITY_NAME` (`Package/Identity/Name`)
    - `MSIX_PUBLISHER` (`Package/Identity/Publisher`)
    - `MSIX_PUBLISHER_DISPLAY_NAME` (`Package/Properties/PublisherDisplayName`)
  - ใช้ [PRIVACY.md](PRIVACY.md) เป็นนโยบายความเป็นส่วนตัว (`https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/blob/main/PRIVACY.md`)
  - นอกจากนี้ยังคงบิลด์ตัวติดตั้ง Win32 NSIS `.exe` (`/S` silent install/uninstall) สำหรับแจกจ่ายโดยตรงผ่าน GitHub Releases
- **macOS (Direct Distribution + Apple Notarization)**: เนื่องจากฟีเจอร์หลักของ MIT คือการเรียก `Homebrew` (`brew install/upgrade/uninstall`), สแกน `/Applications`, และตรวจสุขภาพเครื่องผ่าน CLI ซึ่งขัดกับข้อบังคับ **App Sandbox** และ **Guideline 2.5.2** ของ Mac App Store แนะนำให้แจกจ่ายฝั่ง macOS ผ่านไฟล์ `.dmg` ที่เซ็นด้วย **Apple Developer ID Application + Notarization** (เช่นเดียวกับ VS Code, Docker Desktop และ iTerm2) โดยรองรับ workflow อัตโนมัติไว้แล้วใน `.github/workflows/release.yml`
- **ปล่อยเวอร์ชันใหม่ผ่าน GitHub Releases**: เมื่อ `git tag v1.13.0 && git push origin v1.13.0` ระบบ GitHub Actions จะบิลด์ทั้ง Windows NSIS `.exe` + Windows MSIX `.msix` + macOS Universal `.dmg` พร้อมไฟล์ `SHA256SUMS.txt` และสร้าง Draft Release ให้ตรวจสอบอัตโนมัติ

## สัญญาอนุญาต (License)

เผยแพร่ภายใต้สัญญาอนุญาต [MIT License](LICENSE)

