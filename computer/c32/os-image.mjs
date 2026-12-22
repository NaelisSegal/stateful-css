// The operating system's sources and examples, with 32-bit machine words and a larger memory map.
// This builds what C32 starts with.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { build, compile, preludeText, tmp, withPlace } from '../rust32/build.mjs';

export const map = {
  TABLE:0x2000, POOL:0x2140, POOL_END:0xc000, COMPILER:0xc000,
  REPORT:0x2a000, SOURCE:0x2a005, PROGRAM:0x2a010, PROGRAM_END:0x37cb0,
  BLANK:0x37cb0, SEED:0x37cde, CURSOR:0x37cdf, SCREEN:0x37ce0, NONE:0xffffffff
};
// On C12 sums wrap, and the numbers behind random() need that. Here it has to be asked for.
const wraps = { 'load(SEED) * 31 + c':'load(SEED).wrapping_mul(31).wrapping_add(c)',
  'load(SEED) * 25173 + 13849':'load(SEED).wrapping_mul(25173).wrapping_add(13849)' };
// Its compiler has two reasons that the one of C12 doesn't have.
const last = '        29 => "This is still borrowed",\n';
const more = last + '        30 => "This doesn\'t last long enough",\n        31 => "This has no value yet",\n';
export function source(f) {
  let t = fs.readFileSync(new URL('../os/' + f, import.meta.url),'utf8').replaceAll('u16','u32').replaceAll('Cascade C12','Cascade C32');
  if (f === 'os.rs') for (const [a,b] of Object.entries(wraps)) { assert.ok(t.includes(a)); t = t.replace(a,b); }
  if (f === 'main.rs') { assert.ok(t.includes(last)); t = t.replace(last,more); }
  return withPlace(t,map);
}
function write(f,data) {
  const file = path.join(tmp,f);
  fs.writeFileSync(file,data);
  return file;
}
function checked(c) {
  if (c.error) throw Error(`${c.error} in ${c.file}:${c.line}`);
  return c;
}
const system = source('main.rs'), shared = source('os.rs');
write('os.rs',shared);
export const main = write('main.rs',system);
export const os = checked(compile(main));
assert.ok(os.code.length + os.data < map.TABLE);
const names = [...(system + '\n' + shared).matchAll(/^ *(?:pub )?fn (\w+)/gm)].map(m => m[1]);
const lines = [
  ...[...shared.matchAll(/^pub (const \w+: u32 = \w+;)/gm)].map(m => m[1]),
  ...[...shared.matchAll(/^pub (fn (\w+).*?) \{$/gm)].map(m => `   ${m[1]} = ${os.fns[names.lastIndexOf(m[2])]};`)
];
assert.ok(lines.every(l => l.length <= 47));
export const library = write('library.rs',lines.map(l => l.padEnd(47) + '\n').join(''));
const place = { ORIGIN:map.PROGRAM, REPORT:map.REPORT, SOURCE:map.SOURCE, OUT:map.PROGRAM,
  MOST:map.PROGRAM_END - map.PROGRAM, LIBRARY:1, PRELUDE:5, HEAP_END:map.PROGRAM_END,
  // The shell clears these tables on every compile. Keep more room for compiler code.
  NAMES:1024, TYPES:352, MEMBERS:1024, FNS:800, PARAMS:1200, BINDS:704, FIXES:160,
  NOTES:896, PATHS:320, HOMES:128, REGIONS:400, FLOWS:448 };
// `user` is the compiler that runs there, built by rustc
export const user = build(place);
export const compiler = checked(compile(user.main,build({ORIGIN:map.COMPILER})));
assert.ok(map.COMPILER + compiler.code.length + compiler.data <= map.REPORT, `${compiler.code.length} + ${compiler.data} words`);
const program = name => write(name+'.rs',source('programs/'+name+'.rs'));
export const files = [program('hello'),library,program('guess'),program('draw'),program('primes'),write('prelude.rs',preludeText(place))];
export const image = new Uint32Array(map.COMPILER + compiler.code.length);
image.set(os.code);
image.set(compiler.code,map.COMPILER);
