import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const temporary = mkdtempSync(join(tmpdir(), 'rustudio-icons-'));
const cli = join(root, 'node_modules/@tauri-apps/cli/tauri.js');
function generate(source, output, size) {
  const args = [cli, 'icon', source, '--output', output];
  if (size) args.push('--png', String(size));
  const result = spawnSync(process.execPath, args, { cwd: root, stdio: 'inherit' });
  if (result.status !== 0) throw new Error('Icon generation failed');
}
function copy(source, destination) {
  copyFileSync(source, join(root, destination));
}
function updateMatchingFiles(source, destination) {
  for (const entry of readdirSync(source, { withFileTypes: true })) {
    const from = join(source, entry.name);
    const to = join(destination, entry.name);
    if (entry.isDirectory() && existsSync(to)) updateMatchingFiles(from, to);
    else if (entry.isFile() && existsSync(to)) copyFileSync(from, to);
  }
}
try {
  const color = join(temporary, 'color');
  const large = join(temporary, 'large');
  const mono = join(temporary, 'mono');
  generate('assets/branding/rustudio.svg', color);
  generate('assets/branding/rustudio.svg', large, 1024);
  generate('src-tauri/icons/tray-monochrome.svg', mono, 36);
  updateMatchingFiles(color, join(root, 'src-tauri/icons'));
  copy(join(color, 'icon.png'), 'src/assets/image/logo.png');
  copy(join(color, 'icon.png'), 'website/static/img/logo.png');
  copy(join(color, 'icon.ico'), 'website/static/img/favicon.ico');
  copy(join(root, 'assets/branding/rustudio.svg'), 'website/static/img/logo.svg');
  copy(join(large, '1024x1024.png'), 'src-tauri/icons/icon-macos.png');
  copy(join(mono, '36x36.png'), 'src-tauri/icons/tray-monochrome.png');
} finally {
  rmSync(temporary, { recursive: true, force: true });
}
