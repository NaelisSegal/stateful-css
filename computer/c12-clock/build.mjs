#!/usr/bin/env node
// Writes the clocked C12's page. Usage: node computer/c12-clock/build.mjs
//
// This only saves typing. It copies the boot words and the source text into data.css as they
// are, writes the one stage in stage.css.in out %STAGES% times with the lookups between stages,
// and writes the rules for each bus value, memory word and key. It never runs a program.
import fs from 'node:fs';
import path from 'node:path';
import * as M from './machine.mjs';
const { STAGES: N, BLOCK, STORES, LINE, LINES, WORDS, TURNS, PAGE, TAKE, PORT, SOURCE, SOURCE_MAX, SHOWN, state, stores, labels, chars, demo, firmware } = M;

const here = f => path.join(import.meta.dirname, f);
const read = f => fs.readFileSync(here(f), 'utf8');
const rep = (n, f, join = '') => Array.from({ length: n }, (_, i) => f(i)).join(join);
const down = (from, to, f) => from < to ? '' : rep(from - to + 1, i => f(from - i));
const consts = { STAGES: N, N, STORES, WORDS, TURNS, PAGE, TAKE, PORT, PORT2: 2 * PORT, SOURCE_MAX };
const fill = s => s.replace(/%([A-Z0-9]+)%/g, (all, k) => k in consts ? consts[k] : all);

// ---- data.css: the boot image ----
const rom = firmware.flatMap(row => row.trim().split(/\s+/));
if (rom.length > SOURCE || demo.length > SOURCE_MAX || rom.some(w => !/^[\da-f]{4}$/i.test(w))) throw Error('Bad boot image');
for (const c of demo) if (!chars.includes(c)) throw Error(`The source can't contain ${JSON.stringify(c)}`);
fs.writeFileSync(here('data.css'), `/* The boot image: word number and value. Edit and reload, no build needed. */
:root{--init-len:${demo.length};--init-window:128}
:root{
${rom.map((w, i) => `--boot${i}:${parseInt(w, 16)};`).join('\n')}
${Array.from(demo, (c, i) => `--boot${SOURCE + i}:${c.charCodeAt(0)};`).join('\n')}
}
`);

// ---- wiring.css ----
const out = ['/* Written by build.mjs from machine.mjs and stage.css.in. */'];
const add = s => out.push(s);
const named = new Set();
const prop = (n, inherits = false) => {
  // two values with one name would quietly overwrite each other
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
// a box has two places to give, across and down, so it carries two values
const timeline = n => clicks.includes(n) ? `--${n}` : `--t${n}`;
const listen = (el, own, also = []) => add(`${el}{timeline-scope:${[...own, ...(el === '.tape' ? clicks : [])].map(timeline).join()};animation:${[...own, ...also].map(n => n + ' linear both').join()};animation-timeline:${[...own, ...also].map(timeline).join()}}`);
listen('.tape', tape); listen('.log', stores); listen('.bus', state, clicks);
add(`.ev b{view-timeline-name:if(${rep(TAKE, j => `style(--rel:${j + 1}):--ev${j + 1};`)}else:--pv)}`);
for (const n of carried) prop(n + '-new', true);
for (let i = 0; i < carried.length; i += 2) {
  const [a, b] = carried.slice(i, i + 2);
  add(`.out>b:nth-of-type(${i / 2 + 1}){--is:var(--${a}-new);${b ? `--and:var(--${b}-new);view-timeline:${timeline(a)} inline,${timeline(b)} block` : `view-timeline:${timeline(a)} inline`}}`);
}
for (const n of 'before near i rel k is and'.split(' ')) prop(n, true);
for (const n of 'pvk fresh same undo do go'.split(' ')) prop(n, true);
prop('count');

// memory: a line's animation runs in the step after a write to it
for (let g = 0; g < LINES / 16; g++) {
  prop('hit' + g);
  add(`.ram{--hit${g}:if(style(--up:0):1;${rep(STORES, i => `style(--group${i}:${g})`, ' or ')}:1;else:0)}`);
}
for (let i = 0; i < STORES; i++) { prop('group' + i); add(`.ram{--group${i}:round(down,(var(--l${i}) + 15) / 16 - 1)}`); }
add(`.ram{${rep(LINES, n => `--p${n}:if(style(--hit${n >> 4}:0):var(--hold);style(--up:0) or ${rep(STORES, i => `style(--l${i}:${n + 1})`, ' or ')}:var(--load);else:var(--hold));`, '\n')}}`);
// A line written in two steps running would keep its first value: Chrome reads a running
// animation again only when something about it changes, so its duration changes every step.
add(`.ram{--hold:1ms infinite paused;--load:if(style(--beat:0):2ms infinite;else:3ms infinite);animation:${rep(LINES, n => `line${n} var(--p${n})`, ',')}}`);
// the step after that, the line is paused, and Chrome reads its value once more: it finds
// the same words in the older half of the log
for (let n = 0; n < LINES; n++) add(`@keyframes line${n}{0%,100%{${rep(LINE, w =>
  `--m${n * LINE + w}:if(style(--up:0):var(--boot${n * LINE + w},0);${['', 'o'].map(p => rep(STORES, i => `style(--${p}l${i}:${n + 1}):var(--${p}d${i}_${w});`)).join('')}else:var(--boot${n * LINE + w},0));`)}}}`);

// reading a word: one hex digit of the address at a time
for (let h = 0; h < 16; h++) for (let m = 0; m < 16; m++)
  fn(`ram${h}-${m}`, ['l'], `if(${rep(15, l => `style(--l:${l}):var(--m${h * 256 + m * 16 + l});`)}else:var(--m${h * 256 + m * 16 + 15}))`);
for (let h = 0; h < 16; h++) fn(`ram${h}`, ['m', 'l'], `if(${rep(15, m => `style(--m:${m}):--ram${h}-${m}(var(--l));`)}else:--ram${h}-15(var(--l)))`);
fn('ram', ['at'], `--digits(round(down,var(--at) / 256),mod(round(down,var(--at) / 16),16),mod(var(--at),16))`);
fn('digits', ['h', 'm', 'l'], `if(${rep(15, h => `style(--h:${h}):--ram${h}(var(--m),var(--l));`)}else:--ram15(var(--m),var(--l)))`);
fn('and', ['l', 'h'], `calc(${rep(16, i => `${2 ** i} * mod(round(down,var(--l) / ${2 ** i}),2) * mod(round(down,var(--h) / ${2 ** i}),2)`, ' + ')})`);
add(read('alu.css.in'));

// the circuit
const circuit = [], declare = s => { for (const [, n] of s.matchAll(/^--([\w-]+):/gm)) prop(n); circuit.push(s); };
for (const n of 'ip g n lo hi y k'.split(' ')) prop(n + '0');
add(`.cpu{${rep(16, j => `--q0_${j}:var(--r${j});`)}${rep(STORES, i => `--a0_${i}:-1;--v0_${i}:0;`)}}`);
for (let j = 0; j < 16; j++) prop(`q0_${j}`);
for (let i = 0; i < STORES; i++) { prop(`a0_${i}`); prop(`v0_${i}`); }
const stage = fill(read('stage.css.in')).replace(/\/\*[\s\S]*?\*\/\n?/g, '').trim();
for (let s = 1; s <= N; s++) {
  const p = s - 1, b = Math.floor(p / BLOCK), first = b * BLOCK + 1;
  const reg = x => `if(${down(p, first, i => `style(--t${i}:var(--${x}${s})):var(--x${i});`)}${rep(15, j => `style(--${x}${s}:${j}):var(--q${b}_${j});`)}else:var(--q${b}_15))`;
  const mem = at => `if(${down(p, first, i => `style(--e${i}:var(--${at})):var(--x${i});`)}${down(STORES - 1, 0, i => `style(--a${b}_${i}:var(--${at})):var(--v${b}_${i});`)}else:--ram(var(--${at})))`;
  const link = `if(${down(p, first, i => `style(--t${i}:15):var(--x${i});`)}else:var(--q${b}_15))`;
  declare(stage.replace(/S(?=[:)\]])/g, s).replace(/P(?=[:)\]])/g, p)
    .replace(/\[reg (\w)\]/g, (_, x) => reg(x)).replace(/\[mem (\w+)\]/g, (_, a) => mem(a)).replace('[link]', link));
  if (s % BLOCK && s !== N) continue;
  // end of a block: copy the registers and the list of stores
  const e = b + 1;
  for (let j = 0; j < 16; j++) declare(`--q${e}_${j}:if(${down(s, first, i => `style(--t${i}:${j}):var(--x${i});`)}else:var(--q${b}_${j}));`);
  for (let i = 0; i < STORES; i++) for (const [to, from] of [['a', 'e'], ['v', 'x']])
    declare(`--${to}${e}_${i}:if(style(--n${s}:var(--n${first - 1})):var(--${to}${b}_${i});${rep(s - first + 1, z => `style(--n${first + z}:${i + 1}) and (not style(--e${first + z}:-1)):var(--${from}${first + z});`)}else:var(--${to}${b}_${i}));`);
}
add(`@container style(--go:1){.cpu{\n${circuit.join('\n')}\n}}`);

// what goes back on the bus
const E = Math.ceil(N / BLOCK);
add(`.cpu{${rep(16, j => `--r${j}-new:if(style(--edit:1):${j === 1 ? SOURCE : j === 2 ? `calc(${SOURCE} + var(--len-new))` : 0};style(--go:1):var(--q${E}_${j});else:var(--r${j}));`, '\n')}}`);
// The keys waiting on the tape. Run and Step are taken alone. Editing keys (Restart, Clear,
// Backspace, the arrows and the characters) are taken up to TAKE at once, each one working on
// what the key before it left; a typed character is a store.
for (const n of ['len0', 'window0', 'edit0', 'edit']) prop(n);
add('.cpu{--len0:var(--len);--window0:var(--window);--edit0:0}');
for (let j = 1; j <= TAKE; j++) {
  const p = j - 1;
  for (const n of ['key', 'typed', 'letter', 'len', 'window', 'edit']) prop(n + j);
  add(`.cpu{--key${j}:if(${j === 1 ? 'style(--do:99):0;else:var(--do)' : `style(--key${p} < 3) or style(--up:0) or style(--undo:1) or style(--st:0):0;style(--turn${j}:0):0;style(--new${j} < 3):0;else:var(--new${j})`});
--typed${j}:if(style(--key${j} < 8) or style(--len${p}:${SOURCE_MAX}):0;else:1);
--letter${j}:if(style(--typed${j}:0):0;${Array.from(chars, (c, i) => `style(--key${j}:${i + 8}):${c.charCodeAt(0)};`).join('')}else:0);
--len${j}:if(style(--typed${j}:1):calc(var(--len${p}) + 1);style(--key${j}:4):0;style(--key${j}:5):max(0,var(--len${p}) - 1);else:var(--len${p}));
--window${j}:if(style(--key${j}:6):mod(var(--window${p}) - 1,256);style(--key${j}:7):mod(var(--window${p}) + 1,256);else:var(--window${p}));
--edit${j}:if(style(--typed${j}:1) or style(--key${j}:3) or style(--key${j}:4) or style(--key${j}:5):1;else:var(--edit${p}))}`);
  if (j === 1) continue;
  prop('new' + j); prop('turn' + j);
  add(`.cpu{--new${j}:mod(var(--ev${j}),64);--turn${j}:calc(1 - min(1,abs(round(down,var(--ev${j}) / 64) - var(--at) - ${j})))}`);
}
add(`.cpu{--edit:if(style(--do:99):1;else:var(--edit${TAKE}));
--at-new:if(style(--do:99):0;else:calc(var(--at)${rep(TAKE, j => ` + min(1,var(--key${j + 1}))`)}));
--lk-new:if(style(--do:99):0;${down(TAKE, 1, j => `style(--key${j} > 0):var(--key${j});`)}else:var(--lk));
--len-new:if(style(--do:99):var(--init-len);else:var(--len${TAKE}));--window-new:if(style(--do:99):var(--init-window);else:var(--window${TAKE}))}`);
for (let i = 0; i < STORES; i++) {
  prop(`sa${i}`); prop(`sv${i}`);
  add(`.cpu{--sa${i}:if(${i < TAKE ? `style(--typed${i + 1}:1):calc(${SOURCE} + var(--len${i}));` : ''}style(--go:1):var(--a${E}_${i});else:-1);--sv${i}:if(${i < TAKE ? `style(--typed${i + 1}:1):var(--letter${i + 1});` : ''}style(--go:1):var(--v${E}_${i});else:0);
--l${i}-new:if(style(--sa${i}:-1):0;else:calc(round(down,var(--sa${i}) / ${LINE}) + 1));--ol${i}-new:var(--l${i})}`);
}
// each store hands over its whole line: the newest store to each word, or the word as it was
for (let i = 0; i < STORES; i++) for (let w = 0; w < LINE; w++) {
  const at = `calc((var(--l${i}-new) - 1) * ${LINE} + ${w})`;
  prop(`word${i}_${w}`);
  add(`.cpu{--word${i}_${w}:if(style(--l${i}-new:0):-1;else:${at});--d${i}_${w}-new:if(style(--word${i}_${w}:-1):0;${down(STORES - 1, 0, j => `style(--sa${j}:var(--word${i}_${w})):var(--sv${j});`)}else:--ram(var(--word${i}_${w})));--od${i}_${w}-new:var(--d${i}_${w})}`);
}

// keys
labels.forEach((l, i) => add(`.key${i + 1}{anchor-name:--key${i + 1}}.keys>details:nth-of-type(${i + 1})>summary{position-anchor:--key${i + 1}}.turn:has(>.keys>details:nth-of-type(${i + 1})[open]){--k:${i + 1}}`));

// the text, register and memory panels
const printable = i => chars.includes(String.fromCharCode(i));
add('@counter-style glyph{system:fixed 0;symbols:' + rep(91, i => i === 10 ? '"\\A "' : printable(i) && i !== 32 ? `"${String.fromCharCode(i)}"` : i === 32 ? '" "' : '""', ' ') + '}');
for (let i = 0; i < SHOWN; i++) { prop('char' + i, true); prop('from' + i); }
add(`.source{${rep(SHOWN, i => `--from${i}:if(style(--st:0):-1;else:calc(${SOURCE} + max(0,var(--len) - ${SHOWN}) + ${i}));--char${i}:if(style(--from${i}:-1):0;style(--len > ${i}):--ram(var(--from${i}));else:0);`, '\n')}}`);
add(`.source{transition-property:${rep(SHOWN, i => `--char${i}`, ',')}}`);
add(`.source::before{counter-reset:${rep(SHOWN, i => `c${i} var(--char${i})`, ' ')};content:${rep(SHOWN, i => `counter(c${i},glyph)`, ' ')}}`);
for (let i = 0; i < 16; i++) prop('row' + i);
add(`.mem{${rep(16, i => `--row${i}:calc(16 * var(--window) + ${i});`)}counter-reset:${rep(16, i => `d${i} if(style(--row${i}:-1):0;else:--ram(var(--row${i})))`, ' ')}}`);
add(`.regs{counter-reset:${rep(16, i => `d${i} var(--r${i})`, ' ')}}`);
for (const n of ['mem', 'regs']) add(`.${n}::before{content:${rep(16, i => (n === 'regs' ? `"${i.toString(16).toUpperCase()} " ` : '') + `counter(d${i},word) ${i % 4 === 3 ? '"\\A "' : '"   "'}`, ' ')}}`);
fs.writeFileSync(here('wiring.css'), out.join('\n') + '\n');

// ---- the page ----
fs.writeFileSync(here('control.out.css'), fill(read('control.css')) + fill(read('view.css')));
const sheets = ['data.css', 'wiring.css', 'control.out.css'];
const head = [`<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; img-src data:; base-uri 'none'; form-action 'none'">`,
  `<link rel="icon" href="data:,">`, ...sheets.map(f => `<link rel="stylesheet" href="${f}">`)].join('\n');
const keys = labels.map((l, i) => `<details><summary class="key" aria-label="${l}"></summary></details>`).join('');
const turn = `<div class="turn"><div class="keys">${keys}</div><div class="ports ev"><div class="port"><i></i><b></b></div></div></div>`;
const show = 'source size status stats left-over regs mem addr value'.split(' ').map(c => `<div class="show ${c}"></div>`).join('');
const machine = `<div class="tape"><div class="turns">\n${`<div class="page">${turn.repeat(PAGE)}</div>\n`.repeat(TURNS / PAGE)}</div>
<div class="log"><div class="ram"><div class="bus"><div class="cpu"><div class="ports"><div class="port out"><i></i>${'<b></b>'.repeat(Math.ceil(carried.length / 2))}</div></div></div>${show}</div></div></div></div>`;
const html = read('page.html').replace('<!-- @head -->', () => head).replace('<!-- @machine -->', () => machine)
  .replace('<!-- @keypad -->', () => rep(36, i => `<b class="key${i + 8}">${chars[i]}</b>`));
fs.writeFileSync(here('index.html'), html);
const kb = f => Math.round(fs.statSync(here(f)).size / 1024) + ' KB';
console.log(`C12 clocked: ${N} instructions a step, ${carried.length} values carried, ${LINES} memory lines, ${TURNS} turns. index.html ${kb('index.html')}, wiring.css ${kb('wiring.css')}`);
