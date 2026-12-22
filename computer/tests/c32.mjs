// Run the same boot image and text on Chrome's CSS engine and on the model.
// The only action on the page is Run. Read the saved words independently of --ram.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { cpu } from './processor.mjs';
import { tab } from './tab.mjs';
import { compile, result, sources, home, tmp, withPrelude } from '../rust32/build.mjs';

const words = 262144;
const main = path.join(home, 'compiler/main.rs');
const write = (name, data) => {
  const file = path.join(tmp, name);
  fs.writeFileSync(file, data);
  return file;
};
const filesFor = file => withPrelude(sources(file)).map(f => f || write('empty',''));
const model = (code, files) => cpu(code, files.map(f => fs.readFileSync(f)), words, true);
function run(v) {
  let count = 0;
  while (!v.halt) {
    assert.ok(count < 4e8 && v.wait < 0);
    const start = v.cycles;
    v.run(50000);
    count += (v.cycles - start) & 65535;
  }
  return count;
}
function build(code, files, out) {
  const boot = write('boot.hex', Array.from(code, w => w.toString(16)).join(' '));
  execFileSync(process.execPath, [path.resolve(import.meta.dirname, '../c32/build.mjs')], {
    env: { ...process.env, C12_OUT: out, C12_BOOT: boot, C12_SOURCE: files.join(':') }
  });
}
async function compare(code, files, v, count) {
  build(code, files, tmp);
  const b = await tab();
  try {
    await b.goto('file://' + path.join(tmp, 'index.html'));
    const state = () => b.evaluate(`(() => {
      const css = getComputedStyle(document.querySelector('.cpu'));
      const n = k => +css.getPropertyValue('--' + k);
      return { up:n('up'), st:n('st'), pc:n('pc'), fault:n('flt'), file:n('tf'),
        count:n('mega') * 65536 + n('cyc'), r:Array.from({length:16},(_,i) => n('rl'+i) + 65536*n('rh'+i)) };
    })()`);
    const start = Date.now();
    const pause = async ms => {
      assert.ok(Date.now() - start < Math.max(30000, count * 10), 'page timed out');
      await new Promise(resolve => setTimeout(resolve, ms));
      return state();
    };
    while (!(await pause(50)).up) {}
    await b.evaluate("document.querySelector('.turn summary[aria-label=Run]').click()");
    let s, retired = 0;
    const shadow = model(code,files);
    do {
      s = await pause(count > 1e6 ? 5000 : 20);
      if (s.count > retired) {
        shadow.run(s.count - retired);
        retired = s.count;
        assert.deepEqual([retired,s.pc,s.file,...s.r],[retired,shadow.pc,shadow.file,...shadow.r]);
      }
    } while (s.st === 3 || s.st === 0);
    console.log('Chrome', s.count, 'instructions in', (Date.now() - start) / 1000, 'seconds');
    assert.deepEqual(s, { up:1, st:1, pc:v.pc, fault:v.fault, file:v.file, count, r:[...v.r] });
    const memory = await b.evaluate(`(() => {
      const css = getComputedStyle(document.querySelector('.cpu'));
      const m = [];
      for(let i=0;i<${words};i++){
        const cell = css.getPropertyValue('--triple'+i);
        if(!cell) continue;
        const a = /^calc\\((\\d+) \\+ 65536 \\* (\\d+)\\)$/.exec(cell);
        m.push(i, +a[1] + 65536*a[2]);
      }
      return m.join();
    })()`);
    const m = new Uint32Array(words);
    m.set(code);
    const saved = memory.split(',').map(Number);
    for(let i=0;i+1<saved.length;i+=2) m[saved[i]] = saved[i+1];
    const diff = m.findIndex((w,i) => w !== v.m[i]);
    assert.equal(diff, -1, 'word ' + diff + ' got ' + m[diff] + ' expected ' + v.m[diff]);
  } finally { await b.close(); }
}

const mode = process.argv[2] || 'alu';
assert.ok(['alu','types','model','compiler','build','itself'].includes(mode), 'Unknown test: ' + mode);
if (mode === 'types') {
  // Every instruction that can have a number type, with every type, with and without a check,
  // on values at the edges of the types. What it gives and whether it trapped is stored.
  const edges = [0,1,2,3,7,8,15,16,31,32,127,128,255,256,32767,32768,65535,65536,0x7fffffff,0x80000000,0xffff8000,0xffffff80,0xfffffffe,0xffffffff];
  let seed = +(process.env.SEED ?? 7);
  const random = n => (seed = (Math.imul(seed,1664525) + 1013904223) >>> 0, Math.floor(seed / 2 ** 32 * n));
  const value = t => random(3) ? edges[random(edges.length)] : random(2 ** 32);
  const narrow = (t,v) => t % 2 ? v % 2 ** (8 << (t - 1 >> 1)) : (v << 32 - (8 << (t - 1 >> 1)) >> 32 - (8 << (t - 1 >> 1))) >>> 0;
  const code = [0x14,0x20000], kinds = {}; let n = 0;
  for (let round = 0; round < +(process.env.ROUNDS ?? 3); round++) for (const op of [0x3301,0x337f,0x3380,0x33ff,0x6312,0x7312,0x8312,0x9312,0xa312,0x0732,0x0832,0x0132,0x0e12,0x0f12]) for (let t = 1; t < 7; t++) for (const free of [0,8]) {
    const shift = op === 0x0732 || op === 0x0832, jump = op >> 8 === 0x0e || op >> 8 === 0x0f, long = jump || !free && op !== 0x0132;
    // most are values of the type, as a compiler would have them
    const a = random(6) ? narrow(t,value()) : value(), b = shift && random(4) ? random(34) : random(6) ? narrow(t,value()) : value();
    code.push(0x11,a,0x12,b,0x0131,0x1500,(t | free) * 65536 + op);
    if (long) { code.push(code.length + 2); }
    code.push(0xd001,0x1501,0x5340,0x5541,0x3402);
    n++; kinds[op.toString(16)] = (kinds[op.toString(16)] ?? 0) + 1;
  }
  code.push(1);
  const files = [write('text','')], v = model(code,files), count = run(v);
  assert.equal(v.fault,0);
  const traps = v.m.slice(0x20000,0x20000 + 2 * n).filter((_,i) => i & 1).reduce((s,x) => s + x,0);
  assert.ok(traps > n / 10 && traps < n * 0.9);
  console.log(n,'typed instructions,',traps,'took the second way');
  await compare(code,files,v,count);
} else if (mode === 'alu') {
  const code = [];
  let seed = 123456;
  const random = () => seed = (Math.imul(seed,1664525) + 1013904223) >>> 0;
  code.push(0x14,0x20000);
  for (let i=0;i<40;i++) {
    code.push(0x11,i ? random() : 0xffffffff,0x12,i ? random() : 0xffffffff);
    for (const op of [0x6312,0x7312,0x8312,0x9312,0xa312,0x2312,0x0232,0x0332,0x0432,0x0532,0x0632,0x0732,0x0832,0x0932,0x0c32]) {
      code.push(0x0131,op);
      if(op === 0x2312) code.push(random());
      code.push(0x5340,0x3401);
    }
  }
  code.push(0x11,0x20000,0x12,0x20001,0x13,599,4,0x61,0x75,0x16,0x3ffff,0x5360,0x06,0x30000);
  const end = code.length;
  code.length = 0x30000;
  code.fill(0,end);
  // High stack and RAM, dependent TX reads, a write to the next instruction,
  // and a wrapped load through a pointer whose high bits are set.
  code.push(0x11,0,0x12,0x10001,0x13,3,5,0x4710,0x0a80,0x0a88,0x19,0xffffffff,0x4a91);
  code.push(0x1b,code.length+4,0x1c01,0x5cb0,0);
  const files = [write('text','\x01BC')], v = model(code,files), count = run(v);
  assert.equal(v.fault,0);
  assert.equal(v.r[8],66);
  await compare(code,files,v,count);
} else {
  const A = compile(main);
  assert.ok(!A.error, JSON.stringify(A.error && A));
  const file = mode === 'compiler' ? write('small.rs','fn main() { let a = 0xFFFF0001u32; assert!(a >> 16 == 65535); }') : main;
  const files = filesFor(file);
  if (mode === 'build') {
    build(A.code,files,path.resolve(import.meta.dirname,'../c32'));
  } else {
    const v = model(A.code, files), count = run(v);
    assert.equal(v.fault,0);
    const B = result(v.m, files);
    assert.ok(!B.error, JSON.stringify(B.error && B));
    assert.deepEqual(B.code,compile(file).code);
    console.log('Model', count, 'instructions,', B.code.length, 'identical words,', B.data,'data words');
    if (mode !== 'model') await compare(A.code,files,v,count);
  }
}
