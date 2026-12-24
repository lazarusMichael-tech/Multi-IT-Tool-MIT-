use serde::Serialize;

#[cfg(windows)]
const SHORTCUT_FILE_NAME: &str = "Multi IT Tool.lnk";
#[cfg(windows)]
const SHORTCUT_DESCRIPTION: &str = "Multi IT Tool (MIT)";
#[cfg(windows)]
const MSIX_APP_ID: &str = "App";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopShortcutStatus {
    pub supported: bool,
    pub exists: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDesktopShortcutResult {
    pub ok: bool,
    pub already_existed: bool,
    pub path: Option<String>,
    pub message: String,
}

#[cfg(windows)]
pub fn get_desktop_shortcut_status() -> DesktopShortcutStatus {
    let exists = resolve_desktop_shortcut_path()
        .map(|p| p.exists())
        .unwrap_or(false);
    DesktopShortcutStatus {
        supported: true,
        exists,
    }
}

#[cfg(not(windows))]
pub fn get_desktop_shortcut_status() -> DesktopShortcutStatus {
    DesktopShortcutStatus {
        supported: false,
        exists: false,
    }
}

#[cfg(windows)]
pub fn create_desktop_shortcut() -> CreateDesktopShortcutResult {
    match create_windows_shortcut_inner() {
        Ok((path, already_existed)) => {
            let message = if already_existed {
                "อัปเดตทางลัด Multi IT Tool บนหน้า Desktop เรียบร้อยแล้ว".to_string()
            } else {
                "สร้างทางลัด Multi IT Tool บนหน้า Desktop เรียบร้อยแล้ว".to_string()
            };
            CreateDesktopShortcutResult {
                ok: true,
                already_existed,
                path: Some(path.to_string_lossy().to_string()),
                message,
            }
        }
        Err(err) => CreateDesktopShortcutResult {
            ok: false,
            already_existed: false,
            path: None,
            message: format!("ไม่สามารถสร้างทางลัดบนหน้า Desktop ได้ ({err})"),
        },
    }
}

#[cfg(not(windows))]
pub fn create_desktop_shortcut() -> CreateDesktopShortcutResult {
    CreateDesktopShortcutResult {
        ok: false,
        already_existed: false,
        path: None,
        message: "ฟีเจอร์นี้รองรับเฉพาะบนระบบปฏิบัติการ Windows".to_string(),
    }
}

#[cfg(windows)]
fn resolve_desktop_shortcut_path() -> Result<std::path::PathBuf, String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    unsafe {
        let raw_ptr = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)
            .map_err(|e| format!("SHGetKnownFolderPath failed: {e}"))?;
        let mut len = 0usize;
        while *raw_ptr.0.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(raw_ptr.0, len);
        let path_str = OsString::from_wide(slice);
        CoTaskMemFree(Some(raw_ptr.0 as *const _));
        Ok(std::path::PathBuf::from(path_str).join(SHORTCUT_FILE_NAME))
    }
}

#[cfg(windows)]
fn current_package_family_name() -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS};
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;

    unsafe {
        let mut length: u32 = 0;
        let rc = GetCurrentPackageFamilyName(&mut length, None);
        if rc != ERROR_INSUFFICIENT_BUFFER || length == 0 {
            return None;
        }
        let mut buffer = vec![0u16; length as usize];
        let rc = GetCurrentPackageFamilyName(&mut length, Some(PWSTR(buffer.as_mut_ptr())));
        if rc != ERROR_SUCCESS {
            return None;
        }
        let nul_pos = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        let pfn = String::from_utf16_lossy(&buffer[..nul_pos]);
        if pfn.is_empty() {
            None
        } else {
            Some(pfn)
        }
    }
}

#[cfg(windows)]
struct ComGuard {
    should_uninit: bool,
}

#[cfg(windows)]
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn create_windows_shortcut_inner() -> Result<(std::path::PathBuf, bool), String> {
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

    let shortcut_path = resolve_desktop_shortcut_path()?;
    let already_existed = shortcut_path.exists();
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("ไม่สามารถหาพาธไฟล์โปรแกรมปัจจุบันได้: {e}"))?;
    let current_exe_str = current_exe.to_string_lossy().to_string();

    unsafe {
        let init_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _guard = ComGuard {
            should_uninit: init_hr.is_ok(),
        };

        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("CoCreateInstance(ShellLink) failed: {e}"))?;

        if let Some(pfn) = current_package_family_name() {
            // Microsoft Store / MSIX package: launch via shell:AppsFolder\<PFN>!App
            let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_string());
            let explorer_path = format!(r"{windir}\explorer.exe");
            let args = format!(r"shell:AppsFolder\{pfn}!{MSIX_APP_ID}");
            let target_w = to_wide_null(&explorer_path);
            let args_w = to_wide_null(&args);
            link.SetPath(PCWSTR(target_w.as_ptr()))
                .map_err(|e| format!("SetPath failed: {e}"))?;
            link.SetArguments(PCWSTR(args_w.as_ptr()))
                .map_err(|e| format!("SetArguments failed: {e}"))?;
        } else {
            // Standalone Win32 / NSIS install: point directly at current executable
            let target_w = to_wide_null(&current_exe_str);
            link.SetPath(PCWSTR(target_w.as_ptr()))
                .map_err(|e| format!("SetPath failed: {e}"))?;
            if let Some(parent) = current_exe.parent() {
                let wd_w = to_wide_null(&parent.to_string_lossy());
                let _ = link.SetWorkingDirectory(PCWSTR(wd_w.as_ptr()));
            }
        }

        let icon_w = to_wide_null(&current_exe_str);
        let _ = link.SetIconLocation(PCWSTR(icon_w.as_ptr()), 0);
        let desc_w = to_wide_null(SHORTCUT_DESCRIPTION);
        let _ = link.SetDescription(PCWSTR(desc_w.as_ptr()));

        let persist: IPersistFile = link
            .cast()
            .map_err(|e| format!("QueryInterface(IPersistFile) failed: {e}"))?;
        let out_w = to_wide_null(&shortcut_path.to_string_lossy());
        persist
            .Save(PCWSTR(out_w.as_ptr()), true)
            .map_err(|e| format!("IPersistFile::Save failed: {e}"))?;
    }

    Ok((shortcut_path, already_existed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_shortcut_status_does_not_panic() {
        let status = get_desktop_shortcut_status();
        #[cfg(windows)]
        assert!(status.supported);
        #[cfg(not(windows))]
        assert!(!status.supported);
    }
}
