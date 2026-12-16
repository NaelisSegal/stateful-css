// Three 16-bit words fit exactly in a double. Leave the packed value as an unregistered
// calc() token stream until the read: serialising a large computed number loses digits.
import { STORES, LINE, LINES, BANK, BANKS, masks } from './machine.mjs';

export function memory({ add, prop, fn, rep }) {
  const pack = f => `calc(${f(0)} + 65536 * ${f(1)} + 4294967296 * ${f(2)})`;

  // Keep the directory on the feedback bus. Never-written banks need no animations.
  // A missing triple reads the immutable boot words (zero outside the image).
  for (let i = 0; i < STORES; i++) {
    prop('bank' + i);
    add(`.cpu{--bank${i}:round(down,(var(--l${i}-new) - 1) / ${BANK})}`);
  }
  prop('writing');
  add(`.cpu{--writing:if(${rep(STORES, i => `style(--l${i}-new > 0)`, ' or ')}:1;else:0)}`);
  for (let g = 0; g < BANKS; g++) {
    prop('written' + g);
    const hit = rep(STORES, i => `style(--bank${i}:${g})`, ' or ');
    add(`.cpu{--written${g}:if(style(--writing:0):0;${hit}:${2 ** (g % 16)};else:0)}`);
  }
  masks.forEach((name, j) => {
    const count = Math.min(16, BANKS - j * 16);
    const bits = rep(count, bit =>
      ` + (1 - mod(round(down,var(--${name}) / ${2 ** bit}),2)) * var(--written${j * 16 + bit})`);
    add(`.cpu{--${name}-new:if(style(--do:99):0;style(--writing:0):var(--${name});else:calc(var(--${name})${bits}))}`);
  });

  for (let k = 0; k < LINE / 3; k++) {
    for (const p of ['', 'o']) for (let i = 0; i < STORES; i++) {
      add(`.log{--${p}pack${i}_${k}:${pack(w => `var(--${p}d${i}_${k * 3 + w})`)}}`);
    }
    // When the animation pauses Chrome samples it once more, from the previous log.
    const select = ['', 'o'].map(p => rep(STORES, i =>
      `style(--${p}l${i}:var(--line)):var(--${p}pack${i}_${k});`)).join('');
    add(`@function --store${k}(--line <integer>){result:if(${select}else:var(--absent))}`);
  }

  // Don't make Chrome parse the list of line animations for every empty bank on a write.
  // Changing the duration makes a second consecutive hit on a running line sample again.
  const hit = rep(STORES, i => `style(--l${i}:var(--line))`, ' or ');
  add(`@function --duration(--line <integer>){result:if(${hit}:var(--load);else:1ms infinite paused)}`);
  add(`.ram{--load:if(style(--beat:0):2ms infinite;else:3ms infinite);animation:${rep(BANKS, g => `var(--animations${g},none)`, ',')}}`);
  for (let g = 0; g < BANKS; g++) {
    const first = g * BANK, count = Math.min(BANK, LINES - first);
    prop('active' + g);
    add(`.log{--active${g}:mod(round(down,var(--${masks[g >> 4]}) / ${2 ** (g % 16)}),2)}`);
    const list = rep(count, i => `line${first + i} --duration(${first + i + 1})`, ',');
    add(`@container style(--active${g}:1){.ram{--animations${g}:${list}}}`);
  }
  for (let n = 0; n < LINES; n++) {
    add(`@keyframes line${n}{0%,100%{${rep(LINE / 3, k =>
      `--triple${n * LINE / 3 + k}:--store${k}(${n + 1});`)}}}`);
  }

  // Look up one triple by hex digits. Only the final 16-bit result is typed.
  const leaf = n => `var(--triple${n},${pack(w => `var(--boot${n * 3 + w},0)`)})`;
  function table(start, width) {
    const size = width / 16, name = `--read${width}_${start}`;
    const count = Math.min(16, Math.ceil((LINES * LINE / 3 - start) / size));
    const body = rep(count, j => {
      const n = start + j * size;
      return (j === count - 1 ? 'else:' : `style(--digit:${j}):`) +
        (size === 1 ? leaf(n) : table(n, size)) + ';';
    });
    add(`@function ${name}(--index <integer>,--digit <integer>){result:if(${body})}`);
    return `${name}(var(--index),mod(round(down,var(--index) / ${size}),16))`;
  }
  const lookup = table(0, 65536);
  fn('unpack', ['index','offset'], `mod(round(down,${lookup} / pow(65536,var(--offset))),65536)`);
  fn('ram', ['at'], '--unpack(round(down,var(--at) / 3),mod(var(--at),3))');
}
