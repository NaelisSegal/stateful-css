// Plays the clocked C12 in headless Chrome and compares it with the JavaScript processor
// (processor.mjs): registers, PC, counts, faults, text length and memory window on every frame,
// and all 65,536 words and the text whenever it stops and every quarter of a second between.
// The page has no script; this one only clicks keys and reads values.
//
//   node computer/tests/c12-clock.mjs                  every suite
//   node computer/tests/c12-clock.mjs demo undo        some of them
//
// A page built somewhere else with C12_OUT is tested by giving the same C12_OUT here.
import path from 'node:path';
import { tab } from './tab.mjs';
import { cpu } from './processor.mjs';
import { assemble } from '../c12-clock/seed.mjs';
import { boot as rom, files, chars, codes, TURNS, WORDS, PAGE } from '../c12-clock/machine.mjs';

const page = 'file://' + path.resolve(process.env.C12_OUT || path.join(import.meta.dirname, '../c12-clock'), 'index.html');
const sleep = ms => new Promise(r => setTimeout(r, ms));

// ---- in the page ----
function inPage(cpu, rom, files, chars, keys, words, codes) {
  const el = document.querySelector('.cpu'), turns = [...document.querySelectorAll('.turn')];
  const css = getComputedStyle(el), raw = n => css.getPropertyValue('--' + n);
  // Decode the actual keyframe tokens independently of the CSS lookup circuit.
  const all = words + 1026;                                 // with the lines that hold typed characters
  let boot;
  const memory = () => {
    boot ??= Uint16Array.from({length: all}, (_, i) => +raw('boot' + i));
    const m = boot.slice();
    for (let i = 0; i < all; i += 3) {
      const s = raw('triple' + i / 3);
      if (!s) continue;
      const a = /^calc\((\d+) \+ 65536 \* (\d+) \+ 4294967296 \* (\d+)\)$/.exec(s);
      if (!a) throw Error('malformed triple at ' + i + ': ' + s);
      m[i] = +a[1]; m[i + 1] = +a[2]; m[i + 2] = +a[3];
    }
    return m;
  };
  const G = n => /^m\d+$/.test(n) ? memory()[+n.slice(1)] : +raw(n);
  const T = window.T = { memory, keys, taken: 0, bad: [], frames: 0, steps: 0, last: -1, fixture: null };
  const total = () => G('mega') * 65536 + G('cyc');
  T.reset = () => { T.v = cpu(rom, files, words); if (T.fixture) T.v.m.set(T.fixture); T.taken = 0; T.base = 0; T.done = 0; T.mode = 0; T.running = false; };
  T.one = () => { const op = T.v.op ?? T.v.m[T.v.pc]; T.v.run(1); if (!T.v.fault) T.done++; if (op === 2 || T.mode === 2 || T.v.wait >= 0) T.running = false; };
  T.reset();
  // one click on the reference processor
  T.take = k => {
    const v = T.v;
    if (v.wait >= 0 && k !== 3) { if (k < 3) T.mode = k; else { v.key(codes[k - 1]); T.running = T.mode !== 2; } return; }
    if (k === 1 || k === 2) { T.mode = k; T.running = !v.halt; return; }
    const delta = { 6: -1, 7: 1, 48: -256, 49: 256 }[k];
    if (delta) { v.window = (v.window + delta + words / 16) % (words / 16); return; }
    const text = v.text[0];
    if (k === 4) text.length = 0;
    if (k === 5) text.pop();
    if (k >= 8) text.push(chars.charCodeAt(k - 8));
    v.restart(); T.done = 0; T.running = false;
  };
  T.compare = () => {
    const at = G('at');
    if (!G('up')) return;                                   // starting: memory is being loaded
    if (at < T.taken || (T.taken && total() < T.done && !T.keys.slice(T.taken, at).some(k => k > 2 && k !== 6 && k !== 7 && k < 48))) T.reset();   // a click was taken back
    const v = T.v;
    while (T.taken < at) {
      // The page takes a key only when the machine has stopped. If a whole run fell between
      // two looks, the model has to finish it first.
      while (T.running && !v.halt) T.one();
      T.take(T.keys[T.taken++]);
    }
    const n = total();
    while (T.done < n && !v.halt) T.one();
    if (G('flt') && !v.halt) T.one();
    if (G('cpy')) v.copy(G('done'));                        // part of the way through a block copy
    const want = { pc: v.pc, len: v.text[0].length, window: v.window, halt: +v.halt, flt: v.fault, tf: v.file, wait: v.wait };
    const got = { pc: G('pc'), len: G('len'), window: G('window'), halt: +(G('st') === 1), flt: G('flt'), tf: G('tf'), wait: Math.max(-1, G('st') - 4) };
    const wrong = [];
    if (T.done !== n) wrong.push(`count page ${n} model ${T.done}`);
    for (const k in want) if (want[k] !== got[k]) wrong.push(`${k} page ${got[k]} model ${want[k]}`);
    v.r.forEach((x, i) => { if (G('r' + i) !== x) wrong.push(`r${i} page ${G('r' + i)} model ${x}`); });
    const now = performance.now(), full = G('st') !== 0 || now - (T.looked ?? 0) > 250;
    const key = [at, n, G('done'), G('cpy')].join();
    if (full && T.seen !== key) {
    let m = 0;
    const actual = memory(), keep = G('keep');
    T.checks = (T.checks || 0) + 1; T.looked = performance.now(); T.seen = key;
    v.text[0].forEach((x, i) => { const y = i < keep ? files[0][i] : actual[words + i - keep]; if (y !== x && m++ < 4) wrong.push(`text ${i} page ${y} model ${x}`); });
    v.m.forEach((x, i) => { const y = actual[i]; if (y !== x && m++ < 4) wrong.push(`m${i} page ${y} model ${x}`); });
    const panel = getComputedStyle(document.querySelector('.mem')).counterReset.split(' ');
    for (let i = 0; i < 16; i++) {
      const at = v.window * 16 + i;
      if (+panel[2 * i + 1] !== v.m[at]) { wrong.push('memory panel at ' + at); break; }
    }
    }
    if (wrong.length && T.bad.length < 5) T.bad.push(`turn ${at} instruction ${n}: ${wrong.join(', ')}`);
  };
  // every frame while the tab is drawing
  T.watch = true;
  const f = () => {
    T.frames++;
    try { if (T.watch) T.compare(); }
    catch (error) { T.watch = false; T.bad.push(String(error)); }
    requestAnimationFrame(f);
  };
  requestAnimationFrame(f);
  T.idle = () => G('up') === 1 && G('st') !== 0 && G('at') === T.keys.length && G('do') === 0 && G('undo') === 0;
  T.settle = (limit = 180000) => new Promise((ok, no) => {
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
  T.G = G; T.total = total; T.forget = () => { boot = undefined; T.seen = ''; };
}

// ---- suites ----
const RUN = 1, STEP = 2, RESTART = 3, CLEAR = 4, BACK = 5, PREV = 6, NEXT = 7, UNDO = 0;
const key = c => chars.indexOf(c) + 8;
const words = s => s.trim().split(/\s+/).map(x => parseInt(x, 16));
const asm = s => assemble('AT 0000\n' + s);
const READY = rom.indexOf(2) + 1;
// a program whose words are at 0 in place of the assembler
const suites = {
  async demo(g) {
    await g.press(RUN); g.want('assembled', await g.get('pc'), READY); g.want('message', await g.says('status'), 'Assembled · press Run to run it');
    await g.press(RUN); g.want('sum', await g.get('m65535'), 55);
  },
  async step(g) {
    for (let i = 0; i < 12; i++) await g.press(STEP);
    g.want('twelve steps', await g.ev('T.total()'), 12);
    await g.press(RUN); g.want('assembled', await g.get('pc'), READY);
  },
  async edit(g) {
    await g.press(BACK); await g.press(BACK); await g.type('HL');    // the old text, with a new end
    await g.press(CLEAR); await g.type('LI 1 29'); await g.press(BACK); await g.type('A\nLW D FFFF\nST 1D0');
    await g.press(RUN); await g.press(RUN); g.want('typed program', await g.get('m65535'), 42);
    await g.press(CLEAR); await g.type('JP @X'); await g.press(RUN); g.want('message', await g.says('status'), 'Unknown label · line ');
    await g.press(PREV); await g.press(NEXT); await g.press(RESTART); g.want('restarted', await g.get('pc'), 0);
  },
  // keys pressed faster than the machine takes them wait their turn
  async queue(g) {
    for (const k of [RUN, RUN, CLEAR, ...[...'LI 1 2A\nLW D FFFF\nST 1D0\nHL'].map(key), RUN, RUN]) await g.click(k);
    await g.settle(); g.want('after the queue', await g.get('m65535'), 42);
  },
  async undo(g) {
    await g.press(RUN); await g.press(RUN); g.want('sum', await g.get('m65535'), 55);
    await g.press(UNDO); g.want('before the run', await g.get('m65535'), 0); g.want('back at', await g.get('pc'), READY);
    await g.press(RUN); g.want('again', await g.get('m65535'), 55);
    for (let i = 0; i < 2; i++) await g.press(UNDO);
    g.want('start', await g.ev('T.total()'), 0);
  },
  async panel(g) {
    // Wrap around to F800, cross a tape page and check the click targets after scrolling.
    await g.press(48); g.want('previous bank', await g.get('window'), 0xf80);
    await g.press(49); g.want('next bank', await g.get('window'), 0x80);
    for (let i = 0; i < 24; i++) await g.click(NEXT);
    await g.settle();
    for (const [width, height] of [[1280, 900], [390, 800]]) {
      await g.b.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
      const errors = await g.ev(`(async () => {
        const errors = [];
        for (const section of ['.left', '.right']) {
          document.querySelector(section).scrollIntoView({block:'center'});
          await new Promise(requestAnimationFrame);
          for (const key of document.querySelectorAll(section + ' b')) {
            const { x, y, width, height } = key.getBoundingClientRect();
            const target = document.elementFromPoint(x + width / 2, y + height / 2);
            const expected = key.className === 'rewind' ? '--rewind' : '--' + key.className;
            if (!target?.matches('summary.key') || getComputedStyle(target).positionAnchor !== expected)
              errors.push(key.textContent);
          }
        }
        for (const name of ['source','mem','regs','status','stats','size','addr','left-over','value']) {
          const node = document.querySelector('.' + name);
          const anchor = [...document.querySelectorAll('.slot')].find(s => getComputedStyle(s).anchorName === getComputedStyle(node).positionAnchor);
          const box = node.getBoundingClientRect(), slot = anchor.getBoundingClientRect();
          if (['x','y','width','height'].some(k => Math.abs(box[k] - slot[k]) > 1) ||
              node.scrollWidth > node.clientWidth + 1) errors.push(name);
        }
        return errors;
      })()`);
      g.want('misplaced controls at ' + width, errors.join(), '');
    }
  },
  // saving the live HTML and opening the copy gives the same machine
  async save(g) {
    await g.press(RUN); await g.press(RUN); await g.press(48); await g.type('A'); await g.press(STEP);
    const all = `T.memory().join() + '|' + ['pc','cyc','mega','len','window','at','st',...Array.from({length:16},(_,i)=>'r'+i)].map(T.G).join()`;
    const before = await g.ev(all);
    await g.reopen(await g.ev(`'<!doctype html>' + document.documentElement.outerHTML`));
    await g.settle();
    g.want('reopened copy', await g.ev(all) === before, true);
  },
  // A program that waits for keys: each goes to its register, and edits nothing. Then a text in
  // memory, with one of its letters stored in the same step that reads it.
  keys: { rom: asm(`LW 1 4000\nLW 2 0102\nKY 3\nKY E\nKY F\nKY 0\nMV 40\nLI 0 00\nLI E 41\nSTE11\nLI E 01\nSTE10\nTF 1\nSTE14\nLN 5\nTX 60\nLI 7 03\nTX 87\nLW E FFFF\nKY 9\nBN 92 @A\n:A\nHL`), async play(g) {
    await g.press(RUN); g.want('waits', [await g.get('st'), await g.says('status')].join(), '7,Waiting for a key');
    const len = await g.get('len');
    await g.press(RUN); g.want('still', await g.get('st'), 7);
    for (const [k, r, code] of [[key('Q'), 3, 81], [NEXT, 14, 18], [BACK, 15, 8], [CLEAR, 0, 12]]) { await g.press(k); if (r) g.want('key', await g.get('r' + r), code); }
    g.want('then', [await g.get('r4'), await g.get('r5'), await g.get('r6'), await g.get('r8'), await g.get('len')].join(), [12, 1, 65, 1, len].join());
    await g.press(UNDO); g.want('before', await g.get('st'), 4); await g.press(key(' ')); g.want('another key', await g.get('r4'), 32);
    await g.press(STEP); await g.press(key('\n')); g.want('a step', [await g.get('st'), await g.get('r9')].join(), '2,10');
    await g.press(RUN); g.want('end', await g.get('st'), 1); await g.press(RESTART); await g.press(RUN); await g.press(RESTART); g.want('restarted', await g.get('st'), 3);
  } },
  // the arithmetic, at the edges, then each compare-and-jump both ways
  isa: { rom: asm(`LW 1 FEFF\nLW 2 01F0\nSL 31\nSL 32\nEQ 41\nAN 42\nOR 51\nXR 52\nMV 61\nSH 62\nSR 71\nNT 81\nEQ 91\nAD A12\nSU B12
    MU C12\nDV D12\nMD F12\nDV 010\nAW 2 12 0012\nWT\nLW 1 FFFF\nLI 2 05\nMV 32\nBE 23 @A\nHL\n:A\nBE 12 @Z\nBN 12 @B\nHL\n:B\nBN 23 @Z\nBL 21 @C\nHL\n:C\nBL 12 @Z
    BL 23 @Z\nBA 12 @D\nHL\n:D\nBA 23 @E\nHL\n:E\nBA 21 @Z\nIE 2 05 @F\nHL\n:F\nIE 1 7F @Z\nIN 1 7F @G\nHL\n:G\nIN 2 05 @Z\nJZ 2 @Z\nNZ 2 @H\nHL\n:H
    WT\nLW 4 @I\nJR 4\nHL\n:I\nLW 4 @J\nCR 4\nCX @K\nJX @L\n:J\nRT\n:K\nRT\n:L\nLI 5 77\n:Z\nHL`), async play(g) {
      await g.press(RUN); g.want('signed', await g.get('r3'), 1); g.want('three added', await g.get('r2'), 0x0101); await g.press(RUN);
      g.want('every jump', await g.get('st'), 2); await g.press(RUN); g.want('the end', await g.get('r5'), 0x77);
    } },
  // PUSH and POP, with register E also used as an ordinary register, and locals in a frame
  stack: { rom: asm(`LI 1 06\nPU E\nPO 5\nPU 1\nPU 1\nPO 6\nCL @F\nPO 7\nMV 8E\nLW E F000\nPU 1\nPO E\nMV 9E\nLI E 00\nAW E E0 F000\nLD AE0\nAI E 01\nMV BE\nMV E8\nHL
    :F\nPU F\nAI E FD\nST 1E2\nNZ 1 @G\nLI 2 01\nJP @H\n:G\nAI 1 FF\nCL @F\nLD 1E2\nMU 221\n:H\nAI E 03\nPO F\nRT`), async play(g) {
      await g.press(RUN); g.want('6!', await g.get('r2'), 720);
      for (const [r, x] of [[5, 65535], [6, 6], [7, 6], [8, 65535], [9, 6], [11, 0xf001], [14, 65535]]) g.want('r' + r, await g.get('r' + r), x);
    } },
  // Copies of many sizes and places: up and down, over themselves, part lines, to the very end.
  // A table at 0200 holds from, to, count and which kind.
  copy: { rom: (() => {
    const jobs = [[0, 0x8000, 57, 0], [0x8000, 0x8001, 300, 0], [0x8001, 0x8000, 300, 0], [0x7fff, 0x8064, 333, 0], [0x8064, 0x8002, 200, 0], [5, 0xfffd, 3, 0], [9, 0x9000, 0, 0],
      [0, 0xa001, 20, 1], [3, 0xa000, 1, 1], [0x200, 0x9004, 96, 0], [0x200, 0x9100, 97, 0], [0x9100, 0x9100, 97, 0], [0xff00, 0xfe01, 255, 0]];
    const p = asm(`LW 9 0200\n:A\nLD 190\nLD 291\nLD 392\nLD 493\nJZ 1 @B\n:B\nNZ 4 @T\nCP\nJP @N\n:T\nCT\n:N\nAI 9 04\nAI 0 01\nIN 0 ${jobs.length.toString(16).padStart(2, '0').toUpperCase()} @A\nHL`);
    while (p.length < 0x200) p.push(0);
    return [...p, ...jobs.flat(), ...Array.from({ length: 100 }, (_, i) => 40503 * (i + 1) & 65535)];
  })(), async play(g) { await g.press(RUN); g.want('halted', await g.get('flt') + 8 * await g.get('st'), 8); } },
  // Step does a whole copy, and one that writes over its own opcode still finishes
  overcopy: { rom: asm('LW 1 0100\nLI 3 C8\nCP\nHL'), async play(g) {
    for (let i = 0; i < 3; i++) await g.press(STEP);
    g.want('three steps', [await g.get('st'), await g.get('pc'), await g.get('cyc')].join(), '2,4,3'); await g.press(RUN); g.want('then', await g.says('status'), 'Not an instruction');
  } },
  // each fault stops at its own instruction and leaves everything as it was; Restart clears it
  faults: { rom: asm('LN 1\nLI 2 00\nLI 3 01\nWT\nCT'), async play(g) {
    await g.press(RUN); await g.press(RUN); g.want('text', await g.says('status'), 'Copy out of range'); await g.press(RUN); g.want('still', await g.get('flt'), 4);
    await g.press(RESTART); g.want('cleared', await g.get('flt'), 0);
    for (const [source, says, n, pc] of [['LW 1 FFFF\nLI 3 02\nCP', 'Copy out of range', 2, 3], ['LW 2 FFFF\nLI 3 02\nCP', 'Copy out of range', 2, 3], ['LI 1 07\nJP @A\n:A\nDW 0000', 'Not an instruction', 2, 2],
      ['DW 0008', 'Not an instruction', 0, 0], ['DW 00FF', 'Not an instruction', 0, 0], ['LI 1 07\nPO 1', 'Stack empty', 1, 1], ['LW E E001\nPU 1\nPU 2', 'Stack full', 2, 3], ['LW E 0005\nPU 1', 'Stack full', 1, 2], ['JX FFF0', 'Not an instruction', 1, 0xfff0]]) {
      await g.load(asm(source)); await g.press(RUN);
      g.want(source, [await g.says('status'), await g.get('cyc'), await g.get('pc')].join(), [says, n, pc].join());
    }
  } },
  // Random words run as programs. The model picks ones that stop, and that between them reach
  // every kind of instruction.
  fuzz: { rom: [1], async play(g) {
    let seed = +(process.env.SEED || 12), programs = 0, count = 0; const seen = new Set();
    const random = n => { seed = Math.imul(seed, 1664525) + 1013904223 >>> 0; return Math.floor(seed / 2 ** 32 * n); };
    const word = () => { const k = random(12); if (k < 4) return random(16) << 8 | random(256); if (k === 4) return [16, 32, 48, 64, 80, 96, 96, 112, 4, 5, 6, 7, 3][random(13)] + random(2) * random(16); return (1 + random(15)) << 12 | random(4096); };
    for (let tries = 0; programs < +(process.env.FUZZ || 14) && tries < 1e6; tries++) {
      const image = Array.from({ length: 400 }, word), v = cpu(rom, files), kinds = new Set(); v.m.set(image);
      let n = 0;
      for (; n < 3000 && !v.halt; n++) { const w = v.m[v.pc]; if (w === 2) break; kinds.add(w >> 12 ? w >> 12 : w >> 8 ? 'm' + (w >> 8) : 'c' + (w >> 4 || w)); v.run(1); }
      if (!v.halt || n < 25 || ![...kinds].some(k => !seen.has(k)) && n < 300) continue;
      kinds.forEach(k => seen.add(k)); programs++; count += n;
      await g.load(image); await g.press(RUN); g.want(`program ${programs} stops`, await g.get('st'), 1);
      const bad = await g.ev('T.bad'); if (bad.length) { g.wrong.push(`program ${programs}, seed ${process.env.SEED || 12}`); break; }
    }
    console.log(`   ${programs} random programs, ${count} instructions, ${seen.size} kinds of them`);
  } },
  // Fill a triple with three distinct full-width values, revisit it after a lower bank
  // is allocated and verify that overwriting the middle word preserves both neighbours.
  packed: { rom: asm(`LW 0 C000\nLW 1 FFFE\nLW 2 AA88\nLW 3 FFFF\nST 100\nST 201\nST 302\nWT\nLW 4 1000\nST 140\nWT\nLD 500\nLD 601\nLD 702\nST 301\nWT\nLD 800\nLD 901\nLD A02\nHL`), async play(g) {
    for (let i = 0; i < 4; i++) await g.press(RUN);
    for (const [i, x] of [65534, 0xaa88, 65535, 65534, 65535, 65535].entries())
      g.want('packed read ' + i, await g.get('r' + (5 + i)), x);
  } },
  // New banks of memory, from the top down, at once and several steps apart. What is in the
  // higher ones has to stay.
  banks: { rom: asm(`LW 2 FFF0\nLW 5 0F13\nLI 1 0C\n:A\nST 220\nCP\nMV 41\nLI 6 03\nMD 446\n:B\nJZ 4 @C\nCP\nAI 4 FF\nJP @B\n:C\nSU 225\nAI 1 FF\nNZ 1 @A\nHL`), async play(g) {
    await g.press(RUN); g.want('first store', await g.get('m65520'), 0xfff0); g.want('last store', await g.get('r2'), 0xfff0 - 12 * 0xf13);
  } },
  // Cross 0FFF, write the last partial line, wrap a load, and call code at 8000.
  wide: { rom: asm(`LW D 0FFF\nLW 1 FFFF\nST 1D0\nST 1D1\nLD 1D1\nST 2D2\nLW 3 FFFF\nST 1D3\nST 130\nLD 331\nLW 4 8000\nLI 5 03\nST 540\nWT\nCR 4\nLD 630\nLD 7D1\nHL`), async play(g) {
    await g.press(RUN);
    for (const at of [0xfff, 0x1000, 0x1002, 0xffff]) g.want('store ' + at, await g.get('m' + at), 65535);
    g.want('wrapped load', await g.get('r3'), asm('LW D 0FFF')[0]);
    await g.press(RUN); g.want('load 1000', await g.get('r7'), 65535);
    await g.press(UNDO); g.want('upper memory after Undo', await g.get('m65535'), 65535);
  } },
  // a loop that rewrites the instruction it is about to run, and the second word of one, in one step
  selfmod: { rom: asm(`LI 2 10\n:A\nLW D @P\nLD 1D0\nAI 1 01\nST 1D0\n:P\nLI 3 00\nAI 2 01\nLW D @Q\nAI D 01\nST 2D0\n:Q\nLW 5 0000\nLI 4 64\nSU 524\nNZ 5 @A\nHL`), async play(g) { await g.press(RUN); g.want('halted', await g.get('r3'), 84); } },
  // more stores than one step can hold, to more lines than it can hold, and back over them
  stores: { rom: asm(`LW D 0900\nLI 1 60\n:A\nST 1D0\nST 1DF\nAI D 07\nAI 1 FF\nNZ 1 @A\nLI 2 60\n:B\nLD 3D0\nST 3D9\nAI D F9\nAI 2 FF\nNZ 2 @B\nHL`), async play(g) { await g.press(RUN); g.want('stopped', await g.get('st'), 1); } },
  // Only when named, with C12_SOURCE set to two files: reading, lengths and copies in both
  files: { named: true, rom: asm(`LI 3 08\nLW 2 4000\nCT\nLN 1\n:A\nAI 1 FF\nTX 41\nLI 5 01\nTF 5\nLN 6\nLI 1 02\nLW 2 5001\nMV 36\nAI 3 FE\nCT\nTX 76\nAI 6 FF\nTX 86\nLI 9 05\nTF 9\nLN A\nTX B0\nHL`), async play(g) {
    await g.press(BACK); await g.type('XYZ'); await g.press(RUN); const f = files[1];
    for (const [r, x] of [[4, 90], [6, f.length - 1], [7, 0], [8, f.at(-1)], [10, 0], [11, 0]]) g.want('r' + r, await g.get('r' + r), x);
    g.want('copied', (await g.ev(`[...T.memory().slice(0x5001, 0x5001 + ${f.length - 2})].join()`)) === f.slice(2).join(), true);
  } },
  // Only when named, as it needs rustc: what the small Rust compiler makes of its test programs.
  rust: { named: true, async play(g) {
    const { readdirSync } = await import('node:fs'), { compile, home } = await import('./rust-build.mjs');
    for (const f of readdirSync(home + '/tests').filter(f => f.endsWith('.rs')).sort()) {
      await g.load([...compile(`${home}/tests/${f}`).code]);
      const t = performance.now(); await g.click(RUN); await g.ev('T.settle(600000)'); await g.ev('T.compare()');
      console.log(`   ${f}: ${await g.ev('T.total()')} instructions, ${((performance.now() - t) / 1000).toFixed(1)} s, ${await g.get('flt') ? 'panics' : 'output ' + await g.get('m65535')}`);
    }
  } },
  // Only when named, with C12_SOURCE=computer/c12-clock/assembler.asm: the assembler assembles
  // itself, the copy moves into its place, and assembles itself again.
  itself: { named: true, async play(g) {
    await g.ev('T.watch = false');
    for (const copy of ['first', 'second']) {
      const t = performance.now(); await g.click(RUN); await g.ev('T.settle(3600000)'); await g.ev('T.compare()');
      const n = await g.ev('T.total()'), out = await g.ev(`[...T.memory().slice(0x800, 0x800 + ${rom.length + 1})].join()`);
      g.want(copy + ' copy', out === [...rom, 1].join(), true); g.want('message', await g.says('status'), 'Assembled · press Run to run it');
      console.log(`   ${copy} copy: ${rom.length} words, ${n} instructions so far, ${Math.round((performance.now() - t) / 1000)} s`);
    }
  } },
  async factorial(g) {
    const { readFileSync } = await import('node:fs');
    await g.press(CLEAR); await g.type(readFileSync(new URL('../c12-clock/factorial.asm', import.meta.url), 'utf8').trim());
    await g.press(RUN); await g.press(RUN); g.want('6!', await g.get('m65535'), 720); g.want('stack', await g.get('r14'), 65535);
  },
  // a WAIT in the last place of a register block, and in the last place of a step
  boundary: { rom: [...Array(15).fill(0x3101), 2, ...Array(127).fill(0x3101), 2, 0x3101, 1], async play(g) {
    await g.press(RUN); g.want('first wait', await g.get('pc'), 16);
    await g.press(RUN); g.want('second wait', await g.get('pc'), 144);
    await g.press(RUN); g.want('halt', await g.get('st'), 1); g.want('r1', await g.get('r1'), 143);
  } },
  // a tab the browser freezes in the middle of a run carries on where it was
  async freeze(g) {
    await g.click(RUN);
    for (let i = 0; i < 4; i++) { await g.b.send('Page.setWebLifecycleState', { state: 'frozen' }); await sleep(150); await g.b.send('Page.setWebLifecycleState', { state: 'active' }); await g.b.send('Emulation.setFocusEmulationEnabled', { enabled: true }); await sleep(60); if (i < 3) await g.b.send('Emulation.setFocusEmulationEnabled', { enabled: false }); }
    await g.settle(); await g.press(RUN); g.want('sum', await g.get('m65535'), 55);
  },
  // Compare identical keys near either end of a replay. The full suite below also
  // checks visibility on every intervening click. Keep inspections out of the timings.
  latency: { named: true, async play(g) {
    for (const start of [0, TURNS - PAGE]) {
      if (start) {
        await g.ev(`{
          const turns = document.querySelectorAll('.turn');
          while (T.keys.length < ${start}) {
            turns[T.keys.length].querySelector('summary[aria-label="Next"]').parentElement.open = true;
            T.keys.push(${NEXT});
          }
        }`);
        while (g.keys.length < start) g.keys.push(NEXT);
      }
      await g.settle();
      const times = await g.ev(`(async () => {
        T.watch = false;
        const times = [];
        try {
          for (let i = 0; i < 5; i++) {
            const t = performance.now();
            T.press(${NEXT});
            do { await new Promise(requestAnimationFrame); } while (!T.idle());
            times.push(Math.round(performance.now() - t));
          }
        } finally { T.watch = true; }
        T.compare();
        return times;
      })()`);
      g.keys.push(...Array(5).fill(NEXT));
      console.log(`   Next at clicks ${start + 1}–${start + 5}: ${times.join(', ')} ms`);
    }
  } },
  // the last turn works, no key is offered after it, and Undo leads back
  async full(g) {
    await g.press(RUN); await g.press(RUN);
    while (g.keys.length < TURNS) await g.click(NEXT);
    let s = performance.now(); await g.settle(); console.log(`   ${TURNS} turns taken, ${Math.round(performance.now() - s)} ms after the last click`);
    g.want('keys offered', await g.ev(`[...document.querySelectorAll('.keys>details:not([open])')].filter(d => d.checkVisibility()).length`), 0);
    s = performance.now(); await g.press(UNDO); console.log(`   Undo from the last turn: ${Math.round(performance.now() - s)} ms`);
    g.want('taken', await g.get('at'), TURNS - 1); await g.press(PREV); g.want('sum', await g.get('m65535'), 55);
  },
  // Only when named: an endless program, C12_LONG instructions of it (default a million).
  // Random numbers, loads and stores over 2,048 words, multiply, divide, calls and the stack.
  long: { named: true, rom: asm(`LI 1 2D\nLW 1 B52D\nLI 5 07\n:A\nSH 25\nMV 21\nSH 25\nXR 12\nLI 5 09\nMV 21\nSR 25\nXR 12\nLI 5 08\nMV 21\nSH 25\nXR 12\nLI 5 07\nLW 6 07FF\nMV 31\nAN 36\nLW 6 4000\nAD 336
    LD 730\nMU 871\nAD 884\nPU 8\nST 830\nLD 931\nDV A89\nMD B19\nAD 44A\nAD 44B\nCL @S\nPO C\nBL 4C @A\nJP @A\n:S\nAI 4 01\nRT`), async play(g) {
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
    await g.settle(); await g.press(RUN); g.want('sum', await g.get('m65535'), 55);
  },
};

async function open(suite) {
  const b = await tab();
  const g = { b, keys: [], wrong: [], ev: x => b.evaluate(x) };
  const start = async url => {
    await b.goto(url);
    if (suite.rom) await g.ev(`document.querySelector('.tape').style.display = 'none';
      ${JSON.stringify(suite.rom)}.forEach((w, i) => document.documentElement.style.setProperty('--boot' + i, w));
      document.body.offsetWidth`);
    await g.ev(`(${inPage})(${cpu}, ${JSON.stringify(rom)}, ${JSON.stringify(files)}, ${JSON.stringify(chars)}, ${JSON.stringify(g.keys)}, ${WORDS}, ${JSON.stringify(codes)})`);
    if (suite.rom) { await g.ev(`T.fixture = ${JSON.stringify(suite.rom)}; T.reset(); document.querySelector('.tape').style.display = ''`); }
  };
  try { await start(page); await g.ev('T.settle()'); } catch (e) { await b.close(); throw e; }
  Object.assign(g, {
    settle: () => g.ev('T.settle()'),
    async click(k) { await g.ev(`T.press(${k})`); k ? g.keys.push(k) : g.keys.pop(); },
    says: c => g.ev(`(getComputedStyle(document.querySelector('.${c}'), '::before').content.match(/"[^"]*"/) ?? [''])[0].slice(1, -1)`),
    // start again with other words at 0, in the same page
    async load(image) {
      await g.ev(`(async () => {
        T.watch = false;
        const tape = document.querySelector('.tape'), s = document.documentElement.style;
        tape.style.display = 'none'; document.querySelectorAll('.turn [open]').forEach(d => d.open = false); document.body.offsetWidth;
        s.cssText = ''; ${JSON.stringify(image)}.forEach((w, i) => s.setProperty('--boot' + i, w)); document.body.offsetWidth;
        T.forget(); T.keys.length = 0; T.fixture = ${JSON.stringify(image)}; T.reset(); tape.style.display = '';
        for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame);
        T.watch = true;
      })()`);
      g.keys.length = 0; await g.settle();
    },
    async press(k) { await g.click(k); return g.settle(); },
    async type(s) { for (const c of s) await g.click(key(c)); await g.settle(); },
    get: n => g.ev(`T.G(${JSON.stringify(n)})`),
    want(what, got, want) { if (got !== want) g.wrong.push(`${what}: page ${got}, expected ${want}`); },
    async reopen(html) {
      g.wrong.push(...await g.ev('T.bad'));
      const { writeFileSync, rmSync } = await import('node:fs');
      const f = path.resolve(import.meta.dirname, `../c12-clock/saved-copy-${process.pid}.test.html`);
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
    try {
      try { await (suite.play ?? suite)(g); } catch (e) { g.wrong.push(String(e.message || e).slice(0, 300)); }
      const T = await g.ev(`({ bad: T.bad, checks: T.checks, scripts: document.scripts.length, n: T.total() })`);
      const wrong = [...g.wrong, ...T.bad]; if (T.scripts) wrong.push('the page has a script');
      console.log(`${name}: ${wrong.length ? 'FAILED' : 'ok'}, ${g.keys.length} turns, ${T.n} instructions, ${T.checks} full comparisons, ${((performance.now() - s) / 1000).toFixed(1)} s`);
      for (const w of wrong) console.log('   ' + w);
      failed += wrong.length ? 1 : 0;
    } finally {
      await g.b.close();
    }
  }
  process.exit(failed ? 1 : 0);
}
