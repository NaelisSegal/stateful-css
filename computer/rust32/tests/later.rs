// Types that are only known further on.
#[path = "../machine.rs"]
mod machine;
use machine::*;
#[derive(Clone, Copy, PartialEq)]
struct P { x: u16, y: u16 }
struct Pair<A, B> { a: A, b: B }
fn pick<T>(a: T, b: T, first: bool) -> T { if first { a } else { b } }
fn wide(a: u32) -> u32 { a }
fn main() {
    let mut v = Vec::new();
    v.push(3); v.push(4);
    store(0xD000, v[0] + wide(v[1]));
    let mut w = Vec::new();
    for i in 0..4 { w.push(P { x: i, y: i * i }); }
    store(0xD001, w[3].y as u32 + w.len() as u32);
    let mut a = None;
    if load(0xD100) == 0 { a = Some(P { x: 7, y: 8 }); }
    if let Some(p) = a { store(0xD002, p.x as u32); }
    let mut best = None;
    for x in &v { if best.is_none() { best = Some(*x); } }
    store(0xD003, best.unwrap_or(9));
    let c = pick(1, 2, false); let d: u8 = c; store(0xD004, d as u32);
    let t = Pair { a: Vec::new(), b: None }; let Pair { mut a, b } = t; a.push('x'); let e: Option<i8> = b;
    store(0xD005, a[0] as u32 + e.is_none() as u32);
    let mut grid = Vec::new();
    for i in 0..3 { let mut row = Vec::new(); for j in 0..3 { row.push(i * j); } grid.push(row); }
    let s: i16 = grid[2][2]; store(0xD006, s as u32);
    let z: Vec<_> = v.clone(); store(0xD007, z.len() as u32);
    let r = if load(0xD100) == 1 { Err('e') } else { Ok(5) };
    match r { Ok(n) => store(0xD008, n), Err(c) => store(0xD008, c as u32) }
    let many = [None, Some(1), None]; let mut n = 0; for m in many { if let Some(k) = m { n += k; } } store(0xD009, n as u32);
    let b = Box::new((1, Some(2))); let (q, u) = *b; let y: u8 = q; store(0xD00A, y as u32 + u.unwrap() as u32);
    let mut st = Vec::new(); st.push((1u32, 'a')); while let Some((k, c)) = st.pop() { if k < 4 { st.push((k + 1, 'b')); } store(0xD010 + k, c as u32); }
    halt();
}
