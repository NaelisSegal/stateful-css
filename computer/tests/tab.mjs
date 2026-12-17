// A headless Chrome with remote debugging: CDP is its address. Only close the tab this test created.
const cdp = process.env.CDP || 'http://127.0.0.1:9222';

export async function tab() {
  const t = await (await fetch(cdp + '/json/new?about:blank', {method: 'PUT'})).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  const pending = new Map();
  let id = 0, load;
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    pending.set(++id, {resolve, reject});
    ws.send(JSON.stringify({id, method, params}));
  });
  ws.onmessage = e => {
    const m = JSON.parse(e.data);
    if (m.method === 'Page.loadEventFired') load?.resolve();
    const request = pending.get(m.id);
    if (!request) return;
    pending.delete(m.id);
    if (m.error) request.reject(Error(JSON.stringify(m.error)));
    else request.resolve(m.result);
  };
  ws.onclose = () => {
    const err = Error('Chrome tab closed during test');
    for (const request of pending.values()) request.reject(err);
    load?.reject(err);
  };
  async function close() {
    ws.close();
    await fetch(cdp + '/json/close/' + t.id);
  }
  try {
    await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
    await send('Page.enable');
  } catch (error) {
    await close();
    throw error;
  }
  return {
    send, close,
    async goto(url) {
      load = Promise.withResolvers();
      try {
        const [navigation] = await Promise.all([send('Page.navigate', {url}), load.promise]);
        if (navigation.errorText) throw Error(navigation.errorText);
      } finally {
        load = null;
      }
    },
    async evaluate(expression) {
      const r = await send('Runtime.evaluate', {expression, returnByValue: true, awaitPromise: true});
      if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
      return r.result.value;
    },
  };
}
