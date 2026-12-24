use std::net::TcpListener;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use tokio::process::Command as TokioCommand;
use tokio::sync::Semaphore;

use crate::scanner::{
    decode_command_output, is_windows_python_store_stub, read_refreshed_windows_path,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvDoctorCheck {
    pub id: String,
    pub title: String,
    pub status: &'static str,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_command: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvDoctorReport {
    pub os: &'static str,
    pub checked_at: String,
    pub checks: Vec<EnvDoctorCheck>,
}

fn build_readonly_cmd(bin: &str, args: &[&str], path_override: Option<&str>) -> TokioCommand {
    let mut std_cmd = std::process::Command::new(bin);
    std_cmd
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std_cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        if let Some(refreshed) = path_override {
            std_cmd.env("PATH", refreshed);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = path_override;
        let current_path =
            std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".into());
        std_cmd.env("PATH", format!("/opt/homebrew/bin:/usr/local/bin:{current_path}"));
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = path_override;
    }

    let mut cmd = TokioCommand::from(std_cmd);
    cmd.kill_on_drop(true);
    cmd
}

async fn run_readonly(
    bin: &str,
    args: &[&str],
    timeout_ms: u64,
    path_override: Option<&str>,
) -> Option<(bool, String)> {
    let mut cmd = build_readonly_cmd(bin, args, path_override);
    let output = tokio::time::timeout(Duration::from_millis(timeout_ms), cmd.output())
        .await
        .ok()?
        .ok()?;
    let stdout = decode_command_output(&output.stdout);
    let stderr = decode_command_output(&output.stderr);
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{stdout}\n{stderr}"),
    };
    Some((output.status.success(), combined))
}

async fn check_package_manager(is_win: bool, path_override: Option<&str>) -> EnvDoctorCheck {
    if is_win {
        match run_readonly("winget", &["--version"], 3000, path_override).await {
            Some((true, out)) if !out.is_empty() => {
                let ver = out.lines().next().unwrap_or("").trim();
                EnvDoctorCheck {
                    id: "pkg-manager".to_string(),
                    title: "Windows Package Manager (winget)".to_string(),
                    status: "ok",
                    summary: format!("พร้อมใช้งาน ({ver})"),
                    detail: Some("สามารถใช้ One-Click Install, อัปเดต และถอนการติดตั้งอัตโนมัติใน MIT ได้ทันที".to_string()),
                    fix_command: None,
                }
            }
            _ => EnvDoctorCheck {
                id: "pkg-manager".to_string(),
                title: "Windows Package Manager (winget)".to_string(),
                status: "error",
                summary: "ไม่พบคำสั่ง winget ในระบบ".to_string(),
                detail: Some("กรุณาอัปเดต \"App Installer\" จาก Microsoft Store เพื่อให้ระบบติดตั้งอัตโนมัติทำงานได้".to_string()),
                fix_command: Some("ms-windows-store://pdp/?ProductId=9NBLGGH4NNS1".to_string()),
            },
        }
    } else {
        match run_readonly("brew", &["--version"], 3000, path_override).await {
            Some((true, out)) if !out.is_empty() => {
                let ver = out.lines().next().unwrap_or("").trim();
                EnvDoctorCheck {
                    id: "pkg-manager".to_string(),
                    title: "Homebrew (macOS Package Manager)".to_string(),
                    status: "ok",
                    summary: format!("พร้อมใช้งาน ({ver})"),
                    detail: Some("สามารถใช้ติดตั้ง อัปเดต และถอนการติดตั้งผ่าน MIT ได้ทันที".to_string()),
                    fix_command: None,
                }
            }
            _ => EnvDoctorCheck {
                id: "pkg-manager".to_string(),
                title: "Homebrew (macOS Package Manager)".to_string(),
                status: "error",
                summary: "ยังไม่พบ Homebrew ในเครื่อง".to_string(),
                detail: Some("จำเป็นต้องติดตั้ง Homebrew ก่อนใช้งานระบบติดตั้งอัตโนมัติบน macOS".to_string()),
                fix_command: Some("/bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"".to_string()),
            },
        }
    }
}

async fn check_git_identity(path_override: Option<&str>) -> EnvDoctorCheck {
    let git_ver = run_readonly("git", &["--version"], 2500, path_override).await;
    let Some((true, ver_out)) = git_ver else {
        return EnvDoctorCheck {
            id: "git-identity".to_string(),
            title: "การตั้งค่าชื่อ-อีเมล Git (user.name / user.email)".to_string(),
            status: "warn",
            summary: "ยังไม่ได้ติดตั้ง Git ในเครื่อง".to_string(),
            detail: Some("แนะนำติดตั้ง Git จากคลังโปรแกรมของ MIT เพื่อใช้งานส่งงานและทำงานกลุ่มผ่าน GitHub".to_string()),
            fix_command: None,
        };
    };

    let (name_res, email_res) = tokio::join!(
        run_readonly("git", &["config", "--global", "user.name"], 2000, path_override),
        run_readonly("git", &["config", "--global", "user.email"], 2000, path_override),
    );
    let user_name = name_res
        .filter(|(ok, s)| *ok && !s.trim().is_empty())
        .map(|(_, s)| s.trim().to_string());
    let user_email = email_res
        .filter(|(ok, s)| *ok && !s.trim().is_empty())
        .map(|(_, s)| s.trim().to_string());

    match (user_name, user_email) {
        (Some(name), Some(email)) => EnvDoctorCheck {
            id: "git-identity".to_string(),
            title: "การตั้งค่าชื่อ-อีเมล Git (user.name / user.email)".to_string(),
            status: "ok",
            summary: format!("ตั้งค่าเรียบร้อย ({name} <{email}>)"),
            detail: Some(format!("ตรวจพบ {} พร้อมใช้งาน git commit ได้ทันที", ver_out.lines().next().unwrap_or("git"))),
            fix_command: None,
        },
        (name, email) => {
            let missing = match (name.is_some(), email.is_some()) {
                (false, false) => "ยังไม่ได้ตั้งค่าทั้ง user.name และ user.email",
                (false, true) => "ยังไม่ได้ตั้งค่า user.name",
                (true, false) => "ยังไม่ได้ตั้งค่า user.email",
                _ => "",
            };
            EnvDoctorCheck {
                id: "git-identity".to_string(),
                title: "การตั้งค่าชื่อ-อีเมล Git (user.name / user.email)".to_string(),
                status: "warn",
                summary: missing.to_string(),
                detail: Some("หากไม่ตั้งค่า 2 ค่านี้จะไม่สามารถรัน git commit ได้ (ปัญหาที่นักศึกษาปี 1 เจอบ่อยที่สุด)".to_string()),
                fix_command: Some("git config --global user.name \"Your Name\" && git config --global user.email \"you@example.com\"".to_string()),
            }
        }
    }
}

async fn check_java_home(is_win: bool, path_override: Option<&str>) -> EnvDoctorCheck {
    let java_home = std::env::var("JAVA_HOME").ok().filter(|s| !s.trim().is_empty());
    let has_java = if !is_win && cfg!(target_os = "macos") {
        run_readonly("/usr/libexec/java_home", &[], 2000, None)
            .await
            .map(|(ok, _)| ok)
            .unwrap_or(false)
    } else {
        run_readonly("java", &["-version"], 2500, path_override)
            .await
            .map(|(ok, _)| ok)
            .unwrap_or(false)
    };

    if !has_java {
        return EnvDoctorCheck {
            id: "java-home".to_string(),
            title: "ตัวแปรระบบ JAVA_HOME (Java / Android / Flutter)".to_string(),
            status: "ok",
            summary: "ยังไม่ได้ติดตั้ง JDK ในเครื่อง (ข้ามการตรวจ JAVA_HOME)".to_string(),
            detail: Some("หากเรียนวิชา Java OOP, Spring Boot หรือ Flutter/Android ค่อยติดตั้ง OpenJDK 21 LTS จากคลังโปรแกรม".to_string()),
            fix_command: None,
        };
    }

    match java_home {
        Some(ref path) if Path::new(path).exists() => EnvDoctorCheck {
            id: "java-home".to_string(),
            title: "ตัวแปรระบบ JAVA_HOME (Java / Android / Flutter)".to_string(),
            status: "ok",
            summary: format!("ตั้งค่าถูกต้อง ({path})"),
            detail: Some("Gradle, Maven, Android Studio และ Flutter สามารถเรียกใช้ JDK ได้ถูกต้อง".to_string()),
            fix_command: None,
        },
        Some(ref bad_path) => EnvDoctorCheck {
            id: "java-home".to_string(),
            title: "ตัวแปรระบบ JAVA_HOME (Java / Android / Flutter)".to_string(),
            status: "warn",
            summary: format!("JAVA_HOME ชี้ไปยังโฟลเดอร์ที่ไม่มีอยู่จริง ({bad_path})"),
            detail: Some("อาจทำให้ Gradle / Android Studio / Flutter หา JDK ไม่เจอ กรุณาอัปเดต JAVA_HOME ให้ตรงกับโฟลเดอร์ JDK ปัจจุบัน".to_string()),
            fix_command: None,
        },
        None => EnvDoctorCheck {
            id: "java-home".to_string(),
            title: "ตัวแปรระบบ JAVA_HOME (Java / Android / Flutter)".to_string(),
            status: "warn",
            summary: "พบ Java ในเครื่อง แต่ยังไม่ได้ตั้งค่าตัวแปร JAVA_HOME".to_string(),
            detail: Some("เครื่องมืออย่าง Maven, Gradle, Android Studio และ Flutter มักต้องใช้ JAVA_HOME เพื่อให้บิลด์ผ่าน".to_string()),
            fix_command: Some(if is_win {
                "where java".to_string()
            } else {
                "export JAVA_HOME=$(/usr/libexec/java_home)".to_string()
            }),
        },
    }
}

async fn check_python_windows_alias(is_win: bool, path_override: Option<&str>) -> Option<EnvDoctorCheck> {
    if !is_win {
        return None;
    }

    let where_out = run_readonly("where", &["python"], 2000, path_override).await;
    let Some((true, out)) = where_out else {
        return None;
    };

    let lines: Vec<&str> = out.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let first_is_stub = lines
        .first()
        .map(|line| is_windows_python_store_stub(line, "python"))
        .unwrap_or(false);
    let has_real = lines
        .iter()
        .any(|line| !is_windows_python_store_stub(line, "python"));

    if first_is_stub && has_real {
        Some(EnvDoctorCheck {
            id: "python-alias".to_string(),
            title: "ลำดับ PATH ของ Python (WindowsApps Alias)".to_string(),
            status: "warn",
            summary: "Windows Store Alias (WindowsApps\\python.exe) อยู่ก่อน Python จริงใน PATH".to_string(),
            detail: Some("เวลาพิมพ์ python ใน Terminal อาจเด้งไปหน้า Microsoft Store แทนที่จะรัน Python จริง — แนะนำปิด App Execution Alias ของ python.exe ใน Windows Settings > Apps > Advanced app settings > App execution aliases".to_string()),
            fix_command: Some("where python".to_string()),
        })
    } else if has_real {
        Some(EnvDoctorCheck {
            id: "python-alias".to_string(),
            title: "ลำดับ PATH ของ Python (WindowsApps Alias)".to_string(),
            status: "ok",
            summary: "คำสั่ง python ชี้ไปยังตัวติดตั้งจริงถูกต้อง".to_string(),
            detail: lines.first().map(|p| format!("ตำแหน่งที่ใช้งาน: {p}")),
            fix_command: None,
        })
    } else {
        None
    }
}

fn check_dev_ports() -> EnvDoctorCheck {
    const PORTS: &[(u16, &str)] = &[
        (80, "HTTP / XAMPP / Laragon"),
        (3306, "MySQL / MariaDB"),
        (5432, "PostgreSQL"),
        (8080, "Spring / Tomcat / Dev"),
    ];

    let mut busy: Vec<String> = Vec::new();
    for &(port, label) in PORTS {
        if TcpListener::bind(("127.0.0.1", port)).is_err() {
            busy.push(format!("{port} ({label})"));
        }
    }

    if busy.is_empty() {
        EnvDoctorCheck {
            id: "dev-ports".to_string(),
            title: "พอร์ตเซิร์ฟเวอร์พัฒนาหลัก (80, 3306, 5432, 8080)".to_string(),
            status: "ok",
            summary: "พอร์ตพัฒนาหลักทั้งหมดว่างพร้อมใช้งาน".to_string(),
            detail: Some("สามารถเปิด XAMPP, Laragon, MySQL, PostgreSQL หรือ Backend API ได้โดยไม่ชนกัน".to_string()),
            fix_command: None,
        }
    } else {
        EnvDoctorCheck {
            id: "dev-ports".to_string(),
            title: "พอร์ตเซิร์ฟเวอร์พัฒนาหลัก (80, 3306, 5432, 8080)".to_string(),
            status: "warn",
            summary: format!("พบพอร์ตที่กำลังถูกใช้งานอยู่: {}", busy.join(", ")),
            detail: Some("หากกำลังรันฐานข้อมูล/เว็บเซิร์ฟเวอร์อยู่ถือว่าปกติ แต่หากเปิด XAMPP/MySQL/Postgres แล้วขึ้น Port in use ให้หยุดบริการที่ชนกันหรือเปลี่ยนพอร์ต".to_string()),
            fix_command: None,
        }
    }
}

async fn check_platform_runtime(is_win: bool, path_override: Option<&str>) -> EnvDoctorCheck {
    if is_win {
        match run_readonly("wsl", &["--status"], 2500, path_override).await {
            Some((true, _)) => EnvDoctorCheck {
                id: "platform-runtime".to_string(),
                title: "Windows Subsystem for Linux (WSL 2)".to_string(),
                status: "ok",
                summary: "WSL พร้อมใช้งานบนเครื่องนี้".to_string(),
                detail: Some("รองรับการรัน Docker Desktop, Ubuntu Linux และ Kali Linux Lab ได้เต็มประสิทธิภาพ".to_string()),
                fix_command: None,
            },
            _ => EnvDoctorCheck {
                id: "platform-runtime".to_string(),
                title: "Windows Subsystem for Linux (WSL 2)".to_string(),
                status: "warn",
                summary: "ยังไม่ได้เปิดใช้งาน WSL 2".to_string(),
                detail: Some("หากต้องการใช้ Docker Desktop หรือฝึก Linux บน Windows แนะนำเปิดใช้งาน WSL 2 และเปิด Virtualization (VT-x / SVM) ใน BIOS".to_string()),
                fix_command: Some("wsl --install".to_string()),
            },
        }
    } else {
        match run_readonly("xcode-select", &["-p"], 2000, None).await {
            Some((true, out)) if !out.is_empty() => EnvDoctorCheck {
                id: "platform-runtime".to_string(),
                title: "Xcode Command Line Tools (macOS)".to_string(),
                status: "ok",
                summary: format!("ติดตั้งแล้ว ({})", out.lines().next().unwrap_or("")),
                detail: Some("พร้อมสำหรับ Homebrew, Git, C/C++ (clang) และคอมไพล์แพ็กเกจสาย Dev".to_string()),
                fix_command: None,
            },
            _ => EnvDoctorCheck {
                id: "platform-runtime".to_string(),
                title: "Xcode Command Line Tools (macOS)".to_string(),
                status: "warn",
                summary: "ยังไม่ได้ติดตั้ง Xcode Command Line Tools".to_string(),
                detail: Some("จำเป็นสำหรับ Homebrew, Git และคอมไพเลอร์ C/C++ บน macOS".to_string()),
                fix_command: Some("xcode-select --install".to_string()),
            },
        }
    }
}

/// Runs read-only environment health checks concurrently without invoking any shell.
pub async fn run_env_doctor() -> EnvDoctorReport {
    let is_win = !cfg!(target_os = "macos");
    let os_key = if is_win { "windows" } else { "macos" };
    let sem = Semaphore::new(4);
    let refreshed_path = read_refreshed_windows_path(&sem).await;
    let path_ref = refreshed_path.as_deref();

    let (pkg, git, java, py_alias, runtime) = tokio::join!(
        check_package_manager(is_win, path_ref),
        check_git_identity(path_ref),
        check_java_home(is_win, path_ref),
        check_python_windows_alias(is_win, path_ref),
        check_platform_runtime(is_win, path_ref),
    );
    let ports = tokio::task::spawn_blocking(check_dev_ports)
        .await
        .unwrap_or_else(|_| EnvDoctorCheck {
            id: "dev-ports".to_string(),
            title: "พอร์ตเซิร์ฟเวอร์พัฒนาหลัก".to_string(),
            status: "warn",
            summary: "ไม่สามารถตรวจสอบพอร์ตได้ในขณะนี้".to_string(),
            detail: None,
            fix_command: None,
        });

    let mut checks = vec![pkg, git, java];
    if let Some(py) = py_alias {
        checks.push(py);
    }
    checks.push(ports);
    checks.push(runtime);

    EnvDoctorReport {
        os: os_key,
        checked_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn env_doctor_runs_cleanly_and_returns_structured_checks() {
        let report = run_env_doctor().await;
        assert!(matches!(report.os, "windows" | "macos"));
        assert!(!report.checked_at.is_empty());
        assert!(report.checks.len() >= 5);
        for check in &report.checks {
            assert!(!check.id.is_empty());
            assert!(!check.title.is_empty());
            assert!(matches!(check.status, "ok" | "warn" | "error"));
        }
    }
}
