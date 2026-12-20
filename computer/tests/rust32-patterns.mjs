// Random patterns for rust32.mjs: types inside types, and a match, if let, let else, let, for or
// parameter that takes values of them apart. rustc says whether the arms take everything, and
// which arm a value ends up in. About half of the matches leave something out.
export function patterns(seed) {
  let s = seed * 2654435761 >>> 0 || 1;
  const rnd = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const pick = a => a[rnd(a.length)], maybe = (n, of = 10) => rnd(of) < n;
  const types = [], decls = [];
  // Each type: its name, a fn that makes a number of it, random values, and random patterns
  const add = t => { t.id = types.length; types.push(t); return t; };
  const simple = [
    add({ name: 'bool', sum: 'if *x { 2 } else { 1 }', parts: ['true', 'false'].map(n => ({ open: n, types: [] })) }),
    add({ name: 'K', sum: 'match *x { K::A => 3, K::B => 4, K::C => 5 }', parts: ['K::A', 'K::B', 'K::C'].map(n => ({ open: n, types: [] })) }),
    add({ name: 'u8', sum: '*x as u32 + 1', number: 0 }), add({ name: 'i32', sum: '*x as u32', number: -2 })];
  const field = (x, i) => `t${x.id}(${i})`;
  const made = {
    option: a => ({ name: `Option<${a.name}>`, sum: `match x { Some(a) => ${field(a, 'a')} * 3 + 1, None => 7 }`, parts: [{ open: 'Some(', types: [a], close: ')' }, { open: 'None', types: [] }] }),
    tuple: (...t) => ({ name: `(${t.map(a => a.name).join(', ')})`, sum: t.map((a, i) => field(a, `&x.${i}`) + ` * ${i * 4 + 1}`).join(' + '), parts: [{ open: '(', types: t, close: ')' }] }),
    array: a => ({ name: `[${a.name}; 2]`, sum: `${field(a, '&x[0]')} + ${field(a, '&x[1]')} * 5`, parts: [{ open: '[', types: [a, a], close: ']' }] }),
    struct: (a, b) => { const n = `S${types.length}`; decls.push(`#[derive(Clone, Copy)]\nstruct ${n} { a: ${a.name}, b: ${b.name} }`); return { name: n, sum: `${field(a, '&x.a')} + ${field(b, '&x.b')} * 5`, parts: [{ open: n + ' { ', types: [a, b], names: ['a', 'b'], close: ' }' }] }; },
    plain: (a, b) => { const n = `S${types.length}`; decls.push(`#[derive(Clone, Copy)]\nstruct ${n}(${a.name}, ${b.name});`); return { name: n, sum: `${field(a, '&x.0')} + ${field(b, '&x.1')} * 5`, parts: [{ open: n + '(', types: [a, b], close: ')' }] }; },
    enum: (a, b) => { const n = `E${types.length}`; decls.push(`#[derive(Clone, Copy)]\nenum ${n} { A, B(${a.name}, ${b.name}), C { p: ${b.name}, q: ${a.name} } }`);
      return { name: n, sum: `match x { ${n}::A => 1, ${n}::B(a, b) => ${field(a, 'a')} + ${field(b, 'b')} * 3, ${n}::C { p, q } => ${field(b, 'p')} + ${field(a, 'q')} * 7 }`,
        parts: [{ open: n + '::A', types: [] }, { open: n + '::B(', types: [a, b], close: ')' }, { open: n + '::C { ', types: [b, a], names: ['p', 'q'], close: ' }' }] }; },
  };
  for (let i = 0; i < 3 + rnd(3); i++) { const of = () => maybe(5) ? pick(simple) : pick(types); add(pick([made.option, made.tuple, made.tuple, made.array, made.struct, made.plain, made.enum])(of(), of())); }
  const size = t => t.parts ? Math.min(400, t.parts.reduce((n, p) => n + p.types.reduce((m, a) => m * size(a), 1), 0)) : 5;
  const number = t => t.number + rnd(5);
  const value = t => { if (!t.parts) return `${number(t)}`; const p = pick(t.parts); return p.open + p.types.map((a, i) => (p.names ? p.names[i] + ': ' : '') + value(a)).join(', ') + (p.close ?? ''); };
  // A pattern as a tree, so that another with the same names can be made from it
  let names;
  const tree = (t, d) => {
    if (maybe(d > 0 ? 2 : 5)) { if (maybe(5)) return { any: 1 }; const n = { name: `n${names.length}`, t }; names.push(n); if (maybe(1)) n.at = tree(t, d - 1); return n; }
    if (!t.parts) { const a = number(t), b = number(t); return maybe(5) ? { text: `${a}` } : { text: pick([`${Math.min(a, b)}..=${Math.max(a, b)}`, `..=${a}`, `${a}..`]) }; }
    if (d > 0 && maybe(1)) { const old = names.length, one = tree(t, d - 1), two = names.length === old ? tree(t, d - 1) : other(one, t); if (names.length === old || two.same) return { either: [one, two] }; names.length = old; return { any: 1 }; }
    const p = pick(t.parts); return { p, of: p.types.map(a => tree(a, d - 1)), rest: maybe(2) };
  };
  // the same names in places that may be others
  const other = (x, t) => {
    if (x.name || x.any || x.text) return { ...x, same: 1 };
    if (x.either) return { ...x, same: 1 };
    const { p, of } = x, two = of.length === 2 && p.types[0] === p.types[1] && maybe(5);
    if (!of.length) return { p: pick(t.parts.filter(q => !q.types.length)), of: [], same: 1 };
    return { p, of: (two ? [of[1], of[0]] : of).map((y, i) => other(y, p.types[i])), same: 1 };
  };
  const text = x => {
    if (x.any) return '_'; if (x.text) return x.text; if (x.name) return x.name + (x.at ? ` @ ${x.at.either ? `(${text(x.at)})` : text(x.at)}` : '');
    if (x.either) return `(${x.either.map(text).join(' | ')})`;
    const { p, of, rest } = x; if (!of.length) return p.open;
    // `3..` isn't allowed in an array
    if (p.open === '[') for (const y of of) if (/\.\.$/.test(y.text ?? '')) y.text += '=100';
    let list = of.map((y, i) => p.names ? (y.name && !y.at && y.name === p.names[i] ? y.name : `${p.names[i]}: ${text(y)}`) : text(y));
    if (p.names) { if (rest) list = list.filter((_, i) => !of[i].any); if (list.length < of.length) list.push('..'); else if (maybe(4)) list.reverse(); }
    else if (rest && of.at(-1).any && p.open !== '[') { while (of.length && list.at(-1) === '_') list.pop(); list.push('..'); }
    return p.open + list.join(', ') + p.close;
  };
  // `x @ ` with names in what follows needs them all to be copies, which they are, or all references
  const make = (t, d) => { names = []; const x = tree(t, d); return { text: text(x), names }; };
  const t = types.at(-1), form = pick(['match', 'match', 'match', 'match', 'iflet', 'letelse', 'let', 'param', 'for']), ref = maybe(4);
  const add_up = p => p.names.map((n, i) => `t${n.t.id}(${ref ? '' : '&'}${n.name}) * ${2 * i + 1}`).join(' + ') || '0';
  let f;
  if (form === 'match') {
    const arms = [], n = 1 + rnd(7);
    for (let i = 0; i < n; i++) { const p = make(t, 1 + rnd(4)); if (p.text === '_' || /^n0$/.test(p.text)) { if (i < n - 1) continue; } arms.push([p, maybe(1) && p.names.length ? ` if ${add_up(p)} > 9` : '']); }
    if (maybe(4)) arms.push([{ text: '_', names: [] }, '']);
    if (!arms.length) arms.push([{ text: '_', names: [] }, '']);
    f = `    match ${ref ? 'x' : '*x'} {\n${arms.map(([p, when], i) => `        ${p.text.startsWith('(') && p.text.includes(' | ') && maybe(5) && p.text.endsWith(')') && 0 ? p.text.slice(1, -1) : p.text}${when} => ${i + 1} + (${add_up(p)}) * 16,`).join('\n')}\n    }`;
  } else {
    const p = make(t, form === 'let' || form === 'param' || form === 'for' ? 2 : 3);
    f = { iflet: `    if let ${p.text} = ${ref ? 'x' : '*x'} { 5 + ${add_up(p)} } else { 4 }`, letelse: `    let ${p.text} = ${ref ? 'x' : '*x'} else { return 3; };\n    6 + ${add_up(p)}`,
      let: `    let ${p.text} = ${ref ? 'x' : '*x'};\n    7 + ${add_up(p)}`, for: `    let all = [*x, ${value(t)}];\n    let mut n = 0u32;\n    for ${p.text} in ${ref ? '&' : ''}all { n = n * 3 + ${add_up(p)}; }\n    n`, param: `    fn_in(${ref ? 'x' : '*x'})` }[form];
    if (form === 'param') decls.push(`fn fn_in(${p.text}: ${ref ? '&' : ''}${t.name}) -> u32 { 8 + ${add_up(p)} }`);
  }
  const values = [...new Set(Array.from({ length: Math.min(60, 2 * size(t)) }, () => value(t)))];
  return `#[derive(Clone, Copy)]\nenum K { A, B, C }\n${decls.join('\n')}\n${types.map(a => `fn t${a.id}(x: &${a.name}) -> u32 { ${a.sum} }`).join('\n')}\nfn f(x: &${t.name}) -> u32 {\n${f}\n}\nfn main() {\n${values.map((v, i) => `    store(${0xd000 + i}, f(&${v}));`).join('\n')}\n    halt();\n}\n`;
}
