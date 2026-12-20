// The reference for the clocked computer's processor (c12-clock/PROCESSOR.md). The browser
// tests compare the page with it. No page imports this module.
import assert from 'node:assert/strict';

// files: arrays of bytes. File 0 is the one the keys edit. Self-contained: tests send its
// source text into the page.
export function cpu(image, files = [[]], words = 65536, wide = false) {
  const text = files.map(f => Array.from(f)), W = words - 1, FLOOR = wide ? 0x38000 : 0xe000;
  const Word = wide ? Uint32Array : Uint16Array;
  const m = new Word(words), r = new Word(16);
  m.set(image);
  const vm = { m, r, text, pc: 0, cycles: 0, halt: false, fault: 0, file: 0, window: 128, copied: 0 };
  // faults: 1 not an instruction, 2 stack full, 3 stack empty, 4 copy out of range
  // Text files 0 to 15 came with the page. Any other number is the address of a text in
  // memory: its length, then a word for each character.
  const size = () => text[vm.file]?.length ?? 0;
  const fault = n => { vm.halt = true; vm.fault = n; };
  vm.restart = () => {
    r.fill(0); r[14] = W; vm.wait = -1;
    Object.assign(vm, { pc: 0, cycles: 0, halt: false, fault: 0, file: 0, copied: 0 });
  };
  // Move a pending block copy on until `to` words are done. Nothing retires.
  vm.copy = to => {
    const w = vm.op ?? (m[vm.pc] & 65535), [, from, at, n] = r, back = w === 4 && from < at && at < from + n;
    vm.op ??= w;
    for (; vm.copied < to; vm.copied++) {
      const i = back ? n - 1 - vm.copied : vm.copied;
      m[at + i] = vm.op === 5 ? text[vm.file][from + i] : m[from + i];
    }
  };
  // Wide: a number type in the upper half of a word. 1 u8, 2 i8, 3 u16, 4 i16, 5 u32, 6 i32, and
  // 8 more for no check. `cut` is what of a number fits in it.
  const bits = t => 8 << ((t & 7) - 1 >> 1), signed = t => t && !(t & 1);
  const as = (t, v) => signed(t) ? v | 0 : v;
  const cut = (t, v) => { const n = 2 ** bits(t), w = (v % n + n) % n; return signed(t) && w >= n / 2 ? w - n : w; };
  const typed = (t, op, l, r) => {
    const n = bits(t);
    if (op === 'shl') return [r >= n, cut(t, l * 2 ** (r % n))];
    if (op === 'shr') return [r >= n, cut(t, Math.floor(l / 2 ** (r % n)))];
    if ((op === '/' || op === '%') && !r) return [true, 0];
    const exact = op === '+' ? l + r : op === '-' ? l - r : op === '*' ? l * r : Math.trunc(l / r);
    return [exact !== cut(t, exact), cut(t, op === '%' ? l % r : op === '*' ? Math.imul(l, r) : exact)];
  };
  // A program is waiting for a key, and this is it.
  vm.key = code => { r[vm.wait] = code; vm.wait = -1; };
  vm.run = count => {
    while (count-- > 0 && !vm.halt && vm.wait < 0) {
      const w = (vm.op ?? m[vm.pc]) & 65535, op = w >> 12, a = w >> 8 & 15, b = w >> 4 & 15, c = w & 15;
      const x = r[b], y = r[c], imm = w & 255, near = imm << 24 >> 24, far = w << 20 >> 20;
      const one = vm.pc + 1 & W, two = vm.pc + 2 & W, second = m[one];
      let next = one;
      const t = wide ? m[vm.pc] >>> 16 & 15 : 0;
      const sum = { 3: '+', 6: '+', 7: '-', 8: '*', 9: '/', 10: '%' }[op] ?? (op ? 0 : { 7: 'shl', 8: 'shr' }[a]);
      if (t && sum) {
        const shift = sum[0] === 's', [bad, v] = typed(t, sum, as(t, op === 3 ? r[a] : x), op === 3 ? near : shift ? y : as(t, y));
        r[op ? a : b] = v;
        vm.pc = (t > 8 ? one : bad ? second : two) & W; vm.cycles = vm.cycles + 1 & 65535;
        continue;
      }
      const when = yes => { next = yes ? second : two; };
      switch (op) {
        case 0:
          switch (a) {
            case 0:
              switch (b) {
                case 0:
                  if (c === 1) { vm.halt = true; break; }
                  if (c === 2) { vm.pc = next & W; vm.cycles = vm.cycles + 1 & 65535; return; }
                  if (c === 3) { next = r[15]; break; }
                  if (c === 4 || c === 5) {
                    const n = r[3];
                    if (n && (r[1] + n > (c === 5 ? size() : words) || r[2] + n > words)) return fault(4);
                    vm.copy(n); vm.copied = 0; delete vm.op; break;
                  }
                  if (c === 6) { next = second; break; }
                  if (c === 7) { r[15] = two; next = second; break; }
                  return fault(1);
                case 1: r[c] = second; next = two; break;
                case 2: r[c] = vm.file > 15 ? m[vm.file] : size(); break;
                case 3: vm.file = y & W; break;
                case 4: next = y; break;
                case 5: r[15] = one; next = y; break;
                case 6: if (r[14] <= FLOOR || r[14] > W) return fault(2); m[r[14] - 1] = y; r[14]--; break;
                case 7: { if (r[14] >= W) return fault(3); const v = m[r[14]]; r[14]++; r[c] = v; break; }
                case 8: vm.wait = c; break;
                default: return fault(1);
              } break;
            case 1: r[b] = t ? cut(t, y) : y; break;
            case 2: r[b] = +(x < y); break;
            case 3: r[b] = wide ? +((x | 0) < (y | 0)) : +(x << 16 < y << 16); break;
            case 4: r[b] = x & y; break;
            case 5: r[b] = x | y; break;
            case 6: r[b] = x ^ y; break;
            case 7: r[b] = x << (y & (wide ? 31 : 15)); break;
            case 8: r[b] = x >>> (y & (wide ? 31 : 15)); break;
            case 9: r[b] = ~y; break;
            case 10: r[b] = vm.file > 15 ? m[vm.file + 1 + y & W] : text[vm.file]?.[y] ?? 0; break;
            case 11: when(x === y); break;
            case 12: r[b] = +(x === y); break;
            case 13: when(x !== y); break;
            case 14: when(as(t, x) < as(t, y)); break;
            case 15: when(as(t, x) >= as(t, y)); break;
          } break;
        case 1: r[a] = imm; break;
        case 2: r[a] = x + y + second; next = two; break;
        case 3: r[a] += near; break;
        case 4: r[a] = m[x + c & W]; break;
        case 5: m[x + c & W] = r[a]; break;
        case 6: r[a] = x + y; break;
        case 7: r[a] = x - y; break;
        case 8: r[a] = Math.imul(x, y); break;
        case 9: r[a] = y ? Math.floor(x / y) : 0; break;
        case 10: r[a] = y ? x % y : 0; break;
        case 11: if (!r[a]) next = one + near & W; break;
        case 12: if (r[a]) next = one + near & W; break;
        case 13: next = one + far & W; break;
        case 14: r[15] = one; next = one + far & W; break;
        case 15: when((r[a] === (imm & 127)) !== imm > 127); break;
      }
      vm.pc = next & W; vm.cycles = vm.cycles + 1 & 65535;
    }
  };
  vm.restart();
  return vm;
}

if (process.argv[1] === import.meta.filename) {
  const { assemble } = await import('../c12-clock/seed.mjs');
  const go = (source, { files, r = {}, m = {}, n = 1e5 } = {}) => {
    const p = cpu(assemble('AT 0000\n' + source), files);
    for (const [i, x] of Object.entries(r)) p.r[i] = x;
    for (const [i, x] of Object.entries(m)) p.m[i] = x;
    p.run(n); return p;
  };
  const list = (p, at, n) => [...p.m.slice(at, at + n)];
  const seq = n => Array.from({ length: n }, (_, i) => 100 + i);

  // text is apart from RAM, and the end is told from a zero byte by the length
  let p = go('CT\nST 000\nTX 40\nTX 53\nLN 6\nLI 7 01\nTF 7\nTX 80\nLN 9\nLI 7 09\nTF 7\nLN A\nTX B0\nHL',
    { files: [[65, 0, 255], [7, 8]], r: { 2: 0xfffd, 3: 3 } });
  assert.deepEqual(list(p, 0xfffd, 3), [65, 0, 255]);
  assert.deepEqual([p.r[4], p.r[5], p.r[6], p.r[8], p.r[9], p.r[10], p.r[11]], [65, 0, 3, 7, 2, 0, 0]);

  // a text in memory, and a key
  p = go('LW 1 4000\nTF 1\nLN 2\nTX 30\nLI 4 01\nTX 54\nLI 6 07\nST 611\nTX 70\nKY 8\nAI 8 01\nHL', { m: { 0x4000: 2, 0x4001: 65, 0x4002: 66 } });
  assert.deepEqual([p.r[2], p.r[3], p.r[5], p.r[7], p.wait, p.halt], [2, 65, 66, 7, 8, false]);
  p.key(10); p.run(9); assert.deepEqual([p.r[8], p.halt], [11, true]);

  // a copy is a memmove in both directions, keeps its registers, and can cover its own opcode
  for (const [from, to] of [[0x8000, 0x8001], [0x8001, 0x8000], [0x8000, 0x8000]]) {
    const data = seq(200), m = Object.fromEntries(data.map((x, i) => [from + i, x]));
    p = go('CP\nHL', { r: { 1: from, 2: to, 3: 200 }, m });
    assert.deepEqual(list(p, to, 200), data); assert.deepEqual([...p.r.slice(1, 4)], [from, to, 200]); assert.equal(p.cycles, 2);
  }
  p = go('CP\nHL\nHL', { r: { 1: 0x100, 2: 0, 3: 2 }, m: { 0x100: 1, 0x101: 1 } });
  assert.deepEqual([p.pc, p.cycles, p.fault], [2, 2, 0]);

  // calls, the stack, and locals through RE
  p = go('CX @A\nHL\n:A\nPU F\nAI E FE\nLI 1 2A\nST 1E1\nCL @B\nLD 2E1\nAI E 02\nPO F\nRT\n:B\nRT');
  assert.deepEqual([p.r[2], p.r[14], p.fault, p.m[0xfffc + 1]], [42, 65535, 0, 42]);
  p = go('LW 1 1234\nPU 1\nPO E\nHL'); assert.equal(p.r[14], 0x1234);
  p = go('PU E\nPO 1\nHL'); assert.equal(p.r[1], 65535);
  p = go(':A\nPU 0\nJP @A'); assert.deepEqual([p.fault, p.r[14], p.pc], [2, 0xe000, 0]);
  p = go('PO 1\nHL'); assert.deepEqual([p.fault, p.pc, p.cycles], [3, 0, 0]);

  // compare and jump: taken and not taken
  for (const [code, x, y, yes] of [['BE', 5, 5, 1], ['BE', 5, 6, 0], ['BN', 5, 6, 1], ['BN', 5, 5, 0], ['BL', 5, 6, 1], ['BL', 6, 6, 0],
    ['BL', 1, 65535, 1], ['BA', 6, 6, 1], ['BA', 5, 6, 0], ['BA', 65535, 1, 1]]) {
    p = go(`${code} 12 @Y\nHL\n:Y\nLI 3 01\nHL`, { r: { 1: x, 2: y } }); assert.equal(p.r[3], yes, code + x + y);
  }
  for (const [code, x, k, yes] of [['IE', 65, '41', 1], ['IE', 65, '42', 0], ['IE', 193, '41', 0], ['IN', 65, '41', 0], ['IN', 65, '42', 1], ['IN', 193, '41', 1]]) {
    p = go(`${code} 1 ${k} @Y\nHL\n:Y\nLI 3 01\nHL`, { r: { 1: x } }); assert.equal(p.r[3], yes, code + x + k);
  }

  // a sum of two registers and a whole word, which wraps
  p = go('AW 1 23 FFF0\nAW 2 22 0001\nAW 3 00 1234\nHL', { r: { 2: 0x8000, 3: 0x8020 } });
  assert.deepEqual([p.r[1], p.r[2], p.r[3], p.cycles], [0x10, 1, 0x1234, 4]);

  // faults leave everything as it was
  for (const w of [0, 8, 15, 0x90, 0xff]) { p = cpu([w]); p.run(9); assert.deepEqual([p.fault, p.pc, p.cycles], [1, 0, 0]); }
  for (const [op, r] of [['CP', { 1: 0, 2: 65535, 3: 2 }], ['CT', { 1: 0, 2: 9, 3: 2 }], ['CP', { 1: 65535, 2: 0, 3: 2 }]]) {
    p = go(op, { r, files: [[1]] }); assert.deepEqual([p.fault, p.pc, p.cycles, p.m[r[2]]], [4, 0, 0, r[2] ? 0 : 4]);
  }
  p = go('CP\nCT\nHL', { r: { 1: 65535, 2: 65535 } }); assert.deepEqual([p.fault, p.cycles], [0, 3]);
  // a literal across the end of memory
  p = cpu([6, 65535]); p.m[65535] = 0x18; p.run(2); assert.deepEqual([p.r[8], p.pc], [6, 1]);
  console.log('Processor model passed');
}
