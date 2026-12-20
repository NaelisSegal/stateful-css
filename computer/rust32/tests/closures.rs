// Closures: what they capture, passing them on, keeping them, and fns as values.
#[path = "../machine.rs"]
mod machine;
use machine::*;
fn out(n: u32, v: u32) { store(0xD000 + n, v); }
fn apply(f: impl Fn(u32) -> u32, x: u32) -> u32 { f(x) * 2 }
fn double(x: u32) -> u32 { x * 2 }
fn each<F>(a: &[u32], mut f: F) where F: FnMut(usize, &u32) { for i in 0..a.len() { f(i, &a[i]); } }
fn map<A, B, F: FnOnce(A) -> B>(a: A, f: F) -> B { f(a) }
fn pick<'a, F: Fn(&u32) -> bool>(a: &'a [u32], f: F) -> Option<&'a u32> {
    for i in 0..a.len() { if f(&a[i]) { return Some(&a[i]); } }
    None
}
fn deeper<F: FnMut(u32)>(n: u32, f: &mut F) { if n != 0 { f(n); deeper(n - 1, f); } }
struct Button<F: FnMut(i32) -> i32> { pressed: u32, action: F }
impl<F: FnMut(i32) -> i32> Button<F> {
    fn press(&mut self, by: i32) -> i32 { self.pressed += 1; (self.action)(by) }
}
struct Counter { n: u32, seen: [u32; 4] }
impl Counter {
    fn add(&mut self, by: u32) -> u32 { let mut f = |x| { self.n += x; self.seen[x as usize & 3] += 1; self.n }; f(by) * f(by + 1) }
    fn twice(&self) -> u32 { let f = || self.n * 2; f() + f() }
}
fn main() {
    // by reference, by value, and changing what it captured
    let n = load(0xD100) + 5;
    let add = |x: u32| x + n;
    out(0, add(add(1)));
    let mut sum = 0;
    let mut more = |x| { sum += x; sum };
    let first = more(2);
    let second = more(40);
    out(1, first * 100 + second);
    out(2, sum);
    let mut at = 7;
    let mut own = move || { at += 1; at };
    out(3, own() * own());
    out(4, at);
    // passed on
    out(5, apply(|x| x * x + n, 3) + apply(double, 4) + apply(&add, 1));
    let mut all = Vec::new();
    let mut most = None;
    each(&[4, 9, 2], |i, x| { all.push(*x * i as u32); if *x > 5 { most = Some(*x); } });
    out(6, all[1] + all[2] + all.len() as u32);
    out(7, most.unwrap());
    let text = String::from("abc");
    out(8, map((1, 2u8), |(a, b)| a + b as u32) + map(text, |t| t.len() as u32));
    out(9, *pick(&[1, 5, 6], |x| *x > n).unwrap());
    let mut digits = 0;
    deeper(4, &mut |k| digits = digits * 10 + k);
    out(10, digits);
    // kept, and one in another
    let mut total = -3;
    let mut b = Button { pressed: 0, action: |by| { total = total * 2 + by; total } };
    b.press(1);
    out(11, b.press(-4) as u32);
    out(12, b.pressed);
    out(13, total as u32);
    let mut c = Counter { n: 3, seen: [0; 4] };
    out(14, c.add(2));
    out(15, c.twice() + c.seen[2] * 100 + c.seen[3] * 1000);
    let a = [3u32, 1, 2];
    let outer = |i: usize| { let inner = |j: usize| a[j] + a[i]; inner(0) * inner(1) };
    out(16, outer(2) + outer(0));
    // a return is for the closure, and so is a ?
    let small = |x: u32| { if x > 3 { return 100; } x };
    out(17, small(2) + small(9));
    let next = |x: Option<u32>| { let y = x?; Some(y + 1) };
    out(18, next(Some(4)).unwrap() + if next(None).is_none() { 50 } else { 0 });
    let copied = small;
    out(19, copied(1) + small(3));
    halt();
}
