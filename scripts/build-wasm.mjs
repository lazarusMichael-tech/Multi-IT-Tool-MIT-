import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();
const isRelease = process.argv.includes('--release');

function run(cmd, args, extraEnv = {}) {
  execFileSync(cmd, args, {
    cwd: ROOT,
    stdio: 'inherit',
    shell: false,
    env: { ...process.env, ...extraEnv },
  });
}

function readOutput(cmd, args) {
  try {
    return execFileSync(cmd, args, {
      cwd: ROOT,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
      shell: false,
    }).trim();
  } catch {
    return '';
  }
}

function getLockedWasmBindgenVersion() {
  const lockPath = path.join(ROOT, 'Cargo.lock');
  if (!fs.existsSync(lockPath)) {
    throw new Error('Cargo.lock not found. Run cargo build first.');
  }
  const content = fs.readFileSync(lockPath, 'utf8');
  const match = content.match(
    /\[\[package\]\]\s+name\s*=\s*"wasm-bindgen"\s+version\s*=\s*"([^"]+)"/
  );
  if (!match) {
    throw new Error('Could not determine locked wasm-bindgen version from Cargo.lock');
  }
  return match[1];
}

function ensureWasmTarget() {
  const installed = readOutput('rustup', ['target', 'list', '--installed']);
  if (!installed.split(/\r?\n/).includes('wasm32-unknown-unknown')) {
    console.log('[mit-wasm] Installing wasm32-unknown-unknown target...');
    run('rustup', ['target', 'add', 'wasm32-unknown-unknown']);
  }
}

function ensureWasmBindgenCli(expectedVersion) {
  const current = readOutput('wasm-bindgen', ['--version']);
  const expectedBanner = `wasm-bindgen ${expectedVersion}`;
  if (current === expectedBanner) {
    return;
  }
  console.log(
    `[mit-wasm] Installing wasm-bindgen-cli ${expectedVersion} (current: ${current || 'missing'})...`
  );
  run('cargo', [
    'install',
    'wasm-bindgen-cli',
    '--version',
    expectedVersion,
    '--locked',
    '--force',
  ]);
}

function tryRunWasmOpt(wasmFile) {
  const version = readOutput('wasm-opt', ['--version']);
  if (!version) {
    console.log(
      '[mit-wasm] wasm-opt not found in PATH; skipping optional -Oz pass (install Binaryen to shrink WASM further).'
    );
    return;
  }

  const beforeBytes = fs.statSync(wasmFile).size;
  const tmpOut = `${wasmFile}.opt`;
  console.log(`[mit-wasm] Optimizing with ${version} (-Oz)...`);
  try {
    run('wasm-opt', [
      '-Oz',
      '--enable-bulk-memory',
      '--enable-nontrapping-float-to-int',
      '--enable-sign-ext',
      '--enable-mutable-globals',
      '-o',
      tmpOut,
      wasmFile,
    ]);
    const afterBytes = fs.statSync(tmpOut).size;
    fs.renameSync(tmpOut, wasmFile);
    const savedKb = ((beforeBytes - afterBytes) / 1024).toFixed(1);
    console.log(
      `[mit-wasm] wasm-opt -Oz: ${(beforeBytes / 1024).toFixed(1)} KB -> ${(afterBytes / 1024).toFixed(1)} KB (saved ${savedKb} KB)`
    );
  } catch (err) {
    fs.rmSync(tmpOut, { force: true });
    throw err;
  }
}

function main() {
  ensureWasmTarget();

  const profileArgs = isRelease ? ['--release'] : ['--profile', 'wasm-dev'];
  const targetDirName = isRelease ? 'release' : 'wasm-dev';
  const cargoEnv = isRelease ? { CARGO_INCREMENTAL: '0' } : {};

  console.log(
    `[mit-wasm] Building mit-ui (${targetDirName}${isRelease ? ', CARGO_INCREMENTAL=0' : ''})...`
  );
  run(
    'cargo',
    ['build', '-p', 'mit-ui', '--target', 'wasm32-unknown-unknown', ...profileArgs],
    cargoEnv
  );

  const wbVersion = getLockedWasmBindgenVersion();
  ensureWasmBindgenCli(wbVersion);

  const outDir = path.join(ROOT, 'src', 'pkg');
  // Wipe outDir cleanly so stale wasm-dev or source-map artifacts never enter production dist/
  fs.rmSync(outDir, { recursive: true, force: true });
  fs.mkdirSync(outDir, { recursive: true });

  const cargoTargetRoot = process.env.CARGO_TARGET_DIR
    ? path.resolve(ROOT, process.env.CARGO_TARGET_DIR)
    : path.join(ROOT, 'target');
  const wasmPath = path.join(
    cargoTargetRoot,
    'wasm32-unknown-unknown',
    targetDirName,
    'mit_ui.wasm'
  );

  console.log(`[mit-wasm] Running wasm-bindgen (${wbVersion})...`);
  run('wasm-bindgen', [
    '--target',
    'web',
    '--no-typescript',
    '--remove-name-section',
    '--remove-producers-section',
    '--out-dir',
    outDir,
    wasmPath,
  ]);

  // Remove any accidental .map files in production output
  if (isRelease) {
    for (const entry of fs.readdirSync(outDir)) {
      if (entry.endsWith('.map')) {
        fs.rmSync(path.join(outDir, entry), { force: true });
      }
    }
  }

  const bgWasm = path.join(outDir, 'mit_ui_bg.wasm');
  if (fs.existsSync(bgWasm)) {
    if (isRelease) {
      tryRunWasmOpt(bgWasm);
    }
    const sizeKb = (fs.statSync(bgWasm).size / 1024).toFixed(1);
    console.log(`[mit-wasm] Generated ${bgWasm} (${sizeKb} KB)`);
  }
}

main();
