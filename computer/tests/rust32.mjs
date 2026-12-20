// Exercise the old Rust programs with the C32 machine API and compare against rustc.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { compile, home, rustc, tmp, words } from '../rust32/build.mjs';
import { cpu } from './processor.mjs';

const tests = path.resolve(home,'../rust/tests');
const exe = path.join(tmp,'native'), out = path.join(tmp,'out.bin'), file = path.join(tmp,'program.rs');
fs.copyFileSync(path.join(home,'machine.rs'),path.join(tmp,'machine.rs'));
function check(name, source) {
  fs.writeFileSync(file,source);
  const built = rustc(file,exe,true);
  assert.equal(built.status,0,built.stderr);
  const native = spawnSync(exe,[],{env:{MACHINE_OUT:out}});
  const a = compile(file);
  assert.ok(!a.error,name+' '+JSON.stringify(a.error && a));
  const v = cpu(a.code,[[]],262144,true);
  v.run(1e7);
  assert.ok(v.halt);
  if (name.startsWith('panic_')) {
    assert.equal(native.status,101);
    assert.deepEqual([v.fault,v.pc],[1,3]);
  } else {
    assert.equal(native.status,0,native.stderr.toString());
    assert.equal(v.fault,0);
    const m = words(out);
    for (const [lo,hi] of [[0xd000,0x10000],[0x30000,0x30100],[0x3ffff,0x40000]]) {
      assert.deepEqual(v.m.slice(lo,hi),m.slice(lo,hi),name);
    }
  }
  console.log(name,'ok');
}
for (const name of fs.readdirSync(tests).filter(n=>n.endsWith('.rs'))) {
  check(name,fs.readFileSync(path.join(tests,name),'utf8').replace('../machine.rs','machine.rs').replaceAll('u16','u32'));
}
check('widths',`mod machine;
use machine::*;
fn main() {
    store(0x30006, 0xFFFF0001u32);
    let a = load(0x30006);
    let mut n = a as u16;
    n -= 2;
    store(0x30000, n as u32);
    store(0x30001, (!n) as u32);
    store(0x30002, a * a);
    store(0x30003, a >> 31);
    store(0x30004, a << 17);
    store(0x30005, 4294967295u32 / a);
    store(0x3FFFF, load(0x30002));
    halt();
}`);
for (const literal of ['4294967296u32','65536u16','256u8']) {
  fs.writeFileSync(file,`fn main() { let a = ${literal}; }`);
  assert.equal(compile(file).error,'Number');
}

// Cross both the old 16-bit address limit and the old collision between
// unresolved jump links and short opcodes. Each module fits in one text file.
const modules = ['a','b','c','d'];
for (const name of modules) {
  const body = '    store(0x30000, x);\n'.repeat(90);
  fs.writeFileSync(path.join(tmp,name+'.rs'),'use super::*;\n'+Array.from({length:60},(_,i)=>
    `pub fn ${name}${i}(x: u32) {\n${body}    if x == 7 { finish(); }\n}\n`).join(''));
}
fs.writeFileSync(file,`mod machine;
use machine::*;
${modules.map(n=>'mod '+n+';').join('\n')}
use d::*;
fn finish() { store(0x3FFFF, 123); }
fn main() { d59(7); halt(); }
`);
const large = compile(file);
assert.ok(!large.error,JSON.stringify(large.error && large));
assert.ok(large.code.length > 65536);
const v = cpu(large.code,[[]],262144,true);
v.run(10000);
assert.deepEqual([v.halt,v.fault,v.m[0x30000],v.m[0x3ffff]],[true,0,7,123]);
console.log('High call and return ok,',large.code.length,'words');
