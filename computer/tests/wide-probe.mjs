#!/usr/bin/env node
// What Chrome can do with numbers wider than 16 bits, measured, for a wider processor.
//
//   CDP=http://127.0.0.1:9222 node computer/tests/wide-probe.mjs
//
// Two things are asked. Sums: is CSS arithmetic exact for numbers of 24, 32 and 48 bits, in the
// kinds of value the machine uses? And the bus: a value goes from one step of the clock to the
// next as a distance in px (see c12-clock/control.css), which is 0 to 131,072 today. How long
// can that distance be before a value comes back changed?
//
// What it said on 20 December 2026, in Chrome 159 on a Mac:
//
// * Inside one expression the arithmetic is exact up to 53 bits. 24 bits times 24 bits is right
//   in one go. 32 bits times 32 bits is not, and is right when one side is taken in two halves.
// * A registered integer that is written out as it stands holds -2^31 to 2^31 - 1. So 32 bits
//   fit with a sign, and not without.
// * But a registered integer that a sum made keeps six digits when something else reads it:
//   999,999 gets through and 1,000,001 arrives as 1,000,000. A function or round() doesn't
//   help. A `>` in a style query on a registered integer is as coarse. `:` (equal) was right.
//   The machine's values are all such sums, from one instruction to the next. That is why a
//   word is 16 bits now.
// * A value that isn't registered is text, and gets through whole, up to 53 bits. Memory keeps
//   three 16-bit words in one that way. A 32-bit word with a 16-bit one, or two of 24 bits, fit.
// * A value that came over the bus is exact also when it is used in a sum, however long. The
//   distance can be 2^24 px with no zoom, 2^23 with the root's `zoom` up to 3, 2^22 at 5. It is
//   2^17 now. So one box could carry 22 bits, and not 32.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { tab } from './tab.mjs';

const X = 2 ** 32 - 1, big = n => BigInt(n);
const css = [], html = [], sums = [];
css.push(...['i', 'a', 'b', 'c'].map(n => `@property --${n}{syntax:"<integer>";inherits:false;initial-value:0}`));
css.push(...['na'].map(n => `@property --${n}{syntax:"<number>";inherits:false;initial-value:0}`));
css.push('@function --low(--x <integer>) returns <integer>{result:mod(var(--x),65536)}');
css.push('@function --same(--x <integer>) returns <integer>{result:var(--x)}');
// a style with data-child in it puts that part on a child, and the answer is read there
const sum = (name, style, want) => {
  sums.push({ name, want: String(want) });
  const [own, child] = style.split('" data-child="');
  html.push(child ? `<div style="${own}"><p class="sum" style="${child}"></p></div>` : `<p class="sum" style="${style}"></p>`);
};

// Every check ends in a small number, 5 if it went right: a big one is not written out in full.
const S = 2 ** 31;
for (const n of [65535, 999999, 1000001, 2 ** 24 - 1, 2 ** 24 + 1, 2 ** 31 - 1, 2 ** 31, X, 2 ** 48 - 1, 2 ** 53 - 1]) {
  const bits = Math.ceil(Math.log2(n + 1)), what = `${bits} bits (${n})`;
  sum(`a registered integer holds ${what}`, `--a:${n};--i:calc(var(--a) - ${n - 5})`, 5);
  sum(`  also when a sum made it`, `--b:1;--a:calc(${n - 1} + var(--b));--i:calc(var(--a) - ${n - 5})`, 5);
  sum(`  and a child can take it from its parent`, `--v:calc(${n - 1} + 1)" data-child="--i:calc(var(--v) - ${n - 5})`, 5);
  sum(`a registered number holds ${what}`, `--na:${n};--i:calc(var(--na) - ${n - 5})`, 5);
  sum(`a value that isn't registered holds ${what}`, `--u:${n};--i:calc(var(--u) - ${n - 5})`, 5);
  sum(`  also when a sum made it`, `--b:1;--u:calc(${n - 1} + var(--b));--i:calc(var(--u) - ${n - 5})`, 5);
}
// can a made number over 999,999 get through some other way?
css.push('@function --inc(--x <integer>) returns <integer>{result:calc(var(--x) + 1)}');
sum('a number of 24 bits that a function made', `--i:calc(--inc(${2 ** 24 - 2}) - ${2 ** 24 - 6})`, 5);
sum('a number of 24 bits that a sum made, rounded', `--b:1;--a:round(${2 ** 24 - 2} + var(--b));--i:calc(var(--a) - ${2 ** 24 - 6})`, 5);
// 32 bits with a sign fit a registered integer: -2^31 to 2^31 - 1. --a and --b are registered
// integers that are written here as they stand, --ua and --ub are not registered.
const wrap = e => `calc(mod(${e} + ${S},4294967296) - ${S})`, signed = n => n >= S ? n - 2 ** 32 : n;
const m32 = (a, b) => Number(big(a) * big(b) % big(2 ** 32));
sum('with a sign: the lowest, -2147483648, is held', `--a:${-S};--i:calc(var(--a) + ${S + 5})`, 5);
{
  const a = X - 7, b = X - 100, a2 = 0x9abcdef1, b2 = 0xfedcba97, r2 = m32(a2, b2);
  const halves = (x, y) => `var(--lo) * var(${y}) + mod(var(--hi) * mod(var(${y}),65536),65536) * 65536`, parts = x => `--lo:mod(var(${x}),65536);--hi:round(down,var(${x}) / 65536)`;
  sum('with a sign: add two and wrap at 32 bits', `--a:${signed(a)};--b:${signed(b)};--i:calc(${wrap('var(--a) + var(--b)')} - ${signed((a + b) % 2 ** 32) - 5})`, 5);
  sum('with a sign: take one from another and wrap', `--a:${signed(5)};--b:${signed(a2)};--i:calc(${wrap('var(--a) - var(--b)')} - ${signed((5 - a2 + 2 ** 33) % 2 ** 32) - 5})`, 5);
  sum('with a sign: 32 bits times 32 bits in one go', `--a:${signed(a2)};--b:${signed(b2)};--i:calc(${wrap('var(--a) * var(--b)')} - ${signed(r2) - 5})`, 5);
  // a = hi * 65536 + lo, with lo from 0 to 65535: each product is below 2^53
  sum('with a sign: 32 bits times 32 bits in halves', `--a:${signed(a2)};--b:${signed(b2)};${parts('--a')};--i:calc(${wrap(halves('--a', '--b'))} - ${signed(r2) - 5})`, 5);
  sum('with a sign: the low 16 bits', `--a:${signed(a2)};--i:calc(mod(var(--a),65536) - ${(a2 & 65535) - 5})`, 5);
  sum('with a sign: the high 16 bits, without the sign', `--a:${signed(a2)};--i:calc(mod(round(down,var(--a) / 65536),65536) - ${(a2 >>> 16) - 5})`, 5);
  sum('with a sign: is one greater than the one below (style query)', `--a:${signed(a2)};--i:if(style(--a > ${signed(a2) - 1}):5;else:0)`, 5);
  sum('  and not greater than itself', `--a:${signed(a2)};--i:if(style(--a > ${signed(a2)}):0;else:5)`, 5);
  sum('with a sign: is one equal to itself (style query)', `--a:${signed(a2)};--i:if(style(--a:${signed(a2)}):5;else:0)`, 5);
  sum('  and not equal to the one below', `--a:${signed(a2)};--i:if(style(--a:${signed(a2) - 1}):0;else:5)`, 5);
  sum('with a sign: given to a function and back', `--a:${signed(a2)};--i:calc(--same(var(--a)) - ${signed(a2) - 5})`, 5);
  sum('not registered, no sign: add two and cut to 32 bits', `--ua:${a};--ub:${b};--i:calc(mod(var(--ua) + var(--ub),4294967296) - ${(a + b) % 2 ** 32 - 5})`, 5);
  sum('not registered, no sign: 32 bits times 32 bits in one go', `--ua:${a2};--ub:${b2};--i:calc(mod(var(--ua) * var(--ub),4294967296) - ${r2 - 5})`, 5);
  sum('not registered, no sign: 32 bits times 32 bits in halves', `--ua:${a2};--ub:${b2};${parts('--ua')};--i:calc(mod(${halves('--ua', '--ub')},4294967296) - ${r2 - 5})`, 5);
  sum('not registered, no sign: is one greater than the one below (style query)', `--ua:${a2};--i:if(style(--ua > ${a2 - 1}):5;else:0)`, 5);
  sum('  and not greater than itself', `--ua:${a2};--i:if(style(--ua > ${a2}):0;else:5)`, 5);
}
sum('24 bits times 24 bits in one go, cut to 24 bits', `--a:${2 ** 24 - 1};--b:${2 ** 24 - 3};--i:calc(mod(var(--a) * var(--b),16777216) - ${Number(big(2 ** 24 - 1) * big(2 ** 24 - 3) % big(2 ** 24)) - 5})`, 5);
sum('three 16-bit words in one value, as memory has them now', `--u:calc(65535 + 65536 * 65534 + 4294967296 * 65533);--i:calc(mod(round(down,var(--u) / 4294967296),65536) - 65528)`, 5);
sum('a 32-bit word and a 16-bit one in one value: the first', `--u:calc(${X - 7} + 4294967296 * 65533);--i:calc(mod(var(--u),4294967296) - ${X - 12})`, 5);
sum('  and the second', `--u:calc(${X - 7} + 4294967296 * 65533);--i:calc(round(down,var(--u) / 4294967296) - 65528)`, 5);
sum('two 24-bit words in one value: the first', `--u:calc(${2 ** 24 - 8} + 16777216 * ${2 ** 24 - 3});--i:calc(mod(var(--u),16777216) - ${2 ** 24 - 13})`, 5);
sum('  and the second', `--u:calc(${2 ** 24 - 8} + 16777216 * ${2 ** 24 - 3});--i:calc(round(down,var(--u) / 16777216) - ${2 ** 24 - 8})`, 5);
css.push('.sum{margin:0}');

// The bus, as in c12-clock: a box in a port, a view timeline whose window is shifted by the
// value, and an animation further out that turns it back into a number.
const ports = [17, 20, 21, 22, 23, 24, 25], zooms = [1, 0.25, 0.9, 1.1, 1.25, 2, 3, 5];
css.push('@property --v{syntax:"<integer>";inherits:true;initial-value:0}', '@property --n{syntax:"<integer>";inherits:false;initial-value:0}');
css.push('.ports{position:absolute;top:0;left:0;width:0;height:0;overflow:clip;visibility:hidden;pointer-events:none}');
css.push('.listen{timeline-scope:--tv;animation-timing-function:linear;animation-fill-mode:both;animation-timeline:--tv}');
css.push('.port>b{position:absolute;width:0;height:0;top:0;view-timeline-name:--tv;view-timeline-axis:inline;view-timeline-inset:calc(1px * var(--n)) calc(-1px * var(--n))}');
const rand = (seed => () => (seed = Math.imul(seed ^ seed >>> 15, 0x2c1b3c6d) + 0x9e3779b9 | 0, (seed >>> 0) / 2 ** 32))(7);
const sent = {};
for (const p of ports) {
  const P = 2 ** p;
  css.push(`@keyframes v${p}{0%{--v:0}100%{--v:${P}}}`, `.p${p}{animation-name:v${p}}`,
    `.p${p} .port{position:absolute;top:0;left:0;width:${P}px;height:${P}px;overflow:hidden;contain:strict}`,
    `.p${p} .port>i{display:block;width:${2 * P}px;height:${2 * P}px}`, `.p${p} .port>b{left:${P}px}`);
  sent[p] = [0, 1, 2, 3, 255, 65535, P / 2 - 1, P / 2, P / 2 + 1, P - 3, P - 2, P - 1, ...Array.from({ length: 48 }, () => Math.floor(rand() * P))];
  // the value is read as it stands, and by a child that uses it in a sum, as the machine does
  for (const n of sent[p]) html.push(`<div class="listen p${p}"><p class="used" style="--i:calc(var(--v) - ${n - 5})"></p><div class="ports"><div class="port"><i></i><b style="--n:${n}"></b></div></div></div>`);
}

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'wide-')), file = path.join(dir, 'probe.html');
fs.writeFileSync(file, `<!doctype html><meta charset="utf-8"><style>\n${css.join('\n')}\n</style>\n${html.join('\n')}\n`);
const b = await tab();
try {
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1000, height: 1000, deviceScaleFactor: 1, mobile: false });
  await b.goto('file://' + file);
  const frames = 'await new Promise(requestAnimationFrame); await new Promise(requestAnimationFrame); await new Promise(requestAnimationFrame);';
  console.log((await b.evaluate('navigator.userAgent')).match(/Chrome\/[\d.]+/)[0]);
  const got = await b.evaluate(`(async () => { ${frames} return [...document.querySelectorAll('.sum')].map(e => getComputedStyle(e).getPropertyValue('--i')); })()`);
  console.log('\nSums');
  sums.forEach((s, i) => console.log(`${got[i] === s.want ? ' exact' : ' WRONG'}  ${s.name}${got[i] === s.want ? '' : `: off by ${got[i] - s.want}`}`));
  console.log(`\nThe bus: of ${sent[17].length} values, how many came back changed, by the longest distance in px: read as they stand / used in a sum.\nzoom is the CSS property on the root.`);
  for (const zoom of zooms) {
    const [read, used] = await b.evaluate(`(async () => { document.documentElement.style.zoom = ${zoom}; ${frames} return [[...document.querySelectorAll('.listen')].map(e => +getComputedStyle(e).getPropertyValue('--v')), [...document.querySelectorAll('.used')].map(e => +getComputedStyle(e).getPropertyValue('--i'))]; })()`);
    let at = 0; const line = [];
    for (const p of ports) {
      const bad = sent[p].filter((n, i) => n !== read[at + i]).length, lost = sent[p].filter((n, i) => used[at + i] !== 5).length; at += sent[p].length;
      line.push(`2^${p} ${bad || 'none'}/${lost || 'none'}`);
    }
    console.log(`  zoom ${String(zoom).padEnd(4)}  ${line.join(',  ')}`);
  }
} finally {
  await b.close();
  fs.rmSync(dir, { recursive: true });
}
