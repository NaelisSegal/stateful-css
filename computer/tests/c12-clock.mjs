// Plays the clocked C12 in headless Chrome and compares it with the JavaScript processor
// (c12.mjs) on every frame: all 4,096 words, 16 registers, PC, instruction count, text length
// and memory window. The page has no script; this one only clicks keys and reads values.
//
//   node computer/tests/c12-clock.mjs                  every suite
//   node computer/tests/c12-clock.mjs demo undo        some of them
import path from 'node:path';
import { launch } from '../../database/tools/cdp.mjs';
import { cpu } from './c12.mjs';
import { firmware, demo, chars, TURNS } from '../c12-clock/machine.mjs';

const page = 'file://' + path.resolve(import.meta.dirname, '../c12-clock/index.html');
const rom = firmware.join(' ').split(/\s+/).map(x => parseInt(x, 16));
const sleep = ms => new Promise(r => setTimeout(r, ms));

// ---- in the page ----
function inPage(cpu, rom, demo, chars, keys) {
  const el = document.querySelector('.cpu'), turns = [...document.querySelectorAll('.turn')];
  const css = getComputedStyle(el), G = n => +css.getPropertyValue('--' + n);
  const T = window.T = { v: cpu(rom, demo), keys, taken: 0, bad: [], frames: 0, steps: 0, last: -1, fixture: null };
  const total = () => G('mega') * 65536 + G('cyc');
  T.reset = () => { T.v = cpu(rom, demo); if (T.fixture) T.v.m.set(T.fixture); T.taken = 0; T.base = 0; T.done = 0; T.mode = 0; T.running = false; };
  T.one = () => { const op = T.v.m[T.v.pc]; T.v.run(1); T.done++; if (op === 2 || T.mode === 2) T.running = false; };
  T.reset();
  // one click on the reference processor
  T.take = k => {
    const v = T.v;
    if (k === 1 || k === 2) { T.mode = k; T.running = !v.halt; return; }
    if (k === 6 || k === 7) { v.window = (v.window + (k === 6 ? 255 : 1)) % 256; return; }
    if (k === 4) v.len = 0;
    if (k === 5 && v.len) v.len--;
    if (k >= 8 && v.len === 1024) return;                   // the text is full: nothing happens
    if (k >= 8) v.m[1024 + v.len++] = chars.charCodeAt(k - 8);
    v.restart(); T.done = 0; T.running = false;
  };
  T.compare = () => {
    const at = G('at');
    if (!G('up')) return;                                   // starting: memory is being loaded
    if (at < T.taken || (T.taken && total() < T.done && !T.keys.slice(T.taken, at).some(k => k > 2 && k !== 6 && k !== 7))) T.reset();   // a click was taken back
    const v = T.v;
    while (T.taken < at) {
      // The page takes a key only when the machine has stopped. If a whole run fell between
      // two looks, the model has to finish it first.
      while (T.running && !v.halt) T.one();
      T.take(T.keys[T.taken++]);
    }
    const n = total();
    while (T.done < n && !v.halt) T.one();
    const want = { pc: v.pc, len: v.len, window: v.window, halt: +v.halt };
    const got = { pc: G('pc'), len: G('len'), window: G('window'), halt: +(G('st') === 1) };
    const wrong = [];
    if (T.done !== n) wrong.push(`count page ${n} model ${T.done}`);
    for (const k in want) if (want[k] !== got[k]) wrong.push(`${k} page ${got[k]} model ${want[k]}`);
    v.r.forEach((x, i) => { if (G('r' + i) !== x) wrong.push(`r${i} page ${G('r' + i)} model ${x}`); });
    let m = 0;
    v.m.forEach((x, i) => { const y = G('m' + i); if (y !== x && m++ < 4) wrong.push(`m${i} page ${y} model ${x}`); });
    T.checks = (T.checks || 0) + 1;
    if (wrong.length && T.bad.length < 5) T.bad.push(`turn ${at} instruction ${n}: ${wrong.join(', ')}`);
  };
  // every frame while the tab is drawing
  T.watch = true;
  const f = () => { T.frames++; if (T.watch) T.compare(); requestAnimationFrame(f); };
  requestAnimationFrame(f);
  T.idle = () => G('up') === 1 && G('st') !== 0 && G('at') === T.keys.length && G('do') === 0 && G('undo') === 0;
  T.settle = (limit = 60000) => new Promise((ok, no) => {
    const s = performance.now(); let calm = 0;
    const g = () => { calm = T.idle() ? calm + 1 : 0; if (calm > 3) ok(Math.round(performance.now() - s)); else if (performance.now() - s > limit) no(Error('did not stop: pc ' + G('pc') + ' count ' + total())); else requestAnimationFrame(g); };
    requestAnimationFrame(g);
  });
  // click what a person could click: the visible key
  T.press = k => {
    if (k) {
      const d = turns[T.keys.length].querySelectorAll(':scope > .keys > details')[k - 1];
      if (!d.checkVisibility()) throw Error(`key ${k} of turn ${T.keys.length + 1} is hidden`);
      d.firstChild.click(); T.keys.push(k);
    } else {
      const d = turns[T.keys.length - 1].querySelector(':scope > .keys > details[open]');
      if (!d.checkVisibility()) throw Error('Undo is hidden');
      d.firstChild.click(); T.keys.pop();
    }
  };
  T.G = G; T.total = total;
}

// ---- suites ----
const RUN = 1, STEP = 2, RESTART = 3, CLEAR = 4, BACK = 5, PREV = 6, NEXT = 7, UNDO = 0;
const key = c => chars.indexOf(c) + 8;
const words = s => s.trim().split(/\s+/).map(x => parseInt(x, 16));
const suites = {
  async demo(g) {
    await g.press(RUN); g.want('assembled', await g.get('pc'), 0x45);
    await g.press(RUN); g.want('sum', await g.get('m4095'), 55);
  },
  async step(g) {
    for (let i = 0; i < 30; i++) await g.press(STEP);
    g.want('thirty steps', await g.ev('T.total()'), 30);
    await g.press(RUN); g.want('assembled', await g.get('pc'), 0x45);
  },
  async edit(g) {
    await g.press(CLEAR); await g.type('LI 1 29'); await g.press(BACK); await g.type('A\nLA FFF\nST 1D0');
    await g.press(RUN); await g.press(RUN); g.want('typed program', await g.get('m4095'), 42);
    await g.press(CLEAR); await g.type('JP @X'); await g.press(RUN); g.want('unknown label', await g.get('pc'), 0xd3);
    await g.press(PREV); await g.press(NEXT); await g.press(RESTART); g.want('restarted', await g.get('pc'), 0);
  },
  // keys pressed faster than the machine takes them wait their turn
  async queue(g) {
    for (const k of [RUN, RUN, CLEAR, ...[...'LI 1 2A\nLA FFF\nST 1D0\nHL'].map(key), RUN, RUN]) await g.click(k);
    await g.settle(); g.want('after the queue', await g.get('m4095'), 42);
  },
  async undo(g) {
    await g.press(RUN); await g.press(RUN); g.want('sum', await g.get('m4095'), 55);
    await g.press(UNDO); g.want('before the run', await g.get('m4095'), 0); g.want('back at', await g.get('pc'), 0x45);
    await g.press(RUN); g.want('again', await g.get('m4095'), 55);
    for (let i = 0; i < 2; i++) await g.press(UNDO);
    g.want('start', await g.ev('T.total()'), 0);
  },
  // saving the live HTML and opening the copy gives the same machine
  async save(g) {
    await g.press(RUN); await g.press(RUN); await g.press(PREV); await g.type('A');
    const all = `[...Array(4096)].map((_, i) => T.G('m' + i)).join() + '|' + ['pc','cyc','len','window','at','st'].map(T.G).join()`;
    const before = await g.ev(all);
    await g.reopen(await g.ev(`'<!doctype html>' + document.documentElement.outerHTML`));
    await g.settle();
    g.want('reopened copy', await g.ev(all) === before, true);
  },
  isa: { rom: words(`11FF 21FE 12F0 2201 0131 0232 0141 0342 0151 0452 0161 0562 0171 0672 0981 1904 01A1 07A9 01B1 08B9 01C1 0CC1 9D10 AE10
    0002 83A1 9412 A512 0002 0000 0000 0000 F03F 1140 1240 53D0 52D0 44D0 6DD1 32FF C2FA 0002 F031 1102 51D0 43D0 0BD0 0002
    D034 0001 0003 0000 F036 0AD0 0001`),
    async play(g) {
      await g.press(RUN); g.want('signed', await g.get('r3'), 0); await g.press(RUN); await g.press(RUN);
      for (let i = 0; i < 64; i += 9) g.want('page ' + i, await g.get('m' + (64 * i + 63)), 64 - i);
      while (await g.get('st') !== 1) await g.press(RUN);
      g.want('halt', await g.get('pc'), 55);
    } },
  // a loop that rewrites the instruction it is about to run, within one step
  selfmod: { rom: words(`F006 1210 41D0 3101 51D0 0000 1300 3201 1464 2400 7524 C5F7 0001`), async play(g) { await g.press(RUN); g.want('halted', await g.get('st'), 1); } },
  // more stores than one step can hold, to more lines than it can hold, and back over them
  stores: { rom: words(`F900 1160 51D0 51DF 3D07 31FF C1FB 1260 43D0 53D9 3DF9 32FF C2FB 0001`), async play(g) { await g.press(RUN); g.want('stopped', await g.get('st'), 1); } },
  async factorial(g) {
    const { readFileSync } = await import('node:fs');
    await g.press(CLEAR); await g.type(readFileSync(new URL('../c12-clock/factorial.asm', import.meta.url), 'utf8').trim());
    await g.press(RUN); await g.press(RUN); g.want('6!', await g.get('m4095'), 720); g.want('stack', await g.get('r14'), 0xf00);
  },
  // a WAIT in the last place of a register block, and in the last place of a step
  boundary: { rom: [...Array(15).fill(0x3101), 2, ...Array(127).fill(0x3101), 2, 0x3101, 1], async play(g) {
    await g.press(RUN); g.want('first wait', await g.get('pc'), 16);
    await g.press(RUN); g.want('second wait', await g.get('pc'), 144);
    await g.press(RUN); g.want('halt', await g.get('st'), 1); g.want('r1', await g.get('r1'), 1024 + 143);
  } },
  // a tab the browser freezes in the middle of a run carries on where it was
  async freeze(g) {
    await g.click(RUN);
    for (let i = 0; i < 4; i++) { await g.b.send('Page.setWebLifecycleState', { state: 'frozen' }); await sleep(150); await g.b.send('Page.setWebLifecycleState', { state: 'active' }); await g.b.send('Emulation.setFocusEmulationEnabled', { enabled: true }); await sleep(60); if (i < 3) await g.b.send('Emulation.setFocusEmulationEnabled', { enabled: false }); }
    await g.settle(); await g.press(RUN); g.want('sum', await g.get('m4095'), 55);
  },
  // the last turn works, no key is offered after it, and Undo leads back
  async full(g) {
    await g.press(RUN); await g.press(RUN);
    while (g.keys.length < TURNS) await g.click(NEXT);
    let s = performance.now(); await g.settle(); console.log(`   ${TURNS} turns taken, ${Math.round(performance.now() - s)} ms after the last click`);
    g.want('keys offered', await g.ev(`[...document.querySelectorAll('.keys>details:not([open])')].filter(d => d.checkVisibility()).length`), 0);
    s = performance.now(); await g.press(UNDO); console.log(`   Undo from the last turn: ${Math.round(performance.now() - s)} ms`);
    g.want('taken', await g.get('at'), TURNS - 1); await g.press(PREV); g.want('sum', await g.get('m4095'), 55);
  },
  // Only when named: an endless program, C12_LONG instructions of it (default a million).
  // Random numbers, loads and stores over half of memory, multiply, divide and calls.
  long: { named: true, rom: words(`112D 21B5 1400 1507 0121 0725 0612 1509 0121 0825 0612 1508 0121 0725 0612 1600 2604 0131 0536
    4730 8871 6884 5830 4931 9A89 AB19 644A 064B E01E D003 3401 0003`), async play(g) {
    const goal = +(process.env.C12_LONG || 1e6);
    await g.ev('T.watch = false'); await g.click(RUN);
    let n = 0, t = performance.now(), slow = Infinity, fast = 0;
    for (let i = 1; n < goal; i++) {
      await sleep(10000);
      const [now, bad] = await g.ev(`new Promise(r => requestAnimationFrame(() => { T.compare(); r([T.total(), T.bad.length]); }))`);
      const s = performance.now(), rate = Math.round((now - n) / (s - t) * 1000); n = now; t = s;
      if (i > 1) { slow = Math.min(slow, rate); fast = Math.max(fast, rate); }
      if (i % 6 === 1) console.log(`   ${n} instructions, ${rate} a second, ${bad ? 'WRONG' : 'all equal'}`);
      if (bad) return;
      if (!rate) { g.wrong.push('stopped at ' + n); return; }
    }
    console.log(`   slowest 10 s: ${slow} a second, fastest: ${fast}`);
    await g.press(UNDO); g.want('Undo stops it', await g.ev('T.total()'), 0);
  } },
  async resize(g) {
    await g.click(RUN);
    for (const [w, h, d] of [[700, 600, 1], [1280, 900, 2], [390, 800, 3], [1280, 900, 1]]) {
      await g.b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: d, mobile: false }); await sleep(120);
    }
    for (const z of [0.25, 0.9, 1.1, 1.25, 3, 1]) { await g.ev(`document.documentElement.style.zoom = ${z}`); await sleep(60); }
    await g.settle(); await g.press(RUN); g.want('sum', await g.get('m4095'), 55);
  },
};

async function open(suite) {
  const b = await launch();
  const g = { b, keys: [], wrong: [], ev: x => Promise.race([b.evaluate(x), sleep(90000).then(() => { throw Error('the page drew nothing for 90 s'); })]) };
  const start = async url => {
    await b.goto(url);
    if (suite.rom) await g.ev(`${JSON.stringify(suite.rom)}.forEach((w, i) => document.documentElement.style.setProperty('--boot' + i, w))`);
    await g.ev(`(${inPage})(${cpu}, ${JSON.stringify(rom)}, ${JSON.stringify(demo)}, ${JSON.stringify(chars)}, ${JSON.stringify(g.keys)})`);
    if (suite.rom) { await g.ev(`document.querySelector('.tape').style.display = 'none'`); await sleep(80);
      await g.ev(`T.fixture = ${JSON.stringify(suite.rom)}; T.reset(); document.querySelector('.tape').style.display = ''`); }
  };
  await start(page); await sleep(300);
  Object.assign(g, {
    settle: () => g.ev('T.settle()'),
    async click(k) { await g.ev(`T.press(${k})`); k ? g.keys.push(k) : g.keys.pop(); },
    async press(k) { await g.click(k); return g.settle(); },
    async type(s) { for (const c of s) await g.click(key(c)); await g.settle(); },
    get: n => g.ev(`T.G(${JSON.stringify(n)})`),
    want(what, got, want) { if (got !== want) g.wrong.push(`${what}: page ${got}, expected ${want}`); },
    async reopen(html) {
      const { writeFileSync, rmSync } = await import('node:fs');
      const f = path.resolve(import.meta.dirname, '../c12-clock/saved-copy.test.html');
      writeFileSync(f, html); try { await start('file://' + f); await sleep(500); } finally { rmSync(f); }
    },
  });
  return g;
}

if (process.argv[1] === import.meta.filename) {
  let failed = 0;
  for (const name of process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(suites).filter(n => !suites[n].named)) {
    const suite = suites[name]; if (!suite) throw Error('no suite ' + name);
    const g = await open(suite), s = performance.now();
    try { await (suite.play ?? suite)(g); } catch (e) { g.wrong.push(String(e.message || e).slice(0, 300)); }
    const T = await g.ev(`({ bad: T.bad, checks: T.checks, scripts: document.scripts.length, n: T.total() })`);
    const wrong = [...g.wrong, ...T.bad]; if (T.scripts) wrong.push('the page has a script');
    console.log(`${name}: ${wrong.length ? 'FAILED' : 'ok'}, ${g.keys.length} turns, ${T.n} instructions, ${T.checks} full comparisons, ${((performance.now() - s) / 1000).toFixed(1)} s`);
    for (const w of wrong) console.log('   ' + w);
    failed += wrong.length ? 1 : 0;
    await g.b.close();
  }
  process.exit(failed ? 1 : 0);
}
