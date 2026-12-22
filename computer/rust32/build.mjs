// Builds the small Rust compiler (rust32/compiler) with rustc, and compiles programs with it.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export const home = import.meta.dirname;
export const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rust-'));
process.on('exit', () => fs.rmSync(tmp, { recursive: true, force: true }));
export const rustcArgs = (from, to, quick = false) => ['--edition', '2021', ...(quick ? [] : ['-O']), '-C', 'overflow-checks=on', '-A', 'warnings', '-A', 'arithmetic_overflow', '-A', 'unconditional_panic', '-o', to, from];
// usize is 32 bits on C32, and 64 here. Programs where that matters are built for wasm32, and run by node.
export const wasm32 = args => ['--target', 'wasm32-wasip1', ...args];
export const rustc = (from, to, quick = false) => spawnSync('rustc', rustcArgs(from, to, quick), { encoding: 'utf8' });
export const words = f => { const b = fs.readFileSync(f); return Uint32Array.from({ length: b.length / 4 }, (_, i) => b.readUInt32LE(4 * i)); };
const reasons = fs.readFileSync(path.join(home, 'compiler/main.rs'), 'utf8').match(/enum Why \{([^}]*)\}/)[1].split(',').map(s => s.trim()).filter(Boolean);

// place.rs says where things are in memory, and main.rs how big the tables are. `place` can put
// other numbers in them.
const numbers = t => Object.fromEntries([...t.matchAll(/const (\w+): \w+ = (\w+)/g)].map(m => [m[1], +m[2]]));
export const alone = numbers(fs.readFileSync(path.join(home, 'compiler/place.rs'), 'utf8'));
export const withPlace = (text, place) => text.replace(/^(.*const (\w+): \w+ = )(\w+);/gm, (all, start, n, x) => `${start}${place[n] ?? x};`);
let built = 0;
export function build(place = {}) {
  const dir = path.join(tmp, 'build' + built++), exe = path.join(dir, 'exe');
  fs.cpSync(path.join(home, 'compiler'), path.join(dir, 'compiler'), { recursive: true });
  fs.copyFileSync(path.join(home, 'machine.rs'), path.join(dir, 'machine.rs'));
  for (const f of ['place.rs', 'main.rs']) fs.writeFileSync(path.join(dir, 'compiler', f), withPlace(fs.readFileSync(path.join(home, 'compiler', f), 'utf8'), place));
  const r = rustc(path.join(dir, 'compiler/main.rs'), exe); assert.equal(r.status, 0, r.stderr);
  return { exe, main: path.join(dir, 'compiler/main.rs'), place: { ...alone, ...place } };
}
let usual;

// The files of a program, in the order the compiler wants them: the modules as they are named.
export const sources = file => [file, ...[...fs.readFileSync(file, 'utf8').matchAll(/^mod (\w+);/gm)].map(m => m[1])
  .filter(m => m !== 'machine').map(m => path.join(path.dirname(file), m + '.rs'))];
// What the compiler leaves in memory: a report, and the code.
export function result(m, files, place = alone) {
  const [why, at, file, length, data] = m.slice(place.REPORT, place.REPORT + 5);
  if (why) return { error: reasons[why], at, file: path.basename(files[file]), line: fs.readFileSync(files[file], 'latin1').slice(0, at).split('\n').length };
  return { code: m.slice(place.OUT, place.OUT + length), data, fns: m.slice(place.OUT + length, place.OUT + length + (place.FNS ?? 720)) };
}
// The prelude is the text file whose number place.rs gives.
export const prelude = path.join(home, 'prelude.rs');
// A place with HEAP_END has its own copy, where the memory a program can ask for ends there.
export const preludeText = place => { const s = fs.readFileSync(prelude, 'utf8'), from = 'const HEAP_END: u32 = 0;'; assert.ok(s.includes(from)); return place.HEAP_END ? s.replace(from, `const HEAP_END: u32 = ${place.HEAP_END};`) : s; };
export const withPrelude = (files, place = alone) => {
  const all = [...files]; while (all.length < place.PRELUDE) all.push('');
  all[place.PRELUDE] = prelude;
  if (place.HEAP_END) { all[place.PRELUDE] = path.join(tmp, `prelude${place.HEAP_END}.rs`); fs.writeFileSync(all[place.PRELUDE], preludeText(place)); }
  return all;
};
export function compile(file, by = (usual ??= build()), files = sources(file)) {
  const out = path.join(tmp, 'out'), all = withPrelude(files, by.place);
  execFileSync(by.exe, { env: { MACHINE_TEXT: all.join(':'), MACHINE_OUT: out }, timeout: 30000 });
  return result(words(out), all, by.place);
}
