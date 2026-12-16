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

const root = path.resolve(import.meta.dirname, '..');
const cdp = 'http://127.0.0.1:9222';

async function tab(url) {
  const t = await (await fetch(cdp + '/json/new?about:blank', {method: 'PUT'})).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
  let id = 0;
  const wait = new Map(), subs = new Set();
  ws.onmessage = e => {
    const m = JSON.parse(e.data);
    if (m.id && wait.has(m.id)) {
      const [ok, no] = wait.get(m.id);
      wait.delete(m.id);
      m.error ? no(Error(JSON.stringify(m.error))) : ok(m.result);
    } else for (const f of subs) f(m);
  };
  const send = (method, params = {}) => new Promise((ok, no) => {
    wait.set(++id, [ok, no]);
    ws.send(JSON.stringify({id, method, params}));
  });
  await send('Page.enable');
  const loaded = new Promise(ok => subs.add(m => m.method === 'Page.loadEventFired' && ok()));
  await send('Page.navigate', {url});
  await loaded;
  return {
    async run(fn) {
      const r = await send('Runtime.evaluate', {expression: `(${fn})()`, returnByValue: true, awaitPromise: true});
      if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
      return r.result.value;
    },
    async close() { await fetch(cdp + '/json/close/' + t.id); ws.close(); },
  };
}

const suites = process.argv.slice(2);
if (!suites.length) suites.push('demo');
let failed = 0;
for (const suite of suites) {
  const fn = execFileSync('node', [path.join(import.meta.dirname, 'c12-browser.mjs'), suite], {cwd: root, maxBuffer: 1e8}).toString();
  const t = await tab('file://' + path.join(root, 'c12/index.xhtml'));
  try {
    console.log(JSON.stringify(await t.run(fn)));
  } catch (e) {
    failed++;
    console.log(suite, 'FAILED', String(e.message || e).slice(0, 400));
  } finally {
    await t.close();
  }
}
process.exit(failed ? 1 : 0);
