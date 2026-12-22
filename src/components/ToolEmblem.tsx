import vscodeLogo from 'devicon/icons/vscode/vscode-original.svg';
import gitLogo from 'devicon/icons/git/git-original.svg';
import githubLogo from 'devicon/icons/github/github-original.svg';
import intellijLogo from 'devicon/icons/intellij/intellij-original.svg';
import pycharmLogo from 'devicon/icons/pycharm/pycharm-original.svg';
import androidstudioLogo from 'devicon/icons/androidstudio/androidstudio-original.svg';
import neovimLogo from 'devicon/icons/neovim/neovim-original.svg';
import nodejsLogo from 'devicon/icons/nodejs/nodejs-original.svg';
import pythonLogo from 'devicon/icons/python/python-original.svg';
import javaLogo from 'devicon/icons/java/java-original.svg';
import flutterLogo from 'devicon/icons/flutter/flutter-original.svg';
import goLogo from 'devicon/icons/go/go-original.svg';
import postmanLogo from 'devicon/icons/postman/postman-original.svg';
import dockerLogo from 'devicon/icons/docker/docker-original.svg';
import dbeaverLogo from 'devicon/icons/dbeaver/dbeaver-original.svg';
import mysqlLogo from 'devicon/icons/mysql/mysql-original.svg';
import postgresqlLogo from 'devicon/icons/postgresql/postgresql-original.svg';
import mongodbLogo from 'devicon/icons/mongodb/mongodb-original.svg';
import redisLogo from 'devicon/icons/redis/redis-original.svg';
import filezillaLogo from 'devicon/icons/filezilla/filezilla-original.svg';
import puttyLogo from 'devicon/icons/putty/putty-original.svg';
import ubuntuLogo from 'devicon/icons/ubuntu/ubuntu-original.svg';
import anacondaLogo from 'devicon/icons/anaconda/anaconda-original.svg';
import jupyterLogo from 'devicon/icons/jupyter/jupyter-original.svg';
import figmaLogo from 'devicon/icons/figma/figma-original.svg';
import notionLogo from 'devicon/icons/notion/notion-original.svg';
import blenderLogo from 'devicon/icons/blender/blender-original.svg';
import sqliteLogo from 'devicon/icons/sqlite/sqlite-original.svg';
import cplusplusLogo from 'devicon/icons/cplusplus/cplusplus-original.svg';
import dotnetLogo from 'devicon/icons/dotnetcore/dotnetcore-original.svg';
import visualstudioLogo from 'devicon/icons/visualstudio/visualstudio-original.svg';
import windows11Logo from 'devicon/icons/windows11/windows11-original.svg';
import windowsServerLogo from 'devicon/icons/windows8/windows8-original.svg';
import linuxLogo from 'devicon/icons/linux/linux-original.svg';
import linuxMintLogo from 'devicon/icons/linuxmint/linuxmint-original.svg';
import fedoraLogo from 'devicon/icons/fedora/fedora-original.svg';
import archLinuxLogo from 'devicon/icons/archlinux/archlinux-original.svg';
import riderLogo from 'devicon/icons/rider/rider-original.svg';
import laravelLogo from 'devicon/icons/laravel/laravel-original.svg';
import arduinoLogo from 'devicon/icons/arduino/arduino-original.svg';
import mariadbLogo from 'devicon/icons/mariadb/mariadb-original.svg';
import rustLogo from 'devicon/icons/rust/rust-original.svg';
import rLogo from 'devicon/icons/r/r-original.svg';
import rstudioLogo from 'devicon/icons/rstudio/rstudio-original.svg';
import phpLogo from 'devicon/icons/php/php-original.svg';
import bunLogo from 'devicon/icons/bun/bun-original.svg';

import {
  siBruno,
  siBurpsuite,
  siCisco,
  siCursor,
  siDiagramsdotnet,
  siIterm2,
  siKalilinux,
  siLaragon,
  siObsidian,
  siOllama,
  siTermius,
  siVirtualbox,
  siVmware,
  siWireshark,
  siXampp,
} from 'simple-icons';

import mitAppIcon from '../assets/images/mit-app-icon.png';
import type { PlatformOS, ToolIconKey } from '../types/toolkit';

export function PlatformIcon({ os, className = 'w-4 h-4' }: { os: PlatformOS; className?: string }) {
  if (os === 'windows') {
    return (
      <svg viewBox="0 0 24 24" fill="currentColor" className={className} aria-hidden="true">
        <path d="M3 5.55 10.35 4.5v7.1H3V5.55Zm8.4-1.2L21 3v8.6h-9.6V4.35ZM3 12.6h7.35v7.05L3 18.6v-6Zm8.4 0H21V21l-9.6-1.35V12.6Z" />
      </svg>
    );
  }
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" className={className} aria-hidden="true">
      <path d="M16.36 12.82c-.02-2.06 1.68-3.05 1.76-3.1-.96-1.4-2.45-1.59-2.98-1.61-1.26-.13-2.47.74-3.11.74-.64 0-1.63-.72-2.69-.7-1.38.02-2.66.8-3.37 2.04-1.44 2.5-.37 6.2 1.03 8.23.69 1 1.51 2.11 2.59 2.07 1.04-.04 1.43-.67 2.69-.67 1.25 0 1.61.67 2.7.65 1.12-.02 1.82-1.01 2.5-2.01.79-1.15 1.11-2.27 1.13-2.33-.03-.01-2.22-.85-2.25-3.31ZM14.3 6.75c.57-.69.96-1.65.85-2.61-.82.03-1.82.55-2.41 1.24-.52.61-.98 1.59-.86 2.53.92.07 1.85-.47 2.42-1.16Z" />
    </svg>
  );
}

export function MitBrandMark({ className = 'w-8 h-8' }: { className?: string }) {
  return (
    <img
      src={mitAppIcon}
      alt=""
      aria-hidden="true"
      referrerPolicy="no-referrer"
      className={`${className} object-contain select-none rounded-lg`}
    />
  );
}

const DEVICON_MAP: Partial<Record<ToolIconKey, string>> = {
  vscode: vscodeLogo,
  git: gitLogo,
  github: githubLogo,
  intellij: intellijLogo,
  pycharm: pycharmLogo,
  androidstudio: androidstudioLogo,
  neovim: neovimLogo,
  nodejs: nodejsLogo,
  python: pythonLogo,
  java: javaLogo,
  flutter: flutterLogo,
  go: goLogo,
  postman: postmanLogo,
  docker: dockerLogo,
  dbeaver: dbeaverLogo,
  mysql: mysqlLogo,
  postgresql: postgresqlLogo,
  mongodb: mongodbLogo,
  redis: redisLogo,
  filezilla: filezillaLogo,
  putty: puttyLogo,
  ubuntu: ubuntuLogo,
  anaconda: anacondaLogo,
  jupyter: jupyterLogo,
  figma: figmaLogo,
  notion: notionLogo,
  blender: blenderLogo,
  sqlite: sqliteLogo,
  cplusplus: cplusplusLogo,
  dotnet: dotnetLogo,
  visualstudio: visualstudioLogo,
  windows11: windows11Logo,
  windows10: windowsServerLogo,
  windowsserver: windowsServerLogo,
  linux: linuxLogo,
  linuxmint: linuxMintLogo,
  fedora: fedoraLogo,
  archlinux: archLinuxLogo,
  rider: riderLogo,
  laravel: laravelLogo,
  arduino: arduinoLogo,
  mariadb: mariadbLogo,
  rust: rustLogo,
  r: rLogo,
  rstudio: rstudioLogo,
  php: phpLogo,
  bun: bunLogo,
};

const SIMPLE_ICON_MAP: Partial<
  Record<ToolIconKey, { path: string; hex: string; title: string }>
> = {
  wireshark: { path: siWireshark.path, hex: `#${siWireshark.hex}`, title: siWireshark.title },
  burpsuite: { path: siBurpsuite.path, hex: `#${siBurpsuite.hex}`, title: siBurpsuite.title },
  xampp: { path: siXampp.path, hex: `#${siXampp.hex}`, title: siXampp.title },
  virtualbox: { path: siVirtualbox.path, hex: `#${siVirtualbox.hex}`, title: siVirtualbox.title },
  vmware: { path: siVmware.path, hex: `#${siVmware.hex}`, title: siVmware.title },
  kalilinux: { path: siKalilinux.path, hex: `#${siKalilinux.hex}`, title: siKalilinux.title },
  obsidian: { path: siObsidian.path, hex: `#${siObsidian.hex}`, title: siObsidian.title },
  ollama: { path: siOllama.path, hex: '#111827', title: siOllama.title },
  termius: { path: siTermius.path, hex: '#1E293B', title: siTermius.title },
  laragon: { path: siLaragon.path, hex: `#${siLaragon.hex}`, title: siLaragon.title },
  cisco: { path: siCisco.path, hex: `#${siCisco.hex}`, title: siCisco.title },
  drawio: { path: siDiagramsdotnet.path, hex: `#${siDiagramsdotnet.hex}`, title: siDiagramsdotnet.title },
  cursor: { path: siCursor.path, hex: '#0F172A', title: siCursor.title },
  bruno: { path: siBruno.path, hex: `#${siBruno.hex}`, title: siBruno.title },
  iterm2: { path: siIterm2.path, hex: `#${siIterm2.hex}`, title: siIterm2.title },
};

interface ToolEmblemProps {
  iconKey: ToolIconKey;
  accentColor: string;
  size?: 'sm' | 'md' | 'lg';
}

export function ToolEmblem({ iconKey, size = 'md' }: ToolEmblemProps) {
  const boxClass =
    size === 'lg'
      ? 'w-14 h-14 rounded-2xl p-2.5'
      : size === 'sm'
      ? 'w-9 h-9 rounded-lg p-1.5'
      : 'w-11 h-11 rounded-xl p-2';

  const deviconSrc = DEVICON_MAP[iconKey];
  if (deviconSrc) {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <img
          src={deviconSrc}
          alt=""
          referrerPolicy="no-referrer"
          className="w-full h-full object-contain select-none"
        />
      </div>
    );
  }

  const simpleIcon = SIMPLE_ICON_MAP[iconKey];
  if (simpleIcon) {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 24 24" fill={simpleIcon.hex} className="w-full h-full">
          <path d={simpleIcon.path} />
        </svg>
      </div>
    );
  }

  if (iconKey === 'terminal') {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
          <rect x="6" y="10" width="52" height="44" rx="8" fill="#1E293B" />
          <path d="M6 18C6 13.58 9.58 10 14 10H50C54.42 10 58 13.58 58 18V21H6V18Z" fill="#334155" />
          <circle cx="14" cy="15.5" r="2" fill="#F87171" />
          <circle cx="21" cy="15.5" r="2" fill="#FBBF24" />
          <circle cx="28" cy="15.5" r="2" fill="#34D399" />
          <path
            d="M16 32L24 38L16 44"
            stroke="#38BDF8"
            strokeWidth="4.2"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
          <path d="M30 44H46" stroke="#F8FAFC" strokeWidth="4.2" strokeLinecap="round" />
        </svg>
      </div>
    );
  }

  if (iconKey === 'rufus') {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
          <rect x="20" y="6" width="24" height="16" rx="2.5" fill="#CBD5E1" stroke="#475569" strokeWidth="2.5" />
          <rect x="25" y="11" width="4.5" height="6" rx="1" fill="#475569" />
          <rect x="34.5" y="11" width="4.5" height="6" rx="1" fill="#475569" />
          <rect x="14" y="21" width="36" height="35" rx="7" fill="#1D4ED8" />
          <rect x="14" y="21" width="36" height="9" rx="3" fill="#2563EB" />
          <circle cx="32" cy="40" r="9.5" fill="#EFF6FF" />
          <path
            d="M32 34.5V45.5M32 34.5L27.5 39M32 34.5L36.5 39"
            stroke="#1D4ED8"
            strokeWidth="3"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      </div>
    );
  }

  if (iconKey === 'balenaetcher') {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
          <rect x="8" y="10" width="48" height="44" rx="11" fill="#4D942B" />
          <path d="M22 22H42V30H29V34H39V40H29V44H43V50H22V22Z" fill="#FFFFFF" />
          <circle cx="46" cy="18" r="5" fill="#A3E635" />
        </svg>
      </div>
    );
  }

  if (iconKey === 'multipass') {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
          <rect x="8" y="8" width="48" height="48" rx="12" fill="#E95420" />
          <rect x="16" y="18" width="32" height="10" rx="3" fill="#FFFFFF" />
          <rect x="16" y="34" width="32" height="12" rx="3" fill="#FED7AA" />
          <circle cx="23" cy="23" r="2.2" fill="#E95420" />
          <circle cx="23" cy="40" r="2.2" fill="#9A3412" />
        </svg>
      </div>
    );
  }

  if (iconKey === 'miniconda') {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
          <circle cx="32" cy="32" r="24" stroke="#44A833" strokeWidth="7" strokeDasharray="112 36" strokeLinecap="round" />
          <circle cx="32" cy="32" r="10" fill="#166534" />
          <circle cx="48" cy="22" r="4.5" fill="#86EFAC" />
        </svg>
      </div>
    );
  }

  if (iconKey === 'pgadmin') {
    return (
      <div
        className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
        aria-hidden="true"
      >
        <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
          <rect x="8" y="10" width="48" height="44" rx="10" fill="#336791" />
          <ellipse cx="32" cy="24" rx="14" ry="5.5" fill="#E0F2FE" />
          <path d="M18 24V40C18 43 24.3 45.5 32 45.5C39.7 45.5 46 43 46 40V24" stroke="#E0F2FE" strokeWidth="3.5" />
          <path d="M18 32C18 35 24.3 37.5 32 37.5C39.7 37.5 46 35 46 32" stroke="#93C5FD" strokeWidth="3" />
        </svg>
      </div>
    );
  }

  // Authentic multi-color Nmap eye-radar emblem
  return (
    <div
      className={`${boxClass} shrink-0 flex items-center justify-center bg-white border border-slate-200/90 dark:border-slate-700/80 shadow-2xs`}
      aria-hidden="true"
    >
      <svg viewBox="0 0 64 64" fill="none" className="w-full h-full">
        <path
          d="M4 32C11.5 18 21 12 32 12C43 12 52.5 18 60 32C52.5 46 43 52 32 52C21 52 11.5 46 4 32Z"
          fill="#E0F2FE"
          stroke="#1D4ED8"
          strokeWidth="3.5"
        />
        <circle cx="32" cy="32" r="14" fill="#2563EB" />
        <circle cx="32" cy="32" r="6.5" fill="#0F172A" />
        <circle cx="28" cy="27.5" r="2.8" fill="#FFFFFF" />
        <path d="M12 32H18M46 32H52" stroke="#0EA5E9" strokeWidth="2.5" strokeLinecap="round" />
      </svg>
    </div>
  );
}
