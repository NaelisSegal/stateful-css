#!/usr/bin/env node
// The compiler compiles itself on the real page. This takes hours.
//
//   node computer/tests/rust-itself.mjs FOLDER            as it is
//   node computer/tests/rust-itself.mjs FOLDER changed    with one message changed
//
// FOLDER gets the page, what it made, and a log. A is the compiler's code as made by the same
// source built with rustc. It is the page's first memory, and the source files are its texts.
// Nothing is put in memory after that: the only click is Run. CDP is a headless Chrome.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { compile, sources, result, alone, home, withPrelude } from './rust-build.mjs';
import { cpu } from './processor.mjs';
import { tab } from './tab.mjs';

const [folder, changed] = process.argv.slice(2);
fs.mkdirSync(folder, { recursive: true });
const log = s => { s = `${new Date().toISOString().slice(0, 19)} ${s}`; console.log(s); fs.appendFileSync(path.join(folder, 'log.txt'), s + '\n'); };
const hex = code => Array.from(code, w => w.toString(16).padStart(4, '0')).join(' ').replace(/((?:\S+ ){15}\S+) /g, '$1\n') + '\n';
const main = path.join(home, 'compiler/main.rs'), A = compile(main);
assert.ok(!A.error, A.error);

// the source that the page gets
fs.rmSync(path.join(folder, 'source'), { recursive: true, force: true });
fs.cpSync(path.join(home, 'compiler'), path.join(folder, 'source/compiler'), { recursive: true });
fs.copyFileSync(path.join(home, 'machine.rs'), path.join(folder, 'source/machine.rs'));
const wrong = path.join(folder, 'wrong.rs');
fs.writeFileSync(wrong, 'fn main() {\n    let a = 3u16;\n    a = 4;\n}\n');
if (changed) {
  // what it says about changing a variable that isn't mut
  const f = path.join(folder, 'source/compiler/flow.rs'), s = fs.readFileSync(f, 'utf8'), from = 'self.fail(Why::NotMut)';
  assert.equal(s.split(from).length, 2);
  fs.writeFileSync(f, s.replace(from, 'self.fail(Why::NotPlace)'));
}
// the prelude is the text file whose number place.rs gives, with empty ones before it
const nothing = path.join(folder, 'empty.txt');
fs.writeFileSync(nothing, '');
const files = withPrelude(sources(path.join(folder, 'source/compiler/main.rs'))).map(f => f || nothing), texts = files.map(f => fs.readFileSync(f));
fs.writeFileSync(path.join(folder, 'a.hex'), hex(A.code));
execFileSync(process.execPath, [path.join(import.meta.dirname, '../c12-clock/build.mjs')], { env: { ...process.env, C12_OUT: folder, C12_BOOT: path.join(folder, 'a.hex'), C12_SOURCE: files.join(':') } });

// the model does the same run, to compare with at the end
const v = cpu(A.code, texts); let count = 0;
while (!v.halt) { const n = v.cycles; v.run(1000); count += v.cycles - n & 65535; }
log(`A is ${A.code.length} words. On the model the run is ${count} instructions`);

const b = await tab();
try {
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
  await b.goto('file://' + path.join(folder, 'index.html'));
  const G = n => b.evaluate(`+getComputedStyle(document.querySelector('.cpu')).getPropertyValue('--${n}')`), wait = ms => new Promise(r => setTimeout(r, ms));
  const total = async () => b.evaluate(`(() => { const s = getComputedStyle(document.querySelector('.cpu')); return +s.getPropertyValue('--mega') * 65536 + +s.getPropertyValue('--cyc'); })()`);
  while (await G('up') !== 1) await wait(100);
  await b.evaluate(`document.querySelector('.turn summary[aria-label=Run]').click()`);
  const t = Date.now(); let next = 0;
  while (await wait(5000), await G('st') === 0 || await total() === 0) if (Date.now() > next) { const n = await total(); log(`${n} instructions, ${Math.round(n / (Date.now() - t) * 1000)} a second`); next = Date.now() + 600000; }
  log(`stopped after ${await total()} instructions and ${Math.round((Date.now() - t) / 60000)} minutes. Fault ${await G('flt')}, pc ${await G('pc')}`);
  const m = Uint16Array.from((await b.evaluate(`(() => {
    const css = getComputedStyle(document.querySelector('.cpu')), raw = n => css.getPropertyValue('--' + n), m = Array.from({ length: 65537 }, (_, i) => +raw('boot' + i));
    for (let i = 0; i < 65536; i += 3) { const a = /^calc\\((\\d+) \\+ 65536 \\* (\\d+) \\+ 4294967296 \\* (\\d+)\\)$/.exec(raw('triple' + i / 3)); if (a) { m[i] = +a[1]; m[i + 1] = +a[2]; m[i + 2] = +a[3]; } }
    return m.slice(0, 65536).join();
  })()`)).split(','));
  fs.writeFileSync(path.join(folder, 'memory.bin'), m);
  let differ = 0; for (let i = 0; i < 65536; i++) if (m[i] !== v.m[i]) differ++;
  log(`${differ} of 65536 words are different from the model's`);
  const B = result(m, files, alone); assert.ok(!B.error, B.error);
  fs.writeFileSync(path.join(folder, 'b.hex'), hex(B.code));
  const same = B.code.length === A.code.length && B.code.every((w, i) => w === A.code[i]);
  log(`B is ${B.code.length} words, ${same ? 'every one the same as in A' : 'not the same as A'}`);
  const says = code => { const c = cpu(code, [fs.readFileSync(wrong)]); while (!c.halt) c.run(1000); return result(c.m, [wrong], alone).error; };
  log(`About a = 4 without mut, A says ${says(A.code)} and B says ${says(B.code)}`);
  assert.equal(differ, 0); assert.equal(same, !changed); log('ok');
} finally { await b.close(); }
