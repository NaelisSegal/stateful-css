#!/usr/bin/env node
// The seed: a second assembler for the same language, in JavaScript. It made the first boot
// image from assembler.asm. The computer now assembles that same file to the same words, so
// this is only a check on it, and a shortcut for the tests. No page uses it.
//
//   node computer/c12-clock/seed.mjs      write boot.hex from assembler.asm
import fs from 'node:fs';

// prefix, operand digits, then the rest: near (8 bits), far (12 bits), word (a second word),
// data (only a word), or the two constant compares
export const codes = {
  HL: [0x0001, 0], WT: [0x0002, 0], RT: [0x0003, 0], CP: [0x0004, 0], CT: [0x0005, 0], JX: [0x0006, 0, 'word'], CX: [0x0007, 0, 'word'],
  LW: [0x001, 1, 'word'], LN: [0x002, 1], TF: [0x003, 1], JR: [0x004, 1], CR: [0x005, 1], PU: [0x006, 1], PO: [0x007, 1], KY: [0x008, 1],
  MV: [0x01, 2], LT: [0x02, 2], SL: [0x03, 2], AN: [0x04, 2], OR: [0x05, 2], XR: [0x06, 2], SH: [0x07, 2], SR: [0x08, 2], NT: [0x09, 2],
  TX: [0x0a, 2], BE: [0x0b, 2, 'word'], EQ: [0x0c, 2], BN: [0x0d, 2, 'word'], BL: [0x0e, 2, 'word'], BA: [0x0f, 2, 'word'],
  LI: [1, 3], AW: [2, 3, 'word'], AI: [3, 3], LD: [4, 3], ST: [5, 3], AD: [6, 3], SU: [7, 3], MU: [8, 3], DV: [9, 3], MD: [10, 3],
  JZ: [11, 1, 'near'], NZ: [12, 1, 'near'], JP: [13, 0, 'far'], CL: [14, 0, 'far'], IE: [15, 3, 'same'], IN: [15, 3, 'other'],
  DW: [0, 0, 'data'], AT: [0, 0, 'at'],
};

export function assemble(text, origin = 0x800) {
  const labels = new Map();
  let out, bias;
  for (const pass of [1, 2]) {
    out = []; bias = 0;
    text.split('\n').forEach((raw, i) => {
      const bad = why => { throw Error(`line ${i + 1}: ${why}: ${raw}`); };
      let s = raw.split(';')[0].replaceAll(' ', '');
      const here = () => origin + out.length + bias & 65535;
      if (!s) return;
      if (s[0] === ':') {
        if (!/^:[A-Z][A-Z\d]?$/.test(s)) bad('label');
        if (pass === 1) { if (labels.has(s.slice(1))) bad('duplicate'); labels.set(s.slice(1), here()); }
        return;
      }
      const [prefix, digits, rest] = codes[s.slice(0, 2)] ?? bad('mnemonic');
      s = s.slice(2);
      const hex = n => { const t = s.slice(0, n); if (t.length < n || /[^\dA-F]/.test(t)) bad('digits'); s = s.slice(n); return n ? parseInt(t, 16) : 0; };
      let w = prefix * 16 ** digits + hex(digits);
      const value = (n, from) => {
        if (s[0] !== '@') return hex(n);
        const name = s.slice(1); s = '';
        if (!labels.has(name)) { if (pass === 2 || !/^[A-Z][A-Z\d]?$/.test(name)) bad('label'); return 0; }
        if (from === undefined) return labels.get(name);
        const d = labels.get(name) - from << 16 >> 16, half = 8 * 16 ** (n - 1);
        if (pass === 2 && (d < -half || d >= half)) bad('too far');
        return d & 16 ** n - 1;
      };
      if (rest === 'near') w = w * 256 + value(2, here() + 1);
      if (rest === 'far') w = w * 4096 + value(3, here() + 1);
      if (rest === 'same' || rest === 'other') { if (w & 128) bad('constant'); if (rest === 'other') w += 128; }
      if (rest === 'at') bias = value(4) - origin - out.length;
      else if (rest !== 'data') out.push(w);
      if (['word', 'same', 'other', 'data'].includes(rest)) out.push(value(4));
      if (s) bad('left over');
    });
  }
  return out;
}

const here = f => new URL(f, import.meta.url);
if (process.argv[1] === import.meta.filename) {
  const words = assemble(fs.readFileSync(here('assembler.asm'), 'utf8'));
  const rows = Array.from({ length: Math.ceil(words.length / 16) }, (_, i) => words.slice(16 * i, 16 * i + 16).map(w => w.toString(16).toUpperCase().padStart(4, '0')).join(' '));
  fs.writeFileSync(here('boot.hex'), rows.join('\n') + '\n');
  console.log(`boot.hex: ${words.length} words`);
}
