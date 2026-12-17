// The small Rust compiler (rust/compiler.rs), built by rustc and run here. What it makes runs on
// the reference processor. Every program is also built by rustc itself, and has to leave the
// same words in memory from D000 to DFFF and at FFFF.
// node computer/tests/rust.mjs            FUZZ=200 SEED=7 for more random programs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { cpu } from './processor.mjs';
import { program } from './rust-random.mjs';
import { compile, home, rustc, tmp, words } from './rust-build.mjs';

function both(name, file, random = false) {
  const exe = path.join(tmp, 'native'), mem = path.join(tmp, 'mem');
  const built = rustc(file, exe, random);
  if (random && built.status && /error\[E0(499|50\d|38\d|59\d)\]/.test(built.stderr)) return 'rustc says no';
  assert.equal(built.status, 0, name + '\n' + built.stderr);
  const c = compile(file);
  if (random && /^Too/.test(c.error)) return c.error;
  assert(!c.error, `${name}: ${c.error} on line ${c.line}`);
  const vm = cpu(c.code); let n = 0;
  while (!vm.halt && n < (random ? 2e6 : 5e7)) { vm.run(1000); n += 1000; }
  if (random && !vm.halt) return 'too long';
  assert(vm.halt, name + ' runs on');
  fs.rmSync(mem, { force: true });
  const r = spawnSync(exe, { env: { MACHINE_OUT: mem }, encoding: 'utf8' });
  if (r.status === 101) {
    assert.deepEqual([vm.fault, vm.pc], [1, 3], name + ': rustc says it panics: ' + r.stderr);
  } else {
    assert.equal(r.status, 0, name + r.stderr); assert.deepEqual([vm.fault, vm.r[14]], [0, vm.r[14]], name);
    const want = words(mem);
    for (const i of [...Array(0x1000).keys()].map(i => i + 0xd000).concat(0xffff)) assert.equal(vm.m[i], want[i], `${name}: word ${i.toString(16)}`);
  }
  let steps = 0; { const v = cpu(c.code); while (!v.halt) { v.run(1); steps++; } }
  return { words: c.code.length, steps, panics: r.status === 101 };
}

const only = process.argv.slice(2);
for (const f of fs.readdirSync(path.join(home, 'tests')).filter(f => f.endsWith('.rs')).sort()) {
  const name = f.slice(0, -3); if (only.length && !only.includes(name)) continue;
  const r = both(name, path.join(home, 'tests', f));
  console.log(`${name}: ok, ${r.words} words, ${r.steps} instructions${r.panics ? ', panics in both' : ''}`);
}

// Programs that are wrong, with the reason and the line. rustc has to turn them down as well.
// The second list is Rust that this compiler can't do yet.
const wrong = [
  ['fn main() { let a = 3; a = 4; }', 'NotMut'], ['fn main() { let a = [1, 2]; a[0] = 4; }', 'NotMut'],
  ['fn f(a: &u16) { *a = 1; }\nfn main() { f(&3); }', 'NotMut'], ['fn main() { let a = 3; let b = &mut a; *b = 1; }', 'NotMut'],
  ['fn f(a: u16) { a += 1; }\nfn main() { f(3); }', 'NotMut'], ['const A: u16 = 3;\nfn main() { A = 4; }', 'NotMut'],
  ['fn main() {\n  let a = b;\n}', 'Unknown', 2], ['fn main() { f(); }', 'Unknown'], ['fn main() { { let a = 1; }\n store(a, 1); }', 'Unknown', 2],
  ['fn main() { for i in 0..3 {}\n store(i, 1); }', 'Unknown', 2],
  ['fn main() { let a: u16 = true; }', 'Mismatch'], ['fn main() { let a: bool = 1; }', 'Mismatch'], ['fn main() { if 1 {} }', 'Mismatch'],
  ['fn main() { let a: u16 = 1; let b = [1, 2]; b[a]; }', 'Mismatch'], ['fn main() { let a = 1u16 as usize + load(3); }', 'Mismatch'],
  ["fn main() { let a = 'a' + 1; }", 'Mismatch'], ['fn main() { let a = true < 1; }', 'Mismatch'], ['fn main() { let a = [1, true]; }', 'Mismatch'],
  ['fn f() -> u16 { true }\nfn main() { f(); }', 'Mismatch'], ['fn f() -> u16 { }\nfn main() { f(); }', 'Mismatch'],
  ['fn f() -> u16 { return; }\nfn main() { f(); }', 'Mismatch'], ['fn f() -> u16 { 1; }\nfn main() { f(); }', 'Mismatch'],
  ['fn f() -> u16 { if load(1) == 2 { 1 } }\nfn main() { f(); }', 'Mismatch'], ['fn f() -> u16 { loop { break; } }\nfn main() { f(); }', 'Mismatch'],
  ['fn f() -> ! { }\nfn main() { f(); }', 'Mismatch'], ['fn f() -> u16 { while true { return 1; } }\nfn main() { f(); }', 'Mismatch'],
  ['fn main() { let a = if load(1) == 2 { 1 } else { true }; }', 'Mismatch'], ['fn main() { if load(1) == 2 { 1 } store(1, 2); }', 'Mismatch'],
  ['fn f(a: &mut u16) {}\nfn main() { let a = 1; f(&a); }', 'Mismatch'], ['fn f(a: &[u16; 3]) {}\nfn main() { f(&[1, 2]); }', 'Mismatch'],
  ['fn f(a: u16) {}\nfn main() { f(&1); }', 'Mismatch'], ['fn main() { let a = 1; *a; }', 'Mismatch'], ['fn main() { let a = 1; a[0]; }', 'Mismatch'],
  ['fn main() { store(1, 2) + 1; }', 'Mismatch'], ['fn main() { !store(1, 2); }', 'Mismatch'],
  ['fn f(a: u16) {}\nfn main() { f(); }', 'Arguments'], ['fn f(a: u16) {}\nfn main() { f(1, 2); }', 'Arguments'],
  ['fn main() { let a = 65536u16; }', 'Number'], ['fn main() { let a = 0x; }', 'Number'], ['fn main() { let a = 12ab; }', 'Number'],
  ['const A: u16 = 65535 + 1;\nfn main() { store(A, 1); }', 'Number'], ['const A: u16 = 3 - 4;\nfn main() { store(A, 1); }', 'Number'],
  ['const A: u16 = 1 << 16;\nfn main() { store(A, 1); }', 'Number'], ['const A: u16 = 1 / 0;\nfn main() { store(A, 1); }', 'Zero'],
  ['fn main() { let a = [1, 2]; store(0, a[2]); }', 'Index'], ['fn main() { break; }', 'Break'], ['fn main() { continue; }', 'Break'],
  ['fn f() { break; }\nfn main() { loop { f(); } }', 'Break'], ['const A: u16 = load(1);\nfn main() {}', 'NotConst'],
  ['fn main() { let n = load(1) as usize; let a = [0; n]; }', 'Mismatch NotConst'],
  ['fn f() {}\nfn f() {}\nfn main() {}', 'Twice', 2], ['const F: u16 = 1;\nconst F: u16 = 1;\nfn main() {}', 'Twice', 2],
  ['fn f() {}', 'NoMain'], ['fn main() { let = 3; }', 'Expected'], ['fn main() { store(1, 2) store(3, 4); }', 'Expected'],
  ['fn main() {', 'Expected'], ['fn main() { let a = (1; }', 'Expected'], ['fn main() { let a = 1 + ; }', 'Expression'],
  ['fn main() { let a = 1 < 2 < 3; }', 'Expression Mismatch'], ['main() {}', 'Item'], ['fn main() { let a: f99 = 1; }', 'Type'],
  ['fn main() { let a = $; }', 'Character'], ["fn main() { let a = 'ab'; }", 'Character'], ["fn main() { let a = '\\q'; }", 'Character'],
];
const notYet = [
  ['fn main() { let a = -1; store(a as u16, 1); }', 'Expression'], ['fn main() { let a = loop { break 3; }; store(a, 1); }', 'NotYet'],
  ['fn f() -> [u16; 2] { [1, 2] }\nfn main() { store(1, f()[0]); }', 'NotYet'], ['struct A { a: u16 }\nfn main() {}', 'Item'],
  ['const A: u16 = B;\nconst B: u16 = 1;\nfn main() { store(A, 1); }', 'Unknown'], ['fn f() { let a = [0; 200]; store(a[1], 1); }\nfn main() { f(); }', 'TooManyVariables'],
  ['fn main() { let mut a = [0; 3]; a[f()] = 1; store(a[0], 1); }\nfn f() -> usize { 1 }', 'NotYet'],
];
if (!only.length || only.includes('wrong')) {
  const file = path.join(tmp, 'wrong.rs'), head = `#[path = "${home}/machine.rs"] mod machine; use machine::*; `;
  for (const [list, status] of [[wrong, 1], [notYet, 0]]) for (const [body, why, line = 0] of list) {
    fs.writeFileSync(file, head + body);
    const c = compile(file); assert(c.error && why.split(' ').includes(c.error), `${JSON.stringify(body)}: ${c.error ?? 'was let through'}, not ${why}`);
    if (line) assert.equal(c.line, line, body);
    const r = spawnSync('rustc', ['--edition', '2021', '-A', 'warnings', '-o', path.join(tmp, 'x'), file], { encoding: 'utf8' });
    assert.equal(r.status, status, `rustc on ${body}\n${r.stderr}`);
  }
  console.log(`wrong: ok, ${wrong.length} programs turned down by both, and ${notYet.length} it can't do yet`);
}

if (!only.length || only.includes('random')) {
  const first = +(process.env.SEED ?? 1), n = +(process.env.FUZZ ?? 60), file = path.join(tmp, 'random.rs');
  const seen = {}; let panics = 0, steps = 0;
  for (let seed = first; seed < first + n; seed++) {
    fs.writeFileSync(file, program(seed));
    let r; try { r = both(`random program ${seed}`, file, true); } catch (e) { if (process.env.KEEP) fs.copyFileSync(file, process.env.KEEP); throw e; }
    if (typeof r === 'string') seen[r] = (seen[r] ?? 0) + 1; else { seen.same = (seen.same ?? 0) + 1; panics += r.panics; steps += r.steps; }
  }
  console.log(`random: ${n} programs, ${steps} instructions, ${panics} panic in both;`, seen);
}
