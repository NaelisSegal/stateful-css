// The small Rust compiler (rust/compiler), built by rustc and run here. What it makes runs on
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
import { single, modules, right, borrows } from './rust-strict.mjs';

function both(name, file, random = false) {
  const exe = path.join(tmp, 'native'), mem = path.join(tmp, 'mem');
  const built = rustc(file, exe, random);
  if (random && built.status && /error\[E0(499|50\d|38\d|59\d)\]/.test(built.stderr)) return 'rustc says no';
  assert.equal(built.status, 0, name + '\n' + built.stderr);
  const c = compile(file);
  if (random && /^(Too|NotYet$|NoType$|Zero$|Number$)/.test(c.error)) return c.error;
  assert(!c.error, `${name}: ${c.error} in ${c.file} on line ${c.line}`);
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
  ['fn main() { let a = load(1) < 2 < 3; }', 'Expression Mismatch'], ['main() {}', 'Item'], ['fn main() { let a: f99 = 1; }', 'Type'],
  ['fn main() { let a = $; }', 'Character'], ["fn main() { let a = 'ab'; }", 'Character NotYet'], ["fn main() { let a = '\\q'; }", 'Character'],
];
const more = [
  ['const A: u16 = 1;\nfn main() { let A = 5u16; store(1, A); }', 'Twice'], ['const A: u16 = 1;\nfn f(A: u16) { store(1, A); }\nfn main() { f(2); }', 'Twice'],
  ['const A: usize = 1;\nfn main() { for A in 0..3usize { store(1, A as u16); } }', 'Twice'],
  // structs
  ['struct A { a: u16 }\nfn main() { let x = A { b: 1 }; }', 'Unknown'], ['struct A { a: u16, b: u16 }\nfn main() { let x = A { a: 1 }; }', 'Missing'],
  ['struct A { a: u16 }\nfn main() { let x = A { a: 1, a: 2 }; }', 'Twice'], ['struct A { a: u16 }\nfn main() { let x = A { a: true }; }', 'Mismatch'],
  ['struct A { a: u16 }\nfn main() { let x = A { a: 1 }; store(x.b, 1); }', 'Unknown'], ['struct A { a: u16 }\nfn main() { let x = A { a: 1 }; x.a = 2; }', 'NotMut'],
  ['struct A { a: u16 }\nfn f(x: &A) { x.a = 1; }\nfn main() { f(&A { a: 1 }); }', 'NotMut'], ['struct A { a: u16, a: u16 }\nfn main() {}', 'Twice'],
  ['struct A { a: B }\nfn main() {}', 'Order Type'], ['struct A { a: &B }\nfn main() {}', 'Type Expected'], ['struct A { a: u16 }\nstruct A { b: u16 }\nfn main() {}', 'Twice', 2],
  ['struct A { a: u16 }\nstruct B { a: u16 }\nfn f(x: A) {}\nfn main() { f(B { a: 1 }); }', 'Mismatch'], ['struct A { a: u16 }\nfn main() { let x = A { a: 1 }; if x == x {} }', 'Mismatch'],
  ['struct A { a: u16 }\nfn main() { let x = A { a: 1 }; let a = [x; 2]; }', 'NotCopy'], ['struct B { b: u16 }\n#[derive(Clone, Copy)] struct A { a: B }\nfn main() {}', 'NotCopy'],
  ['struct A { a: u16 }\nfn f(x: &A) -> A { *x }\nfn main() { f(&A { a: 1 }); }', 'NotCopy'],
  // values that were given away
  ['struct A { a: u16 }\nfn main() { let a = A { a: 1 }; let b = a; store(a.a, b.a); }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) {}\nfn main() { let a = A { a: 1 }; f(a); f(a); }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) {}\nfn main() { let a = A { a: 1 }; if load(1) == 1 { f(a); } store(a.a, 1); }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) {}\nfn main() { let a = A { a: 1 }; loop { f(a); } }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) {}\nfn main() { let a = A { a: 1 }; for i in 0..3 { f(a); } }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) -> bool { true }\nfn main() { let a = A { a: 1 }; while f(a) {} }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) {}\nfn main() { let a = A { a: 1 }; loop { if load(1) == 1 { f(a); continue; } break; } }', 'Moved'],
  ['struct A { a: u16 }\nimpl A { fn take(self) -> u16 { self.a } }\nfn main() { let a = A { a: 1 }; store(a.take(), a.take()); }', 'Moved'],
  ['struct A { a: u16 }\nenum E { X(A), Y }\nfn main() { let e = E::X(A { a: 1 }); match e { E::X(a) => store(a.a, 1), E::Y => {} } if let E::X(b) = e { store(b.a, 2); } }', 'Moved'],
  ['struct A { a: u16 }\nfn f(a: A) {}\nfn main() { let a = A { a: 1 }; match load(1) { 1 => f(a), _ => {} } f(a); }', 'Moved'],
  ['struct A { a: u16 }\nfn main() { let mut a = A { a: 1 }; let b = a; a.a = 2; store(b.a, 1); }', 'Moved'],
  ['struct A { a: u16 }\nstruct B { a: A }\nfn main() { let b = B { a: A { a: 1 } }; let c = b.a; let d = b; store(c.a, d.a.a); }', 'Moved'],
  ['struct A { a: u16 }\nenum E { X(A), Y }\nfn f(e: &E) -> u16 { match *e { E::X(a) => a.a, E::Y => 0 } }\nfn main() { store(f(&E::Y), 1); }', 'NotCopy'],
  ['#[derive(Clone)] struct A { a: u16 }\nfn main() { let a = A { a: 1 }; let b = a; store(a.a, b.a); }', 'Moved'],
  ['struct A { a: u16 }\nfn main() { let a = A { a: 1 }; let b = a.clone(); }', 'Unknown'],
  ['#[derive(Copy)] struct A { a: u16 }\nfn main() {}', 'NotYet'],
  ['struct A<T> { a: T }\nfn main() { let a = A { a: 1u16 }; let b: A<bool> = a; }', 'Mismatch'],
  ['enum M<T> { J(T), N }\nfn main() { let a = M::N; }', 'NoType Unknown Expression'],
  // enums and match
  ['enum E { A, B }\nfn main() { let x = E::C; }', 'Unknown'], ['enum E { A, A }\nfn main() {}', 'Twice'], ['enum E { A(u16), B }\nfn main() { let x = E::A(true); }', 'Mismatch'],
  ['enum E { A(u16), B }\nfn main() { let x = E::A(1, 2); }', 'Expected'], ['enum E { A, B }\nfn main() { let x = E::A; if x == E::B {} }', 'Mismatch'],
  ['enum E { A, B, C }\nfn f(x: E) { match x { E::A => {} E::C => {} } }\nfn main() { f(E::A); f(E::B); f(E::C); }', 'Missing'],
  ['enum E { A(u16), B }\nfn f(x: E) -> u16 { match x { E::A(0) => 1, E::B => 2 } }\nfn main() { f(E::A(1)); f(E::B); }', 'Missing'],
  ['enum E { A(u16), B }\nfn f(x: E) -> u16 { match x { E::A(n) if n > 3 => 1, E::B => 2 } }\nfn main() { f(E::A(1)); f(E::B); }', 'Missing'],
  ['fn main() { match load(1) { 0 => {} 1 => {} } }', 'Missing'], ['fn main() { match load(1) == 2 { true => {} } }', 'Missing'],
  ["fn main() { match 'a' { 'a'..='z' => {} } }", 'Missing'], ['fn main() { match load(1) { true => {} _ => {} } }', 'Mismatch'],
  ['fn main() { let a = match load(1) { 0 => 1, _ => true }; }', 'Mismatch'], ['enum E { A, B }\nenum F { A, B }\nfn f(x: E) { match x { F::A => {} _ => {} } }\nfn main() { f(E::A); }', 'Mismatch'],
  ['enum E { A(u16), B }\nfn f(x: &E) { match x { E::A(n) => *n = 1, E::B => {} } }\nfn main() { f(&E::A(1)); }', 'NotMut'],
  ['enum E { A, B }\nfn main() { let x = E::A + E::B; }', 'Mismatch'], ['#[derive(PartialEq)] enum E { A, B }\nfn main() { if E::A < E::B {} }', 'Mismatch'],
  // methods and traits
  ['struct A { a: u16 }\nimpl A { fn f(&self) {} }\nfn main() { A { a: 1 }.g(); }', 'Unknown'], ['struct A { a: u16 }\nimpl A { fn f(&mut self) {} }\nfn main() { let x = A { a: 1 }; x.f(); }', 'NotMut'],
  ['struct A { a: u16 }\nimpl A { fn f() {} }\nfn main() { A { a: 1 }.f(); }', 'Unknown'], ['struct A { a: u16 }\nimpl A { fn f(&self) {} fn f(&self) {} }\nfn main() {}', 'Twice'],
  ['trait T { fn f(&self) -> u16; }\nstruct A { a: u16 }\nstruct B { a: u16 }\nimpl T for A { fn f(&self) -> u16 { self.a } }\nfn main() { store(B { a: 1 }.f(), 1); }', 'Unknown', 5],
  ['trait T { fn f(&self) -> u16; }\nstruct A { a: u16 }\nimpl T for A { }\nfn main() {}', 'Missing'], ['trait T { fn f(&self) -> u16; }\nstruct A { a: u16 }\nimpl T for A { fn f(&self) -> bool { true } }\nfn main() {}', 'Mismatch', 3],
  ['trait T { fn f(&self); }\nstruct A { a: u16 }\nimpl T for A { fn f(&self) {} fn g(&self) {} }\nfn main() {}', 'Mismatch'],
  // numbers whose type isn't clear, u8 and strings
  ['fn main() { let mut a = 1; a += 1usize; store(a, 1); }', 'Mismatch'], ['fn main() { let i = 1; let a = [1u16, 2]; store(i, a[i]); }', 'Mismatch'],
  ['fn main() { let a = 256u8; }', 'Number'], ['fn main() { let a = 1u8; store(a, 1); }', 'Mismatch'], ['const A: u8 = 200 + 100;\nfn main() { store(A as u16, 1); }', 'Number'],
  ['fn main() { let a = "ab"; store(a, 1); }', 'Mismatch'], ['fn main() { let a = "ab"; a[0]; }', 'Mismatch'], ['fn main() { "ab; }', 'Character'],
  ['fn f(a: u8) {}\nfn main() { f(300); }', 'Number'], ['struct A { a: u8 }\nfn main() { let x = A { a: 300 }; }', 'Number'], ['fn f() -> u8 { 300 }\nfn main() { f(); }', 'Number'],
  ['fn main() { let a = [1u8, 300]; }', 'Number'], ['fn main() { let a: [u8; 2] = [1, 300]; }', 'NoType'], ['fn main() { let a = load(1) as u8; if a == 300 {} }', 'Number'],
  ['fn main() { let a = load(1) as u8; let b = a + 300; }', 'Number'], ['fn main() { let a: u8 = if load(1) == 2 { 300 } else { 1 }; }', 'NoType'],
  ['fn main() { let a = [300, 1u8]; }', 'Number NoType'], ['fn main() { let mut a = 1u8; a = 300; a += 300; }', 'Number'],
  ['fn f(a: &str) {}\nfn main() { f(1); }', 'Mismatch'], ['fn main() { let a = "ab".as_bytes()[1] + 1u16; }', 'Mismatch'],
];
const notYet = [
  ['fn main() { let a = -1; store(a as u16, 1); }', 'Expression'], ['fn main() { let a = loop { break 3; }; store(a, 1); }', 'NotYet'],
  ['const A: u16 = B;\nconst B: u16 = 1;\nfn main() { store(A, 1); }', 'Unknown'], ['fn f() { let a = [0; 200]; store(a[1], 1); }\nfn main() { f(); }', 'TooManyVariables'],
  ['fn main() { let a: u16; if load(1) == 2 { a = 1; } else { a = 2; } store(a, 1); }', 'NotYet'], ['struct A { b: B }\nstruct B { b: u16 }\nfn main() {}', 'Order'],
  // rustc makes these i32, which isn't here
  ['fn main() { let mut a = 1; a += 1; if a > 2 { store(1, 1); } }', 'NoType'], ['fn main() { if 1 < 2 { store(1, 1); } }', 'NoType'],
  ['struct A { a: u16 }\nstruct B { a: A, b: u16 }\nfn main() { let b = B { a: A { a: 1 }, b: 2 }; let c = b.a; store(c.a, b.b); }', 'Moved'], ['struct A;\nfn main() {}', 'Expected'],
  ['trait T { fn f(&self) -> u16 { 1 } }\nfn main() {}', 'Expected'],
  ['fn main() { let (a, b) = (load(1), load(2)); store(a, b); }', 'Expected'], ['fn f(a: &[u16]) {}\nfn main() { f(&[1]); }', 'NotYet'],
];
wrong.push(...more);
// Option, Result and ?, and what can be compared
wrong.push(
  ['fn f(a: Option<u16>) -> u16 { a? }\nfn main() { f(Some(1)); }', 'Mismatch'], ['fn f(a: Option<u16>) -> Result<u16, u16> { let b = a?; Ok(b) }\nfn main() { f(Some(1)); }', 'Mismatch'],
  ['fn f(a: Result<u16, u16>) -> Result<u16, bool> { let b = a?; Ok(b) }\nfn main() { f(Ok(1)); }', 'Mismatch'], ['fn main() { let a = None; }', 'NoType'],
  ['fn f(a: Option<u16>) -> u16 { match a { Some(n) => n } }\nfn main() { f(None); }', 'Missing'], ['fn main() { let a: Option<u16> = Some(true); }', 'Mismatch'],
  ['fn f(a: Option<bool>) -> u16 { match a { Some(true) => 1, None => 2 } }\nfn main() { f(None); }', 'Missing'],
  ['fn f(a: Result<u16, bool>) -> u16 { match a { Ok(n) => n, Err(true) => 1 } }\nfn main() { f(Ok(1)); }', 'Missing'],
  ['fn main() { let a: Option<u16> = Some(1); match load(1) { Some(n) => {} _ => {} } }', 'Mismatch Number Unknown'], ['fn main() { assert!(1u16); }', 'Mismatch'],
  ['struct A { a: u16 }\nfn main() { let a = A { a: 1 }; let b = A { a: 1 }; if a == b {} }', 'Mismatch'],
  ['#[derive(PartialEq)] struct A { a: u16 }\nfn main() { let a = A { a: 1 }; let b = A { a: 1 }; if a < b {} }', 'Mismatch'],
  ['struct A { a: u16 }\nfn main() { let a = Some(A { a: 1 }); if a == None {} }', 'Mismatch'], ['fn main() { let a: Option<u16> = Ok(1); }', 'Mismatch NoType'],
  ['fn main() { let a = Some(1u16); let b: u16 = a; }', 'Mismatch'], ['fn main() { let a: Option<u16> = None; a.unwrap_or(true); }', 'Mismatch'],
  ['fn main() { let a = [1u16, 2]; let b = [1u16, 2, 3]; if a == b {} }', 'Mismatch'], ['fn main() { nothing!(); }', 'Unknown'],
  // Box, Vec and String
  ['fn main() { let v: Vec<u16> = Vec::new(); v.push(1); }', 'NotMut'], ['fn main() { let mut v: Vec<u16> = Vec::new(); v.push(true); }', 'Mismatch'],
  ['fn main() { let mut v: Vec<u16> = Vec::new(); v.push(1); let w = v; v.push(2); }', 'Moved'], ['fn main() { let b = Box::new(1u16); let c = b; let d = *b; }', 'Moved'],
  ['fn main() { let mut v: Vec<u16> = Vec::new(); v.push(1); for x in &v { *x = 2; } }', 'NotMut'], ['fn main() { let v: Vec<u16> = Vec::new(); for x in v {} let n = v.len(); }', 'Moved'],
  ['fn main() { let s = String::new(); s.push(\'a\'); }', 'NotMut'], ['fn main() { let mut s = String::new(); s.push_str(1); }', 'Mismatch'],
  ['fn main() { let a = [1u16, 2]; for x in a.len() {} }', 'Mismatch'], ['fn main() { let v: Vec<u16> = Vec::new(); let x: bool = v[0]; }', 'Mismatch'],
);
if (!only.length || only.includes('wrong')) {
  const file = path.join(tmp, 'wrong.rs'), head = `#[path = "${home}/machine.rs"] mod machine; use machine::*; `, odd = [];
  for (const [list, status] of [[wrong, 1], [notYet, 0]]) for (const [body, why, line = 0] of list) {
    fs.writeFileSync(file, head + body);
    const c = compile(file);
    if (!c.error || !why.split(' ').includes(c.error) || line && c.line !== line) { odd.push(`${JSON.stringify(body)}: ${c.error ?? 'was let through'} on line ${c.line}, not ${why} ${line || ''}`); continue; }
    const r = spawnSync('rustc', ['--edition', '2021', '-A', 'warnings', '-o', path.join(tmp, 'x'), file], { encoding: 'utf8' });
    if (r.status !== status) odd.push(`rustc on ${body}\n${r.stderr.slice(0, 600)}`);
  }
  // Each of these is looked at by both, in a folder of its own.
  const dir = path.join(tmp, 'strict'), head2 = `#[path = "${home}/machine.rs"]\nmod machine;\nuse machine::*;\n`;
  const says = files => {
    fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir);
    for (const [k, t] of Object.entries(files)) if (typeof t === "string") fs.writeFileSync(path.join(dir, k + '.rs'), k === 'main' ? head2 + t : t);
    const file = path.join(dir, 'main.rs'), r = rustc(file, path.join(dir, 'x'), true);
    return [r.status === 0, !compile(file).error];
  };
  for (const [list, want] of [[single.map(main => ({ main })), [false, false]], [modules, [false, false]], [right, [true, true]], [borrows.map(main => ({ main })), [false, true]]])
    for (const files of list) { const got = says(files); if (String(got) !== String(want)) odd.push(`${JSON.stringify(files)}: rustc ${got[0]}, here ${got[1]}`); }
  assert(!odd.length, odd.join('\n'));
  console.log(`wrong: ok, ${wrong.length + single.length + modules.length} programs turned down by both, and ${notYet.length} it can't do yet`);
}

if (!only.length || only.includes('random')) {
  const first = +(process.env.SEED ?? 1), n = +(process.env.FUZZ ?? 60), file = path.join(tmp, 'random.rs');
  const seen = {}; let panics = 0, steps = 0;
  for (let seed = first; seed < first + n; seed++) {
    fs.writeFileSync(file, program(seed));
    let r; try { r = both(`random program ${seed}`, file, true); } catch (e) { if (process.env.KEEP) fs.copyFileSync(file, process.env.KEEP); throw e; }
    if (r === process.env.FIND) { fs.copyFileSync(file, process.env.KEEP); console.log('kept', seed); }
    if (typeof r === 'string') seen[r] = (seen[r] ?? 0) + 1; else { seen.same = (seen.same ?? 0) + 1; panics += r.panics; steps += r.steps; }
  }
  console.log(`random: ${n} programs, ${steps} instructions, ${panics} panic in both;`, seen);
}
