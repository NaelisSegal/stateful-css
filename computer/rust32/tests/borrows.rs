// References with lifetimes, `let x;`, and values that come and go.
#[path = "../machine.rs"]
mod machine;
use machine::*;
struct Link { value: u32, next: Option<Box<Link>> }
impl Link {
    fn add(&mut self, value: u32) {
        let mut at = self;
        while at.next.is_some() { at = at.next.as_mut().unwrap(); }
        at.next = Some(Box::new(Link { value, next: None }));
    }
    fn sum(&self) -> u32 {
        let mut at = self;
        let mut n = 0;
        loop {
            n = n * 10 + at.value;
            match &at.next { Some(next) => at = next, None => break }
        }
        n
    }
}
struct Reader<'a> { text: &'a str, at: usize }
impl<'a> Reader<'a> {
    fn of(text: &'a str) -> Reader<'a> { Reader { text, at: 0 } }
    fn all(&self) -> &'a str { self.text }
    fn skip(&mut self, n: usize) -> &mut Self { self.at += n; self }
}
struct Two<'a, T> { a: &'a mut T, many: &'a [T] }
impl<'a, T: Copy> Two<'a, T> {
    fn take(&mut self, i: usize) -> &T { *self.a = self.many[i]; &*self.a }
}
enum Part<'a> { One(&'a mut u32), Many(&'a mut [u32]) }
fn raise(p: Part, by: u32) {
    match p {
        Part::One(x) => *x += by,
        Part::Many(all) => for x in all { *x += by; },
    }
}
trait Shown { fn name(&self) -> &str; }
impl<'a> Shown for Reader<'a> { fn name(&self) -> &str { self.text } }
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str { if a.len() >= b.len() { a } else { b } }
fn biggest<'a>(all: &'a [u32], least: &'a u32) -> &'a u32 {
    let mut best = least;
    for x in all { if *x > *best { best = x; } }
    best
}
fn name_len<T: Shown>(t: &T) -> u32 { t.name().len() as u32 }
fn find<'a>(all: &'a mut Vec<u32>, n: u32) -> Option<&'a mut u32> {
    for i in 0..all.len() { if all[i] == n { return Some(&mut all[i]); } }
    None
}
fn main() {
    let mut l = Link { value: 1, next: None };
    l.add(2); l.add(3);
    store(0xD000, l.sum());
    let text = String::from("hello");
    let all;
    {
        let mut r = Reader::of(&text);
        r.skip(1).skip(2);
        store(0xD001, r.at as u32);
        all = r.all();
        store(0xD002, name_len(&r));
    }
    store(0xD003, longest(all, "abc").len() as u32);
    let mut a = [1, 2, 3, 4];
    let (x, rest) = (5, &a[1..]);
    store(0xD004, *biggest(rest, &x) + *biggest(&a, &0));
    raise(Part::Many(&mut a[2..]), 10);
    raise(Part::One(&mut a[0]), 100);
    store(0xD005, a[0] * 1000 + a[2] + a[3]);
    let mut one = 0;
    let mut two = Two { a: &mut one, many: &a };
    store(0xD006, *two.take(3) + *two.take(1));
    store(0xD007, one);
    let late: u32;
    let other;
    if load(0xD100) == 0 { late = 3; other = Some(&a[1]); } else { late = 4; other = None; }
    store(0xD008, late + *other.unwrap());
    let found = loop { let n = 'a: { if late == 3 { break 'a &a[3]; } &a[0] }; break n; };
    store(0xD009, *found);
    let mut v = Vec::new();
    for i in 0..5 { v.push(i * i); }
    if let Some(x) = find(&mut v, 9) { *x = 90; }
    v.push(v.len() as u32);
    store(0xD00A, v[3] + v[5]);
    let mut words = Vec::new();
    words.push(String::from("a")); words.push(String::from("bcd"));
    let mut n = 0;
    for w in &words { n += w.len(); }
    for w in words { let mine = w; n = n * 10 + mine.len(); }
    store(0xD00B, n as u32);
    let mut big = [0u32; 300];
    big[299] = late; let last = &mut big[299]; *last += 1;
    store(0xD00C, deep(*last));
    halt();
}
fn deep(n: u32) -> u32 {
    let mut room = [n; 200];
    room[199] += 1;
    if n == 0 { room[199] } else { room[199] + deep(n - 1) }
}
