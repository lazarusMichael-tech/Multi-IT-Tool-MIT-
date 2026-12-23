use leptos::prelude::*;
use mit_core::types::{PlatformOS, ToolCategoryId, ToolIconKey};
use crate::simple_icons_data::simple_icon_for;

pub fn devicon_path(key: ToolIconKey) -> Option<&'static str> {
    Some(match key {
        ToolIconKey::Vscode => "/icons/devicons/vscode.svg",
        ToolIconKey::Git => "/icons/devicons/git.svg",
        ToolIconKey::Github => "/icons/devicons/github.svg",
        ToolIconKey::Intellij => "/icons/devicons/intellij.svg",
        ToolIconKey::Pycharm => "/icons/devicons/pycharm.svg",
        ToolIconKey::Androidstudio => "/icons/devicons/androidstudio.svg",
        ToolIconKey::Neovim => "/icons/devicons/neovim.svg",
        ToolIconKey::Nodejs => "/icons/devicons/nodejs.svg",
        ToolIconKey::Python => "/icons/devicons/python.svg",
        ToolIconKey::Java => "/icons/devicons/java.svg",
        ToolIconKey::Flutter => "/icons/devicons/flutter.svg",
        ToolIconKey::Go => "/icons/devicons/go.svg",
        ToolIconKey::Postman => "/icons/devicons/postman.svg",
        ToolIconKey::Docker => "/icons/devicons/docker.svg",
        ToolIconKey::Dbeaver => "/icons/devicons/dbeaver.svg",
        ToolIconKey::Mysql => "/icons/devicons/mysql.svg",
        ToolIconKey::Postgresql => "/icons/devicons/postgresql.svg",
        ToolIconKey::Mongodb => "/icons/devicons/mongodb.svg",
        ToolIconKey::Redis => "/icons/devicons/redis.svg",
        ToolIconKey::Filezilla => "/icons/devicons/filezilla.svg",
        ToolIconKey::Putty => "/icons/devicons/putty.svg",
        ToolIconKey::Ubuntu => "/icons/devicons/ubuntu.svg",
        ToolIconKey::Anaconda => "/icons/devicons/anaconda.svg",
        ToolIconKey::Jupyter => "/icons/devicons/jupyter.svg",
        ToolIconKey::Figma => "/icons/devicons/figma.svg",
        ToolIconKey::Notion => "/icons/devicons/notion.svg",
        ToolIconKey::Blender => "/icons/devicons/blender.svg",
        ToolIconKey::Sqlite => "/icons/devicons/sqlite.svg",
        ToolIconKey::Cplusplus => "/icons/devicons/cplusplus.svg",
        ToolIconKey::Dotnet => "/icons/devicons/dotnet.svg",
        ToolIconKey::Visualstudio => "/icons/devicons/visualstudio.svg",
        ToolIconKey::Windows11 => "/icons/devicons/windows11.svg",
        ToolIconKey::Windows10 => "/icons/devicons/windows10.svg",
        ToolIconKey::Windowsserver => "/icons/devicons/windowsserver.svg",
        ToolIconKey::Linux => "/icons/devicons/linux.svg",
        ToolIconKey::Linuxmint => "/icons/devicons/linuxmint.svg",
        ToolIconKey::Fedora => "/icons/devicons/fedora.svg",
        ToolIconKey::Archlinux => "/icons/devicons/archlinux.svg",
        ToolIconKey::Rider => "/icons/devicons/rider.svg",
        ToolIconKey::Laravel => "/icons/devicons/laravel.svg",
        ToolIconKey::Arduino => "/icons/devicons/arduino.svg",
        ToolIconKey::Mariadb => "/icons/devicons/mariadb.svg",
        ToolIconKey::Rust => "/icons/devicons/rust.svg",
        ToolIconKey::R => "/icons/devicons/r.svg",
        ToolIconKey::Rstudio => "/icons/devicons/rstudio.svg",
        ToolIconKey::Php => "/icons/devicons/php.svg",
        ToolIconKey::Bun => "/icons/devicons/bun.svg",
        _ => return None,
    })
}

#[component]
pub fn PlatformIcon(os: PlatformOS, #[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    match os {
        PlatformOS::Windows => view! {
            <svg viewBox="0 0 24 24" fill="currentColor" class=class aria-hidden="true">
                <path d="M3 5.55 10.35 4.5v7.1H3V5.55Zm8.4-1.2L21 3v8.6h-9.6V4.35ZM3 12.6h7.35v7.05L3 18.6v-6Zm8.4 0H21V21l-9.6-1.35V12.6Z" />
            </svg>
        }
        .into_any(),
        PlatformOS::Macos => view! {
            <svg viewBox="0 0 24 24" fill="currentColor" class=class aria-hidden="true">
                <path d="M16.36 12.82c-.02-2.06 1.68-3.05 1.76-3.1-.96-1.4-2.45-1.59-2.98-1.61-1.26-.13-2.47.74-3.11.74-.64 0-1.63-.72-2.69-.7-1.38.02-2.66.8-3.37 2.04-1.44 2.5-.37 6.2 1.03 8.23.69 1 1.51 2.11 2.59 2.07 1.04-.04 1.43-.67 2.69-.67 1.25 0 1.61.67 2.7.65 1.12-.02 1.82-1.01 2.5-2.01.79-1.15 1.11-2.27 1.13-2.33-.03-.01-2.22-.85-2.25-3.31ZM14.3 6.75c.57-.69.96-1.65.85-2.61-.82.03-1.82.55-2.41 1.24-.52.61-.98 1.59-.86 2.53.92.07 1.85-.47 2.42-1.16Z" />
            </svg>
        }
        .into_any(),
    }
}

#[component]
pub fn MitBrandMark(#[prop(default = "w-8 h-8")] class: &'static str) -> impl IntoView {
    view! {
        <img
            src="/mit-app-icon.png"
            alt=""
            aria-hidden="true"
            referrerpolicy="no-referrer"
            class=format!("{class} object-contain select-none rounded-lg")
        />
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmblemSize {
    Sm,
    Md,
    Lg,
}

#[component]
pub fn ToolEmblem(
    icon_key: ToolIconKey,
    #[prop(default = EmblemSize::Md)] size: EmblemSize,
) -> impl IntoView {
    let box_class = match size {
        EmblemSize::Lg => "w-14 h-14 rounded-2xl p-2.5",
        EmblemSize::Sm => "w-9 h-9 rounded-lg p-1.5",
        EmblemSize::Md => "w-11 h-11 rounded-xl p-2",
    };
    let wrap_class = format!(
        "{box_class} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs"
    );

    if let Some(src) = devicon_path(icon_key) {
        return view! {
            <div class=wrap_class aria-hidden="true">
                <img
                    src=src
                    alt=""
                    referrerpolicy="no-referrer"
                    class="w-full h-full object-contain select-none"
                />
            </div>
        }
        .into_any();
    }

    if let Some(si) = simple_icon_for(icon_key) {
        return view! {
            <div class=wrap_class aria-hidden="true">
                <svg viewBox="0 0 24 24" fill=si.hex class="w-full h-full">
                    <path d=si.path />
                </svg>
            </div>
        }
        .into_any();
    }

    let custom_svg = match icon_key {
        ToolIconKey::Terminal => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <rect x="6" y="10" width="52" height="44" rx="8" fill="#1E293B" />
                <path d="M6 18C6 13.58 9.58 10 14 10H50C54.42 10 58 13.58 58 18V21H6V18Z" fill="#334155" />
                <circle cx="14" cy="15.5" r="2" fill="#F87171" />
                <circle cx="21" cy="15.5" r="2" fill="#FBBF24" />
                <circle cx="28" cy="15.5" r="2" fill="#34D399" />
                <path d="M16 32L24 38L16 44" stroke="#38BDF8" stroke-width="4.2" stroke-linecap="round" stroke-linejoin="round" />
                <path d="M30 44H46" stroke="#F8FAFC" stroke-width="4.2" stroke-linecap="round" />
            </svg>
        }
        .into_any(),
        ToolIconKey::Rufus => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <rect x="20" y="6" width="24" height="16" rx="2.5" fill="#CBD5E1" stroke="#475569" stroke-width="2.5" />
                <rect x="25" y="11" width="4.5" height="6" rx="1" fill="#475569" />
                <rect x="34.5" y="11" width="4.5" height="6" rx="1" fill="#475569" />
                <rect x="14" y="21" width="36" height="35" rx="7" fill="#1D4ED8" />
                <rect x="14" y="21" width="36" height="9" rx="3" fill="#2563EB" />
                <circle cx="32" cy="40" r="9.5" fill="#EFF6FF" />
                <path d="M32 34.5V45.5M32 34.5L27.5 39M32 34.5L36.5 39" stroke="#1D4ED8" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
        }
        .into_any(),
        ToolIconKey::Balenaetcher => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <rect x="8" y="10" width="48" height="44" rx="11" fill="#4D942B" />
                <path d="M22 22H42V30H29V34H39V40H29V44H43V50H22V22Z" fill="#FFFFFF" />
                <circle cx="46" cy="18" r="5" fill="#A3E635" />
            </svg>
        }
        .into_any(),
        ToolIconKey::Multipass => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <rect x="8" y="8" width="48" height="48" rx="12" fill="#E95420" />
                <rect x="16" y="18" width="32" height="10" rx="3" fill="#FFFFFF" />
                <rect x="16" y="34" width="32" height="12" rx="3" fill="#FED7AA" />
                <circle cx="23" cy="23" r="2.2" fill="#E95420" />
                <circle cx="23" cy="40" r="2.2" fill="#9A3412" />
            </svg>
        }
        .into_any(),
        ToolIconKey::Miniconda => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <circle cx="32" cy="32" r="24" stroke="#44A833" stroke-width="7" stroke-dasharray="112 36" stroke-linecap="round" />
                <circle cx="32" cy="32" r="10" fill="#166534" />
                <circle cx="48" cy="22" r="4.5" fill="#86EFAC" />
            </svg>
        }
        .into_any(),
        ToolIconKey::Pgadmin => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <rect x="8" y="10" width="48" height="44" rx="10" fill="#336791" />
                <ellipse cx="32" cy="24" rx="14" ry="5.5" fill="#E0F2FE" />
                <path d="M18 24V40C18 43 24.3 45.5 32 45.5C39.7 45.5 46 43 46 40V24" stroke="#E0F2FE" stroke-width="3.5" />
                <path d="M18 32C18 35 24.3 37.5 32 37.5C39.7 37.5 46 35 46 32" stroke="#93C5FD" stroke-width="3" />
            </svg>
        }
        .into_any(),
        _ => view! {
            <svg viewBox="0 0 64 64" fill="none" class="w-full h-full">
                <path d="M4 32C11.5 18 21 12 32 12C43 12 52.5 18 60 32C52.5 46 43 52 32 52C21 52 11.5 46 4 32Z" fill="#E0F2FE" stroke="#1D4ED8" stroke-width="3.5" />
                <circle cx="32" cy="32" r="14" fill="#2563EB" />
                <circle cx="32" cy="32" r="6.5" fill="#0F172A" />
                <circle cx="28" cy="27.5" r="2.8" fill="#FFFFFF" />
                <path d="M12 32H18M46 32H52" stroke="#0EA5E9" stroke-width="2.5" stroke-linecap="round" />
            </svg>
        }
        .into_any(),
    };

    view! {
        <div class=wrap_class aria-hidden="true">
            {custom_svg}
        </div>
    }
    .into_any()
}

/// Clean Lucide-compatible inline SVG helper (zero JS dependency).
#[component]
pub fn UiIcon(
    name: &'static str,
    #[prop(default = "w-4 h-4")] class: &'static str,
) -> impl IntoView {
    let inner = match name {
        "layers" => view! {
            <path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z" />
            <path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65" />
            <path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65" />
        }.into_any(),
        "code2" => view! {
            <path d="m18 16 4-4-4-4" /><path d="m6 8-4 4 4 4" /><path d="m14.5 4-5 16" />
        }.into_any(),
        "globe" => view! {
            <circle cx="12" cy="12" r="10" /><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" /><path d="M2 12h20" />
        }.into_any(),
        "database" => view! {
            <ellipse cx="12" cy="5" rx="9" ry="3" /><path d="M3 5v14a9 3 0 0 0 18 0V5" /><path d="M3 12a9 3 0 0 0 18 0" />
        }.into_any(),
        "shield" => view! {
            <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
        }.into_any(),
        "shield-check" => view! {
            <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
            <path d="m9 12 2 2 4-4" />
        }.into_any(),
        "shield-alert" => view! {
            <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
            <path d="M12 8v4" /><path d="M12 16h.01" />
        }.into_any(),
        "hard-drive" => view! {
            <line x1="22" x2="2" y1="12" y2="12" />
            <path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" />
            <line x1="6" x2="6.01" y1="16" y2="16" /><line x1="10" x2="10.01" y1="16" y2="16" />
        }.into_any(),
        "disc" => view! {
            <circle cx="12" cy="12" r="10" /><circle cx="12" cy="12" r="2" />
        }.into_any(),
        "chart" => view! {
            <path d="M3 3v16a2 2 0 0 0 2 2h16" /><path d="M18 17V9" /><path d="M13 17V5" /><path d="M8 17v-3" />
        }.into_any(),
        "palette" => view! {
            <circle cx="13.5" cy="6.5" r=".5" fill="currentColor" />
            <circle cx="17.5" cy="10.5" r=".5" fill="currentColor" />
            <circle cx="8.5" cy="7.5" r=".5" fill="currentColor" />
            <circle cx="6.5" cy="12.5" r=".5" fill="currentColor" />
            <path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z" />
        }.into_any(),
        "bookmark" => view! {
            <path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z" />
        }.into_any(),
        "bookmark-filled" => view! {
            <path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z" fill="currentColor" />
        }.into_any(),
        "menu" => view! {
            <line x1="4" x2="20" y1="12" y2="12" /><line x1="4" x2="20" y1="6" y2="6" /><line x1="4" x2="20" y1="18" y2="18" />
        }.into_any(),
        "x" => view! {
            <path d="M18 6 6 18" /><path d="m6 6 12 12" />
        }.into_any(),
        "x-circle" => view! {
            <circle cx="12" cy="12" r="10" /><path d="m15 9-6 6" /><path d="m9 9 6 6" />
        }.into_any(),
        "search" => view! {
            <circle cx="11" cy="11" r="8" /><path d="m21 21-4.3-4.3" />
        }.into_any(),
        "search-x" => view! {
            <path d="m13.5 8.5-5 5" /><path d="m8.5 8.5 5 5" /><circle cx="11" cy="11" r="8" /><path d="m21 21-4.3-4.3" />
        }.into_any(),
        "chevron-right" => view! { <path d="m9 18 6-6-6-6" /> }.into_any(),
        "chevron-down" => view! { <path d="m6 9 6 6 6-6" /> }.into_any(),
        "chevron-up" => view! { <path d="m18 15-6-6-6 6" /> }.into_any(),
        "arrow-right" => view! { <path d="M5 12h14" /><path d="m12 5 7 7-7 7" /> }.into_any(),
        "arrow-left" => view! { <path d="m12 19-7-7 7-7" /><path d="M19 12H5" /> }.into_any(),
        "sun" => view! {
            <circle cx="12" cy="12" r="4" /><path d="M12 2v2" /><path d="M12 20v2" />
            <path d="m4.93 4.93 1.41 1.41" /><path d="m17.66 17.66 1.41 1.41" />
            <path d="M2 12h2" /><path d="M20 12h2" />
            <path d="m6.34 17.66-1.41 1.41" /><path d="m19.07 4.93-1.41 1.41" />
        }.into_any(),
        "moon" => view! {
            <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
        }.into_any(),
        "terminal-square" => view! {
            <path d="m7 11 2-2-2-2" /><path d="M11 13h4" /><rect width="18" height="18" x="3" y="3" rx="2" ry="2" />
        }.into_any(),
        "terminal" => view! {
            <polyline points="4 17 10 11 4 5" /><line x1="12" x2="20" y1="19" y2="19" />
        }.into_any(),
        "cloud-download" => view! {
            <path d="M12 13v8l-4-4" /><path d="m12 21 4-4" />
            <path d="M4.393 15.269A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.436 8.284" />
        }.into_any(),
        "download" => view! {
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /><polyline points="7 10 12 15 17 10" /><line x1="12" x2="12" y1="15" y2="3" />
        }.into_any(),
        "upload" => view! {
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /><polyline points="17 8 12 3 7 8" /><line x1="12" x2="12" y1="3" y2="15" />
        }.into_any(),
        "monitor-check" => view! {
            <path d="m9 10 2 2 4-4" /><rect width="20" height="14" x="2" y="3" rx="2" /><path d="M12 17v4" /><path d="M8 21h8" />
        }.into_any(),
        "monitor" => view! {
            <rect width="20" height="14" x="2" y="3" rx="2" /><path d="M8 21h8" /><path d="M12 17v4" />
        }.into_any(),
        "loader" => view! {
            <path d="M21 12a9 9 0 1 1-6.219-8.56" />
        }.into_any(),
        "refresh" => view! {
            <path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" /><path d="M21 3v5h-5" />
            <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" /><path d="M8 16H3v5" />
        }.into_any(),
        "rotate-ccw" => view! {
            <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /><path d="M3 3v5h5" />
        }.into_any(),
        "alert-triangle" => view! {
            <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" />
            <path d="M12 9v4" /><path d="M12 17h.01" />
        }.into_any(),
        "alert-circle" => view! {
            <circle cx="12" cy="12" r="10" /><line x1="12" x2="12" y1="8" y2="12" /><line x1="12" x2="12.01" y1="16" y2="16" />
        }.into_any(),
        "check" => view! { <path d="M20 6 9 17l-5-5" /> }.into_any(),
        "check-circle" => view! {
            <circle cx="12" cy="12" r="10" /><path d="m9 12 2 2 4-4" />
        }.into_any(),
        "circle" => view! { <circle cx="12" cy="12" r="10" /> }.into_any(),
        "plus" => view! { <path d="M5 12h14" /><path d="M12 5v14" /> }.into_any(),
        "copy" => view! {
            <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
            <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
        }.into_any(),
        "trash" => view! {
            <path d="M3 6h18" /><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" />
            <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" />
        }.into_any(),
        "wrench" => view! {
            <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z" />
        }.into_any(),
        "clock" => view! {
            <circle cx="12" cy="12" r="10" /><polyline points="12 6 12 12 16 14" />
        }.into_any(),
        "external-link" => view! {
            <path d="M15 3h6v6" /><path d="M10 14 21 3" /><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
        }.into_any(),
        "info" => view! {
            <circle cx="12" cy="12" r="10" /><path d="M12 16v-4" /><path d="M12 8h.01" />
        }.into_any(),
        "lock" => view! {
            <rect width="18" height="11" x="3" y="11" rx="2" ry="2" /><path d="M7 11V7a5 5 0 0 1 10 0v4" />
        }.into_any(),
        "more-horizontal" => view! {
            <circle cx="12" cy="12" r="1" /><circle cx="19" cy="12" r="1" /><circle cx="5" cy="12" r="1" />
        }.into_any(),
        "book-open" => view! {
            <path d="M12 7v14" /><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z" />
        }.into_any(),
        "list-checks" => view! {
            <path d="m3 17 2 2 4-4" /><path d="m3 7 2 2 4-4" /><path d="M13 6h8" /><path d="M13 12h8" /><path d="M13 18h8" />
        }.into_any(),
        "square" => view! {
            <rect width="18" height="18" x="3" y="3" rx="2" />
        }.into_any(),
        "play" => view! {
            <polygon points="6 3 20 12 6 21 6 3" />
        }.into_any(),
        "zap" => view! {
            <path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z" />
        }.into_any(),
        "file-text" => view! {
            <path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" /><path d="M14 2v4a2 2 0 0 0 2 2h4" />
            <path d="M10 9H8" /><path d="M16 13H8" /><path d="M16 17H8" />
        }.into_any(),
        _ => view! { <circle cx="12" cy="12" r="8" /> }.into_any(),
    };

    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=class
            aria-hidden="true"
        >
            {inner}
        </svg>
    }
}

pub fn category_icon_name(cat: ToolCategoryId) -> &'static str {
    match cat {
        ToolCategoryId::All => "layers",
        ToolCategoryId::CodeIde => "code2",
        ToolCategoryId::WebRuntime => "globe",
        ToolCategoryId::DatabaseDevops => "database",
        ToolCategoryId::NetworkSecurity => "shield",
        ToolCategoryId::VirtualizationLinux => "hard-drive",
        ToolCategoryId::OsBoot => "disc",
        ToolCategoryId::DataAi => "chart",
        ToolCategoryId::DesignDocs => "palette",
        ToolCategoryId::Favorites => "bookmark",
    }
}
