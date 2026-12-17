// Random Rust programs for rust.mjs. They are made to have side effects in awkward places: in an
// index, in an argument, on both sides of an assignment. rustc turns a few of them down for
// borrowing something twice, and those are left out.
export function program(seed) {
  let s = seed * 2654435761 >>> 0 || 1;
  const rnd = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const pick = a => a[rnd(a.length)], maybe = (n, of = 10) => rnd(of) < n;
  const lit = () => pick([() => rnd(10), () => rnd(300), () => rnd(65536), () => pick([0, 1, 127, 128, 255, 256, 65408, 65535])])();
  const fns = [], out = [];
  let scope, calls, banned, inner, names = 0, result, budget;
  const vars = (ty, set = false) => scope.filter(v => v.ty === ty && (!set || v.mut) && !banned.includes(v.name));
  const u16 = d => {
    const v = vars('u16'), leaf = () => v.length ? read(pick(v)) : `load(${0xd000 + rnd(64)})`;
    if (d <= 0) return leaf();
    const e = u16(d - 1);                         // never a constant
    switch (rnd(13)) {
      case 0: case 1: return `(${e} ${pick(['+', '-', '*', '&', '|', '^'])} ${maybe(4) ? lit() : u16(d - 1)})`;
      case 2: return `(${lit()} ${pick(['+', '-', '*', '&', '|', '^'])} ${e})`;
      case 3: return maybe(1) ? `(${e} ${pick(['/', '%'])} ${u16(d - 1)})` : `(${e} ${pick(['/', '%'])} (${u16(d - 1)} | 1))`;
      case 4: return `(${e} ${pick(['/', '%'])} ${1 + rnd(300)})`;
      case 5: return maybe(5) ? `(${e} ${pick(['<<', '>>'])} ${rnd(16)})` : `(${pick([lit(), e]) + 'u16'.repeat(0)} ${pick(['<<', '>>'])} (${u16(d - 1)} & 15))`.replace(/^\((\d+) /, '($1u16 ');
      case 6: return `!${e}`;
      case 7: return `(${bool(d - 1)} as u16)`;
      case 8: return `(if ${bool(d - 1)} { ${e} } else { ${maybe(3) ? lit() : u16(d - 1)} })`;
      case 9: case 10: return element(d) ?? e;
      case 11: return call('u16', d) ?? e;
      default: { const m = vars('u16', true); return m.length ? `{ ${write(pick(m))} ${pick(['=', '+=', '^='])} ${e}; ${u16(d - 1)} }`.replace(/^\{(.*)\}$/, '({$1})') : e; }
    }
  };
  const bool = d => {
    const v = vars('bool');
    if (d <= 0) return v.length && maybe(5) ? read(pick(v)) : `(${u16(0)} ${pick(['<', '>', '==', '!=', '<=', '>='])} ${maybe(5) ? lit() : u16(0)})`;
    switch (rnd(9)) {
      case 0: case 1: return `(${u16(d - 1)} ${pick(['<', '>', '==', '!=', '<=', '>='])} ${maybe(4) ? lit() : u16(d - 1)})`;
      case 2: return `(${lit()} ${pick(['<', '>', '==', '!=', '<=', '>='])} ${u16(d - 1)})`;
      case 3: case 4: return `(${bool(d - 1)} ${pick(['&&', '||'])} ${bool(d - 1)})`;
      case 5: return `!${bool(d - 1)}`;
      case 6: return `(${bool(d - 1)} ${pick(['&', '|', '^', '==', '!='])} ${bool(d - 1)})`;
      case 7: return call('bool', d) ?? bool(d - 1);
      default: return `(if ${bool(d - 1)} { ${bool(d - 1)} } else { ${bool(d - 1)} })`;
    }
  };
  const read = v => v.ref ? `*${v.name}` : v.name, write = read;
  const index = d => maybe(1, 60) ? `(${u16(d)} & 15) as usize` : maybe(3) ? `${rnd(8)}` : `(${u16(d)} & 7) as usize`;
  const element = d => { const a = [...vars('arr'), ...vars('grid')]; if (!a.length) return; const v = pick(a); return v.ty === 'grid' ? `${v.name}[${`(${u16(d - 1)} & 3) as usize`}][${index(d - 1)}]` : `${v.name}[${index(d - 1)}]`; };
  const call = (ty, d) => {
    const can = fns.filter(f => f.ty === ty); if (!can.length || calls-- <= 0) return;
    const f = pick(can), before = banned.length;
    const args = f.params.map(p => {
      if (p === 'u16') return maybe(2) ? `${lit()}` : u16(d - 1);
      if (p === 'bool') return bool(d - 1);
      const want = p.slice(p[1] === 'm' ? 5 : 1), v = vars(want, p[1] === 'm');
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
    const a = [...vars('arr', true), ...vars('grid', true)], u = vars('u16', true);
    if (a.length && (maybe(5) || !u.length)) { const v = pick(a); return v.ty === 'grid' ? `${v.name}[${`(${u16(d)} & 3) as usize`}][${index(d)}]` : `${v.name}[${index(d)}]`; }
    return u.length ? write(pick(u)) : undefined;
  };
  const statement = (d, loop) => {
    const name = `v${names++}`, e = 1 + rnd(3);
    switch (rnd(14)) {
      case 0: case 1: { const t = `let ${maybe(6) ? 'mut ' : ''}`, l = `${t}${name} = ${u16(e)};`; scope.push({ name, ty: 'u16', mut: t.includes('mut') }); return l; }
      case 2: { const l = `let mut ${name} = ${bool(e)};`; scope.push({ name, ty: 'bool', mut: true }); return l; }
      case 3: { const l = maybe(5) ? `let mut ${name} = [${u16(1)}; 8];` : `let mut ${name} = [${Array.from({ length: 8 }, () => maybe(5) ? lit() : u16(1))}];`; if (scope.filter(v => v.ty === 'arr').length > 4) return ''; scope.push({ name, ty: 'arr', mut: true }); return l; }
      case 4: { const p = place(2); return p ? `${p} = ${u16(e)};` : ''; }
      case 5: case 6: { const p = place(2); return p ? `${p} ${pick(['+', '-', '*', '&', '|', '^'])}= ${maybe(3) ? lit() : u16(e)};` : ''; }
      case 7: { const p = place(1); return p ? `${p} ${pick(['<<= ', '>>= '])}${rnd(16)};` : ''; }
      case 8: if (d > 0) return `if ${bool(2)} ${block(d - 1, loop)}${maybe(5) ? ` else ${block(d - 1, loop)}` : ''}`;
      case 9: if (d > 0) { const m = maybe(3); scope.push({ name, ty: 'u16', mut: m }); const b = block(d - 1, true); scope = scope.filter(v => v.name !== name); return `for ${m ? 'mut ' : ''}${name} in ${maybe(5) ? rnd(3) + 'u16' : '(' + u16(1) + ' & 3)'}..${3 + rnd(4)} ${b}`; }
      case 10: if (d > 0) return `{ let mut ${name} = 0u16; while ${name} < ${1 + rnd(6)} && ${bool(1)} { ${name} += 1; ${block(d - 1, true).slice(1)} }`;
      case 11: if (loop && maybe(4)) return `if ${bool(1)} { ${pick(['break', 'continue'])}; }`; if (result && maybe(2)) return `if ${bool(1)} { return ${result === 'u16' ? u16(1) : bool(1)}; }`;
      default: return `store(${0xd000 + rnd(64)}${maybe(3) ? ` + (${u16(1)} & 63)` : ''}, ${u16(e)});`;
    }
  };
  const tys = { u16: 'u16', bool: 'bool', '&arr': '&[u16; 8]', '&mut arr': '&mut [u16; 8]', '&mut u16': '&mut u16' };
  const count = 2 + rnd(4);
  for (let n = 0; n < count; n++) {
    const params = Array.from({ length: rnd(5) }, () => pick(Object.keys(tys)));
    scope = params.map((p, i) => ({ name: `p${i}`, ty: p.replace(/^&(mut )?/, ''), mut: p.startsWith('&mut') || (!p.startsWith('&') && i % 2 === 1), ref: p.startsWith('&') }));
    banned = []; calls = 2; budget = 8; result = pick(['u16', 'bool']);
    const head = params.map((p, i) => `${!p.startsWith('&') && i % 2 ? 'mut ' : ''}p${i}: ${tys[p]}`).join(', ');
    const body = Array.from({ length: 1 + rnd(4) }, () => statement(2, false)).join('\n');
    const last = result === 'u16' ? u16(3) : bool(3);
    out.push(`fn f${n}(${head}) -> ${tys[result]} {\n${body}\n${last}\n}`);
    fns.push({ name: `f${n}`, params, ty: result });
  }
  scope = []; banned = []; calls = 12; budget = 30; result = '';
  scope.push({ name: 'a', ty: 'arr', mut: true }, { name: 'g', ty: 'grid', mut: true }, { name: 'x', ty: 'u16', mut: true });
  const main = Array.from({ length: 12 }, () => statement(2, false)).join('\n');
  return `#[path = "${import.meta.dirname.replace(/tests$/, 'rust')}/machine.rs"]\nmod machine;\nuse machine::*;\n${out.join('\n')}\nfn main() {\nlet mut a = [${Array.from({ length: 8 }, lit)}];\nlet mut g = [[${lit()}u16; 8]; 4];\nlet mut x = ${lit()};\n${main}\nfor i in 0..8 { store(0xD080 + i, a[i as usize]); for j in 0..4 { store(0xD088 + j * 8 + i, g[j as usize][i as usize]); } }\nstore(0xD0F0, x);\nhalt();\n}\n`;
}
