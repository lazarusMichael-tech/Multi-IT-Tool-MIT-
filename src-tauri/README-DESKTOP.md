# คู่มือพัฒนาและแพ็ก Multi IT Tool (MIT) ด้วย Tauri v2 (Rust)

โปรเจกต์นี้ย้ายฝั่ง Desktop Backend จาก Electron มาใช้ **Tauri v2 (Rust)** แล้ว โดยยังคงหน้าตา UI React 19 + TypeScript + Tailwind CSS v4 เดิมไว้ 100%

โครงสร้างไฟล์ฝั่ง Desktop:
- `src-tauri/Cargo.toml` — รายการ Rust crates ของแอป
- `src-tauri/tauri.conf.json` — ตั้งค่าหน้าต่าง, CSP Security Policy และ Bundle Targets (`.exe` NSIS / `.dmg` / `.app`)
- `src-tauri/windows/hooks.nsh` — NSIS Clean-Uninstall Hook สำหรับล้างแคช WebView2 (`%LOCALAPPDATA%\com.mit.multiittool`), `%APPDATA%\com.mit.multiittool` และ Registry key ของตัวติดตั้งให้สะอาดอัตโนมัติเมื่อถอนการติดตั้ง (ไม่ลบข้อมูลระหว่างอัปเดตเวอร์ชัน)
- `src-tauri/capabilities/default.json` — สิทธิ์ขั้นต่ำ (Least-Privilege Capability) สำหรับหน้าต่างหลัก
- `src-tauri/src/lib.rs` — จุดเริ่มต้น Tauri App, IPC Command Handlers และ Navigation Security Guard
- `src-tauri/src/security.rs` — ตรวจสอบรหัสโปรแกรม (Regex Allowlist), ลิงก์ `https://` และต้นทาง WebView
- `src-tauri/src/scanner.rs` — ระบบ Auto-Scan แบบขนาน (Async Concurrent) ครบทั้ง 65 โปรแกรม พร้อม `CREATE_NO_WINDOW` บน Windows
- `src-tauri/src/installer.rs` — ระบบ One-Click Install / Update (`winget` / `brew` / `wsl --update`) ครบทั้ง 56 โปรแกรมติดตั้งอัตโนมัติ (และแยก 9 รายการ ISO/Portal เป็น Manual Download) พร้อมระบบเช็กอัปเดตแบบอ่านอย่างเดียว (`mit_check_available_updates`) รันตรงโดยไม่ผ่าน Shell
- `src-tauri/src/uninstaller.rs` — ระบบถอนการติดตั้งและล้างไฟล์ตกค้างอย่างปลอดภัย (Protected Tools & User Data Preservation) รันตรงโดยไม่ผ่าน Shell

---

## 1. สิ่งที่ต้องติดตั้งครั้งเดียวก่อนคอมไพล์เป็นไฟล์ `.exe` / `.dmg`

### สำหรับ Windows
1. ติดตั้ง **Rust** (`rustup`):
   ```powershell
   winget install -e --id Rustlang.Rustup
   ```
2. ติดตั้ง **Visual Studio C++ Build Tools** (เลือก Workload: *Desktop development with C++*):
   ```powershell
   winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
3. เปิด Terminal ใหม่แล้วตรวจสอบ:
   ```powershell
   rustc --version
   cargo --version
   npx tauri info
   ```

*(Windows 10/11 มี Microsoft Edge WebView2 Runtime ติดตั้งมาพร้อมระบบแล้ว)*

### สำหรับ macOS
```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
npx tauri info
```

---

## 2. คำสั่งใช้งานและบิลด์แอป Desktop

```bash
# ติดตั้ง npm dependencies (ทำครั้งแรกครั้งเดียว)
npm install --legacy-peer-deps

# ทดสอบ Unit Tests ฝั่ง TypeScript + Parity กับไฟล์ Rust
npm test

# ตรวจสอบ TypeScript และบิลด์หน้าบ้าน
npm run lint
npm run build

# ทดสอบ Unit Tests ฝั่ง Rust Backend
cargo test --manifest-path src-tauri/Cargo.toml

# เปิดแอป Desktop ในโหมดพัฒนา (Hot Reload)
npm run desktop:dev

# แพ็กเป็นไฟล์ติดตั้งสำหรับแจกจ่าย
npm run desktop:win     # สร้างไฟล์ .exe (NSIS) ใน src-tauri/target/release/bundle/nsis/
npm run desktop:mac     # สร้างไฟล์ .dmg และ .app ใน src-tauri/target/release/bundle/ (รันบน macOS)
```

> **สร้างไอคอนใหม่เมื่อเปลี่ยนโลโก้**: วางไฟล์ PNG ขนาดอย่างน้อย 512×512 ที่ `public/mit-icon.png` แล้วรัน:
> ```bash
> npx tauri icon public/mit-icon.png
> ```

---

## 3. Code Signing & Notarization

ห้ามใส่ไฟล์ใบรับรองหรือรหัสผ่านลงใน Git/โค้ด ให้ตั้งค่าผ่าน Environment Variables ก่อนสั่งบิลด์:

### Windows (`.exe`)
ดูตัวเลือกการเซ็นไฟล์ (เช่น `.pfx` หรือ Azure Trusted Signing) ได้ใน `src-tauri/tauri.conf.json` ภายใต้ `bundle.windows` หรือใช้เครื่องมือ `signtool` / `TAURI_SIGNING_PRIVATE_KEY` ตามผู้ให้บริการใบรับรอง

### macOS (`.dmg` / `.app`)
```bash
export APPLE_CERTIFICATE="base64-encoded-p12"
export APPLE_CERTIFICATE_PASSWORD="your-p12-password"
export APPLE_SIGNING_IDENTITY="Developer ID Application: Your Name (TEAMID)"
export APPLE_ID="your-apple-id@email.com"
export APPLE_PASSWORD="xxxx-xxxx-xxxx-xxxx"
export APPLE_TEAM_ID="YOUR10CHARID"

npm run desktop:mac
```

### สร้างค่า SHA-256 Checksum แนบตอนปล่อยเวอร์ชัน
```powershell
# Windows (PowerShell)
Get-FileHash .\src-tauri\target\release\bundle\nsis\*.exe -Algorithm SHA256 | Format-Table Hash, Path -AutoSize
```

```bash
# macOS / Linux
shasum -a 256 src-tauri/target/release/bundle/dmg/*.dmg
```

---

## 4. สถาปัตยกรรมความปลอดภัย (Tauri v2 Security Hardening)

- **ปิด `withGlobalTauri` และ `dragDropEnabled`** ใน `tauri.conf.json` เพื่อลดพื้นที่การโจมตี
- **Least-Privilege Capabilities (`src-tauri/capabilities/default.json`)** เปิดเฉพาะ `core:default` และไม่มีปลั๊กอิน `shell` หรือ `fs` ทั่วไปให้ฝั่งหน้าเว็บเรียกอิสระ
- **Strict CSP** จำกัด `script-src 'self'`, `object-src 'none'`, `frame-ancestors 'none'` และอนุญาต `connect-src 'self' ipc: http://ipc.localhost` เฉพาะ Tauri IPC
- **Direct Process Execution (No Shell)** คำสั่งติดตั้ง/อัปเดต/ถอนการติดตั้งใน `src-tauri/src/installer.rs` และ `src-tauri/src/uninstaller.rs` ถูกล็อกด้วย Allowlist ทั้ง 56 โปรแกรม (แยก 9 รายการ Manual ISO/Portal ออกจากการทำงานอัตโนมัติ) และเรียก `Command::new(bin).args(args)` โดยตรง ไม่ผ่าน `cmd /c`, `powershell` หรือ `sh -c`
- **Single OS Process Mutual Exclusion** ใช้ `InstallerState.is_running` (`AtomicBool`) ฝั่ง Rust ร่วมกับคิว FIFO ฝั่งหน้าเว็บ เพื่อให้มีคำสั่งติดตั้ง/อัปเดต/ถอนการติดตั้งทำงานได้ทีละ 1 โปรเซสเท่านั้น
- **Protected Uninstall & User Data Preservation** `uninstaller.rs` ป้องกันเครื่องมือสำคัญของระบบ (เช่น `windows-terminal`, `wsl-ubuntu`, `kali-linux` บน Windows และเครื่องมือ ISO/Portal ทั้ง 9 รายการ) รวมถึงไม่ลบข้อมูลผู้ใช้ (เช่น `.ssh`, `.gnupg`, `.gitconfig`, `Documents`, `Desktop`, `Downloads`, VM และฐานข้อมูล) โดยอัตโนมัติ
- **External Link & Navigation Guard** บังคับเปิดเฉพาะลิงก์ `https://` ที่ไม่มี credentials ผ่านเบราว์เซอร์หลัก (`open::that_detached`) และบล็อกการนำทาง WebView ออกไปยังโดเมนภายนอก
