// Reuse the OS sources and examples with 32-bit machine words and a larger memory map.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { build, compile, preludeText, tmp, withPlace } from '../rust32/build.mjs';
import { cpu } from '../tests/processor.mjs';

const map = {
  TABLE:0x2000, POOL:0x2140, POOL_END:0x10000, COMPILER:0x10000,
  REPORT:0x20000, SOURCE:0x20005, PROGRAM:0x20010, PROGRAM_END:0x37cb0,
  BLANK:0x37cb0, SEED:0x37cde, CURSOR:0x37cdf, SCREEN:0x37ce0, NONE:0xffffffff
};
const source = f => withPlace(fs.readFileSync(new URL('../os/' + f, import.meta.url),'utf8')
  .replaceAll('u16','u32').replaceAll('Cascade C12','Cascade C32'),map);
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
const os = checked(compile(write('main.rs',system)));
assert.ok(os.code.length + os.data < map.TABLE);
const names = [...(system + '\n' + shared).matchAll(/^ *(?:pub )?fn (\w+)/gm)].map(m => m[1]);
const lines = [
  ...[...shared.matchAll(/^pub (const \w+: u32 = \w+;)/gm)].map(m => m[1]),
  ...[...shared.matchAll(/^pub (fn (\w+).*?) \{$/gm)].map(m => `   ${m[1]} = ${os.fns[names.lastIndexOf(m[2])]};`)
];
assert.ok(lines.every(l => l.length <= 47));
const library = write('library.rs',lines.map(l => l.padEnd(47) + '\n').join(''));
const place = { ORIGIN:map.PROGRAM, REPORT:map.REPORT, SOURCE:map.SOURCE, OUT:map.PROGRAM,
  MOST:map.PROGRAM_END - map.PROGRAM, LIBRARY:1, PRELUDE:5, HEAP_END:map.PROGRAM_END,
  // The shell clears these tables on every compile. Keep more room for compiler code.
  NAMES:768, TYPES:128, MEMBERS:512, FNS:256, PARAMS:600, BINDS:256, FIXES:160 };
const compiler = checked(compile(build(place).main,build({ORIGIN:map.COMPILER})));
assert.ok(map.COMPILER + compiler.code.length + compiler.data <= map.REPORT);
const program = name => write(name+'.rs',source('programs/'+name+'.rs'));
const files = [program('hello'),library,program('guess'),program('draw'),program('primes'),write('prelude.rs',preludeText(place))];
const image = new Uint32Array(map.COMPILER + compiler.code.length);
image.set(os.code);
image.set(compiler.code,map.COMPILER);
const vm = cpu(image,files.map(f=>fs.readFileSync(f)),262144,true);
vm.run(1e6);
for (const c of 'R HELLO\n') {
  assert.ok(vm.wait >= 0);
  vm.key(c.charCodeAt(0));
  vm.run(2e6);
}
const screen = String.fromCharCode(...vm.m.slice(map.SCREEN,map.SCREEN+800)).replaceAll('\0',' ');
assert.match(screen,/Hello from Rust!/);
assert.ok(vm.wait >= 0);
console.log('C32 shell ran hello on the model');
const out = process.env.C12_OUT || path.join(import.meta.dirname,'os');
fs.mkdirSync(out,{recursive:true});
const hex = a => Array.from(a,w=>w.toString(16)).join(' ');
Object.assign(process.env, {C12_OUT:out,C12_OS:'1',C12_SOURCE:files.join(':'),
  C12_BOOT:write('boot.hex',hex(os.code)+' @'+map.COMPILER.toString(16)+' '+hex(compiler.code))});
await import('./build.mjs');

if (process.argv.includes('--test')) {
  const { tab } = await import('../tests/tab.mjs');
  const b = await tab();
  try {
    await b.goto('file://' + path.resolve(out,'index.html'));
    const keys = ['R','Space','H','E','L','L','O','Enter'];
    await b.evaluate(`(() => {
      const turns = document.querySelectorAll('.turn');
      ${JSON.stringify(keys)}.forEach((key,i) => turns[i].querySelector('summary[aria-label="'+key+'"]').click());
    })()`);
    const start = Date.now();
    for (;;) {
      await new Promise(resolve => setTimeout(resolve,2000));
      const [at,st,pc,cycles,shown] = await b.evaluate(`(() => {
        const css = getComputedStyle(document.querySelector('.cpu'));
        const n = k => +css.getPropertyValue('--'+k);
        const screen = getComputedStyle(document.querySelector('.screen')).counterReset;
        return [n('at'),n('st'),n('pc'),n('mega')*65536+n('cyc'),
          Array.from(screen.matchAll(/s\\d+ (\\d+)/g),m=>+m[1])];
      })()`);
      assert.ok(st !== 1 && Date.now()-start < 600000, `stopped at ${pc} after ${cycles} instructions`);
      if (at === keys.length && st > 3) {
        assert.equal(pc,vm.pc);
        assert.equal(cycles & 65535,vm.cycles);
        assert.deepEqual(shown,Array.from(vm.m.slice(map.SCREEN,map.SCREEN+800)));
        console.log('Chrome matched the shell screen and PC after',cycles,'instructions');
        break;
      }
    }
  } finally { await b.close(); }
}
