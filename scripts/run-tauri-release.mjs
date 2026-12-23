import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();
const tauriCliEntry = path.join(ROOT, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');

if (!fs.existsSync(tauriCliEntry)) {
  console.error('[mit-release] @tauri-apps/cli not found. Run npm install first.');
  process.exit(1);
}

const args = process.argv.slice(2);
console.log(`[mit-release] Running tauri ${args.join(' ')} (CARGO_INCREMENTAL=0)...`);

execFileSync(process.execPath, [tauriCliEntry, ...args], {
  cwd: ROOT,
  stdio: 'inherit',
  shell: false,
  env: {
    ...process.env,
    CARGO_INCREMENTAL: '0',
  },
});
