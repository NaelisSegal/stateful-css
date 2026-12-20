#!/usr/bin/env node
// Tests the operating system on the model of the processor. Usage: node computer/tests/os.mjs
//   C32=1         the one of C32
//   SEED, EDITS   for the random edits
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { start, presses, SCREEN, wide, c32 } from './os-type.mjs';

const random = seed => () => (seed = Math.imul(seed ^ seed >>> 15, 0x2c1b3c6d) + 0x9e3779b9 | 0, (seed >>> 0) / 2 ** 32);
const ROWS = 19, WIDEST = 39;
// where the files start: main.rs says
const POOL = wide ? c32.map.POOL : +fs.readFileSync(new URL('../os/main.rs', import.meta.url), 'utf8').match(/^const POOL: u16 = (0x\w+);/m)[1], POOL_END = wide ? c32.map.POOL_END : 0x2800;
const u16 = wide ? t => t.replaceAll('u16', 'u32') : t => t, program = f => u16(fs.readFileSync(new URL(`../os/programs/${f}.rs`, import.meta.url), 'latin1'));

// What the editor should do, with a list of lines.
class Editor {
  constructor(text) { this.lines = text.split('\n'); this.y = this.x = 0; }
  key(c) {
    const { lines } = this, line = lines[this.y], len = () => lines[this.y].length;
    if (c === 17) { if (this.x) this.x--; else if (this.y) { this.y--; this.x = len(); } }
    else if (c === 18) { if (this.x < line.length) this.x++; else if (this.y < lines.length - 1) { this.y++; this.x = 0; } }
    else if (c === 19) { if (this.y) { this.y--; this.x = Math.min(this.x, len()); } else this.x = 0; }
    else if (c === 20) { if (this.y < lines.length - 1) { this.y++; this.x = Math.min(this.x, len()); } }
    else if (c === 10) {
      const before = line.slice(0, this.x), far = before.match(/^ */)[0].length + (before.endsWith('{') ? 4 : 0);
      lines.splice(this.y, 1, before, line.slice(this.x)); this.y++; this.x = 0;
      if (lines[this.y].length + far <= WIDEST) { lines[this.y] = ' '.repeat(far) + lines[this.y]; this.x = far; }
    } else if (c === 8) {
      if (this.x) { lines[this.y] = line.slice(0, this.x - 1) + line.slice(this.x); this.x--; }
      else if (this.y && lines[this.y - 1].length + line.length <= WIDEST) { this.y--; this.x = len(); lines.splice(this.y, 2, lines[this.y] + line); }
    } else {
      if (c === 125 && this.x >= 4 && !line.slice(0, this.x).trim()) { lines[this.y] = line.slice(4); this.x -= 4; }
      const now = lines[this.y];
      if (now.length < WIDEST) { lines[this.y] = now.slice(0, this.x) + String.fromCharCode(c) + now.slice(this.x); this.x++; }
    }
  }
}

const suites = {
  editor() {
    const rand = random(+(process.env.SEED || 1)), n = +(process.env.EDITS || 20000);
    const vm = start(), keys = [...presses('{Up}{Up}{Down}{Down}{Down}{Left}{Right}{Right}\n\n\n{}{} {Back}{Back}xyz;'), ...[10, 8, 8, 20, 20, 19, 18, 17]].filter(c => c !== 14);
    vm.type('e long\n');
    const pool = vm.m.slice(POOL, POOL_END), ed = new Editor(String.fromCharCode(...pool.slice(1, 1 + pool[0])));
    let most = 0, mode = 0;
    for (let i = 0; i < n; i++) {
      if (i % 400 === 0) mode = rand() * 3 | 0;
      // lines grow in one mode, the text gets shorter in another
      const r = rand(), c = mode === 1 && r < .4 ? 88 : mode === 2 && r < .4 ? 8 : mode === 0 && r < .1 ? 10 : keys[rand() * keys.length | 0];
      if (ed.lines.join('\n').length > Math.min(POOL_END - POOL, 8000) - 300 && c !== 8) continue;
      most = Math.max(most, vm.press(c)); ed.key(c >= 65 && c <= 90 ? c + 32 : c);
      const text = ed.lines.join('\n'), got = String.fromCharCode(...vm.m.slice(POOL + 1, POOL + 1 + text.length));
      const cells = vm.m.slice(SCREEN.at, SCREEN.at + ROWS * 40), where = cells.findIndex(w => w & 512);
      const top = ed.y - Math.floor(where / 40), shown = ed.lines.slice(top, top + ROWS);
      const want = Array.from({ length: ROWS }, (_, y) => (shown[y] ?? '').padEnd(40)).join('');
      const have = Array.from(cells, w => String.fromCharCode((w & 511) || 32)).join('');
      assert.equal(got, text, `edit ${i}, key ${c}`);
      assert.ok(!vm.halt && vm.m[POOL + 1 + text.length] === 10 && have === want && where % 40 === ed.x,
        `edit ${i}, key ${c}\n${have.match(/.{40}/g).join('|\n')}|\nwanted\n${want.match(/.{40}/g).join('|\n')}|\ncursor ${where % 40} ${Math.floor(where / 40)}, wanted ${ed.x}, line ${ed.y}`);
    }
    return `${n} keys, at most ${most} instructions for one`;
  },
  // Make, change and delete files at random, and look at each one's text when it is opened.
  files() {
    const rand = random(+(process.env.SEED || 1)), vm = start(), have = new Map(), n = 600;
    const fresh = 'use os::*;\n\nfn main() {\n    \n}\n', bottom = () => vm.screen().split('\n').slice(-3).join('\n');
    for (const f of ['hello', 'guess', 'draw', 'primes']) have.set(f, program(f));
    let full = 0;
    for (let i = 0; i < n; i++) {
      const name = rand() < .2 ? ['hello', 'guess', 'draw', 'primes'][rand() * 4 | 0] : 'f' + (rand() * 30 | 0), there = have.has(name);
      vm.type('c\n');
      if (rand() < .25) {
        vm.type(`delete ${name}\n`);
        assert.equal(/no such file/.test(bottom()), !there, `${i} delete ${name}`);
        have.delete(name);
        continue;
      }
      vm.type(`e ${name}\n`);
      if (/no room/.test(bottom())) { full++; assert.ok(have.size === 24 || !wide && [...have.values()].join('').length > 3000, `${i}: ${have.size} files`); continue; }
      const ed = new Editor(have.get(name) ?? fresh), rows = t => t.split('\n').slice(0, 19).map(l => l.trimEnd()).join('\n').trimEnd();
      assert.equal(vm.screen().split('\n').slice(0, 19).join('\n').trimEnd(), rows(ed.lines.join('\n')), `${i} edit ${name}`);
      for (let k = rand() * 40 | 0; k > 0; k--) { const c = rand() < .1 ? 10 : rand() < .2 ? 20 : 49 + (rand() * 9 | 0); vm.press(c); ed.key(c); }
      vm.press(27);
      have.set(name, ed.lines.join('\n'));
      assert.ok(!vm.halt);
    }
    vm.type('c\nlist\n');
    const listed = vm.screen().split('\n').slice(1, -2).join(' ').replace(/ +/g, ' ');
    assert.deepEqual(listed.trim().split(' ').sort(), [...have.keys()].sort());
    return `${n} times, ${full} without room, ${have.size} files at the end`;
  },
  // A restart, or a fault in a program, keeps the files, also one that is being edited.
  restart() {
    const vm = start(), names = () => { vm.type('c\nlist\n'); return vm.screen().split('\n').slice(1, -2).join(' ').trim().split(/ +/).sort(); };
    vm.type('e mine\n{Down}{Down}{Down}{Right}{Right}{Right}{Right}abc{Esc}');
    vm.type('e two\n{Down}{Down}{Down}{Right}{Right}{Right}{Right}xyz');
    vm.restart(); vm.go();
    assert.match(vm.screen(), /Your files are still here/);
    assert.deepEqual(names(), ['draw', 'guess', 'hello', 'mine', 'primes', 'two']);
    vm.type('e two\n');
    assert.match(vm.screen(), /^use os::\*;\n\nfn main\(\) \{\n {4}xyz/);
    vm.type('{Esc}e mine\n');
    assert.match(vm.screen(), /^use os::\*;\n\nfn main\(\) \{\n {4}abc/);
    // a program that never stops calling itself fills the stack, and that is a fault
    vm.type('{Esc}e deep\n{Down}{Down}{Down}f(1);{Down}{Down}\nfn f(n: u16) {\nf(n + 1);\n}{Esc}'.replaceAll('u16', wide ? 'u32' : 'u16'));
    vm.type('c\nrun deep\n');
    for (let i = 0; i < 400 && !vm.halt; i++) vm.run(100000);
    assert.ok(vm.fault, 'it should stop with a fault');
    vm.restart(); vm.go();
    assert.match(vm.screen(), /Your files are still here/);
    assert.deepEqual(names(), ['deep', 'draw', 'guess', 'hello', 'mine', 'primes', 'two']);
    // the editor says when a line is full
    vm.type('e mine\n{Down}{Down}{Down}' + 'x'.repeat(40));
    assert.match(vm.screen().split('\n')[19], /Line full$/);
    vm.type('{Left}');
    assert.doesNotMatch(vm.screen().split('\n')[19], /full/);
    return 'files kept after a restart in the editor and after a stack fault; Line full shown';
  },
  // The messages for the compiler's errors are in the same order as its enum Why.
  reasons() {
    const read = f => fs.readFileSync(new URL(f, import.meta.url), 'utf8');
    const why = read(wide ? '../rust32/compiler/main.rs' : '../rust/compiler/main.rs').match(/enum Why \{([^}]*)\}/)[1].split(',').map(t => t.trim()).filter(Boolean);
    const arms = [...(wide ? c32.source('main.rs') : read('../os/main.rs')).match(/fn reason[^]*?\n\}/)[0].matchAll(/^ +(\d+) => /gm)].map(m => +m[1]);
    assert.deepEqual(arms, Array.from({ length: why.length - 1 }, (_, i) => i + 1), `enum Why has ${why.length - 1} reasons`);
    return `${arms.length} messages for ${why.length - 1} reasons`;
  },
  // The compiler in the system makes the same words as the one built by rustc, or says the same.
  // Then rustc builds the program itself, with the system's functions as a library, and the
  // screen has to be the same.
  async programs() {
    const { compile, rustc, tmp } = wide ? await import('../rust32/build.mjs') : await import('./rust-build.mjs');
    const { user, place = { REPORT: c32.map?.REPORT } } = wide ? c32 : await import('../os/seed.mjs'), checks = wide ? 'on' : 'off';
    const at = f => new URL('../os/' + f, import.meta.url).pathname, lib = path.join(tmp, 'lib.rs');
    const shared = wide ? path.join(tmp, 'shared.rs') : at('os.rs'); if (wide) fs.writeFileSync(shared, c32.source('os.rs'));
    fs.writeFileSync(lib, `#[path = "${at(wide ? '../rust32/machine.rs' : '../rust/machine.rs')}"] pub mod machine;\n#[path = "${shared}"] mod shared;\npub use shared::*;\n`);
    const made = spawnSync('rustc', ['--edition', '2021', '-O', '-C', 'overflow-checks=' + checks, '-A', 'warnings', '--crate-type', 'rlib', '--crate-name', 'os', '-o', path.join(tmp, 'libos.rlib'), lib], { encoding: 'utf8' });
    assert.equal(made.status, 0, made.stderr);
    const cases = [['hello', ''], ['primes', ''], ['guess', '50\n2{Back}75\n12\n88\n1\n2\n3\n'], ['draw', '{Right}{Right}{Down}{Down} {Left}{Left} {Up}{Up}{Up}{Esc}'], ...extra.map(t => [u16(t), ''])];
    const said = [];
    for (const [what, keys] of cases) {
      const own = what.includes('\n'), file = own || wide ? path.join(tmp, 'p.rs') : at(`programs/${what}.rs`);
      if (own || wide) fs.writeFileSync(file, own ? what : program(what));
      const vm = start(), text = fs.readFileSync(file, 'latin1'), files = [file, wide ? c32.library : at('library.rs')];
      if (own) {
        // type it: the editor puts in the spaces
        vm.type('e p\n' + '{Down}'.repeat(5) + '{Back}'.repeat(40) + '{Esc}');
        vm.type('e p\n');
        while (vm.m[POOL] || vm.m[POOL + 1] !== 10) { vm.type('{Down}'.repeat(3) + '{Back}'.repeat(10)); }
        vm.type(text.split('\n').map(l => l.trim()).join('\n') + '{Esc}');
        assert.equal(String.fromCharCode(...vm.m.slice(POOL + 1, POOL + 1 + vm.m[POOL])), text);
      }
      vm.type(`clear\nrun ${own ? 'p' : what}`);
      // the last Enter makes the seed of random() 0, as it is with rustc
      if (wide) vm.m[c32.map.SEED] = Math.imul(-10, 0xbdef7bdf); else vm.m[0xdcde] = -10 * 31711 & 65535;
      const steps = vm.type('\n'), c = compile(file, user, files);
      const why = vm.m[place.REPORT];
      if (c.error) { assert.ok(why, what); assert.match(vm.screen(), new RegExp(`Line ${c.line}: `)); said.push(vm.screen().split('\n')[2]); continue; }
      assert.equal(why, 0, vm.screen());
      assert.equal(vm.m[place.REPORT + 3], c.code.length);
      vm.type(keys);
      // halt() writes memory out, so there it ends with that
      const hosted = path.join(tmp, 'hosted.rs');
      fs.writeFileSync(hosted, text.replace('fn main()', 'fn main() {\n    inner();\n    halt()\n}\n\nfn inner()'));
      const exe = path.join(tmp, 'p'), r = spawnSync('rustc', ['--edition', '2021', '-O', '-C', 'overflow-checks=' + checks, '-A', 'warnings', '-A', 'unconditional_panic', '--extern', 'os=' + path.join(tmp, 'libos.rlib'), '-o', exe, hosted], { encoding: 'utf8' });
      assert.equal(r.status, 0, r.stderr);
      said.push(`${own ? 'own' : what} ${c.code.length} words, ${steps} instructions`);
      const out = path.join(tmp, 'mem');
      const h = spawnSync(exe, { env: { MACHINE_OUT: out, MACHINE_KEYS: Buffer.from(presses(keys)).toString('latin1') }, encoding: 'latin1' });
      fs.rmSync(exe);
      if (h.status === 101) { assert.match(vm.screen(), /The program panicked/); said.push('panics in both'); continue; }
      assert.equal(h.status, 0, h.stderr);
      const m = fs.readFileSync(out); fs.rmSync(out);
      const cells = Array.from({ length: 800 }, (_, i) => (wide ? m.readUInt32LE(4 * (SCREEN.at + i)) : m.readUInt16LE(2 * (SCREEN.at + i))) & 511), q = ' ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█';
      const host = cells.map(c => c >= 256 ? q[c - 256] : c > 31 ? String.fromCharCode(c) : ' ').join('').match(/.{40}/g).map(l => l.trimEnd()).join('\n').trim();
      assert.ok(host && vm.screen().includes(host), `${what}\n${vm.screen()}\nwith rustc\n${host}`);
      said.push('the screen is the same');
    }
    return '\n  ' + said.join('\n  ');
  },
  // Everything in boot.hex comes out the same from the compiler when it runs on the processor.
  async image() {
    const { compile, build, sources, result, withPrelude } = wide ? await import('../rust32/build.mjs') : await import('./rust-build.mjs');
    const { user, at = { COMPILER: c32.map?.COMPILER } } = wide ? c32 : await import('../os/seed.mjs');
    const { cpu } = await import('./processor.mjs'), { boot } = await import('./os-type.mjs');
    const say = [];
    for (const [what, by, main, from] of [['the system', build(), wide ? c32.main : new URL('../os/main.rs', import.meta.url).pathname, 0], ['the compiler', build({ ORIGIN: at.COMPILER }), user.main, at.COMPILER]]) {
      const files = withPrelude(sources(main), by.place), vm = cpu(compile(by.main).code, files.map(f => f ? fs.readFileSync(f) : Buffer.alloc(0)), ...wide ? [262144, true] : []);
      while (!vm.halt) vm.run(1000);
      const { code, error } = result(vm.m, files);
      assert.ok(!error, error); code.forEach((w, i) => assert.equal(boot[from + i], w, `${what}, word ${i}`));
      say.push(`${what}, ${code.length} words`);
    }
    return say.join(', and ');
  },
};
const extra = [
  'use os::*;\n\nfn main() {\n    let a = 5;\n    a = 6;\n}\n',
  'use os::*;\n\nfn main() {\n    let x: u16 = "no";\n}\n',
  'use os::*;\n\nfn main() {\n    let a = [1u16, 2, 3];\n    let mut i = 0;\n    while i < 4 {\n        number(a[i]);\n        i += 1;\n    }\n}\n',
  'use os::*;\n\nconst MINE: u16 = SCREEN + WIDE * 3;\n\nfn number(n: u16) {\n    store(MINE, n + 48);\n}\n\nfn main() {\n    number(7);\n    go(3, 5);\n    print("there");\n    halt();\n}\n',
  'fn main() {\n    print("no use");\n}\n',
  'use os::*;\n\nfn main() {\n    let a: u16 = 2\n    number(a);\n}\n',
  // Option, Vec and String come from the prelude, which is a text file here too
  'use os::*;\n\nfn half(n: u16) -> Option<u16> {\n    if n % 2 == 0 {\n        Some(n / 2)\n    } else {\n        None\n    }\n}\n\nfn main() {\n    let mut v: Vec<u16> = Vec::new();\n    for i in 0..10 {\n        if let Some(h) = half(i * 3) {\n            v.push(h);\n        }\n    }\n    let mut s = String::from("sum");\n    s.push(\' \');\n    print(s.as_str());\n    let mut sum = 0;\n    for x in &v {\n        sum += *x;\n    }\n    number(sum);\n}\n',
];
const chosen = process.argv.slice(2);
for (const name of chosen.length ? chosen : Object.keys(suites)) console.log(`${name}: ok, ${await suites[name]()}`);
