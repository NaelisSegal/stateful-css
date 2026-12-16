// Run on either side of a change. The same image works with the 4K and 64K pages.
// Supply paths to built pages, oldest first. No model or RAM inspection in the timed loop.
import assert from 'node:assert/strict';
import { pathToFileURL } from 'node:url';
import { tab } from './tab.mjs';

const pages = process.argv.slice(2);
if (!pages.length) pages.push('computer/c12-clock/index.html');
const rounds = Number(process.env.ROUNDS || 3);
if (!Number.isInteger(rounds) || rounds < 1) throw Error('ROUNDS must be a positive integer');
const stores = 2048;
const upper = process.env.UPPER === '1';
// Write 0800..0FFF in ascending order with a descending counter. One ST per four
// instructions. Every full clock step ends on the sixteenth store.
// For UPPER=1 replace LA 800 with HI D F8 (RD starts at zero) to finish right at FFFF.
const image = [0x1100, 0x2108, upper ? 0x2df8 : 0xf800, 0x51d0, 0x3d01, 0x31ff, 0xc1fc, 0x0001];

async function setup(rom) {
  const tape = document.querySelector('.tape');
  tape.style.display = 'none';
  document.querySelectorAll('.turn [open]').forEach(d => d.open = false);
  rom.forEach((w, i) => document.documentElement.style.setProperty('--boot' + i, w));
  document.body.offsetWidth;
  tape.style.display = '';
  const css = getComputedStyle(document.querySelector('.cpu'));
  for (let i = 0; i < 5; i++) await new Promise(requestAnimationFrame);
  if (+css.getPropertyValue('--st') !== 3) throw Error('boot failed');
}

async function timeRun() {
  const css = getComputedStyle(document.querySelector('.cpu'));
  const read = n => +css.getPropertyValue('--' + n);
  let hidden = document.hidden;
  const onVisibility = () => { hidden ||= document.hidden; };
  document.addEventListener('visibilitychange', onVisibility);
  const start = performance.now();
  document.querySelector('summary.key').click();
  while (read('st') !== 1) {
    if (performance.now() - start > 300000) throw Error('did not halt at PC ' + read('pc'));
    await new Promise(requestAnimationFrame);
  }
  document.removeEventListener('visibilitychange', onVisibility);
  if (hidden) throw Error('Page lost visibility during the benchmark. Discard this run.');
  return { ms: performance.now() - start, n: read('cyc') + 65536 * read('mega') };
}

function check(count, base) {
  const css = getComputedStyle(document.querySelector('.cpu'));
  const raw = n => css.getPropertyValue('--' + n);
  const packed = raw('used0') !== '';
  for (let i = 0; i < count; i++) {
    const at = base + i;
    const terms = packed && raw('triple' + Math.floor(at / 3)).match(/\d+/g);
    const word = packed ? +(terms?.[2 * (at % 3)]) : +raw('m' + at);
    if (word !== count - i) throw Error('wrong word at ' + at + ': ' + word);
  }
}

for (const page of pages) {
  const t = await tab();
  try {
    await t.goto(pathToFileURL(page).href);
    await t.send('Performance.enable', {timeDomain: 'threadTicks'});
    const cpu = async () => (await t.send('Performance.getMetrics')).metrics.find(m => m.name === 'ThreadTime').value;
    const times = [], threads = [];
    for (let i = 1; i <= rounds; i++) {
      await t.evaluate(`(${setup})(${JSON.stringify(image)})`);
      const before = await cpu();
      const { ms, n } = await t.evaluate(`(${timeRun})()`);
      const thread = (await cpu() - before) * 1000;
      assert.equal(n, 4 * stores + 4);
      await t.evaluate(`(${check})(${stores},${upper ? 0xf800 : 0x800})`);
      times.push(ms); threads.push(thread);
      console.log(`${page} #${i}  ${n} instructions, ${stores} stores checked, ${Math.round(ms)} ms wall, ${Math.round(thread)} ms CPU`);
    }
    const median = a => {
      a.sort((x, y) => x - y);
      return (a[Math.floor((a.length - 1) / 2)] + a[Math.floor(a.length / 2)]) / 2;
    };
    console.log(`median  ${Math.round(median(times))} ms wall, ${Math.round(median(threads))} ms CPU`);
  } finally {
    await t.close();
  }
}
