// How fast the clocked computer is at different work. Median of three runs of each, from the
// click on Run until it halts, and the time Chrome's main thread was busy.
//
//   node computer/tests/c12-clock-bench.mjs                  every job, the page in c12-clock
//   node computer/tests/c12-clock-bench.mjs a.html b.html    other built pages
//   JOBS=stores,copy ROUNDS=1 node computer/tests/c12-clock-bench.mjs
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { tab } from './tab.mjs';
import { cpu } from './processor.mjs';
import { assemble } from '../c12-clock/seed.mjs';

const jobs = {
  arithmetic: 'LW 1 1800\n:A\nAI 2 01\nAI 3 01\nAI 1 FF\nNZ 1 @A\nHL',
  'compare and jump': 'LW 1 0C00\n:A\nAI 2 01\nBE 23 @B\nBE 23 @B\nBE 23 @B\nBE 23 @B\nAI 1 FF\nNZ 1 @A\n:B\nHL',
  calls: 'LW 1 0400\n:A\nCL @B\nAI 1 FF\nNZ 1 @A\nHL\n:B\nPU F\nPU 1\nCL @C\nPO 1\nPO F\nRT\n:C\nRT',
  stores: 'LW 1 0800\nLW D 2000\n:A\nST 1D0\nAI D 01\nAI 1 FF\nNZ 1 @A\nHL',
  'scattered stores': 'LW 1 0800\nLW D 2000\n:A\nST 1D0\nAI D 1B\nAI 1 FF\nNZ 1 @A\nHL',
  'copy by loop': 'LW 2 4000\nLW 3 0400\n:A\nLD 410\nST 420\nAI 1 01\nAI 2 01\nAI 3 FF\nNZ 3 @A\nHL',
  'block copy': 'LW 2 4000\nLW 3 0400\nCP\nHL',
};
const rounds = Number(process.env.ROUNDS || 3);
const names = process.env.JOBS?.split(',') ?? Object.keys(jobs);
const pages = process.argv.slice(2);
if (!pages.length) pages.push(path.join(import.meta.dirname, '../c12-clock/index.html'));

async function setup(image) {
  const tape = document.querySelector('.tape'), s = document.documentElement.style;
  tape.style.display = 'none';
  document.querySelectorAll('.turn [open]').forEach(d => d.open = false);
  document.body.offsetWidth;
  s.cssText = '';
  image.forEach((w, i) => s.setProperty('--boot' + i, w));
  document.body.offsetWidth;
  tape.style.display = '';
  for (let i = 0; i < 8; i++) await new Promise(requestAnimationFrame);
}
async function run() {
  const css = getComputedStyle(document.querySelector('.cpu')), read = n => +css.getPropertyValue('--' + n);
  const start = performance.now();
  document.querySelector('summary.key').click();
  while (read('st') !== 1) {
    if (performance.now() - start > 300000) throw Error('did not halt at PC ' + read('pc'));
    await new Promise(requestAnimationFrame);
  }
  const ms = performance.now() - start;
  return { ms, n: read('cyc') + 65536 * read('mega'), fault: read('flt'), r: Array.from({ length: 16 }, (_, i) => read('r' + i)).join() };
}

for (const page of pages) {
  const t = await tab();
  try {
    await t.goto(pathToFileURL(path.resolve(page)).href);
    await t.send('Performance.enable', { timeDomain: 'threadTicks' });
    const busy = async () => (await t.send('Performance.getMetrics')).metrics.find(m => m.name === 'ThreadTime').value * 1000;
    console.log(page);
    for (const name of names) {
      const image = assemble('AT 0000\n' + jobs[name]), model = cpu(image), runs = [];
      let n = 0;
      while (!model.halt) { model.run(1); n++; }
      for (let i = 0; i < rounds; i++) {
        await t.evaluate(`(${setup})(${JSON.stringify(image)})`);
        const before = await busy(), got = await t.evaluate(`(${run})()`);
        if (got.fault || got.n !== n || got.r !== [...model.r].join()) throw Error(`${name}: wrong result ${JSON.stringify(got)}`);
        runs.push([got.ms, await busy() - before]);
      }
      const median = k => runs.map(r => r[k]).sort((a, b) => a - b)[runs.length >> 1];
      console.log(`  ${name.padEnd(17)} ${String(n).padStart(6)} instructions  ${(median(0) / 1000).toFixed(2).padStart(6)} s  ${(median(1) / 1000).toFixed(2).padStart(6)} s busy  ${String(Math.round(n / median(0) * 1000)).padStart(6)} a second`);
    }
  } finally {
    await t.close();
  }
}
