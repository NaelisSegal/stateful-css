// Build the page with the operating system on it. With --test, Chrome runs a program in it.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { cpu } from '../tests/processor.mjs';
import { map, os, compiler, files, image } from './os-image.mjs';

const write = (f,data) => { const file = path.join(path.dirname(files[0]),f); fs.writeFileSync(file,data); return file; };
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
