# Multi IT Tool (MIT)

[![CI](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/actions/workflows/ci.yml/badge.svg)](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/lazarusMichael-tech/Multi-IT-Tool-MIT-?label=release)](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-emerald.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS-blue.svg)](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/releases)

ศูนย์รวมเครื่องมือ คู่มือติดตั้งละเอียด และระบบติดตั้ง/อัปเดต/ถอนการติดตั้งอัตโนมัติสำหรับนักศึกษาสายไอที (Windows & macOS) พัฒนาด้วย **Full-Stack Rust** (`mit-core` + **Leptos 0.7 WASM** + **Tauri v2**) — ทำงานแบบ **Offline-First** และเคารพความเป็นส่วนตัวตาม **PDPA**

---

## ดาวน์โหลดและติดตั้ง (Download)

| แพลตฟอร์ม | ช่องทาง | รายละเอียด |
|---|---|---|
| **Windows 10/11 (แนะนำ)** | [Microsoft Store (`9PNH8KBMTL0L`)](https://apps.microsoft.com/detail/9PNH8KBMTL0L) | แพ็กเกจ **MSIX** เซ็นรับรองโดย Microsoft Store *(ไม่มีคำเตือน SmartScreen, อัปเดตผ่าน Store อัตโนมัติ)* |
| **Windows 10/11 (x64 Direct)** | [GitHub Releases (Latest)](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/releases/latest) | ตัวติดตั้ง **NSIS `.exe`** (`currentUser`, สร้างทางลัด Desktop ให้อัตโนมัติ) และไฟล์ **`.msix`** |
| **macOS (Universal)** | [GitHub Releases (Latest)](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/releases/latest) | ไฟล์ **`universal.dmg`** รองรับทั้ง **Apple Silicon (M-series)** และ **Intel** |

> **สำหรับผู้ใช้ Microsoft Store (MSIX):** ตามข้อกำหนดของ Windows แอปแบบ MSIX จะติดตั้งลงใน **Start Menu** โดยไม่สร้างไอคอนบนหน้า Desktop อัตโนมัติ — คุณสามารถเปิดแอปจาก Start แล้วกดปุ่ม **`สร้างทางลัดบน Desktop`** ที่แถบด้านซ้ายของแอปได้ทันที (หรือลากไอคอนจาก Start Menu มาวางบน Desktop เอง)
>
> **สำหรับผู้ใช้ macOS:** ตัวติดตั้ง `.dmg` บน GitHub Releases ยังเป็นแบบ unsigned (รอ Apple Developer ID Notarization) หากเปิดครั้งแรกแล้วขึ้นแจ้งเตือน Gatekeeper ให้คลิกขวาที่แอป → **Open** (หรือกด **Open Anyway** ใน *System Settings → Privacy & Security*)

---

## ความสามารถหลัก

- **คลังโปรแกรมสำหรับนักศึกษา IT 71 รายการ** ครอบคลุม Code & IDE, Web/Mobile/Languages, Database & Backend, Network & Cybersecurity, Virtualization & Linux, OS & Boot, Data Science & AI และ UI/UX/3D/Docs
- **ติดตั้ง / อัปเดต / ถอนการติดตั้งอัตโนมัติ (Native Desktop)** ผ่าน `winget`, `wsl` (Windows) และ `Homebrew` (macOS) พร้อมคิวแบบ Sequential FIFO (รันทีละ 1 Process ป้องกันไฟล์และตัวติดตั้งชนกัน) และแถบความคืบหน้าเรียลไทม์
- **System Check & Environment Doctor (Read-Only)** สแกนตรวจโปรแกรมและเวอร์ชันที่ติดตั้งแล้วในเครื่อง ตรวจเช็กอัปเดต และวิเคราะห์สุขภาพสภาพแวดล้อมพื้นฐาน (`winget`/`brew`, Git config, `JAVA_HOME`, พอร์ตชนกัน, WSL/Xcode CLT)
- **Batch Script & Custom Lab Packs** สร้างสคริปต์ `.ps1` / `.sh` สำหรับติดตั้งเป็นชุด พร้อม Starter Packs 6 ชุดตามสายการเรียน และรองรับ Export/Import โปรไฟล์ `.mitpack.json`
- **ปุ่มสร้างทางลัดบน Desktop (Windows Opt-in)** สร้างทางลัด `Multi IT Tool.lnk` ผ่าน Windows COM API โดยตรงเมื่อผู้ใช้กดสั่งเอง รองรับทั้งการติดตั้งจาก Microsoft Store (MSIX `shell:AppsFolder\<PFN>!App`) และไฟล์ NSIS `.exe`
- **คู่มือติดตั้งละเอียด & คำสั่งที่ใช้บ่อย** แยกตาม Windows และ macOS พร้อมปุ่มคัดลอกคำสั่งและวิธีแก้ปัญหาที่พบบ่อย (Troubleshooting)

---

## สถาปัตยกรรมความปลอดภัยและความเป็นส่วนตัว

- **No Arbitrary Shell Execution**: Backend Rust เรียกเฉพาะคำสั่งระบบ (`winget`, `brew`, `wsl`) โดยตรงด้วย `Command::new(bin)` และรายการอาร์กิวเมนต์คงที่ ไม่ผ่าน `cmd`, `powershell`, `sh` หรือ `bash` — ส่วนการสร้างทางลัดบน Desktop ใช้ native Windows COM (`IShellLinkW` + `IPersistFile`) โดยไม่เรียก shell
- **Strict Catalog Allowlist**: ตรวจสอบ `tool_id` ทุกคำสั่งด้วย `^[a-z0-9][a-z0-9-]{0,63}$` และจับคู่กับตาราง Allowlist (`INSTALL_SPECS`, `TOOL_PROBES`, `CLEANUP_SPECS`) เท่านั้น คำสั่งสร้างทางลัดไม่รับพารามิเตอร์จาก frontend
- **Explicit Consent & Legal Compliance**: การติดตั้งทุกครั้งต้องยืนยันผ่าน `InstallConsentModal` (พร้อมข้อตกลงการใช้งานเพื่อการศึกษาตาม พ.ร.บ. คอมพิวเตอร์ฯ สำหรับเครื่องมือสาย Cybersecurity) และการถอนการติดตั้งต้องยืนยันผ่าน `UninstallConfirmModal` โดยปกป้องไฟล์ผู้ใช้ (`.ssh`, `.gnupg`, `.gitconfig`, `Documents`, ฐานข้อมูล, VM, โมเดล AI)
- **Offline-First & PDPA**: ไม่มีบัญชีผู้ใช้ ไม่เก็บข้อมูลส่วนบุคคล ไม่ส่ง Telemetry ใดๆ ออกไปยังเซิร์ฟเวอร์ภายนอก — อ่านรายละเอียดได้ที่ [PRIVACY.md](PRIVACY.md)

---

## โครงสร้างโปรเจกต์

```text
├── crates/
│   ├── mit-core/          # Pure Rust domain logic, 71-tool catalog, queue, parser, compliance & tests
│   └── mit-ui/            # Leptos 0.7 CSR WebAssembly UI + Tauri IPC bridge
├── src-tauri/             # Tauri v2 native desktop backend (scanner, installer, uninstaller, doctor, shortcut, security)
├── packaging/msix/        # Microsoft Store AppxManifest template & Wide310x150Logo asset
├── src/                   # Vite entry (bootstrap.js, Tailwind v4 styles.css)
├── public/                # Static icons, devicons SVG, zero-FOUC theme-init.js
├── scripts/               # WASM, Tauri release & MSIX packaging helpers
└── .github/workflows/     # CI (Clippy, tests, WASM) & Release (Windows NSIS/MSIX + macOS Universal DMG)
```

---

## คำสั่งสำหรับพัฒนาและบิลด์

### สิ่งที่ต้องติดตั้งล่วงหน้า
- [Rust Toolchain (`rustup`)](https://www.rust-lang.org/tools/install) (รองรับ target `wasm32-unknown-unknown`)
- [Node.js LTS](https://nodejs.org/) (สำหรับ Vite + Tailwind CSS v4 และ `@tauri-apps/cli`)
- *(สำหรับบิลด์ `.msix`)* Windows SDK (`MakeAppx.exe`)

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

- **Microsoft Store (Windows — MSIX)**: ส่งแอปแบบ **`.msix` (`runFullTrust`)** ผ่าน [Microsoft Partner Center](https://partner.microsoft.com/dashboard) โดย Microsoft จะ **re-sign ให้อัตโนมัติฟรี** และไม่ติดคำเตือน SmartScreen
  - ตั้งค่า GitHub Repository Secrets (จาก **Product management → Product identity**):
    - `MSIX_IDENTITY_NAME`
    - `MSIX_PUBLISHER`
    - `MSIX_PUBLISHER_DISPLAY_NAME`
  - ใช้ [PRIVACY.md](PRIVACY.md) เป็นนโยบายความเป็นส่วนตัว และยังคงบิลด์ Win32 NSIS `.exe` (`/S` silent install/uninstall) คู่กันบน GitHub Releases
- **macOS (Direct Distribution + Apple Notarization)**: เนื่องจากฟีเจอร์หลักของ MIT คือการเรียก `Homebrew` (`brew install/upgrade/uninstall`), สแกน `/Applications`, และตรวจสุขภาพเครื่องผ่าน CLI ซึ่งขัดกับข้อบังคับ **App Sandbox** และ **Guideline 2.5.2** ของ Mac App Store จึงแจกจ่ายฝั่ง macOS ผ่านไฟล์ Universal `.dmg` (รองรับ Apple Silicon + Intel) โดย workflow `.github/workflows/release.yml` บิลด์บน `macos-15-intel` และรองรับการเซ็น/Notarize อัตโนมัติทันทีเมื่อตั้งค่า Secrets (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`)
- **ปล่อยเวอร์ชันใหม่ผ่าน GitHub Releases**: เมื่อรัน `git tag -a v1.14.0 -m "Release v1.14.0" && git push origin v1.14.0` ระบบ GitHub Actions จะบิลด์ทั้ง **Windows NSIS `.exe`**, **Windows MSIX `.msix`**, และ **macOS Universal `.dmg`** พร้อม `SHA256SUMS.txt` แล้วสร้าง Draft Release ให้อัตโนมัติ (สามารถสั่งรันแยกฝั่งผ่าน `workflow_dispatch` พร้อมตัวเลือก `platform: all | windows-only | macos-only` ได้ด้วย)

---

## แจ้งปัญหาและสัญญาอนุญาต

- **แจ้งบั๊ก / เสนอฟีเจอร์:** [GitHub Issues](https://github.com/lazarusMichael-tech/Multi-IT-Tool-MIT-/issues)
- **นโยบายความเป็นส่วนตัว (PDPA):** [PRIVACY.md](PRIVACY.md)
- **สัญญาอนุญาต (License):** เผยแพร่ภายใต้สัญญาอนุญาต [MIT License](LICENSE)
