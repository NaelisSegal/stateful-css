// Random types that are made of other types, with derives, traits of std and operators, and random
// values of them. What all of them give when they are compared, sorted and cloned goes in memory.
export function values(seed) {
  let s = seed * 2654435761 >>> 0 || 1;
  const r = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const of = a => a[r(a.length)], some = (n, f) => Array.from({ length: n }, (_, i) => f(i));
  const types = []; // { name, value: () => text, dflt }
  const words = ['', 'a', 'ab', 'b', 'ba', 'abc', 'zz'];
  const base = [
    { name: 'u32', value: () => String(r(4)), dflt: true }, { name: 'i32', value: () => String(r(5) - 2), dflt: true },
    { name: 'u8', value: () => String(r(3) + 254 & 255), dflt: true }, { name: 'bool', value: () => of(['true', 'false']), dflt: true },
    { name: 'char', value: () => of(["'a'", "'b'", "'z'"]), dflt: true }, { name: 'String', value: () => `String::from("${of(words)}")`, dflt: true },
  ];
  function type(deep) {
    const k = deep > 2 ? 0 : r(10);
    if (k < 4 || k < 6 && !types.length) return of(base);
    if (k < 6) return of(types);
    const a = type(deep + 1);
    if (k === 6) return { name: `Vec<${a.name}>`, value: () => { const n = r(3); return n ? `vec![${some(n, a.value).join(', ')}]` : 'Vec::new()'; }, dflt: true };
    if (k === 7) return { name: `Option<${a.name}>`, value: () => r(3) ? `Some(${a.value()})` : 'None', dflt: true };
    if (k === 8) return { name: `Box<${a.name}>`, value: () => `Box::new(${a.value()})` };
    const b = type(deep + 1);
    return { name: `(${a.name}, ${b.name})`, value: () => `(${a.value()}, ${b.value()})`, dflt: a.dflt && b.dflt };
  }
  let text = 'use std::cmp::Ordering;\nuse std::ops::{Add, AddAssign, Neg, Index};\nfn out(at: u32, x: u32) { store(0xd000 + at, x); }\nfn put(x: u32) { let n = load(0xdfff); store(0xd000 + n, x); store(0xdfff, n + 1); }\n';
  text += 'fn code(o: Ordering) -> u32 { match o { Ordering::Less => 1, Ordering::Equal => 2, Ordering::Greater => 3 } }\n';
  text += 'fn all<T: Ord + Clone>(v: &[T]) {\n    for i in 0..v.len() {\n        let mut bits = 0;\n        for j in 0..v.len() {\n            let k = v[j].clone();\n            bits = bits * 4 + code(v[i].cmp(&k));\n            if (v[i] == k) != (code(v[i].cmp(&k)) == 2) || (v[i] < k) != (v[i].cmp(&k) == Ordering::Less) { bits += 1000; }\n        }\n        put(bits);\n    }\n}\n';
  const n = 2 + r(3);
  for (let t = 0; t < n; t++) {
    const name = 'T' + t, how = r(6);
    const own = how === 5, derive = extra => `#[derive(${['Debug', 'Clone', ...(own ? [] : ['PartialEq', 'Eq', 'PartialOrd', 'Ord']), ...extra].join(', ')})]\n`;
    let made;
    if (how < 4) {
      const fields = some(1 + r(3), () => type(0)), named = r(2), d = fields.every(f => f.dflt), plain = r(3) === 0;
      text += derive(d ? ['Default'] : []) + `struct ${name}${named ? ` { ${fields.map((f, i) => `f${i}: ${f.name}`).join(', ')} }` : `(${fields.map(f => f.name).join(', ')});`}\n`;
      made = { name, value: () => named ? `${name} { ${fields.map((f, i) => `f${i}: ${f.value()}`).join(', ')} }` : `${name}(${fields.map(f => f.value()).join(', ')})`, dflt: d };
    } else if (how === 4) {
      const kinds = some(2 + r(3), i => r(3) ? some(1 + r(2), () => type(0)) : []);
      const numbers = kinds.every(k => !k.length) && r(2);
      text += derive([]) + `enum ${name} { ${kinds.map((k, i) => `K${i}` + (k.length ? `(${k.map(f => f.name).join(', ')})` : numbers ? ` = ${20 - 3 * i}` : '')).join(', ')} }\n`;
      made = { name, value: () => { const i = r(kinds.length); return `${name}::K${i}` + (kinds[i].length ? `(${kinds[i].map(f => f.value()).join(', ')})` : ''); } };
    } else {
      // its own way to compare: the other way round, by one field
      const f = type(1);
      text += derive([]) + `struct ${name} { key: ${f.name}, rest: u32 }\nimpl PartialEq for ${name} { fn eq(&self, o: &Self) -> bool { self.key == o.key } }\nimpl Eq for ${name} {}\n`
        + `impl PartialOrd for ${name} { fn partial_cmp(&self, o: &${name}) -> Option<Ordering> { Some(self.cmp(o)) } }\nimpl Ord for ${name} { fn cmp(&self, o: &Self) -> Ordering { ${of(['o.key.cmp(&self.key)', 'self.key.cmp(&o.key).reverse()', 'if self.key < o.key { Ordering::Greater } else if self.key == o.key { Ordering::Equal } else { Ordering::Less }'])} } }\n`;
      made = { name, value: () => `${name} { key: ${f.value()}, rest: ${r(9)} }` };
    }
    types.push(made);
  }
  // one with operators, sometimes with a type parameter
  const g = r(2), num = of(['u32', 'i32']), V = g ? `V<${num}>` : 'V';
  text += g ? `#[derive(Debug, Clone, Copy, PartialEq, Default)]\nstruct V<T> { x: T, y: T }\nimpl<T: Add<Output = T>> Add for V<T> { type Output = ${of(['Self', 'V<T>'])}; fn add(self, o: Self) -> ${of(['Self', 'V<T>', 'Self::Output'])} { V { x: self.x + o.x, y: self.y + o.y } } }\nimpl<T: AddAssign> AddAssign for V<T> { fn add_assign(&mut self, o: V<T>) { self.x += o.x; self.y += o.y; } }\nimpl<T> Index<usize> for V<T> { type Output = T; fn index(&self, i: usize) -> &T { if i == 0 { &self.x } else { &self.y } } }\n`
    : `#[derive(Debug, Clone, Copy, PartialEq, Default)]\nstruct V { x: ${num}, y: ${num} }\nimpl Add for V { type Output = V; fn add(self, o: V) -> ${of(['V', 'Self', 'Self::Output'])} { V { x: self.x + o.x, y: self.y + o.y } } }\nimpl AddAssign for V { fn add_assign(&mut self, o: V) { *self = *self + o; } }\nimpl Index<usize> for V { type Output = ${num}; fn index(&self, i: usize) -> &Self::Output { if i == 0 { &self.x } else { &self.y } } }\n`;
  text += `trait Size { const K: u32; fn size(&self) -> u32; fn twice(&self) -> u32 { self.size() * 2 + Self::K } }\nimpl Size for ${V} { const K: u32 = ${r(9)}; fn size(&self) -> u32 { (self[0] + self[1]) as u32 } }\nimpl Size for String { const K: u32 = ${r(9)}; fn size(&self) -> u32 { self.len() as u32 } ${r(2) ? 'fn twice(&self) -> u32 { Self::K }' : ''} }\n`;
  for (const [i, t] of types.entries()) {
    const k = 3 + r(3);
    text += `fn t${i}() {\n    let mut v: Vec<${t.name}> = vec![${some(k, t.value).join(', ')}];\n    all(&v);\n    let w = v.clone();\n    ${of(['v.sort();', 'v.sort_by(|a, b| b.cmp(a));', 'v.sort_by(|a, b| a.partial_cmp(b).unwrap());'])}\n`
      + `    for x in &v { let mut at = 0; while w[at] != *x { at += 1; } put(at as u32); }\n    put((v == w) as u32 + (v < w) as u32 * 2 + w.contains(&v[0]) as u32 * 4 + (v >= w) as u32 * 8);\n`
      + `    let a = w[0].clone().max(w[1].clone());\n    put((a == w[0]) as u32 + (a == w[1]) as u32 * 2 + (w.iter().max() == v.iter().max()) as u32 * 4);\n    put((Some(&w[0]) < Some(&w[1])) as u32 + ((&w[0], 1) == (&w[1], 1)) as u32 * 2 + ((2, w[1].clone()) > (2, w[0].clone())) as u32 * 4);\n`
      + (t.dflt ? `    let d = ${of([`${t.name}::default()`, `{ let d: ${t.name} = Default::default(); d }`])};\n    put(code(d.cmp(&w[0])));\n    assert_eq!(d, d.clone());\n` : '') + '}\n';
  }
  const v = () => `V { x: ${r(9)}, y: ${r(9)} }`, sum = d => d > 2 || !r(3) ? of(['a', 'b', v()]) : `${sum(d + 1)} + ${r(2) ? sum(d + 1) : `(${sum(d + 1)})`}`;
  text += `fn main() {\n${types.map((_, i) => `    t${i}();\n`).join('')}    let a: ${V} = ${v()};\n    let b = ${v()};\n    let mut c: ${V} = ${sum(0)};\n    c += ${sum(0)};\n    put(c.size() * 100 + c[${r(2)}] as u32);\n    put(c.twice() + String::from("${of(words)}").twice() + <${num}>::default() as u32);\n    assert_ne!(c + ${v()}, c + V { x: 10, y: ${r(9)} });\n    let t = String::from("${of(words)}") + "${of(words)}" + &String::from("${of(words)}");\n    put(t.len() as u32 + (t == "${of(words)}") as u32 * 10 + (t.as_str() < "${of(words)}") as u32 * 20);\n    halt();\n}\n`;
  return text.replaceAll(`<${num}>::default()`, `${num}::default()`);
}
