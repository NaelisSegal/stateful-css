// Random values, in random types with derive(Debug) and with a Display of their own, put in text by
// format! and write! in random ways. The text goes in memory.
export function formats(seed) {
  let s = seed * 2654435761 >>> 0 || 1;
  const r = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const of = a => a[r(a.length)], some = (n, f) => Array.from({ length: n }, (_, i) => f(i));
  const texts = ['""', '"a"', '"ab c"', '"q\\"x"', '"\\u{e9}\\u{fc}"', '"tab\\t\\n"', '"it\'s"', '"\\\\{}"', '"\\u{1}\\u{7f}\\u{85}\\u{a0}\\u{ad}"'];
  const ints = { u8: ['0', '7', '255'], i8: ['0', '-1', '-128', '127'], u32: ['0', '10', '4294967295', '123456'], i32: ['0', '-7', '-2147483648', '99'], u16: ['0', '65535'], usize: ['3', '1000'] };
  const base = [...Object.entries(ints).map(([name, v]) => ({ name, value: () => of(v) + (of(v)[0] === '-' ? '' : ''), int: true, shows: true })),
    { name: 'bool', value: () => of(['true', 'false']), shows: true }, { name: 'char', value: () => of(["'a'", "'\\''", "'\"'", "'\\n'", "'\\u{e9}'", "'\\u{0}'"]), shows: true },
    { name: "&'static str", value: () => of(texts), shows: true }, { name: 'String', value: () => `String::from(${of(texts)})`, shows: true }, { name: '()', value: () => '()' }];
  const types = [];
  function type(deep) {
    const k = deep > 2 ? 0 : r(11);
    if (k < 4) return of(base.slice(0, -1));
    if (k < 6) return types.length ? of(types) : of(base.slice(0, -1));
    const a = type(deep + 1);
    if (k === 6) return { name: `Vec<${a.name}>`, value: () => { const n = r(3); return n ? `vec![${some(n, a.value).join(', ')}]` : 'Vec::new()'; } };
    if (k === 7) return { name: `Option<${a.name}>`, value: () => r(3) ? `Some(${a.value()})` : 'None' };
    if (k === 8) return { name: `Box<${a.name}>`, value: () => `Box::new(${a.value()})`, shows: a.shows, int: false };
    if (k === 9) return { name: `[${a.name}; 2]`, value: () => `[${a.value()}, ${a.value()}]` };
    const b = r(4) ? type(deep + 1) : base.at(-1);
    return r(4) ? { name: `(${a.name}, ${a.name})`, value: () => `(${a.value()}, ${a.value()})` } : { name: `Result<${b.name}, ${a.name}>`, value: () => r(2) ? `Ok(${b.value()})` : `Err(${a.value()})` };
  }
  const flags = t => {
    let f = r(3) ? '' : of(['', '*', '-', '0', 'x', ' ']) + of(['<', '^', '>']);
    if (r(4) === 0) f += '+';
    if (t === 'x' && r(2)) f += '#';
    if (r(4) === 0) f += '0';
    if (r(2)) f += r(12);
    if (r(5) === 0) f += '.' + r(4);
    return f;
  };
  let text = 'use std::fmt;\nuse std::fmt::Write;\nfn put(s: &str) { let mut n = load(0xdfff); store(0xd000 + n, s.len() as u32); for b in s.bytes() { n += 1; store(0xd000 + n % 4000, b as u32); } store(0xdfff, n + 1); }\n';
  const n = 2 + r(3);
  const hole = (t, x) => t.int && r(5) === 0 ? `{${x}:${flags('x')}${of(['x', 'X', 'b', 'o'])}}` : t.shows && r(2) ? (r(2) ? `{${x}}` : `{${x}:${flags('')}}`) : r(2) ? `{${x}:?}` : `{${x}:${flags('')}?}`;
  for (let i = 0; i < n; i++) {
    const name = 'T' + i, how = r(5);
    if (how < 3) {
      const fields = some(r(4), () => type(0)), named = r(2) && fields.length;
      text += `#[derive(Debug)]\nstruct ${name}${named ? ` { ${fields.map((f, k) => `f${k}: ${f.name}`).join(', ')} }` : fields.length ? `(${fields.map(f => f.name).join(', ')});` : ';'}\n`;
      const shows = fields.length && r(2);
      if (shows) {
        const parts = fields.map((f, k) => [f, `self.${named ? 'f' : ''}${k}`]).filter(() => r(4));
        text += `impl fmt::Display for ${name} {\n    fn fmt(&self, f: &mut fmt::Formatter${of(['', "<'_>"])}) -> fmt::Result {\n${parts.map(([f, x]) => `        write!(f, "${of(['', '<', '{{', 'a b'])}${hole(f, '')}", ${x})?;\n`).join('')}        ${of(['f.write_str(">")', 'write!(f, "}}")', 'f.pad("end")', 'Ok(())'])}\n    }\n}\n`;
      }
      types.push({ name, shows, value: () => named ? `${name} { ${fields.map((f, k) => `f${k}: ${f.value()}`).join(', ')} }` : fields.length ? `${name}(${fields.map(f => f.value()).join(', ')})` : name });
    } else {
      const kinds = some(1 + r(4), () => r(3) ? some(1 + r(2), () => type(0)) : []), names = kinds.map(() => r(2));
      const own = r(3) === 0;
      text += `${own ? '' : '#[derive(Debug)]\n'}enum ${name} { ${kinds.map((k, v) => `Kind${v}` + (!k.length ? '' : names[v] ? ` { ${k.map((f, j) => `p${j}: ${f.name}`).join(', ')} }` : `(${k.map(f => f.name).join(', ')})`)).join(', ')} }\n`;
      if (own) text += `impl fmt::Debug for ${name} { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { match self { ${name}::Kind0 ${!kinds[0].length ? '' : names[0] ? '{ .. } ' : '(..) '}=> f.write_str("zero"), ${kinds.length > 1 ? `_ => write!(f, "{:>4}", ${of(['1', '"b"', "'c'", 'true'])})` : ''} } } }\n`;
      types.push({ name, value: () => { const v = r(kinds.length), k = kinds[v]; return `${name}::Kind${v}` + (!k.length ? '' : names[v] ? ` { ${k.map((f, j) => `p${j}: ${f.value()}`).join(', ')} }` : `(${k.map(f => f.value()).join(', ')})`); } });
    }
  }
  const lines = [];
  for (let k = 0; k < 11; k++) {
    const all = some(1 + r(3), () => r(2) ? { ...of(types) } : type(0));
    all.forEach((t, i) => lines.push(`let v${k}_${i}: ${t.name} = ${t.value()};`));
    const caught = r(3) === 0, args = [];
    const holes = all.map((t, i) => { if (caught) return hole(t, `v${k}_${i}`); args.push(`${of(['', '&'])}v${k}_${i}`); return hole(t, r(2) ? '' : '@' + i); });
    // either all have a number or none has
    const body = holes.map(h => h.replace(/@\d/, args.length && holes.every(x => x.includes('@')) ? h.match(/@(\d)/)[1] : '') + of(['', ' ', ', ', '{{', '}}', '\\n'])).join('');
    const list = args.map(a => ', ' + a).join('');
    lines.push(of([`put(&format!("${body}"${list}));`, `put(&format!("${of(['', 'x', '\\"'])}${body}"${list}${of(['', ','])}));`, `{ let mut s = String::from("${of(['', 'ab'])}"); ${of(['write', 'writeln'])}!(s, "${body}"${list}).unwrap(); put(&s); }`]));
    const t = all.findIndex(x => x.shows);
    if (t >= 0) lines.push(of([`put(&v${k}_${t}.to_string());`, `{ let w = ${r(9)}; put(&format!("{:>w$}|{:1$}", v${k}_${t}, ${r(9)}usize)); }`]));
  }
  return text + `fn main() {\n    ${lines.join('\n    ')}\n    halt();\n}\n`;
}
