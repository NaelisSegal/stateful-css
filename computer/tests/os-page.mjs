#!/usr/bin/env node
// The operating system on the real page, next to the model. Every key is a click on the key that
// is there to be seen. After each, the registers, all of memory and the screen are compared.
//
//   node computer/tests/os-page.mjs                  every suite
//   node computer/tests/os-page.mjs hello save       some of them
//
// CDP is the address of a headless Chrome, and SHOTS a folder for pictures.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { start, presses, boot, files, codes, SCREEN } from './os-type.mjs';
import { tab } from './tab.mjs';

const { labels } = await import('../c12-clock/machine.mjs');
const folder = process.env.C12_OUT || path.join(import.meta.dirname, '../os'), shown = labels.map((l, i) => l ? i : -1).filter(i => i >= 0);
const UNDO = -1, RESTART = labels.indexOf('Restart'), RESTART_KEY = -2;

function inPage() {
  const cpu = document.querySelector('.cpu'), css = getComputedStyle(cpu), raw = n => css.getPropertyValue('--' + n), G = n => +raw(n);
  const all = 65536; let boot;
  window.T = {
    G, total: () => G('mega') * 65536 + G('cyc'),
    memory() {
      boot ??= Uint16Array.from({ length: all }, (_, i) => +raw('boot' + i));
      const m = boot.slice();
      for (let i = 0; i < all; i += 3) {
        const s = raw('triple' + i / 3); if (!s) continue;
        const a = /^calc\((\d+) \+ 65536 \* (\d+) \+ 4294967296 \* (\d+)\)$/.exec(s); if (!a) throw Error('malformed triple: ' + s);
        m[i] = +a[1]; if (i + 1 < all) m[i + 1] = +a[2]; if (i + 2 < all) m[i + 2] = +a[3];
      }
      let t = ''; for (const w of m) t += String.fromCharCode(w); return btoa(unescape(encodeURIComponent(Array.from(m).join())));
    },
    // the middle of a key, and whether a click there is for the turn that is next
    spot(selector, want) {
      const e = document.querySelector(selector), r = e.getBoundingClientRect(), x = r.x + r.width / 2, y = r.y + r.height / 2;
      const hit = document.elementFromPoint(x, y);
      if (hit?.tagName !== 'SUMMARY') throw Error(`${selector} is covered by ${hit?.className || hit?.tagName}`);
      if (want && hit.ariaLabel !== want) throw Error(`${selector} is ${hit.ariaLabel}`);
      return [x, y];
    },
    async settle(limit) {
      const s = performance.now(); let calm = 0;
      for (;;) {
        await new Promise(requestAnimationFrame);
        calm = G('up') === 1 && G('st') !== 0 && G('do') === 0 && G('undo') === 0 && G('at') === document.querySelectorAll('.keys > details[open]').length ? calm + 1 : 0;
        if (calm > 3) return performance.now() - s;
        if (performance.now() - s > limit) throw Error('did not stop: pc ' + G('pc') + ' count ' + this.total());
      }
    },
  };
}

async function open(file = path.join(folder, 'index.html')) {
  const b = await tab(), g = { b, taken: [], ms: 0, instructions: 0 };
  const ev = async e => b.evaluate(e);
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1000, height: 1000, deviceScaleFactor: 1, mobile: false });
  await b.goto('file://' + file);
  await ev(`(${inPage})()`);
  g.ev = ev;
  g.model = start();
  g.total = g.model.go() + 0;
  g.settle = async (limit = 600000) => { g.ms += await ev(`T.settle(${limit})`); };
  g.same = async what => {
    const v = g.model, m = atob(await ev('T.memory()')).split(',').map(Number), wrong = [];
    for (let i = 0; i < 65536; i++) if (m[i] !== v.m[i] && wrong.push(`${i.toString(16)} is ${m[i]}, not ${v.m[i]}`) > 4) break;
    const r = await ev(`[...Array(16).keys()].map(i => T.G('r' + i))`), [pc, st] = await ev(`[T.G('pc'), T.G('st')]`);
    if (String(r) !== String([...v.r])) wrong.push(`registers ${r}, not ${[...v.r]}`);
    if (pc !== v.pc) wrong.push(`pc ${pc}, not ${v.pc}`);
    if (st !== (v.wait >= 0 ? 4 + v.wait : 1)) wrong.push('status ' + st);
    // the numbers behind the characters that are drawn
    const cells = (await ev(`getComputedStyle(document.querySelector('.screen')).counterReset`)).split(' ').filter((_, i) => i & 1).map(Number);
    if (String(cells) !== String([...v.m.slice(SCREEN.at, SCREEN.at + 800)])) wrong.push('the screen is different');
    assert.ok(!wrong.length, `after ${what}: ${wrong.join('; ')}`);
  };
  g.click = async i => {
    const [x, y] = await ev(i === UNDO ? `T.spot('.rewind')` : `T.spot('.key${i + 1}', ${JSON.stringify(labels[i])})`);
    for (const type of ['mousePressed', 'mouseReleased']) await b.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
  };
  g.key = async c => {
    const i = codes.findIndex((x, i) => x === c && labels[i]);
    await g.click(i); g.taken.push(c); await g.settle(); g.model.key(c); g.instructions += g.model.go();
  };
  g.type = async (text, each = true) => { for (const c of presses(text)) { await g.key(c); if (each) await g.same(`${JSON.stringify(text)}, at ${c}`); } await g.same(JSON.stringify(text)); };
  g.replay = () => { g.model = start(); for (const c of g.taken) { if (c === RESTART_KEY) g.model.restart(); else g.model.key(c); g.model.go(); } };
  g.restart = async () => { await g.click(RESTART); g.taken.push(RESTART_KEY); await g.settle(); g.model.restart(); g.instructions += g.model.go(); await g.same('Restart'); };
  g.undo = async () => { await g.click(UNDO); g.taken.pop(); await g.settle(); g.replay(); await g.same('Undo'); };
  g.shot = async name => { if (process.env.SHOTS) fs.writeFileSync(path.join(process.env.SHOTS, name + '.png'), Buffer.from((await b.send('Page.captureScreenshot', { format: 'png' })).data, 'base64')); };
  await g.settle();
  return g;
}

const suites = {
  async start(g) { await g.same('the start'); await g.shot('start'); await g.type('help\nlist\n'); },
  async hello(g) {
    await g.type('run hello\n', false); assert.match(g.model.screen(), /Hello from Rust!\n1 4 9/); await g.shot('hello');
    await g.type('r hello\n', false);                       // it is still there, so this is quick
  },
  async edit(g) {
    await g.type('edit new\n{Down}{Down}{Down}{Right}{Right}{Right}{Right}number(6 * 7))\nput(\'!\');{Up}{Right}{Right}{Right}{Right}{Right}{Back};', true); await g.shot('edit');
    await g.type('{Esc}run new\n', false); assert.match(g.model.screen(), /\n42!\n>/); await g.shot('new');
  },
  async error(g) { await g.type('e bad\n{Down}{Down}{Down}{Right}{Right}{Right}{Right}let a = 1u16;\na = 2;{Esc}r bad\n', false); assert.match(g.model.screen(), /Line 5: This isn't mut/); await g.shot('error'); },
  async undo(g) {
    await g.type('list', true); await g.undo(); await g.undo(); await g.type('s\n', true); await g.undo();
    await g.type('st\n'); assert.match(g.model.screen(), /letters free/);
  },
  async draw(g) { await g.type('r draw\n', false); await g.type('{Right}{Right}{Down}{Down}{Down}{Left} {Left} {Left}{Up}{Esc}'); await g.shot('draw'); },
  // Restart in the middle of an edit keeps the files, and the changes made so far.
  async restart(g) {
    assert.equal(await g.ev(`getComputedStyle(document.querySelector('.unsupported')).display`), 'none', 'the notice for old browsers shows');
    await g.type('e kept\n{Down}{Down}{Down}{Right}{Right}{Right}{Right}abc', false);
    await g.restart();
    assert.match(g.model.screen(), /Your files are still here/);
    await g.type('e kept\n', false); assert.match(g.model.screen(), /^use os::\*;\n\nfn main\(\) \{\n {4}abc/);
    await g.shot('restart');
  },
  // Save the page as a browser does, and open the copy. It plays the clicks again.
  async save(g) {
    await g.type('e note\nkeep this{Esc}', false);
    const file = path.join(folder, 'saved-test.html');
    fs.writeFileSync(file, '<!doctype html>' + await g.ev(`document.documentElement.outerHTML`));
    const again = await open(file);
    try { again.model = g.model; again.taken = g.taken; await again.same('opening it again'); await again.type('r n\n', false); } finally { fs.rmSync(file); await again.b.close(); }
  },
};
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(suites)) {
  const g = await open();
  try { await suites[name](g); console.log(`${name}: ok, ${g.taken.length} keys, ${g.instructions} instructions, ${(g.ms / 1000).toFixed(1)} s, ${Math.round(g.instructions / g.ms * 1000)} a second`); } finally { await g.b.close(); }
}
