// Executable design for the next processor. No page imports this module.
// A tick models one stage, including one word of a pending copy.
import assert from 'node:assert/strict';
import { cpu } from './c12.mjs';

export function processor(image, bytes = []) {
  if (bytes.length > 65535) throw RangeError('source too long');
  const text = Uint8Array.from(bytes);
  const vm = cpu(image, '', 65536);
  const { m, r, run } = vm;
  function restart() {
    r.fill(0);
    Object.assign(vm, { pc: 0, sp: 65535, halt: false, fault: null, copy: null, cycles: 0 });
  }
  function fault(reason) { vm.halt = true; vm.fault = reason; }
  function tick() {
    if (vm.halt) return;
    const w = m[vm.pc], a = w & 15;
    let next = (vm.pc + 1) & 65535;
    if (!vm.copy && (w === 4 || w === 5)) {
      const from = r[1], to = r[2], left = r[3], src = w === 5 ? text : m;
      if (left && (from + left > src.length || to + left > m.length)) return fault('range');
      const back = w === 4 && from < to && to < from + left;
      const offset = back ? left - 1 : 0;
      if (left) vm.copy = { text: w === 5, from: from + offset, to: to + offset, left, step: back ? -1 : 1 };
    }
    if (vm.copy) {
      const c = vm.copy;
      m[c.to] = (c.text ? text : m)[c.from];
      c.from += c.step; c.to += c.step;
      if (--c.left) return;
      vm.copy = null;
    } else if (w === 6 || w === 7) {
      if (w === 7) r[15] = next + 1;
      next = m[next];
    } else if ((w >> 4) === 1) {
      r[a] = m[next]; next = (next + 1) & 65535;
    } else if ((w >> 4) === 2) {
      r[a] = text.length;
    } else if ((w >> 8) === 13) {
      r[(w >> 4) & 15] = text[r[a]] ?? 0;
    } else if ((w >> 4) === 0xe0) {
      if (vm.sp === 0xe000) return fault('overflow');
      m[--vm.sp] = r[a];
    } else if ((w >> 4) === 0xf0) {
      if (vm.sp === 0xffff) return fault('underflow');
      r[a] = m[vm.sp++];
    } else {
      run(1); // Includes the zero-length copy, a no-op in the original instruction set.
      return;
    }
    vm.pc = next;
    vm.cycles = (vm.cycles + 1) & 65535;
  }
  restart();
  return { get pc() { return vm.pc; }, get sp() { return vm.sp; }, get cycles() { return vm.cycles; },
    get fault() { return vm.fault; }, get halt() { return vm.halt; }, m, r, restart, tick };
}

if (process.argv[1] === import.meta.filename) {
  const step = (p, n) => { for (let i = 0; i < n; i++) p.tick(); };
  const src = [65, 0, 255];
  const input = processor([0x0023, 0x0012, 0xfffd, 5, 0x5000, 0x0d40, 0x0d53], src);
  src[0] = 42;
  step(input, 8);
  assert.deepEqual([...input.m.slice(-3)], [65, 0, 255]);
  assert.equal(input.m[0], 0);
  assert.equal(input.r[4], 65);
  assert.equal(input.r[5], 0);

  const move = processor([4, 4]);
  const data = Array.from({length: 17}, (_, i) => 100 + i);
  move.m.set(data, 0x8000);
  move.r.set([0x8000, 0x8001, 17], 1);
  step(move, 16);
  assert.equal(move.pc, 0);
  assert.equal(move.cycles, 0);
  move.tick();
  assert.equal(move.pc, 1);
  assert.deepEqual([...move.r.slice(1, 4)], [0x8000, 0x8001, 17]);
  assert.deepEqual([...move.m.slice(0x8001, 0x8012)], data);
  move.r.set([0x8001, 0x8000], 1);
  step(move, 17);
  assert.deepEqual([...move.m.slice(0x8000, 0x8011)], data);
  assert.equal(move.cycles, 2);

  const calls = processor([7, 0x8000, 1]);
  calls.m.set([0x0e0f, 7, 0x9000, 0x0f0f, 3], 0x8000);
  calls.m[0x9000] = 3;
  step(calls, 6);
  assert.equal(calls.pc, 2);
  assert.equal(calls.sp, 65535);
  assert.equal(calls.r[15], 2);

  const wrap = processor([6, 65535]);
  wrap.m[65535] = 0x0018;
  step(wrap, 2);
  assert.equal(wrap.r[8], 6);
  assert.equal(wrap.pc, 1);
  const self = processor([4, 4, 0, 0, 1, 2, 3]);
  self.tick();
  self.r.set([4, 1, 3], 1);
  step(self, 3);
  assert.deepEqual([...self.m.slice(1, 4)], [1, 2, 3]);
  assert.equal(self.pc, 2);
  for (const op of [4, 5]) {
    const bounds = processor([op], [1]);
    bounds.r.set([0, op === 4 ? 65535 : 10, 2], 1);
    bounds.tick();
    assert.equal(bounds.fault, 'range');
    assert.equal(bounds.m[bounds.r[2]], 0);
    assert.equal(bounds.pc, 0);
    assert.equal(bounds.cycles, 0);
  }
  const stack = processor([0x0f00]);
  stack.tick();
  assert.equal(stack.fault, 'underflow');
  stack.restart();
  stack.m.fill(0x0e00, 0, 8192);
  step(stack, 8192);
  assert.equal(stack.fault, 'overflow');
  assert.equal(stack.sp, 0xe000);
  assert.equal(stack.cycles, 8191);
  console.log('Processor design vectors passed');
}
