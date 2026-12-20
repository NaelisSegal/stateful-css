// Two kinds of memory: words that can be written, and text that can't.
//
// Three 16-bit words fit exactly in a double. Leave the packed value as an unregistered
// calc() token stream until the read: serialising a large computed number loses digits.
import { WIDE, STORES, LINE, LINES, BANK, BANKS, PARTS, masks, WORDS, files } from './machine.mjs';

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

  const cells = WIDE ? LINE : LINE / 3;
  for (let k = 0; k < cells; k++) {
    for (const p of ['', 'o']) for (let i = 0; i < STORES; i++) {
      add(`.log{--${p}pack${i}_${k}:${WIDE
        ? `calc(var(--${p}d${i}_${k}) + 65536 * var(--${p}h${i}_${k}))`
        : pack(w => `var(--${p}d${i}_${k * 3 + w})`)}}`);
    }
    // When the animation pauses Chrome samples it once more, from the previous log.
    const select = ['', 'o'].map(p => rep(STORES, i =>
      `style(--${p}l${i}:var(--line)):var(--${p}pack${i}_${k});`)).join('');
    add(`@function --store${k}(--line <integer>){result:if(${select}else:var(--absent))}`);
  }

  // Don't make Chrome follow the line animations of every empty bank on a write. An empty bank
  // still takes up its full length in the list: when an animation's place in the list changes,
  // Chrome reads its keyframes again, and a paused line would lose its words.
  // Changing the duration makes a second consecutive hit on a running line sample again.
  const hit = rep(STORES, i => `style(--l${i}:var(--line))`, ' or ');
  add(`@function --duration(--line <integer>){result:if(${hit}:var(--load);else:1ms infinite paused)}`);
  // One element with a very long list of animations costs Chrome more than several with short
  // ones, so the banks are dealt out to a few elements, one inside the other.
  add('.ram{--load:if(style(--beat:0):2ms infinite;else:3ms infinite)}');
  const part = g => `.part${g % PARTS}`;
  for (let p = 0; p < PARTS; p++) {
    const mine = Array.from({ length: BANKS }, (_, g) => g).filter(g => g % PARTS === p);
    add(`.part${p}{animation:${mine.map(g => `var(--animations${g},${rep(Math.min(BANK, LINES - g * BANK), () => 'none', ',')})`)}}`);
  }
  // Only the banks written in this step ask each of their lines whether it was one of them.
  // Asking every line in use made each store slower the more memory had been written.
  for (let i = 0; i < STORES; i++) {
    prop('hit' + i);
    add(`.log{--hit${i}:round(down,(var(--l${i}) - 1) / ${BANK})}`);
  }
  for (let g = 0; g < BANKS; g++) {
    const first = g * BANK, count = Math.min(BANK, LINES - first);
    prop('active' + g, true);
    add(`.log{--active${g}:if(${rep(STORES, i => `style(--hit${i}:${g})`, ' or ')}:2;else:mod(round(down,var(--${masks[g >> 4]}) / ${2 ** (g % 16)}),2))}`);
    const lines = how => rep(count, i => `line${first + i} ${how(first + i + 1)}`, ',');
    add(`@container style(--active${g}:1){${part(g)}{--animations${g}:${lines(() => '1ms infinite paused')}}}`);
    add(`@container style(--active${g}:2){${part(g)}{--animations${g}:${lines(n => `--duration(${n})`)}}}`);
  }
  for (let n = 0; n < LINES; n++) {
    add(`@keyframes line${n}{0%,100%{${rep(cells, k =>
      `--triple${n * cells + k}:--store${k}(${n + 1});`)}}}`);
  }

  if (WIDE) {
    // Untyped all the way back to the stage. A typed return would lose digits.
    const lookup = table({ add, rep }, 'read', LINES * LINE, n =>
      `var(--triple${n},var(--boot${n},0))`);
    add(`@function --ram(--index <integer>){result:${lookup}}`);
    return;
  }
  const lookup = table({ add, rep }, 'read', LINES * LINE / 3, n => `var(--triple${n},${pack(w => `var(--boot${n * 3 + w},0)`)})`);
  fn('unpack', ['index','offset'], `mod(round(down,${lookup} / pow(65536,var(--offset))),65536)`);
  fn('ram', ['at'], '--unpack(round(down,var(--at) / 3),mod(var(--at),3))');
}

// Look up one packed value of many by the hex digits of its number. Only what is taken
// out of it is typed.
function table({ add, rep }, label, total, leaf) {
  let width = 16;
  while (width < total) width *= 16;
  const level = (start, width) => {
    const size = width / 16, name = `--${label}${width}_${start}`;
    const count = Math.min(16, Math.ceil((total - start) / size));
    const body = rep(count, j => {
      const n = start + j * size;
      return (j === count - 1 ? 'else:' : `style(--digit:${j}):`) + (size === 1 ? leaf(n) : level(n, size)) + ';';
    });
    add(`@function ${name}(--index <integer>,--digit <integer>){result:if(${body})}`);
    return `${name}(var(--index),mod(round(down,var(--index) / ${size}),16))`;
  };
  return level(0, width);
}

// The text never changes while a program runs, and sits on :root, above everything that
// does. So it costs nothing until it is read. Six bytes are packed in one value.
// The keys change file 0 only at its end: --keep bytes of the file are still there, and what
// was typed after them is in the memory lines that start at word 65,536.
export const SIX = 6;
export function text({ add, fn, rep }) {
  files.forEach((bytes, f) => {
    if (!bytes.length) return fn('byte' + f, ['at'], '0');
    const lookup = table({ add, rep }, `text${f}_`, Math.ceil(bytes.length / SIX), n => `var(--text${f}-${n},0)`);
    fn('six' + f, ['index', 'offset'], `mod(round(down,${lookup} / pow(256,var(--offset))),256)`);
    fn('byte' + f, ['at'], `--six${f}(round(down,var(--at) / ${SIX}),mod(var(--at),${SIX}))`);
  });
  const rest = files.slice(1);
  fn('textlen', ['file'], `if(style(--file:0):var(--len);${rep(rest.length, i => `style(--file:${i + 1}):var(--size${i + 1});`)}else:0)`);
  fn('text', ['at', 'file'], `if(style(--file:0):if(style(--at >= var(--len)):0;style(--at < var(--keep)):--byte0(var(--at));else:--ram(calc(${WORDS} + var(--at) - var(--keep))));
${rep(rest.length, i => `style(--file:${i + 1}):if(style(--at < var(--size${i + 1})):--byte${i + 1}(var(--at));else:0);`)}else:0)`);
}
// the text as it stands in data.css
export const packed = (bytes, f, rep) => rep(Math.ceil(bytes.length / SIX), n =>
  `--text${f}-${n}:calc(${bytes.slice(n * SIX, n * SIX + SIX).map((b, i) => i ? `${256 ** i} * ${b}` : b).join(' + ')});`, '\n');
