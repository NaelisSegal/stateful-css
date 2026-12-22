// The Rust compiler of C32 (rust32/compiler), built by rustc and run here. What it makes runs on
// the reference processor. Every program is also built by rustc, as a debug build: both have to
// leave the same words in memory, or both have to panic. What rustc turns down has to be turned
// down here too, and what this compiler can't do it has to say.
//
//   node computer/tests/rust32.mjs                            everything, with 80 random programs
//   node computer/tests/rust32.mjs programs features wrong strict borrows closures iterators generics values text format random patterns large        some of it
//   FUZZ=1000 SEED=5000 node computer/tests/rust32.mjs random
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { cpu } from './processor.mjs';
import { compile, home, rustcArgs, wasm32, tmp, words, withPrelude, sources, result, build } from '../rust32/build.mjs';
import { program } from './rust32-random.mjs';
import { patterns } from './rust32-patterns.mjs';
import { helpers, start, programs as borrowing, later, borrows as borrower } from './rust32-borrows.mjs';
import * as closing from './rust32-closures.mjs';
import * as going from './rust32-iterators.mjs';
import { formats } from './rust32-format.mjs';
import { texts } from './rust32-text.mjs';
import { values } from './rust32-values.mjs';
import * as typing from './rust32-generics.mjs';
import { single, modules, right, borrows } from './rust-strict.mjs';
import { wrong, notYet } from './rust-wrong.mjs';

const self = new URL(import.meta.url).pathname, only = process.argv.slice(2), part = n => !only.length || only.includes(n), odd = [];
const LANES = +(process.env.LANES ?? Math.min(6, os.availableParallelism() - 2));
const run = (exe, args, env = {}, timeout = 0) => new Promise(done => execFile(exe, args, { timeout, env: { PATH: process.env.PATH, HOME: process.env.HOME, ...env }, encoding: 'utf8' }, (e, stdout, stderr) => done({ status: e ? e.code ?? 'killed' : 0, stdout, stderr })));
// Do something with every item, a few at a time.
async function each(list, f) {
  let next = 0; const out = [];
  await Promise.all(Array.from({ length: LANES }, async () => { while (next < list.length) { const i = next++; out[i] = await f(list[i], i); } }));
  return out;
}
let folders = 0;
// Write a program in a folder of its own: { main: text, module: text }
function write(files) {
  const dir = path.join(tmp, 'p' + folders++); fs.mkdirSync(dir);
  for (const [k, t] of Object.entries(files)) if (typeof t === 'string') fs.writeFileSync(path.join(dir, k + '.rs'), t);
  return path.join(dir, 'main.rs');
}
const tidy = file => fs.rmSync(path.dirname(file), { recursive: true, force: true });
const native = (file, strict = false, wasm = false) => run('rustc', wasm ? wasm32(rustcArgs(file, file + '.exe', true)) : strict ? ['--edition', '2021', '-A', 'warnings', '-o', file + '.exe', file] : rustcArgs(file, file + '.exe', true));
// Is this line of a program never reached? Then rustc doesn't mind that what is there can only panic.
async function never(file, line, wasm) {
  if (wasm) return false;
  const lines = fs.readFileSync(file, 'latin1').split('\n'), other = file.replace('main.rs', 'never.rs');
  lines[line - 1] = '{ std::process::exit(77); } ' + lines[line - 1];
  fs.writeFileSync(other, lines.join('\n'), 'latin1');
  if ((await native(other)).status) return false;
  const { status } = await run(other + '.exe', [], { MACHINE_OUT: file + '.mem' });
  return status === 0;
}
// What rustc made, when it is for wasm32. A panic is a trap there.
if (process.argv[2] === 'wasm') {
  const { WASI } = await import('node:wasi'), [file, out] = process.argv.slice(3), dir = path.dirname(out);
  const wasi = new WASI({ version: 'preview1', args: [], env: { MACHINE_OUT: '/out/' + path.basename(out) }, preopens: { '/out': dir } });
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(file), wasi.getImportObject());
  let code = 0; try { code = wasi.start(instance); } catch (e) { if (!(e instanceof WebAssembly.RuntimeError)) throw e; code = 101; }
  process.exit(code);
}
const usual = build(), head = `#[path = "${home}/machine.rs"]\nmod machine;\nuse machine::*;\n`;
async function here(file) {
  const out = file + '.out', all = withPrelude(sources(file));
  const r = await run(usual.exe, [], { MACHINE_TEXT: all.join(':'), MACHINE_OUT: out }, 10000);
  if (r.status) return { error: 'the compiler broke: ' + (r.stderr || 'it went on and on') };
  return result(words(out), all);
}
// Run it both ways. Gives what is different, or the numbers of words and steps.
async function same(file, c, limit = 5e7, wasm = false) {
  const vm = cpu(c.code, [[]], 262144, true); let n = 0;
  while (!vm.halt && n < limit) { vm.run(1000); n += 1000; }
  if (!vm.halt) return { long: true };
  const r = wasm ? await run(process.execPath, ['--no-warnings', self, 'wasm', file + '.exe', file + '.mem']) : await run(file + '.exe', [], { MACHINE_OUT: file + '.mem' });
  if (r.status === 101 || vm.fault) return r.status === 101 && vm.fault === 1 && vm.pc === 3 ? { panics: 1, words: c.code.length, steps: n }
    : { odd: `rustc ${r.status === 101 ? 'panics: ' + r.stderr : 'does not panic'}, here fault ${vm.fault} at ${vm.pc}` };
  if (r.status) return { odd: 'rustc\'s stopped with ' + r.status + r.stderr };
  const want = words(file + '.mem');
  for (const [a, b] of [[0xd000, 0xe000], [0x3ffff, 0x40000]]) for (let i = a; i < b; i++)
    if (vm.m[i] !== want[i]) return { odd: `word ${i.toString(16)} is ${vm.m[i]} and not ${want[i]}` };
  return { panics: 0, words: c.code.length, steps: n };
}

if (part('programs')) {
  // the examples of the old compiler, with u32 where they had u16, and the ones written for this one
  const old = path.resolve(home, '../rust/tests'), own = path.join(home, 'tests');
  const list = [...fs.readdirSync(old).map(f => [f, fs.readFileSync(path.join(old, f), 'utf8').replaceAll('u16', 'u32')]),
    ...fs.readdirSync(own).map(f => ['own/' + f, fs.readFileSync(path.join(own, f), 'utf8')])].filter(([f]) => f.endsWith('.rs') && !fs.existsSync(path.join(own, path.basename(f))) || f.startsWith('own/'));
  await each(list, async ([name, text]) => {
    const file = write({ main: text.replace('"../machine.rs"', `"${home}/machine.rs"`).replace('"../../rust/machine.rs"', `"${home}/machine.rs"`) });
    const built = await native(file); if (built.status) return odd.push(`${name}: rustc: ${built.stderr}`);
    const c = await here(file); if (c.error) return odd.push(`${name}: ${c.error} on line ${c.line} of ${c.file}`);
    const r = await same(file, c); if (r.odd || r.long) return odd.push(`${name}: ${r.odd ?? 'runs on'}`);
    const panics = path.basename(name).startsWith('panic'); if (panics !== !!r.panics) return odd.push(`${name}: ${r.panics ? 'panics' : 'no panic'}`);
    console.log(`${name}: ok, ${r.words} words${r.panics ? ', panics in both' : ''}`); tidy(file);
  });
}

// The reasons that mean it can't do something yet
const cant = /^(Too|NotYet$|NoType$|Order$)/;
const wide = t => t.replaceAll('65536u16', '4294967296u32').replaceAll('65535', '4294967295').replaceAll('1 << 16', '1 << 32').replaceAll('u16', 'u32');
async function judge(files, strict, why) {
  const file = write(files), [r, c] = await Promise.all([native(file, strict), here(file)]), name = JSON.stringify(files.main.replace(head, ''));
  if (c.error?.startsWith('the compiler broke')) odd.push(`${name}: ${c.error}`);
  else if (r.status && !c.error) odd.push(`${name}: rustc turns it down and this doesn't: ${r.stderr.match(/error.*/)?.[0]}`);
  else if (!r.status && c.error && !cant.test(c.error) && !why?.includes(c.error) && why?.[0] !== '') odd.push(`${name}: rustc takes it, and here it is ${c.error} on line ${c.line}`);
  else if (r.status && why?.[0] && !why.includes(c.error)) odd.push(`${name}: ${c.error} and not ${why}`);
  tidy(file);
  return r.status ? 'wrong' : c.error ? 'not yet' : 'right';
}
const count = list => Object.entries(list.reduce((n, x) => ({ ...n, [x]: (n[x] ?? 0) + 1 }), {})).map(([k, n]) => `${n} ${k}`).join(', ');
if (part('wrong')) {
  const { changed, wrong: more } = await import('./rust32-wrong.mjs');
  const all = [...wrong, ...notYet].map(([body, why]) => [wide(body), (changed[body] ?? why).split(' ')]).concat(more.map(([body, why]) => [body, why?.split(' ')]));
  console.log('wrong:', count(await each(all, ([body, why]) => judge({ main: head + body }, true, why))));
}
if (part('strict')) {
  const all = [...single.map(main => ({ main })), ...modules, ...right, ...borrows.map(main => ({ main }))].map(f => Object.fromEntries(Object.entries(f).filter(([, t]) => typeof t === 'string').map(([k, t]) => [k, (k === 'main' ? head : '') + wide(t)])));
  const got = await each(all, f => judge(f, false));
  console.log('strict:', count(got));
}

// Programs that rustc judges too, and some that are right and can't be done yet
const byHand = async (name, programs, later, first = start) => {
  const got = await each(programs, t => judge({ main: head + first + t }, false));
  await each(later, async t => { const file = write({ main: head + first + t }), [r, c] = await Promise.all([native(file), here(file)]); tidy(file); if (r.status || !c.error) odd.push(`${t}: ${r.status ? 'rustc turns it down' : 'this can be done now'}`); });
  console.log(`${name}: ${count(got)}, ${later.length} for later`);
};
if (part('features')) {
  // A text file of small programs: `=== name` and then the program. The ones whose name starts
  // with R are wrong, and both have to say so. The others leave the same in memory.
  const list = fs.readFileSync(new URL('./rust32-features.txt', import.meta.url), 'utf8').split(/^=== /m).slice(1).map(t => [t.slice(0, t.indexOf('\n')), t.slice(t.indexOf('\n') + 1)]);
  const got = await each(list, async ([name, text]) => {
    const file = write({ main: head + text }), [r, c] = await Promise.all([native(file, name.startsWith('R ')), here(file)]);
    const is = name.startsWith('R ') ? (!r.status ? 'rustc takes it' : !c.error ? 'this takes it' : c.error.startsWith('the compiler broke') ? c.error : 0) : r.status ? 'rustc: ' + r.stderr : c.error ? `${c.error} on line ${c.line - 3}` : (await same(file, c)).odd;
    if (is) odd.push(`${name}: ${is}`); tidy(file);
    return name.startsWith('R ') ? 'wrong' : 'right';
  });
  console.log('features:', count(got));
}
if (part('closures')) await byHand('closures', closing.programs, closing.later);
const alike = async (name, runs, first) => {
  await each(runs, async t => {
    const file = write({ main: head + first + t }), [r, c] = await Promise.all([native(file), here(file)]);
    const is = r.status ? 'rustc: ' + r.stderr : c.error ?? (await same(file, c)).odd; if (is) odd.push(`${t}: ${is}`); tidy(file);
  });
  console.log(`${name}: ${runs.length} run`);
};
if (part('iterators')) {
  await byHand('iterators', going.programs, going.later, going.start);
  await alike('iterators', going.runs, going.start);
}
if (part('generics')) {
  await byHand('generics', [...typing.wrong, ...typing.programs.flatMap(typing.changed)], typing.later, typing.start);
  await alike('generics', typing.programs, typing.start);
}
if (part('borrows')) {
  await byHand('borrows', borrowing, later);
  // Many random functions in one file for rustc, which says what is wrong in each, and one by one here
  const first = +(process.env.SEED ?? 1), n = +(process.env.FUZZ ?? 80) * 10, per = 100, seen = {}; let strict = 0;
  const note = k => { seen[k] = (seen[k] ?? 0) + 1; };
  await each(Array.from({ length: Math.ceil(n / per) }, (_, i) => first + i * per), async at => {
    const texts = new Map(Array.from({ length: per }, (_, i) => { const b = borrower(at + i, (at + i) % 2 === 0, (at + i) % 3 === 0); return [at + i, `fn f${at + i}${b.before}${b.body}`]; }));
    let bad, types = 1;
    while (types) {
      types = 0; bad = new Map(); let text = head + helpers, line = text.split('\n').length; const where = [];
      for (const [k, t] of texts) { where.push([line, k]); text += t; line += t.split('\n').length - 1; }
      const file = write({ main: text + 'fn main() {}\n' }), r = await run('rustc', ['--edition', '2021', '-A', 'warnings', '--error-format=json', '--emit=metadata', '-o', file + '.m', file]); tidy(file);
      for (const l of r.stderr.split('\n')) if (l.startsWith('{')) {
        const m = JSON.parse(l), at = m.spans.find(s => s.is_primary)?.line_start; if (m.level !== 'error' || !at) continue;
        const k = where.findLast(w => w[0] <= at)[1]; bad.set(k, m.rendered);
        // it wants to know a type: without that one it looks at the borrows
        if (m.code && !/^E0(38|49|50|51|59|62|71)/.test(m.code.code)) { if (texts.delete(k)) { types++; note('rustc wants a type'); } }
      }
    }
    for (const [k, t] of texts) {
      const file = write({ main: head + helpers + t + 'fn main() {}\n' }), c = await here(file); tidy(file);
      const wrong = what => odd.push(`borrows ${k}: ${what}\n${t}`);
      if (c.error?.startsWith('the compiler broke')) wrong(c.error);
      else if (bad.has(k)) { if (c.error) note('turned down by both'); else wrong('rustc turns it down and this does not: ' + bad.get(k)); }
      else if (!c.error) note('right'); else if (cant.test(c.error)) note(c.error); else { note(`too strict (${k})`); if (++strict > 1 + n / 1000) wrong(`${c.error}, and rustc takes it`); }
    }
  });
  console.log(`borrows: ${n} random:`, seen);
}

for (const kind of ['random', 'closures', 'iterators', 'values', 'text', 'format']) if (part(kind)) {
  const first = +(process.env.SEED ?? 1), n = +(process.env.FUZZ ?? 80), seen = {}; let panics = 0, steps = 0;
  const note = k => { seen[k] = (seen[k] ?? 0) + 1; };
  await each(Array.from({ length: n }, (_, i) => first + i), async seed => {
    const text = kind === 'format' ? head + formats(seed) : kind === 'text' ? head + texts(seed) : kind === 'values' ? head + values(seed) : kind === 'iterators' ? going.chains(seed) : program(seed, undefined, kind === 'closures'), wasm = /\b[ui]size\b/.test(text.slice(text.indexOf('struct P'), text.search(/struct (Q|Down)/))), file = write({ main: text }), keep = what => { odd.push(`${kind} ${seed}: ${what}`); if (process.env.KEEP) fs.copyFileSync(file, path.join(process.env.KEEP, kind[0] + seed + '.rs')); };
    const [built, c] = await Promise.all([native(file, false, wasm), here(file)]);
    if (built.status) { if (/error\[E0(499|50\d|38\d|525|59\d|7\d\d)\]/.test(built.stderr)) { if (c.error) note('borrowed'); else keep('a borrow that is wrong: ' + built.stderr.slice(0, 500)); } else if (/error\[E0(689|28\d)\]/.test(built.stderr)) { if (c.error) note('type left out'); else keep('rustc wants a type'); } else if (/literal out of range/.test(built.stderr) && c.error === 'Number') note('too big'); else keep('rustc: ' + built.stderr.slice(0, 500)); }
    else if (c.error) { if (cant.test(c.error)) { note(c.error); if (process.env.FIND === c.error) keep(`${c.error} on line ${c.line}`); } else if (/^(Zero|Number|Index)$/.test(c.error) && (!wasm && (await run(file + '.exe', [], { MACHINE_OUT: file + '.mem' })).status === 101 || (await native(file, true)).status)) note('known to panic'); else if (/^(Zero|Number|Index)$/.test(c.error) && await never(file, c.line, wasm)) note('would panic, and is never reached'); else keep(`${c.error} on line ${c.line}`); }
    else { const r = await same(file, c, 2e6, wasm); if (r.odd) keep(r.odd); else if (r.long) note('too long'); else { note('same'); panics += r.panics; steps += r.steps; } }
    tidy(file);
  });
  console.log(`${kind}: ${n} programs, ${steps} instructions, ${panics} panic in both;`, seen);
}

if (part('patterns')) {
  // What rustc says is missing has to be missing here, and nothing else.
  const first = +(process.env.SEED ?? 1), n = +(process.env.FUZZ ?? 120), seen = {}, note = k => { seen[k] = (seen[k] ?? 0) + 1; };
  await each(Array.from({ length: n }, (_, i) => first + i), async seed => {
    const file = write({ main: head + patterns(seed) }), keep = what => { odd.push(`patterns ${seed}: ${what}`); if (process.env.KEEP) fs.copyFileSync(file, path.join(process.env.KEEP, 'p' + seed + '.rs')); };
    const [built, c] = await Promise.all([native(file), here(file)]), missing = /error\[E000[45]\]/.test(built.stderr);
    if (built.status && !missing) keep('rustc: ' + built.stderr.slice(0, 500));
    else if (missing) { if (c.error === 'Missing') note('missing'); else if (cant.test(c.error ?? '')) note(c.error); else keep(`${c.error ?? 'taken'} and not Missing`); }
    else if (c.error) { if (cant.test(c.error)) { note(c.error); if (process.env.FIND === c.error) keep(`${c.error} on line ${c.line}`); } else keep(`${c.error} on line ${c.line}`); }
    else { const r = await same(file, c, 2e6); if (r.odd || r.long) keep(r.odd ?? 'runs on'); else note('same'); }
    tidy(file);
  });
  console.log(`patterns: ${n} programs;`, seen);
}

if (part('large')) {
  // Past the old 16-bit limits. Each module fits in one text file.
  const names = ['a', 'b', 'c', 'd'], files = { main: `mod machine;\nuse machine::*;\n${names.map(n => 'mod ' + n + ';').join('\n')}\nuse d::*;\nfn finish() { store(0x3FFFF, 123); }\nfn main() { d59(7); halt(); }\n` };
  for (const n of names) files[n] = 'use super::*;\n' + Array.from({ length: 60 }, (_, i) => `pub fn ${n}${i}(x: u32) {\n${'    store(0x30000, x);\n'.repeat(90)}    if x == 7 { finish(); }\n}\n`).join('');
  const c = compile(write(files)); assert.ok(!c.error, JSON.stringify(c)); assert.ok(c.code.length > 65536);
  const v = cpu(c.code, [[]], 262144, true); v.run(10000);
  assert.deepEqual([v.halt, v.fault, v.m[0x30000], v.m[0x3ffff]], [true, 0, 7, 123]);
  console.log('large: ok,', c.code.length, 'words');
}
if (odd.length) { console.log(odd.slice(0, +(process.env.SHOW ?? 40)).join('\n')); console.log(odd.length, 'wrong'); process.exitCode = 1; }
