// Builds the small Rust compiler (rust/compiler) with rustc, and compiles programs with it.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export const home = path.resolve(import.meta.dirname, '../rust');
export const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rust-'));
process.on('exit', () => fs.rmSync(tmp, { recursive: true, force: true }));
export const rustc = (from, to, quick = false) => spawnSync('rustc', ['--edition', '2021', ...(quick ? [] : ['-O']), '-C', 'overflow-checks=off', '-A', 'warnings', '-A', 'arithmetic_overflow', '-A', 'unconditional_panic', '-o', to, from], { encoding: 'utf8' });
export const words = f => { const b = fs.readFileSync(f); return Uint16Array.from({ length: b.length / 2 }, (_, i) => b.readUInt16LE(2 * i)); };
const reasons = fs.readFileSync(path.join(home, 'compiler/main.rs'), 'utf8').match(/enum Why \{([^}]*)\}/)[1].split(',').map(s => s.trim()).filter(Boolean);

const compiler = path.join(tmp, 'compiler');
{ const r = rustc(path.join(home, 'compiler/main.rs'), compiler); assert.equal(r.status, 0, r.stderr); }

// The files of a program, in the order the compiler wants them: the modules as they are named.
export const sources = file => [file, ...[...fs.readFileSync(file, 'utf8').matchAll(/^mod (\w+);/gm)].map(m => m[1])
  .filter(m => m !== 'machine').map(m => path.join(path.dirname(file), m + '.rs'))];
// What the compiler leaves in memory: 8FF0 is the report, 9000 on the code.
export function result(m, files) {
  const [why, at, file, length, data] = m.slice(0x8ff0, 0x8ff5);
  if (why) return { error: reasons[why], at, file: path.basename(files[file]), line: fs.readFileSync(files[file], 'latin1').slice(0, at).split('\n').length };
  return { code: m.slice(0x9000, 0x9000 + length), data };
}
export function compile(file) {
  const out = path.join(tmp, 'out'), files = sources(file);
  execFileSync(compiler, { env: { MACHINE_TEXT: files.join(':'), MACHINE_OUT: out } });
  return result(words(out), files);
}
