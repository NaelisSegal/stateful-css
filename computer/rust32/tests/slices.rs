// Slices: what can be given as one, parts of them, what they can do, and changing through them.
#[path = "../machine.rs"]
mod machine;
use machine::*;
fn big<T: PartialEq + Copy>(a: &[T], b: T) -> u32 { let mut n = 0; for x in a { if *x == b { n += 1; } } n }
fn add(a: &mut u32) -> u32 { *a += 1; *a }
fn fill(a: &mut [u8]) { let b = &mut *a; b[0] = 3; let c = &mut a[1..]; c[0] = 4; a[2] = 5; }
struct Words { all: Vec<(u32, char)> }
impl Words { fn add(&mut self, c: char) { self.all.push((self.all.len() as u32, c)); } fn last(&self) -> Option<&(u32, char)> { self.all.last() } }
fn main() {
    let v: Vec<u32> = { let mut v: Vec<u32> = Vec::new(); v.push(3); v.push(4); v.push(3); v };
    store(0xD000, big(&v, 3)); store(0xD001, big(&[1u8, 2, 1, 1], 1)); store(0xD002, big(&v[1..], 3));
    store(0xD003, add(&mut 5)); let z = &mut 7; *z += 1; store(0xD004, *z as u32);
    let mut b = [0u8; 4]; fill(&mut b); for i in 0..4 { store(0xD005 + i, b[i as usize] as u32); }
    let mut w = Words { all: Vec::new() }; w.add('a'); w.add('b');
    if let Some(&(n, c)) = w.last() { store(0xD00A, n * 1000 + c as u32); }
    for (i, c) in &w.all { store(0xD010 + i, *c as u32); }
    for &(i, c) in w.all.iter_like() { store(0xD014 + i, c as u32); }
    halt();
}
trait L { fn iter_like(&self) -> &[(u32, char)]; }
impl L for Vec<(u32, char)> { fn iter_like(&self) -> &[(u32, char)] { &self[..] } }
