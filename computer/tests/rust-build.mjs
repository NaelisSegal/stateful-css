// Builds the small Rust compiler (rust/compiler.rs) with rustc, and compiles programs with it.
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
const reasons = fs.readFileSync(path.join(home, 'compiler.rs'), 'utf8').match(/enum Why \{([^}]*)\}/)[1].split(',').map(s => s.trim()).filter(Boolean);

const compiler = path.join(tmp, 'compiler');
{ const r = rustc(path.join(home, 'compiler.rs'), compiler); assert.equal(r.status, 0, r.stderr); }

export function compile(file) {
  const out = path.join(tmp, 'out');
  execFileSync(compiler, { env: { MACHINE_TEXT: file, MACHINE_OUT: out } });
  const m = words(out), at = m[0x7ff1];
  if (m[0x7ff0]) return { error: reasons[m[0x7ff0]], line: fs.readFileSync(file, 'latin1').slice(0, at).split('\n').length };
  return { code: m.slice(0x8000, 0x8000 + m[0x7ff2]) };
}
