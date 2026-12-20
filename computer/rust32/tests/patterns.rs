// Tuples, patterns inside patterns, let else, structs without names for their fields, variants with them, constant tables, labels.
#[path = "../machine.rs"]
mod machine;
use machine::*;
#[derive(Clone, Copy)]
struct P(i32, u8);
struct Unit;
#[derive(Clone, Copy, PartialEq)]
enum S { Dot, Line { from: u32, to: u32 }, Pair(u32, (u8, bool)) }
const TABLE: [u32; 5] = [3, 1, 4, 1, 5];
const GRID: [[i8; 2]; 2] = [[1, -2], [3; 2]];
fn sum(a: &[u32]) -> u32 { let mut n = 0; for x in a { n += *x; } n }
fn both((a, b): (u32, u32), P(c, _): P) -> (u32, i32) { (a * b, c) }
fn grow(a: &mut [u32]) { for i in 0..a.len() { a[i] *= 2; } }
fn find(a: &[u32], want: u32) -> Option<usize> { for i in 0..a.len() { if a[i] == want { return Some(i); } } None }
fn least(a: Option<(u32, i32)>) -> u32 { let Some((x, y)) = a else { return 99; }; x + y as u32 }
fn area(s: &S) -> u32 {
    match s {
        S::Dot => 0,
        S::Line { from, to: 9 } => *from,
        S::Line { from, to } => *to - *from,
        S::Pair(n, (_, true)) | S::Line { from: n, .. } if *n > 5 => *n * 2,
        S::Pair(1 | 2, (a, false)) => *a as u32,
        S::Pair(n, (_, x)) => *n + *x as u32,
    }
}
fn main() {
    let mut at = 0xD000;
    let mut put = [0u32; 1];
    let (a, b) = (load(0xD100) + 3, 4u8);
    store(0xD000, a); store(0xD001, b as u32);
    let t = (a, (b, -5), true);
    store(0xD002, t.0 + (t.1.1 * -1) as u32); store(0xD003, t.1.0 as u32); store(0xD004, t.2 as u32);
    let (n, c) = both((6, 7), P(-3, 1));
    store(0xD005, n); store(0xD006, c as u32);
    store(0xD007, sum(&TABLE)); store(0xD008, sum(&[1, 2, 3])); store(0xD009, sum(&TABLE[1..3]));
    let mut v = [1u32, 2, 3, 4];
    grow(&mut v[1..]);
    grow(&mut v);
    store(0xD00A, v[0]); store(0xD00B, v[3]);
    store(0xD00C, find(&v, 6).unwrap_or(77) as u32); store(0xD00D, find(&v[..2], 6).unwrap_or(77) as u32);
    store(0xD00E, least(None)); store(0xD00F, least(Some((5, 6))));
    let all = [S::Dot, S::Line { from: 3, to: 9 }, S::Line { from: 3, to: 10 }, S::Pair(6, (1, true)), S::Pair(2, (8, false)), S::Pair(3, (8, true))];
    for i in 0..all.len() { store(0xD010 + i as u32, area(&all[i])); }
    let mut k = 0xD020;
    'out: for i in 0..5 { for j in 0..5 { if i * j == 6 { store(k, i * 10 + j); break 'out; } if j > i { continue 'out; } k += 1; } }
    let found = loop { k += 1; if k % 7 == 0 { break k; } };
    store(0xD040, found);
    let z = 'b: { if found > 3 { break 'b 1; } 2 };
    store(0xD041, z);
    store(0xD042, GRID[load(0xD100) as usize][1] as u32);
    let mut w: Vec<u32> = Vec::new(); w.push(5); w.push(2); w.push(9); w.push(2);
    w.sort(); store(0xD043, w[0] * 100 + w[2] * 10 + w[3]); store(0xD044, sum(&w)); w.swap(0, 3); w.reverse();
    store(0xD045, w[0] * 100 + w[2] * 10 + w[3]);
    let s = String::from("hey"); let r: &str = &s; store(0xD046, r.len() as u32); store(0xD047, r.as_bytes()[1] as u32);
    match (a, b) { (3, 1..=3) => store(0xD048, 1), (3, x @ 4..=9) => store(0xD048, x as u32 + 100), _ => {} }
    let (lo, hi) = w.split_at(1); store(0xD049, lo.len() as u32 * 10 + hi.len() as u32);
    if let Some(x) = w.first() { store(0xD04A, *x); }
    let Unit = Unit;
    let mut p = P(1, 2); p.0 += 5; let P(q, _) = p; store(0xD04B, q as u32);
    store(0x3FFFF, 7);
    halt();
}
