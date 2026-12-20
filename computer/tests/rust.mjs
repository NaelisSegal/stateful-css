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
import { wrong, notYet } from './rust-wrong.mjs';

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
