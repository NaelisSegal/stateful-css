// Runs the C12 browser suites in a Chrome started with remote debugging on port 9222 and prints one
// result line a suite. Each suite gets a fresh tab of its own, closed afterwards.
//
//   node computer/tests/c12-run.mjs demo edit isa boundary cross tail
//   C12_SOURCE=computer/c12/factorial.asm node computer/c12/build.mjs && \
//   C12_SOURCE=computer/c12/factorial.asm node computer/tests/c12-run.mjs factorial && node computer/c12/build.mjs
//
// The tab is driven over a bare CDP socket. Through the DevTools MCP the same clicks took
// three to five times longer on a deep page (its instrumentation follows every style change),
// so timings from there say little about what a person at the page gets.
import {execFileSync} from 'node:child_process';
import path from 'node:path';
import {tab} from './tab.mjs';

const root = path.resolve(import.meta.dirname, '..');
const suites = process.argv.slice(2);
if (!suites.length) suites.push('demo');
let failed = 0;
for (const suite of suites) {
  const fn = execFileSync('node', [path.join(import.meta.dirname, 'c12-browser.mjs'), suite], {cwd: root, maxBuffer: 1e8}).toString();
  const t = await tab();
  try {
    await t.goto('file://' + path.join(root, 'c12/index.xhtml'));
    console.log(JSON.stringify(await t.evaluate(`(${fn})()`)));
  } catch (e) {
    failed++;
    console.log(suite, 'FAILED', String(e.message || e).slice(0, 400));
  } finally {
    await t.close();
  }
}
process.exit(failed ? 1 : 0);
