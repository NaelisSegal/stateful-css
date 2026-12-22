// Random calls of the methods of text, characters, numbers, slices, Vec and Option, with small
// arguments, so that empty ones, ends and repeats come up a lot. What each gives goes in memory.
export function texts(seed) {
  let s = seed * 2654435761 >>> 0 || 1;
  const r = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const of = a => a[r(a.length)], some = (n, f) => Array.from({ length: n }, (_, i) => f(i));
  const letters = ['a', 'a', 'b', ' ', ',', '-', 'B', '1', '\\n', '\\r\\n', '\\t', '\\u{e9}', '\\u{2003}', '\\u{20ac}', '\\u{1F40B}', '\\u{a0}'];
  const words = n => `"${some(r(n), () => of(letters)).join('')}"`;
  const one = () => { let c = of(letters); return `'${c === '\\r\\n' ? '\\r' : c}'`; };
  const pat = () => of([() => words(3), one, () => `&String::from(${words(3)})`, () => '""'])();
  const text = () => of(['s', 't', 'u.as_str()', words(8)]);
  const list = () => of([() => `${text()}.split(${pat()})`, () => `${text()}.splitn(${r(4)}, ${pat()})`, () => `${text()}.lines()`, () => `${text()}.split_whitespace()`])();
  const given = () => of([() => `${text()}.trim()`, () => `${text()}.trim_start()`, () => `${text()}.trim_end()`, () => `&${text()}.replace(${pat()}, ${words(3)})`,
    () => `&${text()}.replacen(${pat()}, ${words(3)}, ${r(4)})`, () => `&${text()}.repeat(${r(4)})`, () => `&${text()}.to_ascii_uppercase()`, () => `&${text()}.to_ascii_lowercase()`,
    () => `${text()}.strip_prefix(${pat()}).unwrap_or("no")`, () => `${text()}.strip_suffix(${pat()}).unwrap_or("no")`, () => `&${list()}.collect::<Vec<&str>>().${of(['join("+")', 'concat()'])}`,
    () => `${text()}.split_once(${pat()}).unwrap_or(("n", "o")).${r(2)}`, () => `&cut(${text()}, ${r(6)}, ${r(6)})`, () => `&${text()}.chars().rev().collect::<String>()`,
    () => `&{ let mut q = String::from(${text()}); ${of([`q.insert(0, ${one()});`, `if q.len() > 0 { q.remove(0); }`, `q.insert_str(0, ${words(4)});`, `q.extend(${text()}.chars());`, `if q.is_char_boundary(${r(5)}) { q.truncate(${r(5)}); }`, 'q.pop();'])} q }`])();
  const num = () => of(['0', '7', '-7', '+7', '', '-', '255', '256', '127', '128', '-128', '-129', '4294967295', '4294967296', '2147483648', '-2147483648', '1a', ' 1', '007', '99999999999']);
  const small = () => String(r(5)), v = () => `[${some(1 + r(6), small).join('u32, ')}u32]`;
  const out = [];
  for (let k = 0; k < 26; k++) out.push(of([
    () => `text(${given()});`, () => `text(${given()});`,
    () => `num(${text()}.${of(['find', 'rfind'])}(${pat()}).map_or(99, |x| x as u32));`,
    () => `num(${text()}.${of(['contains', 'starts_with', 'ends_with'])}(${pat()}) as u32);`,
    () => `for x in ${list()} { text(x); }`, () => `num(${list()}.count() as u32);`,
    () => `for (i, c) in ${text()}.char_indices()${of(['', '.rev()'])} { num(i as u32 * 8 + c.len_utf8() as u32); }`,
    () => { const ty = of(['u8', 'i8', 'u32', 'i32', 'u16', 'usize']); const n = ty === 'usize' ? of(['0', '7', '-7', '', 'x']) : num(); return `num("${n}".parse::<${ty}>().map_or_else(|e| if e == "".parse::<${ty}>().unwrap_err() { 1 } else if e == "x".parse::<${ty}>().unwrap_err() { 2 } else { 3 }, |x| x as u32));`; },
    () => `num(u32::from_str_radix("${of(['ff', 'Zz', '102', '', '-1', '+a', 'fffffffff'])}", ${of([2, 10, 16, 36])}).unwrap_or(77));`,
    () => `text(&(${of(['0u32', '7u8', '10u32', '99u16', '100u32', '4294967295u32', '-1i32', '-128i8', 'i32::MIN', '1000000000u32'])}).to_string());`,
    () => { const c = one(); return `num(${some(4, () => `${c}.${of(['is_ascii_digit', 'is_ascii_uppercase', 'is_ascii_lowercase', 'is_ascii_alphabetic', 'is_ascii_alphanumeric', 'is_ascii_hexdigit', 'is_ascii_whitespace', 'is_ascii_punctuation', 'is_ascii_graphic', 'is_ascii_control', 'is_ascii', 'is_whitespace', 'is_control'])}() as u32`).map((x, i) => i ? `${x} * ${10 ** i}` : x).join(' + ')} + ${c}.to_digit(${of([2, 10, 16, 36])}).unwrap_or(9) * 10000);`; },
    () => `{ let mut v = vec!${v()}; let n = v.len(); v.${of(['rotate_left', 'rotate_right'])}(${r(9)} % (n + 1)); all(&v); }`,
    () => `{ let mut v = vec!${v()}; v.${of(['dedup()', 'dedup_by_key(|x| *x / 2)', 'sort()', 'sort_unstable_by_key(|x| 9 - *x)', 'resize(4, 9)', 'reverse()'])}; all(&v); num(v.is_sorted() as u32); }`,
    () => `{ let mut v = vec!${v()}; v.sort(); let x = v.binary_search(&${small()}); num(match x { Ok(i) => i as u32, Err(i) => 50 + i as u32 }); }`,
    () => `{ let mut v = vec!${v()}; let n = v.len(); let d: Vec<u32> = v.drain(${r(9)} % (n + 1)..).${of(['', 'rev().'])}collect(); all(&v); all(&d); v.${of(['append(&mut vec![8, 9])', 'extend(d)', `insert(0, ${small()})`])}; all(&v); }`,
    () => `{ let mut v = vec!${v()}; let n = v.len(); let w = v.${of([`split_off(${r(9)} % (n + 1))`, `swap_remove(${r(9)} % n).checked_sub(1).into_iter().collect::<Vec<u32>>()`])}; all(&v); all(&w); num(v.ends_with(&w) as u32); }`,
    () => `num(${v()}.iter().scan(0, |a, x| { *a += *x; if *a > 7 { None } else { Some(*a) } }).sum::<u32>() * 100 + ${v()}.iter().map_while(|x| x.checked_sub(1)).count() as u32);`,
    () => `num(${v()}.iter().enumerate().${of(['max_by', 'min_by'])}(|a, b| (a.1 % 3).cmp(&(b.1 % 3))).unwrap().0 as u32);`,
  ])());
  return `fn out(at: u32, x: u32) { store(0xd000 + at, x); }\nfn num(x: u32) { let n = load(0xdfff); store(0xdfff, n + 1); store(0xd000 + n % 4000, x); }\nfn text(s: &str) { num(s.len() as u32); for b in s.bytes() { num(b as u32); } }\nfn all(v: &[u32]) { num(v.len() as u32); for x in v { num(*x); } }\n`
    + `fn cut(s: &str, a: usize, b: usize) -> String { if a <= b && s.is_char_boundary(a) && s.is_char_boundary(b) { let t = &s[a..b]; String::from(t) + &s[..a] + &s[b..] } else { String::new() } }\n`
    + `fn main() {\n    let s = ${words(9)};\n    let t = ${words(12)};\n    let u = String::from(${words(7)});\n    text(u.trim()); text(s); text(t);\n    ${out.join('\n    ')}\n    halt();\n}\n`;
}
