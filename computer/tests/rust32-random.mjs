// Random Rust programs for rust32.mjs. `u16` here stands for the number type of the program, which
// can be any. Most sums wrap or are kept small, as one that overflows ends the program. They are made to have side effects in awkward places: in an
// index, in an argument, on both sides of an assignment. rustc turns a few of them down for
// borrowing something twice, and those are left out.
const types = `#[derive(Clone, Copy, PartialEq)]
enum K { A, B, C }
#[derive(Clone, Copy)]
struct P { x: u16, y: u16 }
#[derive(Clone, Copy)]
struct Q { n: u16, p: P, k: K, b: bool, a: [u16; 4] }
#[derive(Clone, Copy)]
enum E { None, One(u16), Two(P, bool), Big(Q), Kind(K), Line { from: u16, to: K } }
trait Width { fn width(&self, by: u16) -> u16; fn grow(&mut self, by: u16) -> u16; }
impl P {
    fn plus(self, o: P) -> P { P { x: self.x.wrapping_add(o.y), y: self.y ^ o.x } }
    fn new(x: u16, y: u16) -> Self { Self { x, y } }
}
impl Width for P {
    fn width(&self, by: u16) -> u16 { self.x.wrapping_mul(by).wrapping_add(self.y) }
    fn grow(&mut self, by: u16) -> u16 { let old = self.x; self.x = self.y.wrapping_add(by); self.y = old; old & 7 }
}
impl Width for Q {
    fn width(&self, by: u16) -> u16 { let mut n = self.p.width(by); for i in 0..4 { n = n.wrapping_mul(3).wrapping_add(self.a[i]); } n.wrapping_add(self.k as u16 + self.b as u16 * 2) }
    fn grow(&mut self, by: u16) -> u16 { self.a[(by & 3) as usize] ^= self.n; self.b = !self.b; self.p.grow(by) }
}
impl Q {
    fn point(&mut self) -> &mut P { self.n = self.n.wrapping_add(1); &mut self.p }
    fn half(&self) -> &P { &self.p }
}
#[derive(Clone, Copy)]
struct Two<A, B> { a: A, b: B }
impl<A, B> Two<A, B> { fn swap(self) -> Two<B, A> { Two { a: self.b, b: self.a } } }
fn pick<T>(a: T, b: T, first: bool) -> T { if first { a } else { b } }
`;
export const numbers = ['u32', 'i32', 'u16', 'i16', 'u8', 'i8', 'usize', 'isize'];
// Only with closures
const uses = `fn twice<F: FnMut(u16) -> u16>(mut f: F, a: u16) -> u16 { let b = f(a); f(b) }
fn once<A, B, F: FnOnce(A) -> B>(a: A, f: F) -> B { f(a) }
fn look(f: impl Fn(&P, bool) -> u16, p: P) -> u16 { f(&p, true) ^ f(&P { x: p.y, y: p.x }, false) }
fn deeper<F>(n: u16, f: &mut F) where F: FnMut(u16) { if n & 7 != 0 { f(n); deeper((n & 7) - 1, f); } }
struct Held<F> { n: u16, f: F }
impl<F: Fn(u16) -> u16> Held<F> { fn go(&self, a: u16) -> u16 { (self.f)(a ^ self.n) } }
`;
export function program(seed, type = numbers[seed % 8], closures = false) {
  const bits = { 8: 8, 16: 16 }[type.slice(1)] ?? 32, signed = type[0] === 'i', most = 2 ** (bits - signed) - 1, least = signed ? -most - 1 : 0;
  let s = seed * 2654435761 >>> 0 || 1;
  const rnd = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const pick = a => a[rnd(a.length)], maybe = (n, of = 10) => rnd(of) < n;
  const number = () => { const n = pick([() => rnd(10), () => rnd(300), () => rnd(65536), () => rnd(2 ** 32), () => pick([0, 1, 127, 128, 255, 256, 32767, 65408, 65535, most, most, least])])(); return Math.max(least, Math.min(most, signed && maybe(4) ? -n : n)); };
  const lit = () => { const n = number(); return n < 0 ? `(${n})` : `${n}`; }, typed = () => { const n = number(); return n < 0 ? `(${n}u16)` : `${n}u16`; };
  const small = a => Math.min(a, most), low = () => signed && maybe(5) ? -rnd(100) : rnd(100);
  // a sum: it wraps, or its sides are small, or rarely it may overflow
  const sum = (a, op, b) => '&|^'.includes(op) ? `(${a} ${op} ${b})` : maybe(1, 100) ? `(${a} ${op} ${b})` : maybe(6) ? `(${a}).wrapping_${{ '+': 'add', '-': 'sub', '*': 'mul' }[op]}(${b})`
    : op === '+' ? `((${a} & 63) + (${b} & 63))` : op === '-' ? `((${a} & 63) + 64 - (${b} & 63))` : `((${a} & 7) * (${b} & 15))`;
  const changed = () => maybe(3) ? `${pick('&|^')}= ${u16(1)}` : maybe(5) ? `+= (${u16(1)} & 3)` : signed ? `-= (${u16(1)} & 3)` : `*= (${u16(1)} & 1)`;
  const fns = [], out = [];
  let scope, calls, banned, inner, names = 0, result, budget;
  const vars = (ty, set = false) => scope.filter(v => v.ty === ty && (!set || v.mut) && !banned.includes(v.name));
  const label = () => `'l${names++}`;
  // A closure with these parameters. `set` is whether it can change what it captures.
  let deep = 0;
  const closure = (params, ty, d, set = true, typed = maybe(5)) => {
    const old = { scope, banned, result, calls, budget }, names = params.map(() => hidden());
    scope = [...scope.map(v => set ? v : { ...v, mut: false }), ...params.map((p, i) => ({ name: names[i], ty: p.replace('&', ''), mut: false, ref: p[0] === '&' }))];
    result = ty; calls = 1; budget = 3; deep++;
    const last = () => ty ? value(ty, d) : '', lines = maybe(6) || !ty ? Array.from({ length: 1 + rnd(2) }, () => statement(1, false)) : [];
    const body = lines.length ? `{ ${lines.join(' ')} ${last()} }` : last(), move = maybe(3) ? 'move ' : '';
    const t = `${move}|${names.map((n, i) => typed ? `${n}: ${tys[params[i]]}` : n).join(', ')}| ${body}`; deep--;
    ({ scope, banned, result, calls, budget } = old); return t;
  };
  const withClosure = d => pick([
    () => `twice(${closure(['u16'], 'u16', d)}, ${u16(d)})`,
    () => { const a = pick(['u16', 'P', 'bool', 'Q', 'T', 'E']); return `once(${value(a, d)}, ${closure([a], 'u16', d, true, true)})`; },
    () => `once((${bool(d)}, ${u16(d)}), |(y, z)| if y { z } else { ${u16(d)} })`,
    () => `look(${closure(['&P', 'bool'], 'u16', d, false)}, ${p(d)})`,
    () => `Held { n: ${u16(d)}, f: ${closure(['u16'], 'u16', d, false)} }.go(${u16(d)})`,
    () => `({ let y = ${closure([], 'u16', d, false)}; y() })`,
    () => { const a = [u16(d), p(d)]; return `({ let z = (${a}); let mut y = ${closure(['u16', 'P'], 'u16', d, true, true)}; y(z.0, z.1) ^ y(7, z.1) })`; },
  ])();
  const closing = d => {
    const ty = pick(['u16', 'P', 'K', 'E', 'Q', 'u8', 'T', 'bool']), a = pick(['u16', 'P', 'u8', 'K']), [x, y, z] = [hidden(), hidden(), hidden()];
    if (maybe(4)) return `deeper(${u16(1)}, &mut ${closure(['u16'], '', 1)});`;
    const t = `let ${x} = (${value(a, 1)}, ${value(a, 1)}); let mut ${y} = ${closure([a], ty, 2, true, true)}; let mut ${z} = ${y}(${x}.0);${maybe(5) ? ` ${z} = ${y}(${x}.1);` : ''}`;
    scope.push({ name: z, ty, mut: true }); return t;
  };
  const u16 = d => {
    const v = vars('u16'), leaf = () => v.length ? read(pick(v)) : `(load(${0xd000 + rnd(64)}) as u16)`;
    if (d <= 0) return leaf();
    if (closures && deep < 2 && maybe(1, 12)) return withClosure(d - 1);
    const e = u16(d - 1);                         // never a constant
    switch (rnd(24)) {
      case 20: return `pick(${maybe(5) ? e : lit()}, ${e}, ${bool(d - 1)})`;
      case 21: return pick([() => `Two { a: ${bool(d - 1)}, b: ${e} }.swap().a`, () => `Some(${e}).unwrap_or(${lit()})`, () => `pick(Some(${e}), None, ${bool(d - 1)}).unwrap_or(${u16(d - 1)})`])().replace(/^Two.*$/s, '({ let z = $&; z })');
      case 22: { const v = vars('opt'); return v.length ? (maybe(5) ? `${pick(v).name}.unwrap_or(${e})` : `(match ${pick(v).name} { Some(z) => z, None => ${e} })`) : e; }
      case 23: { const v = vars('vec'); if (!v.length) return e; const w = pick(v); return maybe(3) ? `(${w.name}.len() as u16)` : `${w.name}[(${e} & 7) as usize % ${w.name}.len()]`; }
      case 17: { const v = [...vars('sl'), ...vars('arr')]; if (!v.length) return e; const w = pick(v); return `(${w.name}${w.ty === 'arr' ? '[..]' : ''}.len() as u16)`; } // the length of an array is known, and then a wrong index is too
      case 18: { const l = label(); return `(${l}: { ${maybe(5) ? `if ${bool(d - 1)} { break ${l} ${u16(d - 1)}; }` : `if ${bool(d - 1)} { if ${bool(0)} { break ${l} ${lit()}; } }`} ${e} })`.replace(/^\((.*)\)$/s, '({ let z = $1; z })'); }
      case 19: return `(loop { if ${bool(d - 1)} { break ${e}; } break ${maybe(4) ? lit() : u16(d - 1)}; })`.replace(/^\((.*)\)$/s, '({ let z = $1; z })');
      case 13: return field(d) ?? e;
      case 14: return `${pick([p, q])(d - 1)}.width(${u16(d - 1)})`;
      case 15: { const t = match(d, 'u16'); return t ?? e; }
      case 16: return pick([() => `(${k(d - 1)} as u16)`, () => `(${u8(d - 1)} as u16)`, () => { const v = [...vars('P', true), ...vars('Q', true)]; return v.length ? `${pick(v).name}.grow(${e})` : e; }])();
      case 0: case 1: return sum(e, pick('+-*&|^'), maybe(4) ? lit() : u16(d - 1));
      case 2: return sum(typed(), pick('+-*&|^'), e);
      case 3: return maybe(1) ? `(${e} ${pick(['/', '%'])} ${u16(d - 1)})` : `(${e} ${pick(['/', '%'])} (${u16(d - 1)} | 1))`;
      case 4: return `(${e} ${pick(['/', '%'])} ${small(1 + rnd(300))})`;
      case 5: return maybe(5) ? `(${e} ${pick(['<<', '>>'])} ${rnd(bits)})` : `(${pick([typed(), e])} ${pick(['<<', '>>'])} (${u16(d - 1)} & ${bits - 1}))`;
      case 6: return `!${e}`;
      case 7: return `(${bool(d - 1)} as u16)`;
      case 8: return `(if ${bool(d - 1)} { ${e} } else { ${maybe(3) ? lit() : u16(d - 1)} })`;
      case 9: case 10: return element(d) ?? e;
      case 11: return call('u16', d) ?? e;
      default: { const m = vars('u16', true); return m.length ? `{ ${write(pick(m))} ${maybe(5) ? '= ' + e : changed()}; ${u16(d - 1)} }`.replace(/^\{(.*)\}$/, '({$1})') : e; }
    }
  };
  const bool = d => {
    const v = vars('bool');
    if (d <= 0) return v.length && maybe(5) ? read(pick(v)) : `(${u16(0)} ${pick(['<', '>', '==', '!=', '<=', '>='])} ${maybe(5) ? lit() : u16(0)})`;
    switch (rnd(12)) {
      case 9: return `(${k(d - 1)} ${pick(['==', '!='])} ${k(d - 1)})`;
      case 10: return `${q(d - 1)}.b`;
      case 11: return match(d, 'bool') ?? bool(d - 1);
      case 0: case 1: return `(${u16(d - 1)} ${pick(['<', '>', '==', '!=', '<=', '>='])} ${maybe(4) ? lit() : u16(d - 1)})`;
      case 2: return `(${lit()} ${pick(['<', '>', '==', '!=', '<=', '>='])} ${u16(d - 1)})`;
      case 3: case 4: return `(${bool(d - 1)} ${pick(['&&', '||'])} ${bool(d - 1)})`;
      case 5: return `!${bool(d - 1)}`;
      case 6: return `(${bool(d - 1)} ${pick(['&', '|', '^', '==', '!='])} ${bool(d - 1)})`;
      case 7: return call('bool', d) ?? bool(d - 1);
      default: return `(if ${bool(d - 1)} { ${bool(d - 1)} } else { ${bool(d - 1)} })`;
    }
  };
  // values of the types above
  const any = (ty, d, more) => {
    const v = vars(ty);
    if (v.length && maybe(d > 0 ? 4 : 8)) return v.length && read(pick(v)).replace(/^\*.*/, '($&)');
    if (d <= 0) return;
    if (maybe(2)) return `(if ${bool(d - 1)} { ${value(ty, d - 1)} } else { ${value(ty, d - 1)} })`;
    if (maybe(2)) return call(ty, d);
    if (maybe(1)) return match(d, ty);
    if (maybe(1)) { const u = vars('u16', true); if (u.length) return `({ ${write(pick(u))} ${changed()}; ${value(ty, d - 1)} })`; }
    return more?.();
  };
  const k = d => any('K', d) ?? (d > 0 && maybe(2) ? `${q(d - 1)}.k` : `K::${pick('ABC')}`);
  const p = d => any('P', d, () => pick([() => `${p(d - 1)}.plus(${p(d - 1)})`, () => `${q(d - 1)}.p`, () => `P::new(${u16(d - 1)}, ${u16(d - 1)})`])()) ?? (maybe(5) ? `(P { x: ${u16(d - 1)}, y: ${u16(d - 1)} })` : `(P { y: ${u16(d - 1)}, x: ${u16(d - 1)} })`);
  const q = d => any('Q', d) ?? `(Q { n: ${u16(d - 1)}, p: ${p(d - 1)}, ${maybe(5) ? `k: ${k(d - 1)}, b: ${bool(d - 1)}` : `b: ${bool(d - 1)}, k: ${k(d - 1)}`}, a: ${maybe(3) ? `[${u16(d - 1)}; 4]` : `[${u16(d - 1)}, ${lit()}, ${lit()}, ${u16(d - 1)}]`} })`;
  const e_ = d => any('E', d) ?? pick([() => 'E::None', () => `E::One(${u16(d - 1)})`, () => `E::Two(${p(d - 1)}, ${bool(d - 1)})`, () => `E::Big(${q(d - 1)})`, () => `E::Kind(${k(d - 1)})`, () => maybe(5) ? `(E::Line { from: ${u16(d - 1)}, to: ${k(d - 1)} })` : `(E::Line { to: ${k(d - 1)}, from: ${u16(d - 1)} })`])();
  const t = d => any('T', d) ?? `(${u16(d - 1)}, ${p(d - 1)}, ${bool(d - 1)})`;
  const u8 = d => {
    const v = vars('u8'); if (d <= 0) return v.length ? read(pick(v)) : `(${u16(0)} as u8)`;
    return pick([() => `(${u16(d - 1)} as u8)`, () => `${(() => { const a = u8(d - 1), b = maybe(5) ? rnd(256) : u8(d - 1); return maybe(5) ? `(${a} ${pick('&|^')} ${b})` : `(${a}).wrapping_${pick(['add', 'sub', 'mul'])}(${b})`; })()}`, () => `(${u8(d - 1)} ${pick(['<<', '>>'])} ${rnd(8)})`, () => `!${u8(d - 1)}`, () => `(${u8(d - 1)} / ${1 + rnd(9)})`])();
  };
  const value = (ty, d) => ({ u16, bool, P: p, Q: q, E: e_, K: k, u8, T: t })[ty](d);
  const field = d => {
    const v = [...vars('P'), ...vars('Q'), ...vars('T')]; if (!v.length) return;
    const w = pick(v); if (w.ty === 'T') return `${w.name}${pick(['.0', '.1.x', '.1.y'])}`; return w.ty === 'P' ? `${w.name}.${pick('xy')}` : `${w.name}${pick(['.n', '.p.x', '.p.y', `.a[(${u16(d - 1)} & 3) as usize]`, `.half().${pick('xy')}`])}`;
  };
  const hidden = () => `v${names++}`;
  // The arms of a match with a value. What they name is only there in their own arm.
  const inArm = (list, f) => { const n = scope.length; for (const [name, ty, ref] of list) scope.push({ name, ty, mut: false, ref }); const t = f(); scope.length = n; return t; };
  const match = (d, ty) => {
    if (d < 1) return;
    const out = (d2 = d - 1) => value(ty, d2);
    switch (rnd(7)) {
      case 5: { const [a, b] = [hidden(), hidden()]; return pick([
        () => `(match (${k(d - 1)}, ${bool(d - 1)}) { (K::A, _) => ${out()}, (K::B | K::C, true) => ${out()}, (${a}, false) => ${inArm([[a, 'K']], () => out())} })`,
        () => `(match ${t(d - 1)} { (0..=9, _, true) => ${out()}, (${a}, P { x: ${b}, .. }, true) => ${inArm([[a, 'u16'], [b, 'u16']], () => out())}, (_, ${a}, _) => ${inArm([[a, 'P']], () => out())} })`,
        () => `(match (${u16(d - 1)}, ${u16(d - 1)}) { (1, ${a}) | (${a}, 1 | 2) => ${inArm([[a, 'u16']], () => out())}, (${a}, ${b}) if ${a} < ${b} => ${inArm([[a, 'u16'], [b, 'u16']], () => out())}, (${a}, _) => ${inArm([[a, 'u16']], () => out())} })`])(); }
      case 6: { const v = vars('E'); if (!v.length) return; const w = pick(v), a = hidden(), b = hidden(); return `(match ${w.ref ? w.name : '&' + w.name} { E::One(${a}) | E::Line { from: ${a}, to: K::B } | E::Two(P { y: ${a}, .. }, false) => ${inArm([[a, 'u16', true]], () => out())}, E::Line { from: ${a} @ 3..=50, to: ${b} } => ${inArm([[a, 'u16', true], [b, 'K', true]], () => out())}, _ => ${out()} })`; }
      case 0: return `(match ${u16(d - 1)} { ${number()} => ${out()}, ${maybe(5) ? `7 | 9 | ${small(rnd(400) + 100)} => ${out()}, ` : ''}${maybe(5) ? `${low()}..=${small(100 + rnd(30000))} => ${out()}, ` : ''}${(() => { const x = hidden(); const guard = maybe(5); return inArm([[x, 'u16']], () => `${x}${guard ? ` if ${bool(d - 1)}` : ''} => ${out()}`) + (guard ? `, _ => ${out()}` : ''); })()} })`;
      case 1: return `(match ${k(d - 1)} { K::A => ${out()}, K::B${maybe(4) ? ` if ${bool(d - 1)} => ${out()}, K::B` : ''}${maybe(5) ? ` | K::C => ${out()}` : ` => ${out()}, K::C => ${out()}`} })`;
      case 2: return `(match ${bool(d - 1)} { true => ${out()}, false => ${out()} })`;
      default: {
        const v = vars('E'), by = v.length && maybe(5) ? pick(v) : 0, ref = by && (by.ref || maybe(5)), subject = by ? (by.ref ? by.name : (ref ? '&' : '') + by.name) : e_(d - 1);
        const [a, b, c, g, h] = [hidden(), hidden(), hidden(), hidden(), hidden()], R = !!ref;
        const arms = [`E::None => ${out()}`, maybe(3) ? `E::One(${rnd(9)}) => ${out()}, E::One(_) => ${out()}` : (maybe(3) ? inArm([[a, 'u16', R]], () => `E::One(${a}) if ${bool(d - 1)} => ${out()}, `) : '') + inArm([[b, 'u16', R]], () => `E::One(${b}) => ${out()}`),
          inArm([[b, 'P', R], [c, 'bool', R]], () => `E::Two(${b}, ${c}) => ${out()}`), inArm([[g, 'Q', R]], () => `E::Big(${g}) => ${out()}`),
          maybe(5) ? inArm([[h, 'K', R]], () => `E::Kind(${h}) => ${out()}`) : `E::Kind(K::B) => ${out()}, E::Kind(_) => ${out()}`,
          maybe(5) ? inArm([[a, 'u16', R], [c, 'K', R]], () => `E::Line { from: ${a}, to: ${c} } => ${out()}`) : `E::Line { .. } => ${out()}`];
        while (maybe(3)) arms.push(arms.shift());
        if (maybe(2)) { arms.length = 3; arms.push(`_ => ${out()}`); }
        return `(match ${subject} { ${arms.join(', ')} })`.replaceAll('One(_) if', 'One(_) if');
      }
    }
  };
  const read = v => v.ref ? `*${v.name}` : v.name, write = read;
  const index = d => maybe(1, 60) ? `(${u16(d)} & 15) as usize` : maybe(3) ? `${rnd(8)}` : `(${u16(d)} & 7) as usize`;
  const element = d => { const a = [...vars('arr'), ...vars('grid'), ...vars('sl')]; if (!a.length) return; const v = pick(a); if (v.ty === 'sl') return `${v.name}[(${u16(d - 1)} & 7) as usize % ${v.name}.len()]`; return v.ty === 'grid' ? `${v.name}[${`(${u16(d - 1)} & 3) as usize`}][${index(d - 1)}]` : `${v.name}[${index(d - 1)}]`; };
  const call = (ty, d) => {
    const can = fns.filter(f => f.ty === ty); if (!can.length || calls-- <= 0) return;
    const f = pick(can), before = banned.length;
    const args = f.params.map(p => {
      if ('PQEKT'.includes(p) || p === 'u8') return value(p, d - 1);
      if (p === 'u16') return maybe(2) ? `${lit()}` : u16(d - 1);
      if (p === 'bool') return bool(d - 1);
      const want = p.slice(p[1] === 'm' ? 5 : 1), v = vars(want, p[1] === 'm');
      if (want === 'sl') {
        const mut = p[1] === 'm' ? '&mut ' : '&', all = [...vars('arr', p[1] === 'm'), ...vars('grid', p[1] === 'm'), ...vars('vec', p[1] === 'm'), ...v];
        if (!all.length) return `${mut}[${Array.from({ length: 1 + rnd(5) }, () => rnd(99)).join(', ')}]`;
        const w = pick(all); banned.push(w.name);
        if (w.ty === 'vec') return mut + w.name + (maybe(5) ? '' : '[..]');
        if (w.ty === 'sl') return maybe(5) ? `${mut}${w.name}[..]` : `${mut}${w.name}[${w.name}.len() / 2..]`;
        const from = w.ty === 'grid' ? `${w.name}[(${u16(0)} & 3) as usize]` : w.name, lo = rnd(7);
        return mut + pick([w.ref && from === w.name ? `${from}[..]` : from, `${from}[${lo}..]`, `${from}[..${lo + 1}]`, `${from}[${lo}..${lo + 1 + rnd(8 - lo)}]`, `${from}[${lo}..=${lo + rnd(8 - lo)}]`, `${from}[(${u16(0)} & 3) as usize..4 + (${u16(0)} & 3) as usize]`]);
      }
      if (!v.length && 'PQET'.includes(want)) return p[1] === 'm' ? `&mut ${want === 'E' ? 'E::None' : value(want, 1)}`.replace('&mut E::None', '&mut [E::None][0]') : `&${want === 'E' ? '[E::None][0]' : value(want, 1)}`;
      if (!v.length) return p === '&arr' ? `&[${Array.from({ length: 8 }, () => rnd(99))}]` : p === '&mut arr' ? `&mut [${rnd(99)}; 8]` : `&mut [${rnd(99)}u16; 2][${rnd(2)}]`;
      const w = pick(v); banned.push(w.name);
      return w.ref ? (p[1] === 'm' ? `&mut *${w.name}` : `&*${w.name}`) : `${p[1] === 'm' ? '&mut ' : '&'}${w.name}`;
    });
    banned.length = before;
    return `${f.name}(${args.join(', ')})`;
  };
  const block = (d, loop) => {
    const mark = scope.length, n = 1 + rnd(4), lines = [];
    for (let i = 0; i < n && budget-- > 0; i++) lines.push(statement(d, loop));
    scope.length = mark;
    return `{\n${lines.join('\n')}\n}`;
  };
  const place = d => {
    const t = [...vars('P', true), ...vars('Q', true), ...vars('T', true)];
    if (t.length && maybe(4)) { const w = pick(t); if (w.ty === 'T') return `${w.name}${pick(['.0', '.1.x', '.1.y'])}`; return w.ty === 'P' ? `${w.name}.${pick('xy')}` : `${w.name}${pick(['.n', '.p.x', '.p.y', `.a[(${u16(d)} & 3) as usize]`, `.point().${pick('xy')}`])}`; }
    const a = [...vars('arr', true), ...vars('grid', true), ...vars('sl', true)], u = vars('u16', true);
    if (a.length && (maybe(5) || !u.length)) { const v = pick(a); if (v.ty === 'sl') return `${v.name}[(${u16(d)} & 7) as usize % ${v.name}.len()]`; return v.ty === 'grid' ? `${v.name}[${`(${u16(d)} & 3) as usize`}][${index(d)}]` : `${v.name}[${index(d)}]`; }
    return u.length ? write(pick(u)) : undefined;
  };
  const statement = (d, loop) => {
    if (closures && deep < 2 && maybe(1, 8)) return closing(d);
    const name = `v${names++}`, e = 1 + rnd(3);
    switch (rnd(29)) {
      case 24: case 25: { const n = rnd(3) ? 1 + rnd(3) : 0, add = () => maybe(5) ? u16(1) : `${rnd(100)}`; let l = `let mut ${name} = Vec::new(); `; for (let i = 0; i <= n; i++) l += `${name}.push(${add()}); `; if (maybe(3)) l += `for z in 0..3 { ${name}.push(z); } `; scope.push({ name, ty: 'vec', mut: true }); return l; }
      case 26: { const l = `let mut ${name} = None; ${maybe(5) ? `if ${bool(1)} { ${name} = Some(${maybe(5) ? u16(1) : rnd(100)}); }` : `for z in 0..3 { if ${name}.is_none() && ${bool(1)} { ${name} = Some(z); } }`}`; scope.push({ name, ty: 'opt', mut: true }); return l; }
      case 27: { const m = maybe(5); scope.push({ name, ty: 'u16', mut: m }); return `let ${m ? 'mut ' : ''}${name} = ${rnd(100)};`; }
      case 28: { const v = vars('vec', true), o = vars('opt', true); return v.length && maybe(6) ? `${pick(v).name}.${pick([`push(${u16(1)})`, `reverse()`, `insert(0, ${u16(1)})`, `sort()`])};` : o.length ? `${pick(o).name} = ${maybe(7) ? `Some(${u16(1)})` : 'None'};` : ''; }
      case 20: { const [a, b, c] = [hidden(), hidden(), hidden()], m = maybe(5) ? 'mut ' : ''; const l = pick([() => { const l = `let (${m}${a}, P { x: ${b}, y: _ }, ${c}) = ${t(2)};`; scope.push({ name: a, ty: 'u16', mut: !!m }, { name: b, ty: 'u16' }, { name: c, ty: 'bool' }); return l; },
        () => { const l = `let (${a}, ${m}${b}) = (${u16(1)}, ${p(1)});`; scope.push({ name: a, ty: 'u16' }, { name: b, ty: 'P', mut: !!m }); return l; }]); return l(); }
      case 21: { const a = hidden(), v = e_(2), stop = loop ? pick(['break', 'continue']) + (maybe(5) ? ' ' + pick(loop) : '') : result ? `return ${value(result, 1)}` : ''; if (!stop) return ''; const l = `let E::One(${a}) = ${v} else { ${stop}; };`; scope.push({ name: a, ty: 'u16' }); return l; }
      case 22: { const v = [...vars('sl'), ...vars('arr')]; if (!v.length || d < 1) return ''; const w = pick(v), x = hidden(), l = label(), by = maybe(5); banned.push(w.name); const b = inArm([[x, 'u16', !by]], () => block(d - 1, [...(loop || []), l])); banned.pop(); return `${l}: for ${by ? '&' : ''}${x} in ${w.mut && w.ref ? `&${w.name}[..]` : w.ref ? w.name : '&' + w.name} ${b}`; }
      case 23: { const w = [...vars('sl', true), ...vars('arr', true)]; return w.length ? `${pick(w).name}.${pick([`reverse()`, `fill(${u16(1)})`, `swap(0, 0)`])};` : ''; }
      case 14: case 15: { const ty = pick(['P', 'Q', 'E', 'K', 'u8', 'P', 'E', 'T', 'T']), m = maybe(6), l = `let ${m ? 'mut ' : ''}${name}${maybe(3) ? ': ' + (ty === 'T' ? tys.T : ty) : ''} = ${value(ty, 2)};`; scope.push({ name, ty, mut: m }); return l; }
      case 16: { const ty = pick(['P', 'Q', 'E', 'K', 'u8', 'T']), v = vars(ty, true); if (v.length) return `${write(pick(v))} = ${value(ty, 2)};`; const w = vars('Q', true); return w.length ? `${pick(w).name}.p = ${p(2)};` : ''; }
      case 17: { const v = vars('E', true); if (!v.length) return ''; const w = pick(v); banned.push(w.name); const a = hidden(), b = hidden(), c = hidden();
        const t = `match ${w.ref ? w.name : '&mut ' + w.name} { E::One(${a}) => *${a} = ${u16(1)}, E::Two(${a}, ${b}) => { ${a}.x = ${u16(1)}; *${b} = !*${b}; } E::Big(${c}) => { ${c}.p.grow(${u16(1)}); ${c}.a[1] ^= ${5}; } E::Kind(${a}) => *${a} = ${k(1)}, _ => {} }`; banned.pop(); return t; }
      case 18: { const x = hidden(); const v = e_(2); return inArm([[x, 'u16', false]], () => `if let E::One(${x}) = ${v} ${block(d - 1, loop)}${maybe(5) ? ' else ' + `{ store(${0xd000 + rnd(64)}, 3); }` : ''}`); }
      case 19: { const v = vars('E', true); if (!v.length || d < 1) return ''; const w = pick(v), x = hidden(); return `while let E::One(${x}) = ${write(w)} { if ${x} > 5 || ${x} < 0 { ${write(w)} = E::None; } else { ${write(w)} = E::One(${x} + 1); } store(${0xd000 + rnd(64)}, ${x} as u32); }`; }
      case 0: case 1: { const t = `let ${maybe(6) ? 'mut ' : ''}`, l = `${t}${name} = ${u16(e)};`; scope.push({ name, ty: 'u16', mut: t.includes('mut') }); return l; }
      case 2: { const l = `let mut ${name} = ${bool(e)};`; scope.push({ name, ty: 'bool', mut: true }); return l; }
      case 3: { const l = maybe(5) ? `let mut ${name} = [${u16(1)}; 8];` : `let mut ${name} = [${Array.from({ length: 8 }, (_, i) => i && maybe(5) ? lit() : u16(1))}];`; if (scope.filter(v => v.ty === 'arr').length > 4) return ''; scope.push({ name, ty: 'arr', mut: true }); return l; }
      case 4: { const p = place(2); return p ? `${p} = ${u16(e)};` : ''; }
      case 5: case 6: { const p = place(2); return p ? `${p} ${changed()};` : ''; }
      case 7: { const p = place(1); return p ? `${p} ${pick(['<<= ', '>>= '])}${rnd(bits)};` : ''; }
      case 8: if (d > 0) return `if ${bool(2)} ${block(d - 1, loop)}${maybe(5) ? ` else ${block(d - 1, loop)}` : ''}`;
      case 9: if (d > 0) { const m = maybe(3); scope.push({ name, ty: 'u16', mut: m }); const l = label(); const b = block(d - 1, [...(loop || []), l]); scope = scope.filter(v => v.name !== name); return `${l}: for ${m ? 'mut ' : ''}${name} in ${maybe(5) ? rnd(3) + 'u16' : '(' + u16(1) + ' & 3)'}..${3 + rnd(4)} ${b}`; }
      case 10: if (d > 0) { const l = label(); return `{ let mut ${name} = 0u16; ${l}: while ${name} < ${1 + rnd(6)} && ${bool(1)} { ${name} += 1; ${block(d - 1, [...(loop || []), l]).slice(1)} }`; }
      case 11: if (loop && maybe(4)) return `if ${bool(1)} { ${pick(['break', 'continue'])}${maybe(5) ? ' ' + pick(loop) : ''}; }`; if (result && maybe(2)) return `if ${bool(1)} { return ${value(result, 1)}; }`;
      default: return `store(${0xd000 + rnd(64)}${maybe(3) ? ` + (${u16(1)} & 63) as u32` : ''}, ${u16(e)} as u32);`;
    }
  };
  const tys = { T: '(u16, P, bool)', u16: 'u16', bool: 'bool', '&arr': '&[u16; 8]', '&mut arr': '&mut [u16; 8]', '&mut u16': '&mut u16',
    P: 'P', Q: 'Q', E: 'E', K: 'K', u8: 'u8', '&P': '&P', '&mut P': '&mut P', '&mut Q': '&mut Q', '&Q': '&Q', '&E': '&E', '&mut E': '&mut E', '&T': '&(u16, P, bool)', '&sl': '&[u16]', '&mut sl': '&mut [u16]' };
  const count = 2 + rnd(4);
  for (let n = 0; n < count; n++) {
    const params = Array.from({ length: rnd(6) }, () => pick(Object.keys(tys)));
    scope = params.map((p, i) => ({ name: `p${i}`, ty: p.replace(/^&(mut )?/, ''), mut: p.startsWith('&mut') || (!p.startsWith('&') && i % 2 === 1), ref: p.startsWith('&') }));
    banned = []; calls = 2; budget = 8; result = pick(['u16', 'bool', 'u16', 'P', 'Q', 'E', 'K', 'u8', 'T']);
    const head = params.map((p, i) => `${!p.startsWith('&') && i % 2 ? 'mut ' : ''}p${i}: ${tys[p]}`).join(', ');
    const body = Array.from({ length: 1 + rnd(4) }, () => statement(2, false)).join('\n');
    const last = value(result, 3);
    out.push(`fn f${n}(${head}) -> ${tys[result]} {\n${body}\n${last}\n}`);
    fns.push({ name: `f${n}`, params, ty: result });
  }
  scope = []; banned = []; calls = 12; budget = 30; result = '';
  scope.push({ name: 'a', ty: 'arr', mut: true }, { name: 'g', ty: 'grid', mut: true }, { name: 'x', ty: 'u16', mut: true }, { name: 'pp', ty: 'P', mut: true }, { name: 'qq', ty: 'Q', mut: true }, { name: 'ee', ty: 'E', mut: true });
  const main = Array.from({ length: 12 }, () => statement(2, false)).join('\n');
  return `#[path = "${import.meta.dirname.replace(/tests$/, 'rust32')}/machine.rs"]\nmod machine;\nuse machine::*;\n${types}${closures ? uses : ''}${out.join('\n')}\nfn main() {\nlet mut a = [${Array.from({ length: 8 }, typed)}];\nlet mut g = [[${typed()}; 8]; 4];\nlet mut x = ${typed()};\nlet mut pp = P { x: 3, y: ${lit()} };\nlet mut qq = Q { n: 1, p: pp, k: K::B, b: true, a: [1, 2, ${lit()}, 4] };\nlet mut ee = E::Two(pp, false);\n${main}\nfor i in 0..8 { store(0xD080 + i, a[i as usize] as u32); for j in 0..4 { store(0xD088 + j * 8 + i, g[j as usize][i as usize] as u32); } }\nstore(0xD0F0, x as u32);\nstore(0xD0F1, pp.width(3) as u32);\nstore(0xD0F2, qq.width(5) as u32);\nif let E::Big(b) = ee { store(0xD0F3, b.width(7) as u32); }\nhalt();\n}\n`.replaceAll('u16', type);
}
