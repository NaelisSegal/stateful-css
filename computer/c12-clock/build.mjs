#!/usr/bin/env node
// Writes the clocked C12's page. Usage: node computer/c12-clock/build.mjs
//
// This only saves typing. It copies the boot words and the source text into data.css as they
// are, writes the one stage in stage.css.in out %STAGES% times with the lookups between stages,
// and writes the rules for each bus value, memory word and key. It never runs a program.
import fs from 'node:fs';
import path from 'node:path';
import { memory, text, packed } from './memory.mjs';
import * as M from './machine.mjs';
const { WIDE, OS, SCREEN, STAGES: N, BLOCK, STORES, LINE, LINES, WORDS, PLACES, FLOOR, TURNS, PAGE, TAKE, PORT, TEXT, SHOWN, RADIX, codes, state, stores, labels, chars, files, boot } = M;

const here = f => path.join(import.meta.dirname, f);
const home = OS ? here('../os') : WIDE ? here('../c32') : import.meta.dirname;
const made = f => path.join(process.env.C12_OUT || home, f);
const read = f => fs.readFileSync(here(f), 'utf8');
const rep = (n, f, join = '') => Array.from({ length: n }, (_, i) => f(i)).join(join);
const down = (from, to, f) => from < to ? '' : rep(from - to + 1, i => f(from - i));
const READY = boot.indexOf(2) + 1;                // where the assembler waits when it has finished
const consts = { READY, STAGES: N, N, STORES, LINE, LAST: WORDS - 1, SPAN: STORES * LINE, WORDS, FLOOR, TURNS, PAGE, TAKE, PORT, PORT2: 2 * PORT, RADIX,
  IDLE: OS ? 0 : 3 };                             // with an operating system it starts by itself
const fill = s => s.replace(/%([A-Z0-9]+)%/g, (all, k) => k in consts ? consts[k] : all);

// ---- data.css: the boot image ----
if (boot.length > (WIDE ? WORDS : OS || process.env.C12_BOOT ? 0xd000 : 0x800) || boot.some(w => !(w >= 0 && w < (WIDE ? 2 ** 32 : 65536)))) throw Error('Bad boot image');
// Keep each declaration block below Chrome's property count limit.
const blocks = css => WIDE ? css.split('\n').map((line, i) =>
  i && i % 4096 === 0 ? '}\n:root{\n' + line : line).join('\n') : css;
fs.writeFileSync(made('data.css'), `/* The boot image: word number and value. Then the text: the length of each file in
   bytes, and its bytes, six to a line, the first one first. */
:root{--init-window:128;${files.map((f, i) => `--size${i}:${f.length}`).join(';')}}
:root{
${blocks(boot.map((w, i) => WIDE && !w ? '' : `--boot${i}:${w};`).filter(Boolean).join('\n'))}
${blocks(files.map((f, i) => packed(f, i, rep)).join('\n'))}
}
`);

// ---- wiring.css ----
const out = ['/* Written by build.mjs from machine.mjs and stage.css.in. */'];
const add = s => out.push(s);
const named = new Set();
const prop = (n, inherits = false) => {
  // These are token streams in C32. Only the halves of a result are registered.
  if (WIDE && /^(?:r[abc]?|ld|x|both|raw|f|lv|rv|exact|cut|q\d+_|v\d+_|sv|sp)\d+$/.test(n)) return;
  // Two values with one name would quietly overwrite each other.
  if (named.has(n)) throw Error(`--${n} is declared twice`);
  named.add(n);
  add(`@property --${n}{syntax:"<integer>";inherits:${inherits};initial-value:0}`);
};
const fn = (name, args, body) => add(`@function --${name}(${args.map(a => `--${a} <integer>`).join(',')}) returns <integer>{result:${body}}`);

// the bus: a timeline, an animation and a box for every value
const tape = ['at', 'lk'], carried = [...tape, ...stores, ...state];
const clicks = [...rep(TAKE, j => `ev${j + 1}`, ' ').split(' '), 'pv'];
for (const n of [...carried, ...clicks]) {
  prop(n, true);
  add(`@keyframes ${n}{0%{--${n}:0}100%{--${n}:${PORT}}}`);
}
const timeline = n => clicks.includes(n) ? `--${n}` : `--t${n}`;
const listen = (el, own, also = []) => add(`${el}{timeline-scope:${[...own, ...(el === '.tape' ? clicks : [])].map(timeline).join()};animation:${[...own, ...also].map(n => n + ' linear both').join()};animation-timeline:${[...own, ...also].map(timeline).join()}}`);
listen('.tape', tape); listen('.log', stores); listen('.bus', state, clicks);
add(`.ev b{view-timeline-name:if(${rep(TAKE, j => `style(--rel:${j + 1}):--ev${j + 1};`)}else:--pv)}`);
for (const n of carried) prop(n + '-new', true);
// One box carries them all. Every value has its own view timeline on that box, and the
// value is how far the timeline's window is shifted (its inset).
add(`.out>b{view-timeline-name:${carried.map(timeline)};view-timeline-axis:inline;view-timeline-inset:${carried.map(n => `calc(1px * var(--${n}-new)) calc(-1px * var(--${n}-new))`)}}`);
for (const n of 'before near i rel k is'.split(' ')) prop(n, true);
for (const n of 'pvk fresh same undo do go copy'.split(' ')) prop(n, true);
for (const n of 'count empty room bad move back low high first copied over'.split(' ')) prop(n);

memory({ add, prop, fn, rep });
text({ add, fn, rep });
fn('and', ['l', 'h'], `calc(${rep(16, i => `${2 ** i} * mod(round(down,var(--l) / ${2 ** i}),2) * mod(round(down,var(--h) / ${2 ** i}),2)`, ' + ')})`);
if (!WIDE) add(read('alu.css.in'));

// the circuit
const circuit = [], declare = s => { for (const [, n] of s.matchAll(/^--([\w-]+):/gm)) prop(n); circuit.push(s); };
for (const n of 'ip sp g n lo hi y k'.split(' ')) prop(n + '0');
// Register E is --sp, which every stage hands on, so the blocks leave it out.
const regs = Array.from({ length: 16 }, (_, j) => j).filter(j => j !== 14);
add(`.cpu{${regs.map(j => `--q0_${j}:var(--r${j});`).join('')}${rep(STORES, i => `--a0_${i}:-1;--v0_${i}:0;`)}}`);
for (const j of regs) prop(`q0_${j}`);
for (let i = 0; i < STORES; i++) { prop(`a0_${i}`); prop(`v0_${i}`); }
const stage = fill(read(WIDE ? '../c32/stage.css.in' : 'stage.css.in')).replace(/\/\*[\s\S]*?\*\/\n?/g, '').trim();
for (let s = 1; s <= N; s++) {
  const p = s - 1, b = Math.floor(p / BLOCK), first = b * BLOCK + 1;
  const reg = x => `if(style(--${x}${s}:14):var(--sp${p});${down(p, first, i => `style(--t${i}:var(--${x}${s})):var(--x${i});`)}${regs.slice(0, -1).map(j => `style(--${x}${s}:${j}):var(--q${b}_${j});`).join('')}else:var(--q${b}_15))`;
  const mem = at => `if(${down(p, first, i => `style(--e${i}:var(--${at})):var(--x${i});`)}${down(STORES - 1, 0, i => `style(--a${b}_${i}:var(--${at})):var(--v${b}_${i});`)}else:--ram(var(--${at})))`;
  const link = `if(${down(p, first, i => `style(--t${i}:15):var(--x${i});`)}else:var(--q${b}_15))`;
  declare(stage.replace(/S(?=[:)\] ])/g, s).replace(/P(?=[:)\] ])/g, p)
    .replace(/\[reg (\w)\]/g, (_, x) => reg(x)).replace(/\[mem (\w+)\]/g, (_, a) => mem(a)).replace('[link]', link));
  if (s % BLOCK && s !== N) continue;
  // end of a block: copy the registers and the list of stores
  const e = b + 1;
  for (const j of regs) declare(`--q${e}_${j}:if(${down(s, first, i => `style(--t${i}:${j}):var(--x${i});`)}else:var(--q${b}_${j}));`);
  for (let i = 0; i < STORES; i++) for (const [to, from] of [['a', 'e'], ['v', 'x']])
    declare(`--${to}${e}_${i}:if(style(--n${s}:var(--n${first - 1})):var(--${to}${b}_${i});${rep(s - first + 1, z => `style(--n${first + z}:${i + 1}) and (not style(--e${first + z}:-1)):var(--${from}${first + z});`)}else:var(--${to}${b}_${i}));`);
}
add(`@container style(--go:1){.cpu{\n${circuit.join('\n')}\n}}`);

// what goes back on the bus
const E = Math.ceil(N / BLOCK);
if (WIDE) {
  add(`.bus{${rep(16, j => `--r${j}:calc(var(--rl${j}) + 65536 * var(--rh${j}));`)}}`);
  for (let j = 0; j < 16; j++) {
    const result = j === 14 ? 'sp' + N : `q${E}_${j}`;
    add(`.cpu{--out${j}:if(style(--edit:1):${j === 14 ? WORDS - 1 : 0};style(--sent > 0) and style(--st:${j + 4}):var(--sent);style(--go:1):var(--${result});else:var(--r${j}));
--rl${j}-new:mod(var(--out${j}),65536);--rh${j}-new:round(down,var(--out${j}) / 65536)}`);
  }
} else add(`.cpu{${rep(16, j => `--r${j}-new:if(style(--edit:1):${j === 14 ? 65535 : 0};style(--sent > 0) and style(--st:${j + 4}):var(--sent);style(--go:1):var(--${j === 14 ? 'sp' + N : `q${E}_${j}`});else:var(--r${j}));`, '\n')}}`);
// The keys waiting on the tape. Run and Step are taken alone. Editing keys (Restart, Clear,
// Backspace, the arrows and the characters) are taken up to TAKE at once, each one working on
// what the key before it left; a typed character is a store.
// A program that waits for a key (--st > 3) gets one, as a number in its register, and only
// Restart still edits.
for (const n of ['len0', 'keep0', 'window0', 'edit0', 'edit', 'ed1', 'sent']) prop(n);
add(`.cpu{--ed1:if(style(--st > 3) and (not style(--key1:3)):0;else:var(--key1));
--sent:if(style(--st < 4) or style(--key1:0):0;${codes.map((c, i) => c ? `style(--key1:${i + 1}):${c};` : '').join('')}else:0)}`);
add('.cpu{--len0:var(--len);--keep0:var(--keep);--window0:var(--window);--edit0:0}');
for (let j = 1; j <= TAKE; j++) {
  const p = j - 1, ed = j === 1 ? '--ed1' : '--key' + j;   // the key, if it edits
  for (const n of ['key', 'typed', 'letter', 'len', 'keep', 'window', 'edit']) prop(n + j);
  add(`.cpu{--key${j}:if(${j === 1 ? 'style(--do:99):0;else:var(--do)' : `style(--key${p} < 3) or style(--up:0) or style(--undo:1) or style(--st:0) or style(--st > 3):0;style(--turn${j}:0):0;style(--new${j} < 3):0;else:var(--new${j})`});
--typed${j}:if(style(${ed} < 8) or style(${ed} >= ${8 + chars.length}) or style(--len${p}:${TEXT}):0;else:1);
--letter${j}:if(style(--typed${j}:0):0;${Array.from(chars, (c, i) => `style(${ed}:${i + 8}):${c.charCodeAt(0)};`).join('')}else:0);
--len${j}:if(style(--typed${j}:1):calc(var(--len${p}) + 1);style(${ed}:4):0;style(${ed}:5):max(0,var(--len${p}) - 1);else:var(--len${p}));
--keep${j}:if(style(--typed${j}:1):var(--keep${p});else:min(var(--keep${p}),var(--len${j})));
--window${j}:mod(var(--window${p}) + if(style(${ed}:6):-1;style(${ed}:7):1;style(${ed}:48):-256;style(${ed}:49):256;else:0),${WORDS / 16});
--edit${j}:if(style(--typed${j}:1) or style(${ed}:3) or style(${ed}:4) or style(${ed}:5):1;else:var(--edit${p}))}`);
  if (j === 1) continue;
  prop('new' + j); prop('turn' + j);
  add(`.cpu{--new${j}:mod(var(--ev${j}),${RADIX});--turn${j}:calc(1 - min(1,abs(round(down,var(--ev${j}) / ${RADIX}) - var(--at) - ${j})))}`);
}
add(`.cpu{--edit:if(style(--do:99):1;else:var(--edit${TAKE}));
--at-new:if(style(--do:99):0;else:calc(var(--at)${rep(TAKE, j => ` + min(1,var(--key${j + 1}))`)}));
--lk-new:if(style(--do:99):0;${down(TAKE, 1, j => `style(--key${j} > 0):var(--key${j});`)}else:var(--lk));
--len-new:if(style(--do:99):var(--size0);else:var(--len${TAKE}));--keep-new:if(style(--do:99):var(--size0);else:var(--keep${TAKE}));--window-new:if(style(--do:99):var(--init-window);else:var(--window${TAKE}))}`);
for (let i = 0; i < STORES; i++) {
  prop(`sa${i}`); prop(`sv${i}`); prop(`line${i}`);
  add(`.cpu{--sa${i}:if(${i < TAKE ? `style(--typed${i + 1}:1):calc(${WORDS} + var(--len${i}) - var(--keep${i}));` : ''}style(--go:1):var(--a${E}_${i});else:-1);--sv${i}:if(${i < TAKE ? `style(--typed${i + 1}:1):var(--letter${i + 1});` : ''}style(--go:1):var(--v${E}_${i});else:0);
--line${i}:if(style(--sa${i}:-1):0;else:calc(round(down,var(--sa${i}) / ${LINE}) + 1));--ol${i}-new:var(--l${i});
--l${i}-new:if(style(--move:1):calc((var(--first) + ${i + 1}) * clamp(0,var(--high) - (var(--first) + ${i}) * ${LINE},1));style(--line${i}:0):0;${rep(i, j => `style(--line${j}:var(--line${i})):0;`)}else:var(--line${i}))}`);
}
// Only the first slot for a line puts it on the bus. Merge all its stores newest first. In a
// block copy the slots are 16 lines in a row, and a word that is --in it comes from --src.
const moves = [];
for (let i = 0; i < STORES; i++) for (let w = 0; w < LINE; w++) {
  const at = `calc((var(--l${i}-new) - 1) * ${LINE} + ${w})`;
  for (const n of ['word', 'in', 'src']) prop(`${n}${i}_${w}`);
  const now = j => `style(--sa${j}:var(--word${i}_${w})):var(--sv${j});`;
  add(`.cpu{--word${i}_${w}:if(style(--l${i}-new:0):-1;else:${at});
--${WIDE ? 'merged' : 'd'}${i}_${w}-new:if(style(--word${i}_${w}:-1) or style(--word${i}_${w} >= ${PLACES}):0;style(--move:1):if(style(--in${i}_${w}:1) and style(--cpy:2):--text(var(--src${i}_${w}),var(--tf));else:--ram(var(--src${i}_${w})));${down(STORES - 1, 0, now)}else:--ram(var(--word${i}_${w})));--od${i}_${w}-new:var(--d${i}_${w})}`);
  if (WIDE) {
    const id = `${i}_${w}`;
    add(`.cpu{--d${id}-new:mod(var(--merged${id}-new),65536);--h${id}-new:round(down,var(--merged${id}-new) / 65536);--oh${id}-new:var(--h${id})}`);
  }
  moves.push(`--in${i}_${w}:calc(clamp(0,var(--word${i}_${w}) - var(--low) + 1,1) * clamp(0,var(--high) - var(--word${i}_${w}),1));--src${i}_${w}:calc(var(--word${i}_${w}) - var(--in${i}_${w}) * (var(--r2) - var(--r1)));`);
}
add(`@container style(--copy:1){.cpu{${moves.join('\n')}}}`);

// keys
const shown = labels.map((label, i) => ({ label, k: i + 1 })).filter(key => key.label);
shown.forEach(({ k }, i) => add(`.key${k}{anchor-name:--key${k}}.keys>details:nth-of-type(${i + 1})>summary{position-anchor:--key${k}}.turn:has(>.keys>details:nth-of-type(${i + 1})[open]){--k:${k}}`));

// the text, register and memory panels
add('@counter-style glyph{system:fixed 0;symbols:' + rep(256, i => i === 10 ? '"\\A "' : i === 0 ? '""' : i < 32 || i > 126 ? '"·"' : `"\\${i.toString(16)} "`, ' ') + '}');
if (!OS) {
  for (let i = 0; i < SHOWN; i++) { prop('char' + i, true); prop('from' + i); }
  add(`.source{${rep(SHOWN, i => `--from${i}:if(style(--st:0):-1;else:calc(max(0,var(--len) - ${SHOWN}) + ${i}));--char${i}:if(style(--from${i}:-1):0;style(--len > ${i}):--text(var(--from${i}),0);else:0);`, '\n')}}`);
  add(`.source{transition-property:${rep(SHOWN, i => `--char${i}`, ',')}}`);
  add(`.source::before{counter-reset:${rep(SHOWN, i => `c${i} var(--char${i})`, ' ')};content:${rep(SHOWN, i => `counter(c${i},glyph)`, ' ')}}`);
  for (let i = 0; i < 16; i++) prop('row' + i);
  if (WIDE) {
    // CSS counters saturate at signed INT_MAX. Print the two halves independently.
    for (const panel of ['regs','mem']) {
      const value = i => panel === 'regs' ? `var(--r${i})` : `--ram(var(--row${i}))`;
      const rows = rep(16, i => `--row${i}:calc(16 * var(--window) + ${i});`);
      add(`.${panel}{${rows}counter-reset:${rep(16,i => `h${i} round(down,${value(i)} / 65536) l${i} mod(${value(i)},65536)`, ' ')}}`);
      add(`.${panel}::before{content:${rep(16,i =>
        (panel === 'regs' ? `"${i.toString(16).toUpperCase()} " ` : '') +
        `counter(h${i},word) counter(l${i},word) ${i % 4 === 3 ? '"\\A "' : '"  "'}`, ' ')}}`);
    }
  } else {
    add(`.mem{${rep(16, i => `--row${i}:calc(16 * var(--window) + ${i});`)}counter-reset:${rep(16, i => `d${i} if(style(--row${i}:-1):0;else:--ram(var(--row${i})))`, ' ')}}`);
    add(`.regs{counter-reset:${rep(16, i => `d${i} var(--r${i})`, ' ')}}`);
    for (const n of ['mem', 'regs']) add(`.${n}::before{content:${rep(16, i => (n === 'regs' ? `"${i.toString(16).toUpperCase()} " ` : '') + `counter(d${i},word) ${i % 4 === 3 ? '"\\A "' : '"   "'}`, ' ')}}`);
  }
}
if (SCREEN) {
  // Each cell reads its own word straight from the memory line it is in. 32 to 126 are
  // characters. 256 and up are the sixteen ways to fill the quarters of a cell.
  const { at, across, down } = SCREEN, quarters = ' ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█';
  add('@counter-style none{system:cyclic;symbols:" "}');
  // 512 more is the same character with a line under it, for the cursor
  add(`@counter-style cursor{system:fixed 544;fallback:none;symbols:${rep(95, i => i ? `"\\${(32 + i).toString(16)} \\332 "` : '"_"', ' ')}}`);
  add(`@counter-style cell{system:fixed 0;fallback:cursor;symbols:${rep(272, i => i > 255 ? `"${quarters[i - 256]}"` : i < 32 || i > 126 ? '" "' : `"\\${i.toString(16)} "`, ' ')}}`);
  const word = n => WIDE ? `var(--triple${n},0)` : `mod(round(down,var(--triple${Math.floor(n / 3)},0) / ${65536 ** (n % 3)}),65536)`;
  add(`.screen{counter-reset:${rep(across * down, i => `s${i} ${word(at + i)}`, ' ')}}`);
  add(`.screen::before{content:${rep(across * down, i => `counter(s${i},cell)${i % across === across - 1 ? ' "\\A "' : ''}`, ' ')}}`);
}
fs.writeFileSync(made('wiring.css'), out.join('\n') + '\n');

// ---- the page ----
fs.writeFileSync(made('control.out.css'), fill(read('control.css')) + fill(read('view.css')) + (WIDE ? read('../c32/view.css') : '') + (OS ? fs.readFileSync(path.join(home, 'view.css'), 'utf8') : ''));
const sheets = ['data.css', 'wiring.css', 'control.out.css'];
const head = [`<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; img-src data:; base-uri 'none'; form-action 'none'">`,
  `<link rel="icon" href="data:,">`, ...sheets.map(f => `<link rel="stylesheet" href="${f}">`)].join('\n');
const quote = s => s.replace(/[&"<]/g, c => `&#${c.charCodeAt(0)};`);
const keys = shown.map(({ label }) => `<details><summary class="key" aria-label="${quote(label)}"></summary></details>`).join('');
const turn = `<div class="turn"><div class="keys">${keys}</div><div class="ports ev"><div class="port"><i></i><b></b></div></div></div>`;
const show = (OS ? 'screen status left-over' : 'source size status stats left-over regs mem addr value').split(' ').map(c => `<div class="show ${c}"></div>`).join('');
const machine = `<div class="tape"><div class="turns">\n${`<div class="page">${turn.repeat(PAGE)}</div>\n`.repeat(TURNS / PAGE)}</div>
<div class="log">${rep(M.PARTS, p => `<div class="ram part${p}">`)}<div class="bus"><div class="cpu"><div class="ports"><div class="port out"><i></i><b></b></div></div></div>${show}</div>${'</div>'.repeat(M.PARTS)}</div></div>`;
const html = (OS ? fs.readFileSync(path.join(home, 'page.html'), 'utf8') : read(WIDE ? '../c32/page.html' : 'page.html')).replaceAll('C12', WIDE ? 'C32' : 'C12').replace('<!-- @head -->', () => head).replace('<!-- @machine -->', () => machine)
  .replace('<!-- @keypad -->', () => rep(36, i => `<b class="key${i + 8}">${chars[i]}</b>`))
  // a row of keys, by their labels
  .replace(/<!-- @row (.*) -->/g, (_, row) => `<div class="keyrow">${row.split(' ').map(l => {
    const k = labels.indexOf(l.length > 1 ? l.split('=')[0] : l) + 1; if (!k) throw Error('no key ' + l);
    return `<b class="key${k}${l.length > 1 ? ' ' + l.split('=')[0].toLowerCase() : ''}">${quote(l.split('=')[1] || l)}</b>`;
  }).join('')}</div>`);
fs.writeFileSync(made('index.html'), html);
const kb = f => Math.round(fs.statSync(made(f)).size / 1024) + ' KB';
console.log(`${WIDE ? "C32" : "C12"} clocked: ${N} instructions a step, ${carried.length} values carried, ${LINES} memory lines, ${TURNS} turns. index.html ${kb('index.html')}, wiring.css ${kb('wiring.css')}`);
