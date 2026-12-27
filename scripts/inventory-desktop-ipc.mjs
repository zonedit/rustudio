import { readFileSync, readdirSync, writeFileSync, mkdirSync } from 'node:fs';
import { resolve, relative, dirname, join } from 'node:path';

// Static inventory. Dynamic command names require manual review.
const root = resolve(process.argv[2] ?? '.');
const output = process.argv[3];
const read = (file) => readFileSync(file, 'utf8');
const registry = read(join(root, 'src-tauri/src/lib.rs'));
const start = registry.indexOf('tauri::generate_handler![');
const end = registry.indexOf(']);', start);
if (start < 0 || end < 0) throw new Error('Desktop command registry not found');
const entries = registry.slice(start, end);
const commands = [...entries.matchAll(/commands::([\w:]+),/g)]
  .map((match) => ({ name: match[1].split('::').at(-1), rust: `commands::${match[1]}`, calls: [] }));
const byName = new Map(commands.map((command) => [command.name, command]));
const unknown = [];
const events = [];
function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!['__tests__', 'node_modules', 'target'].includes(entry.name)) walk(path);
    } else if (/\.(tsx?|rs)$/.test(entry.name) && !/\.(test|spec)\./.test(entry.name)) {
      const source = read(path);
      const file = relative(root, path).replaceAll('\\', '/');
      const location = (index) => ({ file, line: source.slice(0, index).split('\n').length });
      if (/\.tsx?$/.test(path)) {
        for (const match of source.matchAll(/\binvoke(?:<[^\n]*?>)?\s*\(\s*['"]([\w-]+)['"]/g)) {
          const command = byName.get(match[1]);
          if (command) command.calls.push(location(match.index));
          else unknown.push({ name: match[1], ...location(match.index) });
        }
      }
      for (const match of source.matchAll(/\b(?:emit|listen|emit_to)\s*\(\s*["']([^"']+)["']/g)) {
        events.push({ name: match[1], ...location(match.index) });
      }
    }
  }
}
walk(join(root, 'src'));
walk(join(root, 'src-tauri/src'));
const result = JSON.stringify({ commands, unregisteredLiteralCalls: unknown, events }, null, 2) + '\n';
if (output) {
  const path = resolve(output);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, result);
} else process.stdout.write(result);
