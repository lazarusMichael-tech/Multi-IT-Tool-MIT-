import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const ROOT = process.cwd();
const TAURI_CONF_PATH = path.join(ROOT, 'src-tauri', 'tauri.conf.json');
const TEMPLATE_PATH = path.join(ROOT, 'packaging', 'msix', 'AppxManifest.template.xml');
const MSIX_DIR = path.join(ROOT, 'packaging', 'msix');
const ICONS_DIR = path.join(ROOT, 'src-tauri', 'icons');

const REQUIRED_ASSETS = [
  { name: 'StoreLogo.png', dir: ICONS_DIR },
  { name: 'Square44x44Logo.png', dir: ICONS_DIR },
  { name: 'Square71x71Logo.png', dir: ICONS_DIR },
  { name: 'Square150x150Logo.png', dir: ICONS_DIR },
  { name: 'Wide310x150Logo.png', dir: MSIX_DIR },
  { name: 'Square310x310Logo.png', dir: ICONS_DIR },
];

const PLACEHOLDER_NAME = 'PLACEHOLDER.MultiITTool';
const PLACEHOLDER_PUBLISHER = 'CN=PLACEHOLDER-REPLACE-WITH-PARTNER-CENTER-ID';
const DEFAULT_PUBLISHER_DISPLAY = 'Multi IT Tool';

function parseArgs(argv) {
  const opts = {
    exe: '',
    outDir: path.join(ROOT, 'release'),
    strict: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--exe' && argv[i + 1]) {
      opts.exe = path.resolve(ROOT, argv[++i]);
    } else if (arg === '--out-dir' && argv[i + 1]) {
      opts.outDir = path.resolve(ROOT, argv[++i]);
    } else if (arg === '--strict') {
      opts.strict = true;
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }
  return opts;
}

function escapeXml(value) {
  return String(value)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&apos;');
}

function toMsixVersion(semver) {
  const match = String(semver).trim().match(/^(\d+)\.(\d+)\.(\d+)$/);
  if (!match) {
    throw new Error(`Invalid SemVer in tauri.conf.json: "${semver}" (expected MAJOR.MINOR.PATCH)`);
  }
  return `${match[1]}.${match[2]}.${match[3]}.0`;
}

function findMakeAppx() {
  if (process.platform !== 'win32') {
    throw new Error('MakeAppx.exe is only available on Windows.');
  }

  try {
    const whereOut = execFileSync('where.exe', ['makeappx.exe'], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
      shell: false,
    }).trim();
    if (whereOut) {
      return whereOut.split(/\r?\n/)[0].trim();
    }
  } catch {
    // Fall back to Windows Kits SDK lookup below.
  }

  const kitsBin = 'C:\\Program Files (x86)\\Windows Kits\\10\\bin';
  if (!fs.existsSync(kitsBin)) {
    throw new Error('Windows SDK not found at C:\\Program Files (x86)\\Windows Kits\\10\\bin');
  }

  const versions = fs
    .readdirSync(kitsBin, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && /^\d+\.\d+\.\d+\.\d+$/.test(entry.name))
    .map((entry) => entry.name)
    .sort((a, b) => {
      const pa = a.split('.').map(Number);
      const pb = b.split('.').map(Number);
      for (let i = 0; i < 4; i += 1) {
        if (pa[i] !== pb[i]) return pb[i] - pa[i];
      }
      return 0;
    });

  for (const ver of versions) {
    const candidate = path.join(kitsBin, ver, 'x64', 'makeappx.exe');
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }

  throw new Error('makeappx.exe (x64) not found in Windows SDK installation.');
}

function resolveExePath(explicitExe) {
  if (explicitExe) {
    if (!fs.existsSync(explicitExe)) {
      throw new Error(`Executable not found: ${explicitExe}`);
    }
    return explicitExe;
  }

  const targetRoot = process.env.CARGO_TARGET_DIR
    ? path.resolve(ROOT, process.env.CARGO_TARGET_DIR)
    : path.join(ROOT, 'src-tauri', 'target');
  const defaultExe = path.join(targetRoot, 'release', 'multi-it-tool.exe');
  if (!fs.existsSync(defaultExe)) {
    throw new Error(
      `Release binary not found at ${defaultExe}. Build it first (e.g. npm run desktop:win).`
    );
  }
  return defaultExe;
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  const tauriConf = JSON.parse(fs.readFileSync(TAURI_CONF_PATH, 'utf8'));
  const displayName = tauriConf.productName || 'Multi IT Tool';
  const semver = tauriConf.version;
  const msixVersion = toMsixVersion(semver);
  const description =
    tauriConf.bundle?.shortDescription ||
    'Multi IT Tool (MIT) — Developer toolkit for IT students';

  const identityName = (process.env.MSIX_IDENTITY_NAME || '').trim() || PLACEHOLDER_NAME;
  const publisher = (process.env.MSIX_PUBLISHER || '').trim() || PLACEHOLDER_PUBLISHER;
  const publisherDisplayName =
    (process.env.MSIX_PUBLISHER_DISPLAY_NAME || '').trim() || DEFAULT_PUBLISHER_DISPLAY;

  const isPlaceholder =
    identityName === PLACEHOLDER_NAME || publisher === PLACEHOLDER_PUBLISHER;

  if (isPlaceholder && opts.strict) {
    throw new Error(
      'MSIX_IDENTITY_NAME and MSIX_PUBLISHER must be set to your Microsoft Partner Center values (--strict).'
    );
  }

  if (isPlaceholder) {
    console.warn(
      '[mit-msix] WARNING: Using placeholder Partner Center identity values. Set MSIX_IDENTITY_NAME, MSIX_PUBLISHER, and MSIX_PUBLISHER_DISPLAY_NAME before uploading to Microsoft Store.'
    );
  }

  const makeAppx = findMakeAppx();
  const exePath = resolveExePath(opts.exe);
  const template = fs.readFileSync(TEMPLATE_PATH, 'utf8');
  const manifest = template
    .replaceAll('__IDENTITY_NAME__', escapeXml(identityName))
    .replaceAll('__PUBLISHER__', escapeXml(publisher))
    .replaceAll('__VERSION__', escapeXml(msixVersion))
    .replaceAll('__DISPLAY_NAME__', escapeXml(displayName))
    .replaceAll('__PUBLISHER_DISPLAY_NAME__', escapeXml(publisherDisplayName))
    .replaceAll('__DESCRIPTION__', escapeXml(description));

  const stagingDir = fs.mkdtempSync(path.join(os.tmpdir(), 'mit-msix-'));
  try {
    const assetsDir = path.join(stagingDir, 'Assets');
    fs.mkdirSync(assetsDir, { recursive: true });

    fs.copyFileSync(exePath, path.join(stagingDir, 'multi-it-tool.exe'));

    const loaderPath = path.join(path.dirname(exePath), 'WebView2Loader.dll');
    if (fs.existsSync(loaderPath)) {
      fs.copyFileSync(loaderPath, path.join(stagingDir, 'WebView2Loader.dll'));
      console.log('[mit-msix] Bundled WebView2Loader.dll alongside multi-it-tool.exe');
    }

    for (const asset of REQUIRED_ASSETS) {
      const src = path.join(asset.dir, asset.name);
      if (!fs.existsSync(src)) {
        throw new Error(`Required MSIX icon missing: ${src}`);
      }
      fs.copyFileSync(src, path.join(assetsDir, asset.name));
    }

    fs.writeFileSync(path.join(stagingDir, 'AppxManifest.xml'), manifest, 'utf8');

    fs.mkdirSync(opts.outDir, { recursive: true });
    const suffix = isPlaceholder ? '-unsigned-test' : '';
    const fileName = `Multi.IT.Tool_${semver}_x64${suffix}.msix`;
    const outPath = path.join(opts.outDir, fileName);

    console.log(`[mit-msix] Packing ${fileName} (version ${msixVersion}) with ${makeAppx}...`);
    execFileSync(makeAppx, ['pack', '/d', stagingDir, '/p', outPath, '/o'], {
      stdio: 'inherit',
      shell: false,
    });

    const data = fs.readFileSync(outPath);
    const sha256 = crypto.createHash('sha256').update(data).digest('hex');
    const sizeMb = (data.length / (1024 * 1024)).toFixed(2);
    console.log(`[mit-msix] Created ${outPath} (${sizeMb} MB)`);
    console.log(`[mit-msix] SHA-256: ${sha256}  ${fileName}`);
  } finally {
    fs.rmSync(stagingDir, { recursive: true, force: true });
  }
}

main();
