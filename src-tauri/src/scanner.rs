use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use chrono::{SecondsFormat, Utc};
use regex::Regex;
use serde::Serialize;
use tokio::process::Command as TokioCommand;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::installer::{is_safe_winget_id, match_winget_id_to_tool, strip_terminal_sequences};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemCheckPayload {
    pub mit_system_check: u8,
    pub os: &'static str,
    pub scanned_at: String,
    pub installed: Vec<String>,
    pub versions: HashMap<String, String>,
}

pub struct GlobProbe {
    pub base_dir: &'static str,
    pub pattern: &'static str,
    pub sub_path: &'static str,
}

pub struct OsProbe {
    pub commands: &'static [&'static str],
    pub paths: &'static [&'static str],
    pub globs: &'static [GlobProbe],
    pub apps: &'static [&'static str],
    pub wsl_distro: Option<&'static str>,
    pub vbox_match: Option<&'static str>,
    pub version_args: Option<(&'static str, &'static [&'static str])>,
}

impl OsProbe {
    const fn empty() -> Self {
        Self {
            commands: &[],
            paths: &[],
            globs: &[],
            apps: &[],
            wsl_distro: None,
            vbox_match: None,
            version_args: None,
        }
    }
}

pub struct ToolProbeEntry {
    pub id: &'static str,
    pub windows: OsProbe,
    pub macos: OsProbe,
}

/// Native read-only OS detection probes for all 71 MIT catalog tools on Windows and macOS.
/// Executed strictly inside the Tauri Rust backend (never via an arbitrary shell).
pub static TOOL_PROBES: &[ToolProbeEntry] = &[
    ToolProbeEntry {
        id: "vscode",
        windows: OsProbe {
            commands: &["code"],
            paths: &[
                r"%LOCALAPPDATA%\Programs\Microsoft VS Code\Code.exe",
                r"C:\Program Files\Microsoft VS Code\Code.exe",
            ],
            version_args: Some(("code", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["code"],
            apps: &["Visual Studio Code.app"],
            version_args: Some(("code", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "git",
        windows: OsProbe {
            commands: &["git"],
            paths: &[r"C:\Program Files\Git\cmd\git.exe"],
            version_args: Some(("git", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["git"],
            version_args: Some(("git", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "github-desktop",
        windows: OsProbe {
            commands: &["github"],
            paths: &[r"%LOCALAPPDATA%\GitHubDesktop\GitHubDesktop.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["GitHub Desktop.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "intellij",
        windows: OsProbe {
            commands: &["idea64", "idea"],
            globs: &[
                GlobProbe {
                    base_dir: r"C:\Program Files\JetBrains",
                    pattern: r"(?i)^IntelliJ IDEA",
                    sub_path: r"bin\idea64.exe",
                },
                GlobProbe {
                    base_dir: r"%LOCALAPPDATA%\Programs",
                    pattern: r"(?i)^IntelliJ IDEA",
                    sub_path: r"bin\idea64.exe",
                },
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["IntelliJ IDEA CE.app", "IntelliJ IDEA.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "pycharm",
        windows: OsProbe {
            commands: &["pycharm64", "pycharm"],
            globs: &[
                GlobProbe {
                    base_dir: r"C:\Program Files\JetBrains",
                    pattern: r"(?i)^PyCharm",
                    sub_path: r"bin\pycharm64.exe",
                },
                GlobProbe {
                    base_dir: r"%LOCALAPPDATA%\Programs",
                    pattern: r"(?i)^PyCharm",
                    sub_path: r"bin\pycharm64.exe",
                },
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["PyCharm CE.app", "PyCharm.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "android-studio",
        windows: OsProbe {
            paths: &[
                r"C:\Program Files\Android\Android Studio\bin\studio64.exe",
                r"%LOCALAPPDATA%\Programs\Android Studio\bin\studio64.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Android Studio.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "neovim",
        windows: OsProbe {
            commands: &["nvim"],
            version_args: Some(("nvim", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["nvim"],
            version_args: Some(("nvim", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "nodejs",
        windows: OsProbe {
            commands: &["node"],
            paths: &[r"C:\Program Files\nodejs\node.exe"],
            version_args: Some(("node", &["-v"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["node"],
            version_args: Some(("node", &["-v"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "python",
        windows: OsProbe {
            commands: &["python", "py"],
            globs: &[
                GlobProbe {
                    base_dir: r"%LOCALAPPDATA%\Programs\Python",
                    pattern: r"(?i)^Python3\d+$",
                    sub_path: "python.exe",
                },
                GlobProbe {
                    base_dir: r"C:\Program Files",
                    pattern: r"(?i)^Python3\d+$",
                    sub_path: "python.exe",
                },
                GlobProbe {
                    base_dir: r"C:\",
                    pattern: r"(?i)^Python3\d+$",
                    sub_path: "python.exe",
                },
            ],
            version_args: Some(("python", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["python3"],
            version_args: Some(("python3", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "java",
        windows: OsProbe {
            commands: &["javac", "java"],
            version_args: Some(("java", &["-version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["javac", "java"],
            version_args: Some(("java", &["-version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "flutter",
        windows: OsProbe {
            commands: &["flutter"],
            paths: &[r"C:\src\flutter\bin\flutter.bat", r"C:\flutter\bin\flutter.bat"],
            version_args: Some(("flutter", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["flutter"],
            version_args: Some(("flutter", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "go",
        windows: OsProbe {
            commands: &["go"],
            paths: &[r"C:\Program Files\Go\bin\go.exe"],
            version_args: Some(("go", &["version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["go"],
            version_args: Some(("go", &["version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "postman",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\Postman\Postman.exe",
                r"C:\Program Files\Postman\Postman.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Postman.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "docker",
        windows: OsProbe {
            commands: &["docker"],
            paths: &[r"C:\Program Files\Docker\Docker\Docker Desktop.exe"],
            version_args: Some(("docker", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["docker"],
            apps: &["Docker.app"],
            version_args: Some(("docker", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "dbeaver",
        windows: OsProbe {
            paths: &[
                r"C:\Program Files\DBeaver\dbeaver.exe",
                r"%LOCALAPPDATA%\DBeaver\dbeaver.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["DBeaver.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "mysql-workbench",
        windows: OsProbe {
            globs: &[GlobProbe {
                base_dir: r"C:\Program Files\MySQL",
                pattern: r"(?i)^MySQL Workbench",
                sub_path: "MySQLWorkbench.exe",
            }],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["MySQLWorkbench.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "postgresql",
        windows: OsProbe {
            commands: &["psql"],
            globs: &[GlobProbe {
                base_dir: r"C:\Program Files\PostgreSQL",
                pattern: r"^\d+",
                sub_path: r"bin\psql.exe",
            }],
            version_args: Some(("psql", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["psql"],
            apps: &["Postgres.app"],
            version_args: Some(("psql", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "pgadmin",
        windows: OsProbe {
            paths: &[
                r"C:\Program Files\pgAdmin 4\runtime\pgAdmin4.exe",
                r"%LOCALAPPDATA%\Programs\pgAdmin 4\runtime\pgAdmin4.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["pgAdmin 4.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "mongodb",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\MongoDBCompass\MongoDBCompass.exe",
                r"C:\Program Files\MongoDB Compass\MongoDBCompass.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["MongoDB Compass.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "xampp",
        windows: OsProbe {
            paths: &[r"C:\xampp\xampp-control.exe", r"D:\xampp\xampp-control.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["XAMPP"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "redis",
        windows: OsProbe {
            commands: &["redis-cli"],
            paths: &[
                r"%LOCALAPPDATA%\Programs\Redis Insight\Redis Insight.exe",
                r"C:\Program Files\Redis Insight\Redis Insight.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["redis-cli"],
            apps: &["Redis Insight.app", "RedisInsight.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "wireshark",
        windows: OsProbe {
            commands: &["tshark"],
            paths: &[r"C:\Program Files\Wireshark\Wireshark.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["tshark"],
            apps: &["Wireshark.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "nmap",
        windows: OsProbe {
            commands: &["nmap"],
            paths: &[
                r"C:\Program Files (x86)\Nmap\nmap.exe",
                r"C:\Program Files\Nmap\nmap.exe",
            ],
            version_args: Some(("nmap", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["nmap"],
            version_args: Some(("nmap", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "burpsuite",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\Programs\BurpSuiteCommunity\BurpSuiteCommunity.exe",
                r"C:\Program Files\BurpSuiteCommunity\BurpSuiteCommunity.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Burp Suite Community Edition.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "termius",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\Programs\Termius\Termius.exe",
                r"C:\Program Files\Termius\Termius.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Termius.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "filezilla",
        windows: OsProbe {
            paths: &[r"C:\Program Files\FileZilla FTP Client\filezilla.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["FileZilla.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "putty",
        windows: OsProbe {
            commands: &["putty"],
            paths: &[
                r"C:\Program Files\PuTTY\putty.exe",
                r"C:\Program Files (x86)\PuTTY\putty.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["putty"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "wsl-ubuntu",
        windows: OsProbe {
            wsl_distro: Some("Ubuntu"),
            ..OsProbe::empty()
        },
        macos: OsProbe::empty(),
    },
    ToolProbeEntry {
        id: "multipass",
        windows: OsProbe {
            commands: &["multipass"],
            paths: &[r"C:\Program Files\Multipass\bin\multipass.exe"],
            version_args: Some(("multipass", &["version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["multipass"],
            version_args: Some(("multipass", &["version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "virtualbox",
        windows: OsProbe {
            commands: &["VBoxManage"],
            paths: &[r"C:\Program Files\Oracle\VirtualBox\VirtualBox.exe"],
            version_args: Some(("VBoxManage", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["VBoxManage"],
            apps: &["VirtualBox.app"],
            version_args: Some(("VBoxManage", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "kali-linux",
        windows: OsProbe {
            wsl_distro: Some("kali"),
            vbox_match: Some("kali"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["UTM.app"],
            vbox_match: Some("kali"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "anaconda",
        windows: OsProbe {
            paths: &[
                r"%USERPROFILE%\anaconda3\Scripts\conda.exe",
                r"C:\ProgramData\anaconda3\Scripts\conda.exe",
            ],
            version_args: Some(("conda", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Anaconda-Navigator.app"],
            version_args: Some(("conda", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "miniconda",
        windows: OsProbe {
            paths: &[
                r"%USERPROFILE%\miniconda3\Scripts\conda.exe",
                r"%LOCALAPPDATA%\miniconda3\Scripts\conda.exe",
                r"C:\ProgramData\miniconda3\Scripts\conda.exe",
            ],
            version_args: Some(("conda", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            paths: &[
                "%HOME%/miniconda3/bin/conda",
                "/opt/miniconda3/bin/conda",
                "/opt/homebrew/Caskroom/miniconda",
                "/usr/local/Caskroom/miniconda",
            ],
            version_args: Some(("conda", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "jupyter",
        windows: OsProbe {
            commands: &["jupyter"],
            version_args: Some(("jupyter", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["jupyter"],
            version_args: Some(("jupyter", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "ollama",
        windows: OsProbe {
            commands: &["ollama"],
            paths: &[r"%LOCALAPPDATA%\Programs\Ollama\ollama app.exe"],
            version_args: Some(("ollama", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["ollama"],
            apps: &["Ollama.app"],
            version_args: Some(("ollama", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "figma",
        windows: OsProbe {
            paths: &[r"%LOCALAPPDATA%\Figma\Figma.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Figma.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "obsidian",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\Obsidian\Obsidian.exe",
                r"%LOCALAPPDATA%\Programs\obsidian\Obsidian.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Obsidian.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "notion",
        windows: OsProbe {
            paths: &[r"%LOCALAPPDATA%\Programs\Notion\Notion.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Notion.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "blender",
        windows: OsProbe {
            commands: &["blender"],
            globs: &[GlobProbe {
                base_dir: r"C:\Program Files\Blender Foundation",
                pattern: r"(?i)^Blender",
                sub_path: "blender.exe",
            }],
            version_args: Some(("blender", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["blender"],
            apps: &["Blender.app"],
            version_args: Some(("blender", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "mysql-server",
        windows: OsProbe {
            commands: &["mysqld", "mysql"],
            globs: &[GlobProbe {
                base_dir: r"C:\Program Files\MySQL",
                pattern: r"(?i)^MySQL Server",
                sub_path: r"bin\mysqld.exe",
            }],
            version_args: Some(("mysql", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["mysqld", "mysql"],
            version_args: Some(("mysql", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "sqlite-browser",
        windows: OsProbe {
            paths: &[
                r"C:\Program Files\DB Browser for SQLite\DB Browser for SQLite.exe",
                r"C:\Program Files (x86)\DB Browser for SQLite\DB Browser for SQLite.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["DB Browser for SQLite.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "laragon",
        windows: OsProbe {
            paths: &[r"C:\laragon\laragon.exe", r"D:\laragon\laragon.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe::empty(),
    },
    ToolProbeEntry {
        id: "laravel-herd",
        windows: OsProbe {
            commands: &["herd"],
            paths: &[r"%LOCALAPPDATA%\Programs\Herd\Herd.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["herd"],
            apps: &["Herd.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "cpp-gcc",
        windows: OsProbe {
            commands: &["g++", "gcc"],
            paths: &[r"C:\msys64\ucrt64\bin\g++.exe", r"C:\MinGW\bin\g++.exe"],
            version_args: Some(("g++", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["clang++", "g++"],
            version_args: Some(("clang++", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "dotnet-sdk",
        windows: OsProbe {
            commands: &["dotnet"],
            paths: &[r"C:\Program Files\dotnet\dotnet.exe"],
            version_args: Some(("dotnet", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["dotnet"],
            version_args: Some(("dotnet", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "visual-studio",
        windows: OsProbe {
            globs: &[
                GlobProbe {
                    base_dir: r"C:\Program Files\Microsoft Visual Studio",
                    pattern: r"^\d{4}$",
                    sub_path: r"Community\Common7\IDE\devenv.exe",
                },
                GlobProbe {
                    base_dir: r"C:\Program Files\Microsoft Visual Studio",
                    pattern: r"^\d{4}$",
                    sub_path: r"Professional\Common7\IDE\devenv.exe",
                },
                GlobProbe {
                    base_dir: r"C:\Program Files\Microsoft Visual Studio",
                    pattern: r"^\d{4}$",
                    sub_path: r"Enterprise\Common7\IDE\devenv.exe",
                },
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe::empty(),
    },
    ToolProbeEntry {
        id: "rider",
        windows: OsProbe {
            commands: &["rider64", "rider"],
            globs: &[
                GlobProbe {
                    base_dir: r"C:\Program Files\JetBrains",
                    pattern: r"(?i)^JetBrains Rider",
                    sub_path: r"bin\rider64.exe",
                },
                GlobProbe {
                    base_dir: r"%LOCALAPPDATA%\Programs",
                    pattern: r"(?i)^Rider",
                    sub_path: r"bin\rider64.exe",
                },
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Rider.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "cisco-packet-tracer",
        windows: OsProbe {
            globs: &[GlobProbe {
                base_dir: r"C:\Program Files",
                pattern: r"(?i)^Cisco Packet Tracer",
                sub_path: r"bin\PacketTracer.exe",
            }],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Cisco Packet Tracer 8.2.2", "Cisco Packet Tracer"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "drawio",
        windows: OsProbe {
            paths: &[
                r"C:\Program Files\draw.io\draw.io.exe",
                r"%LOCALAPPDATA%\Programs\draw.io\draw.io.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["draw.io.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "windows-terminal",
        windows: OsProbe {
            commands: &["wt"],
            ..OsProbe::empty()
        },
        macos: OsProbe::empty(),
    },
    ToolProbeEntry {
        id: "iterm2",
        windows: OsProbe::empty(),
        macos: OsProbe {
            apps: &["iTerm.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "cursor",
        windows: OsProbe {
            commands: &["cursor"],
            paths: &[r"%LOCALAPPDATA%\Programs\cursor\Cursor.exe"],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["cursor"],
            apps: &["Cursor.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "bruno",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\Programs\bruno\Bruno.exe",
                r"C:\Program Files\Bruno\Bruno.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Bruno.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "rufus",
        windows: OsProbe {
            commands: &["rufus"],
            paths: &[
                r"%LOCALAPPDATA%\Microsoft\WinGet\Links\rufus.exe",
                r"C:\Program Files\Rufus\rufus.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe::empty(),
    },
    ToolProbeEntry {
        id: "balena-etcher",
        windows: OsProbe {
            paths: &[
                r"%LOCALAPPDATA%\Programs\balena-etcher\balenaEtcher.exe",
                r"C:\Program Files\balenaEtcher\balenaEtcher.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["balenaEtcher.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "windows-11",
        windows: OsProbe {
            vbox_match: Some("win11"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("win11"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "windows-10",
        windows: OsProbe {
            vbox_match: Some("win10"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("win10"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "windows-server-2022",
        windows: OsProbe {
            vbox_match: Some("2022"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("2022"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "windows-server-2025",
        windows: OsProbe {
            vbox_match: Some("2025"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("2025"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "ubuntu-desktop",
        windows: OsProbe {
            vbox_match: Some("ubuntu"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("ubuntu"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "linux-mint",
        windows: OsProbe {
            vbox_match: Some("mint"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("mint"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "fedora",
        windows: OsProbe {
            wsl_distro: Some("Fedora"),
            vbox_match: Some("fedora"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("fedora"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "arch-linux",
        windows: OsProbe {
            wsl_distro: Some("Arch"),
            vbox_match: Some("arch"),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            vbox_match: Some("arch"),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "arduino-ide",
        windows: OsProbe {
            commands: &["arduino-ide"],
            paths: &[
                r"%LOCALAPPDATA%\Programs\Arduino IDE\Arduino IDE.exe",
                r"C:\Program Files\Arduino IDE\Arduino IDE.exe",
                r"C:\Program Files (x86)\Arduino\arduino.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["Arduino IDE.app", "Arduino.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "mariadb",
        windows: OsProbe {
            commands: &["mariadb", "mariadbd"],
            globs: &[
                GlobProbe {
                    base_dir: r"C:\Program Files",
                    pattern: r"(?i)^MariaDB",
                    sub_path: r"bin\mariadb.exe",
                },
                GlobProbe {
                    base_dir: r"C:\Program Files",
                    pattern: r"(?i)^MariaDB",
                    sub_path: r"bin\mysqld.exe",
                },
            ],
            version_args: Some(("mariadb", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["mariadb", "mariadbd"],
            version_args: Some(("mariadb", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "vmware-workstation-pro",
        windows: OsProbe {
            commands: &["vmware", "vmrun"],
            paths: &[
                r"C:\Program Files (x86)\VMware\VMware Workstation\vmware.exe",
                r"C:\Program Files\VMware\VMware Workstation\vmware.exe",
                r"D:\VMware Workstation\vmware.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe::empty(),
    },
    ToolProbeEntry {
        id: "rust",
        windows: OsProbe {
            commands: &["rustc", "cargo", "rustup"],
            paths: &[r"%USERPROFILE%\.cargo\bin\rustc.exe"],
            version_args: Some(("rustc", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["rustc", "cargo"],
            version_args: Some(("rustc", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "r-lang",
        windows: OsProbe {
            commands: &["Rscript", "R"],
            globs: &[GlobProbe {
                base_dir: r"C:\Program Files\R",
                pattern: r"(?i)^R-",
                sub_path: r"bin\Rscript.exe",
            }],
            version_args: Some(("Rscript", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["Rscript", "R"],
            apps: &["R.app"],
            version_args: Some(("Rscript", &["--version"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "rstudio",
        windows: OsProbe {
            paths: &[
                r"C:\Program Files\RStudio\rstudio.exe",
                r"%LOCALAPPDATA%\Programs\RStudio\rstudio.exe",
            ],
            ..OsProbe::empty()
        },
        macos: OsProbe {
            apps: &["RStudio.app"],
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "php",
        windows: OsProbe {
            commands: &["php"],
            paths: &[
                r"%LOCALAPPDATA%\Microsoft\WinGet\Links\php.exe",
                r"C:\php\php.exe",
            ],
            version_args: Some(("php", &["-v"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["php"],
            version_args: Some(("php", &["-v"])),
            ..OsProbe::empty()
        },
    },
    ToolProbeEntry {
        id: "bun",
        windows: OsProbe {
            commands: &["bun"],
            paths: &[r"%USERPROFILE%\.bun\bin\bun.exe"],
            version_args: Some(("bun", &["--version"])),
            ..OsProbe::empty()
        },
        macos: OsProbe {
            commands: &["bun"],
            version_args: Some(("bun", &["--version"])),
            ..OsProbe::empty()
        },
    },
];

fn expand_env_path(raw_path: &str) -> String {
    let mut out = String::with_capacity(raw_path.len());
    let mut rest = raw_path;

    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        if let Some(end) = after_start.find('%') {
            let key = &after_start[..end];
            if !key.is_empty() {
                if let Ok(val) = std::env::var(key) {
                    out.push_str(&val);
                }
            }
            rest = &after_start[end + 1..];
        } else {
            out.push('%');
            rest = after_start;
            break;
        }
    }
    out.push_str(rest);
    out
}

/// Decodes stdout/stderr safely, supporting UTF-16LE (BOM `FF FE` or null-byte heuristic
/// such as `wsl.exe -l -q`), UTF-16BE (`FE FF`), UTF-8 with optional BOM, and stripping stray NUL/BOM.
pub fn decode_command_output(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }

    // Explicit UTF-16LE BOM
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units)
            .replace(['\0', '\u{feff}'], "")
            .trim()
            .to_string();
    }

    // Explicit UTF-16BE BOM
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units)
            .replace(['\0', '\u{feff}'], "")
            .trim()
            .to_string();
    }

    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);

    // Heuristic for BOM-less UTF-16LE (common in Windows `wsl.exe -l -q`):
    // even byte count with predominantly NUL bytes at odd indices.
    if body.len() >= 2 && body.len() % 2 == 0 {
        let pairs = body.len() / 2;
        let odd_nulls = body.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
        let even_nulls = body.iter().step_by(2).filter(|&&b| b == 0).count();
        if odd_nulls > even_nulls && (odd_nulls * 4 >= pairs || (even_nulls == 0 && odd_nulls > 0)) {
            let units: Vec<u16> = body
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            return String::from_utf16_lossy(&units)
                .replace(['\0', '\u{feff}'], "")
                .trim()
                .to_string();
        }
    }

    String::from_utf8_lossy(body)
        .replace(['\0', '\u{feff}'], "")
        .trim()
        .to_string()
}

/// Reads the latest Machine + User `PATH` from the Windows Registry (read-only via `reg query`,
/// zero shell) so newly installed CLI tools are visible to the scanner without restarting MIT.
#[cfg(windows)]
pub(crate) async fn read_refreshed_windows_path(sem: &Semaphore) -> Option<String> {
    let parse_reg_path = |raw: &str| -> Option<String> {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.to_ascii_lowercase().starts_with("path") {
                if let Some(idx) = trimmed.find("REG_EXPAND_SZ").or_else(|| trimmed.find("REG_SZ")) {
                    let after_type = &trimmed[idx..];
                    if let Some(sp) = after_type.find(char::is_whitespace) {
                        let val = after_type[sp..].trim();
                        if !val.is_empty() {
                            return Some(expand_env_path(val));
                        }
                    }
                }
            }
        }
        None
    };

    let (sys_out, user_out) = tokio::join!(
        run_command_safe_with_path(
            "reg",
            &[
                "query",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
                "/v",
                "Path",
            ],
            1500,
            sem,
            None,
        ),
        run_command_safe_with_path("reg", &["query", r"HKCU\Environment", "/v", "Path"], 1500, sem, None),
    );

    let mut parts: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let winget_links = format!(r"{local_app_data}\Microsoft\WinGet\Links");
        if seen.insert(winget_links.to_ascii_lowercase()) {
            parts.push(winget_links);
        }
    }

    for source in [
        sys_out.as_deref().and_then(parse_reg_path),
        user_out.as_deref().and_then(parse_reg_path),
        std::env::var("PATH").ok(),
    ]
    .into_iter()
    .flatten()
    {
        for entry in source.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            if seen.insert(entry.to_ascii_lowercase()) {
                parts.push(entry.to_string());
            }
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(";"))
    }
}

#[cfg(not(windows))]
pub(crate) async fn read_refreshed_windows_path(_sem: &Semaphore) -> Option<String> {
    None
}

fn build_hidden_tokio_command(bin: &str, args: &[&str], path_override: Option<&str>) -> TokioCommand {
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
        } else if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            // Ensure WinGet portable shims are visible even if installed after app launch
            let winget_links = format!(r"{local_app_data}\Microsoft\WinGet\Links");
            let current_path = std::env::var("PATH").unwrap_or_default();
            if !current_path
                .to_ascii_lowercase()
                .contains(&winget_links.to_ascii_lowercase())
            {
                std_cmd.env("PATH", format!("{winget_links};{current_path}"));
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = path_override;
        let current_path = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".into());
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

async fn run_command_safe_with_path(
    bin: &str,
    args: &[&str],
    timeout_ms: u64,
    sem: &Semaphore,
    path_override: Option<&str>,
) -> Option<String> {
    let _permit = sem.acquire().await.ok()?;
    let mut cmd = build_hidden_tokio_command(bin, args, path_override);
    let output = tokio::time::timeout(Duration::from_millis(timeout_ms), cmd.output())
        .await
        .ok()?
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = decode_command_output(&output.stdout);
    let stderr = decode_command_output(&output.stderr);
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{stdout}\n{stderr}"),
    };

    Some(combined)
}

/// Filters out Windows Store App Execution Alias stubs (`...\Microsoft\WindowsApps\python*.exe`)
/// so a fresh Windows machine without Python is never falsely marked as installed.
pub fn is_windows_python_store_stub(path_line: &str, cmd: &str) -> bool {
    if !matches!(cmd.to_ascii_lowercase().as_str(), "python" | "python3") {
        return false;
    }
    let normalized = path_line.trim().replace('/', "\\").to_ascii_lowercase();
    normalized.contains("\\microsoft\\windowsapps\\python")
}

async fn command_exists(
    cmd: &str,
    is_win: bool,
    sem: &Semaphore,
    path_override: Option<&str>,
) -> bool {
    let lookup_bin = if is_win { "where" } else { "which" };
    let Some(out) = run_command_safe_with_path(lookup_bin, &[cmd], 2000, sem, path_override).await
    else {
        return false;
    };

    if is_win {
        return out
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .any(|line| !is_windows_python_store_stub(line, cmd));
    }

    // macOS: `/usr/bin/{java,javac,clang++,g++,git,python3}` exist as Apple stub shims even when
    // no JDK or Xcode Command Line Tools are installed. Verify without spawning interactive popups.
    let lines: Vec<&str> = out
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return false;
    }

    if cfg!(target_os = "macos")
        && lines.iter().all(|p| p.starts_with("/usr/bin/"))
    {
        if matches!(cmd, "java" | "javac") {
            return run_command_safe_with_path("/usr/libexec/java_home", &[], 2000, sem, None)
                .await
                .is_some();
        }
        if matches!(cmd, "clang++" | "g++" | "git" | "python3") {
            return run_command_safe_with_path("xcode-select", &["-p"], 2000, sem, None)
                .await
                .is_some();
        }
    }

    true
}

fn match_glob_dir(glob: &GlobProbe) -> bool {
    let resolved_base = expand_env_path(glob.base_dir);
    let base_path = Path::new(&resolved_base);
    if !base_path.exists() {
        return false;
    }
    let Ok(regex) = Regex::new(glob.pattern) else {
        return false;
    };
    let Ok(entries) = std::fs::read_dir(base_path) else {
        return false;
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if !regex.is_match(&name_str) {
            continue;
        }
        if base_path.join(name).join(glob.sub_path).exists() {
            return true;
        }
    }

    false
}

fn mac_app_exists(app_name: &str) -> bool {
    if Path::new("/Applications").join(app_name).exists() {
        return true;
    }
    if let Ok(home) = std::env::var("HOME") {
        return Path::new(&home).join("Applications").join(app_name).exists();
    }
    false
}

fn find_probe(id: &str) -> Option<&'static ToolProbeEntry> {
    TOOL_PROBES.iter().find(|entry| entry.id == id)
}

fn is_valid_winget_list_version(token: &str) -> bool {
    let trimmed = token.trim();
    if trimmed.is_empty() || trimmed.len() > 48 {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(lower.as_str(), "winget" | "msstore" | "unknown") {
        return false;
    }
    trimmed.chars().any(|c| c.is_ascii_digit())
}

/// Parses read-only `winget list` output into catalog-allowlisted tool IDs and optional installed versions.
/// Excludes WSL distro entries (`wsl-ubuntu`, `kali-linux`) so `wsl -l -q` remains authoritative for distros.
pub fn parse_winget_list_installed(raw_output: &str) -> HashMap<&'static str, Option<String>> {
    let mut found: HashMap<&'static str, Option<String>> = HashMap::new();
    let mut in_table = false;

    for raw_line in raw_output.lines() {
        let line = strip_terminal_sequences(raw_line);
        if line.is_empty() {
            continue;
        }

        if !in_table {
            if line.len() >= 20 && line.chars().all(|c| c == '-') {
                in_table = true;
            }
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 2 {
            continue;
        }

        for (idx, tok) in tokens.iter().enumerate() {
            if idx == 0 && !tok.contains('.') {
                continue;
            }
            if !is_safe_winget_id(tok) {
                continue;
            }
            let Some(tool_id) = match_winget_id_to_tool(tok) else {
                continue;
            };
            // Let `wsl -l -q` stay authoritative for WSL Linux distros (Microsoft.WSL alone != Ubuntu installed)
            if matches!(tool_id, "wsl-ubuntu" | "kali-linux") {
                continue;
            }

            let candidate_ver = match tokens.get(idx + 1).copied() {
                Some("<" | ">") => tokens.get(idx + 2).copied(),
                other => other,
            };
            let version = candidate_ver
                .filter(|v| is_valid_winget_list_version(v))
                .map(|v| v.chars().take(48).collect::<String>());

            found
                .entry(tool_id)
                .and_modify(|existing| {
                    if existing.is_none() && version.is_some() {
                        *existing = version.clone();
                    }
                })
                .or_insert(version);
            break;
        }
    }

    found
}

/// Scans the host OS concurrently for all requested (or all 71 catalog) tools.
pub async fn scan_installed_tools(requested_ids: Option<Vec<String>>) -> SystemCheckPayload {
    let is_win = !cfg!(target_os = "macos");
    let os_key = if is_win { "windows" } else { "macos" };

    let target_entries: Vec<&'static ToolProbeEntry> = match requested_ids {
        Some(ids) if !ids.is_empty() => {
            let mut seen = HashSet::new();
            ids.into_iter()
                .filter_map(|id| {
                    let entry = find_probe(&id)?;
                    if seen.insert(entry.id) {
                        Some(entry)
                    } else {
                        None
                    }
                })
                .collect()
        }
        _ => TOOL_PROBES.iter().collect(),
    };

    let sem = Arc::new(Semaphore::new(16));
    let refreshed_path = Arc::new(read_refreshed_windows_path(&sem).await);

    let (wsl_out, vbox_out, winget_list_out) = tokio::join!(
        async {
            if is_win {
                run_command_safe_with_path("wsl", &["-l", "-q"], 2500, &sem, refreshed_path.as_deref()).await
            } else {
                None
            }
        },
        run_command_safe_with_path("VBoxManage", &["list", "vms"], 2500, &sem, refreshed_path.as_deref()),
        async {
            if is_win {
                run_command_safe_with_path(
                    "winget",
                    &["list", "--disable-interactivity", "--accept-source-agreements"],
                    20000,
                    &sem,
                    refreshed_path.as_deref(),
                )
                .await
            } else {
                None
            }
        },
    );

    let wsl_text = Arc::new(wsl_out.unwrap_or_default().to_lowercase());
    let vbox_text = Arc::new(vbox_out.unwrap_or_default().to_lowercase());
    let winget_installed = Arc::new(
        winget_list_out
            .as_deref()
            .map(parse_winget_list_installed)
            .unwrap_or_default(),
    );

    let mut join_set = JoinSet::new();

    for entry in &target_entries {
        let probe = if is_win { &entry.windows } else { &entry.macos };
        let id = entry.id;
        let sem = Arc::clone(&sem);
        let wsl_text = Arc::clone(&wsl_text);
        let vbox_text = Arc::clone(&vbox_text);
        let winget_installed = Arc::clone(&winget_installed);
        let refreshed_path = Arc::clone(&refreshed_path);

        join_set.spawn(async move {
            let winget_entry = winget_installed.get(id);
            let mut found = winget_entry.is_some();

            if !found {
                for raw_path in probe.paths {
                    let expanded = expand_env_path(raw_path);
                    if !expanded.is_empty() && Path::new(&expanded).exists() {
                        found = true;
                        break;
                    }
                }
            }

            if !found {
                for glob in probe.globs {
                    if match_glob_dir(glob) {
                        found = true;
                        break;
                    }
                }
            }

            if !found && !is_win {
                for app_name in probe.apps {
                    if mac_app_exists(app_name) {
                        found = true;
                        break;
                    }
                }
            }

            if !found {
                if let Some(distro) = probe.wsl_distro {
                    if wsl_text.contains(&distro.to_lowercase()) {
                        found = true;
                    }
                }
            }

            if !found {
                if let Some(vm_match) = probe.vbox_match {
                    if vbox_text.contains(&vm_match.to_lowercase()) {
                        found = true;
                    }
                }
            }

            if !found {
                for cmd in probe.commands {
                    if command_exists(cmd, is_win, &sem, refreshed_path.as_deref()).await {
                        found = true;
                        break;
                    }
                }
            }

            if !found {
                return None;
            }

            let winget_version = winget_entry.and_then(|v| v.clone());
            let version = if winget_version.is_some() {
                winget_version
            } else if let Some((bin, args)) = probe.version_args {
                run_command_safe_with_path(bin, args, 2500, &sem, refreshed_path.as_deref())
                    .await
                    .and_then(|out| {
                        let first_line = out.lines().next()?.trim();
                        if first_line.is_empty() {
                            None
                        } else {
                            Some(first_line.chars().take(48).collect::<String>())
                        }
                    })
            } else {
                None
            };

            Some((id, version))
        });
    }

    let mut found_map: HashMap<&'static str, Option<String>> = HashMap::new();
    while let Some(res) = join_set.join_next().await {
        if let Ok(Some((id, version))) = res {
            found_map.insert(id, version);
        }
    }

    let mut installed = Vec::new();
    let mut versions = HashMap::new();
    for entry in target_entries {
        if let Some(maybe_ver) = found_map.remove(entry.id) {
            installed.push(entry.id.to_string());
            if let Some(ver) = maybe_ver {
                versions.insert(entry.id.to_string(), ver);
            }
        }
    }

    SystemCheckPayload {
        mit_system_check: 1,
        os: os_key,
        scanned_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        installed,
        versions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_all_71_catalog_tools_without_duplicates() {
        assert_eq!(TOOL_PROBES.len(), 71);
        let mut seen = HashSet::new();
        for entry in TOOL_PROBES {
            assert!(seen.insert(entry.id), "duplicate tool probe id: {}", entry.id);
            let has_win = !entry.windows.commands.is_empty()
                || !entry.windows.paths.is_empty()
                || !entry.windows.globs.is_empty()
                || entry.windows.wsl_distro.is_some()
                || entry.windows.vbox_match.is_some();
            let has_mac = !entry.macos.commands.is_empty()
                || !entry.macos.paths.is_empty()
                || !entry.macos.apps.is_empty()
                || entry.macos.vbox_match.is_some();
            assert!(has_win || has_mac, "missing any OS probe for {}", entry.id);
        }

        // Guard against known false-positive probes on Windows/macOS
        let win11 = find_probe("windows-11").unwrap();
        assert!(win11.windows.paths.is_empty());
        let srv22 = find_probe("windows-server-2022").unwrap();
        assert!(srv22.windows.paths.is_empty());
        let srv25 = find_probe("windows-server-2025").unwrap();
        assert!(srv25.windows.paths.is_empty());
        let miniconda = find_probe("miniconda").unwrap();
        assert!(miniconda.windows.commands.is_empty());
        assert!(miniconda.macos.commands.is_empty());
        let kali = find_probe("kali-linux").unwrap();
        assert!(kali.macos.apps.contains(&"UTM.app"));
    }

    #[test]
    fn filters_windows_store_python_execution_alias_stub() {
        assert!(is_windows_python_store_stub(
            r"C:\Users\Student\AppData\Local\Microsoft\WindowsApps\python.exe",
            "python"
        ));
        assert!(is_windows_python_store_stub(
            r"C:\Users\Student\AppData\Local\Microsoft\WindowsApps\python3.exe",
            "python3"
        ));
        assert!(!is_windows_python_store_stub(
            r"C:\Users\Student\AppData\Local\Programs\Python\Python313\python.exe",
            "python"
        ));
        assert!(!is_windows_python_store_stub(
            r"C:\Users\Student\AppData\Local\Microsoft\WindowsApps\wt.exe",
            "wt"
        ));
    }

    #[test]
    fn decodes_utf16_null_bytes_from_wsl_output() {
        let raw = b"\xef\xbb\xbfU\0b\0u\0n\0t\0u\0\r\0\n\0";
        assert_eq!(decode_command_output(raw), "Ubuntu");

        // Standard BOM-less UTF-16LE output from `wsl -l -q`
        let wsl_le: Vec<u8> = "Ubuntu-24.04\r\nkali-linux\r\n"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        assert_eq!(decode_command_output(&wsl_le), "Ubuntu-24.04\r\nkali-linux");

        // UTF-16LE with FF FE BOM including Thai text
        let mut with_bom = vec![0xFFu8, 0xFEu8];
        for u in "Ubuntu ภาษาไทย".encode_utf16() {
            with_bom.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_command_output(&with_bom), "Ubuntu ภาษาไทย");

        // Regular UTF-8 with Thai text
        assert_eq!(decode_command_output("ทดสอบภาษาไทย".as_bytes()), "ทดสอบภาษาไทย");
    }

    #[test]
    fn parses_winget_list_installed_catalog_tools_and_skips_wsl_runtime() {
        let sample = "\
Name                 Id                         Version      Available   Source
-------------------------------------------------------------------------------
Docker Desktop       Docker.DockerDesktop       4.103.0                  winget
Git                  Git.Git                    2.56.1.2                 winget
Python 3.15          Python.Python.3.15         3.15.3                   winget
Neovim               Neovim.Neovim              < 0.11.0     0.11.0      winget
Windows Subsystem    Microsoft.WSL              2.4.12.0                 winget
Unknown App          Vendor.UnknownApp          1.0.0                    winget
";
        let map = parse_winget_list_installed(sample);
        assert_eq!(map.get("docker").and_then(|v| v.as_deref()), Some("4.103.0"));
        assert_eq!(map.get("git").and_then(|v| v.as_deref()), Some("2.56.1.2"));
        assert_eq!(map.get("python").and_then(|v| v.as_deref()), Some("3.15.3"));
        assert_eq!(map.get("neovim").and_then(|v| v.as_deref()), Some("0.11.0"));
        assert!(!map.contains_key("wsl-ubuntu"));
        assert!(!map.contains_key("vscode"));
    }

    #[tokio::test]
    async fn scan_executes_cleanly_on_host() {
        let payload = scan_installed_tools(Some(vec!["nodejs".to_string(), "git".to_string()])).await;
        assert_eq!(payload.mit_system_check, 1);
        assert!(matches!(payload.os, "windows" | "macos"));
        assert!(!payload.scanned_at.is_empty());
    }
}
