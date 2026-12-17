// The operating system on the model, for typing at it.
process.env.C12_OS = '1';
const { boot, files, codes, SCREEN } = await import('../c12-clock/machine.mjs');
const { cpu } = await import('./processor.mjs');
export { boot, files, codes, SCREEN };

// What to press for some text. {Up} and so on are keys; a { by itself is a {.
const shifted = { '?': '/', '^': '6', '$': '4', '~': '-', '`': "'" };
const named = { Up: 19, Down: 20, Left: 17, Right: 18, Esc: 27, Back: 8, Shift: 14 };
export function presses(text) {
  const out = [];
  for (let i = 0; i < text.length; i++) {
    const c = text[i], name = c === '{' && text.slice(i).match(/^\{(\w+)\}/)?.[1];
    if (name in named) { out.push(named[name]); i += name.length + 1; } else if (shifted[c]) out.push(14, shifted[c].charCodeAt(0));
    else if (/[A-Z]/.test(c)) out.push(14, c.charCodeAt(0));
    else out.push(c.toUpperCase().charCodeAt(0));
  }
  for (const c of out) if (!codes.includes(c)) throw Error('no key for ' + c);
  return out;
}
export function start() {
  const vm = cpu(Uint16Array.from(boot, w => w ?? 0), files);
  vm.steps = [];
  // Run until it waits for a key. Gives the number of instructions.
  vm.go = () => { let n = 0; while (!vm.halt && vm.wait < 0) { const from = vm.cycles; vm.run(500); n += vm.cycles - from & 65535; } return n; };
  vm.press = c => { vm.key(c); const n = vm.go(); vm.steps.push(n); return n; };
  vm.type = text => presses(text).reduce((n, c) => n + vm.press(c), 0);
  const { at, across, down } = SCREEN, quarters = ' ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█';
  vm.screen = () => Array.from({ length: down }, (_, y) => Array.from(vm.m.slice(at + y * across, at + (y + 1) * across),
    w => { const c = w & 511; return c >= 256 && c < 272 ? quarters[c - 256] : c > 31 && c < 127 ? String.fromCharCode(c) : ' '; }).join('').trimEnd()).join('\n').trimEnd();
  vm.go();
  return vm;
}
