#!/usr/bin/env node
// Writes boot.hex, library.rs and prelude.rs, with the small Rust compiler built by rustc.
//
//   node computer/os/seed.mjs
//
// boot.hex has the system at 0 and the compiler at 2800. The compiler's words are the ones it
// makes when it compiles itself. library.rs is what `use os::*;` means for a program here: the
// lines of os.rs that say what there is, and the address of each function.
import fs from 'node:fs';
import path from 'node:path';
import { compile, build, preludeText } from '../tests/rust-build.mjs';

const here = f => path.join(import.meta.dirname, f);
const system = fs.readFileSync(here('main.rs'), 'utf8'), shared = fs.readFileSync(here('os.rs'), 'utf8');
export const at = Object.fromEntries([...system.matchAll(/^const (\w+): u16 = (0x\w+);/gm)].map(m => [m[1], +m[2]]));
const ok = (c, what) => { if (c.error) throw Error(`${what}: ${c.error} in ${c.file}, line ${c.line}`); return c; };

const os = ok(compile(here('main.rs')), 'The system');
if (os.code.length + os.data > at.TABLE) throw Error(`The system needs ${os.code.length + os.data} words`);

// after the code is the address of each fn, in the order of the source
const fns = text => [...text.matchAll(/^ *(?:pub )?fn (\w+)/gm)].map(m => m[1]), all = [...fns(system), ...fns(shared)];
const address = name => os.fns[all.lastIndexOf(name)];
const lines = [
  ...[...shared.matchAll(/^pub (const \w+: u16 = \w+;)/gm)].map(m => m[1]),
  ...[...shared.matchAll(/^pub (fn (\w+).*?) \{$/gm)].map(m => `   ${m[1]} = ${address(m[2])};`)];
for (const l of lines) if (l.length > 47) throw Error('Too long: ' + l);
// all lines are as long, with the name at the same place
const library = lines.map(l => l.padEnd(47) + '\n').join('');

// The compiler for the programs here: they are at another place, and small.
export const place = {
  ORIGIN: at.PROGRAM, REPORT: at.REPORT, SOURCE: at.SOURCE, OUT: at.PROGRAM, MOST: at.PROGRAM_END - at.PROGRAM, LIBRARY: 1, PRELUDE: 5, HEAP_END: at.PROGRAM_END,
  NAMES: 520, TYPES: 60, MEMBERS: 180, PAYLOADS: 24, FNS: 150, PARAMS: 180, TAKEN: 16, LOCALS: 40, STRINGS: 50, FIXES: 120,
};
export const user = build(place);
const inside = build({ ORIGIN: at.COMPILER }), compiler = ok(compile(user.main, inside), 'The compiler');
const end = at.COMPILER + compiler.code.length + compiler.data;
if (import.meta.main) {
  console.log(`system ${os.code.length} + ${os.data} words, compiler ${compiler.code.length} + ${compiler.data}, to ${end.toString(16)}`);
  if (end > at.REPORT) throw Error('The compiler is too long');
  const rows = code => Array.from({ length: Math.ceil(code.length / 16) }, (_, i) => Array.from(code.slice(16 * i, 16 * i + 16), w => w.toString(16).padStart(4, '0')).join(' ') + '\n').join('');
  fs.writeFileSync(here('library.rs'), library);
  fs.writeFileSync(here('prelude.rs'), preludeText(place));
  fs.writeFileSync(here('boot.hex'), `${rows(os.code)}@${at.COMPILER.toString(16)}\n${rows(compiler.code)}`);
}
