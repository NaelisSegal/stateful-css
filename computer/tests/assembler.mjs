// The guest assembler on the reference processor, against the seed assembler.
// node computer/tests/assembler.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { cpu } from './processor.mjs';
import { assemble, codes } from '../c12-clock/seed.mjs';
const read = f => fs.readFileSync(new URL('../c12-clock/' + f, import.meta.url), 'utf8');
const A = read('boot.hex').trim().split(/\s+/).map(w => parseInt(w, 16));
const bytes = s => [...Buffer.from(s)];
const until = p => { while (!p.halt) { const w = p.m[p.pc]; p.run(1); if (w === 2) break; } return p; };
const total = p => { let n = 0; while (!p.halt) { const w = p.m[p.pc]; p.run(1); n++; if (w === 2) break; } return n; };
const run = s => until(cpu(A, [bytes(s)]));
const out = (p, n) => [...p.m.slice(0x800, 0x800 + n)];
const same = s => { const p = run(s), want = [...assemble(s), 1]; assert.equal(p.halt, false, `error ${p.r[13]} on line ${p.r[12]} of\n${s}`); assert.deepEqual(out(p, want.length), want, s); assert.equal(p.m[0x800 + want.length], 0); return p; };
const error = (s, code, line) => { const p = run(s); assert.deepEqual([p.halt, p.fault, p.r[13], p.r[12]], [true, 0, code, line], JSON.stringify(s)); };

assert.deepEqual(assemble(read('assembler.asm')), A, 'boot.hex is out of date: run seed.mjs');

// every mnemonic, with every digit in every place
for (const [name, [, digits, rest]] of Object.entries(codes)) {
  if (name === 'AT') continue;
  const lines = [];
  for (let d = 0; d < 16; d++) for (let at = 0; at < Math.max(1, digits); at++) {
    if (rest === 'same' || rest === 'other') if (at === 1 && d > 7) continue;
    const ops = Array.from({ length: digits }, (_, i) => (i === at ? d : (3 * i + d) % (rest === 'same' || rest === 'other' ? 8 : 16)).toString(16).toUpperCase()).join(' ');
    const tail = { near: 2, far: 3, word: 4, data: 4, same: 4, other: 4 }[rest] ?? 0;
    lines.push(`${name} ${ops} ${'0123456789ABCDEF'.repeat(2).slice(d, d + tail)}`);
  }
  same(lines.join('\n'));
}
// labels: one and two characters, forward and back, near, far and whole, at the edges of reach
same(':A\nJP @A\nJP @Z9\nJZ 1 @A\nNZ 2@Z9\nLW 3 @Z9\nCX @A\nBE 12 @Z9\nIE 4 41 @A\nIN 4 7F @Z9\nDW @A\n:Z9\nHL');
same([':A', ...Array(127).fill('RT'), 'NZ 1 @A', 'NZ 1 @B', ...Array(127).fill('RT'), ':B'].join('\n'));
error([':A', ...Array(128).fill('RT'), 'NZ 1 @A'].join('\n'), 5, 130);
error(['NZ 1 @B', ...Array(128).fill('RT'), ':B'].join('\n'), 5, 1);
same([':A', ...Array(2047).fill('RT'), 'JP @A', 'CL @B', ...Array(2047).fill('RT'), ':B'].join('\n'));
error([':A', ...Array(2048).fill('RT'), 'JP @A'].join('\n'), 5, 2050);
error(['CL @B', ...Array(2048).fill('RT'), ':B'].join('\n'), 5, 1);
// layout, comments, AT
same('; a\n\n  LI 1 2A ; b\n:Q ; c\n   ;d\nHL;e\n AT 4000\n:R\nLW 1 @R\nJX @Q\nAT 0000\n:S\nDW @S\n');
same(''); same('HL\n;no newline');
for (const [s, code, line] of [['HL\nXX', 4, 2], ['H', 4, 1], ['LI 1 2', 1, 1], ['LI 1 2G', 1, 1], ['LI 1 2:', 1, 1], ['HL 1', 1, 1], ['\n\nJP @X', 3, 3], [':A\n:A', 2, 2], [':1', 1, 1], [':ABC', 1, 1],
  ['IE 1 80 0000', 1, 1], ['IN 1 80 0000', 1, 1], ['LW 1 @', 1, 1], ['li 1 2a', 4, 1], ['HL\0', 1, 1], ['HL ;a\0b\nHL', 1, 1]]) error(s, code, line);
{ // the output limit
  const p = run('DW 0000\n'.repeat(0xd001)); assert.deepEqual([p.halt, p.r[13]], [true, 6]);
}
for (const [f, n] of [['demo.asm', 55], ['factorial.asm', 720]]) {
  const s = read(f), p = cpu(A, [bytes(s)]), a = total(p), b = total(p);
  assert.equal(p.m[65535], n); assert.equal(p.r[14], 65535); console.log(`${f}: ${a} instructions to assemble, ${b} to run`);
}
// The assembler assembles itself, the copy takes over, and does it again.
{
  const s = read('assembler.asm'), p = cpu(A, [bytes(s)]), a = total(p);
  assert.deepEqual([p.halt, p.r[13], p.r[12]], [false, 0, 0]); assert.deepEqual(out(p, A.length), A);
  p.m.fill(0xffff, 0, 0x800 - 0); p.m.set(A.slice(0, 0), 0);           // spoil the first one
  p.m.set([6, 0x800], p.pc);                                          // all that is left of it is the jump
  p.m.fill(0, 0x800 + A.length + 1, 0xd800);
  const b = total(p); assert.deepEqual([...p.m.slice(0, A.length)], A); assert.deepEqual(out(p, A.length), A);
  console.log(`assembler.asm: ${s.length} bytes to ${A.length} words, ${a} instructions, then ${b} for the copy to do it again`);
}
console.log('Assembler passed');
