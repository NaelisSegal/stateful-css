#!/usr/bin/env node
// Runs programs in the system on the model, and with rustc, and compares the screens. The file
// goes straight into the system's memory, as a file it finds after a restart, so its lines can
// be longer than the editor's.
//
//   node computer/tests/rosetta.mjs                     the programs in rust/rosetta
//   node computer/tests/rosetta.mjs a.rs b.rs           others
//   KEYS='...'  keys to press after it starts; SHOW=1  print the screen
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
const T = import.meta.dirname + '/', OS = path.join(import.meta.dirname, '../os') + '/';
const { start, presses, SCREEN } = await import(T + 'os-type.mjs');
const { tmp } = await import(T + 'rust-build.mjs');
const main = fs.readFileSync(OS + 'main.rs', 'utf8'), c = n => +main.match(new RegExp(`^const ${n}: u16 = (0x\\w+);`, 'm'))[1];
const TABLE = c('TABLE'), POOL = c('POOL'), KEPT = c('KEPT');
const lib = path.join(tmp, 'lib.rs');
fs.writeFileSync(lib, `#[path = "${OS}../rust/machine.rs"] pub mod machine;\n#[path = "${OS}os.rs"] mod shared;\npub use shared::*;\n`);
const made = spawnSync('rustc', ['--edition', '2021', '-O', '-C', 'overflow-checks=off', '-A', 'warnings', '--crate-type', 'rlib', '--crate-name', 'os', '-o', path.join(tmp, 'libos.rlib'), lib], { encoding: 'utf8' });
assert.equal(made.status, 0, made.stderr);
const q = ' ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█';
const dir = path.join(import.meta.dirname, '../rust/rosetta');
const chosen = process.argv.slice(2), list = chosen.length ? chosen : fs.readdirSync(dir).filter(f => f.endsWith('.rs')).sort().map(f => path.join(dir, f));
let bad = 0;
for (const file of list) {
  const text = fs.readFileSync(file, 'latin1'), keys = process.env.KEYS || '';
  // put the file in the pool and in the copy of the list, then restart: the system finds it
  const vm = start(), m = vm.m, files = m[TABLE + 1];
  m[POOL] = text.length; for (let i = 0; i < text.length; i++) m[POOL + 1 + i] = text.charCodeAt(i);
  m[POOL + 1 + text.length] = 0; m[POOL + 2 + text.length] = 0;
  const e = TABLE + 2 + files * 13; m[e] = POOL; for (let j = 0; j < 12; j++) m[e + 1 + j] = 'p'.charCodeAt(0) * (j === 0);
  m[TABLE + 1] = files + 1;
  vm.restart(); vm.go(); vm.type('clear\nrun p');
  m[0xdcde] = -10 * 31711 & 65535;        // random()'s seed, as with rustc
  const t0 = Date.now(); let n = vm.type('\n'); if (keys) n += vm.type(keys);
  const name = path.basename(file);
  if (/Line \d+:/.test(vm.screen())) { bad++; console.log(`${name}: COMPILE ERROR\n${vm.screen()}`); continue; }
  const hosted = path.join(tmp, 'hosted.rs');
  fs.writeFileSync(hosted, text.replace('fn main()', 'fn main() {\n    inner();\n    halt()\n}\n\nfn inner()'));
  const exe = path.join(tmp, 'p'), r = spawnSync('rustc', ['--edition', '2021', '-O', '-C', 'overflow-checks=off', '-A', 'warnings', '-A', 'unconditional_panic', '--extern', 'os=' + path.join(tmp, 'libos.rlib'), '-o', exe, hosted], { encoding: 'utf8' });
  if (r.status) { bad++; console.log(`${name}: RUSTC SAYS NO\n${r.stderr.slice(0, 1500)}`); continue; }
  const out = path.join(tmp, 'mem'), h = spawnSync(exe, { env: { MACHINE_OUT: out, MACHINE_KEYS: Buffer.from(presses(keys)).toString('latin1') }, encoding: 'latin1' });
  const mm = fs.readFileSync(out);
  const cells = Array.from({ length: 800 }, (_, i) => mm.readUInt16LE(2 * (SCREEN.at + i)) & 511);
  const host = cells.map(c => c >= 256 ? q[c - 256] : c > 31 ? String.fromCharCode(c) : ' ').join('').match(/.{40}/g).map(l => l.trimEnd());
  const mine = vm.screen().split('\n');
  // the system's screen has two lines more at the top (the command, Compiling...)
  const tail = host.join('\n').trim().split('\n').slice(-16).join('\n');
  const same = vm.screen().includes(tail);
  if (!same) bad++;
  console.log(`${name}: ${same ? 'SAME' : 'DIFFERENT'} as rustc, ${n} instructions to compile and run (~${Math.max(1, Math.round(n / 1000 / 60))} min on the page at 1,000 a second), code ${m[0x9AF0 + 3]} words${h.status ? ', rustc exit ' + h.status : ''}`);
  if (!same || process.env.SHOW) console.log(vm.screen() + (same ? '' : '\n--- rustc ---\n' + host.join('\n').trimEnd()));
}
process.exit(bad ? 1 : 0);
