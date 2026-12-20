// Type parameters, for rust32.mjs. These are right. Each is also tried with every bound left out,
// and with others in its place, and then rustc says what is right.
export const start = `fn out(n: u32, v: u32) { store(0xD000 + n, v); }
#[derive(Clone, Copy, PartialEq, Eq)] struct P { x: u32, y: u32 }
#[derive(Clone, PartialEq)] struct Q { n: u32 }
struct N { n: u32 }
trait Size { fn size(&self) -> u32; fn grow(&mut self, by: u32); }
trait Make { fn make(n: u32) -> Self; fn same(&self, other: &Self) -> bool; }
impl Size for P { fn size(&self) -> u32 { self.x * self.y } fn grow(&mut self, by: u32) { self.x += by; } }
impl Size for N { fn size(&self) -> u32 { self.n } fn grow(&mut self, by: u32) { self.n += by; } }
impl Make for P { fn make(n: u32) -> P { P { x: n, y: 1 } } fn same(&self, other: &P) -> bool { self.x == other.x } }
`;
export const programs = [
  'fn count(it: impl Iterator<Item = impl Size>) -> u32 { let mut n = 0; for x in it { n += x.size(); } n } fn main() { out(0, count(vec![N { n: 3 }, N { n: 4 }].into_iter())); halt(); }',
  'fn f<T: PartialEq>(a: &[T], b: &T) -> u32 { let mut n = 0; for i in 0..a.len() { if a[i] == *b { n += 1; } } n } fn main() { out(0, f(&[1u8, 2, 1], &1)); out(1, f(&[P { x: 1, y: 2 }], &P { x: 1, y: 2 })); halt(); }',
  'fn most<T: PartialOrd + Copy>(a: &[T]) -> T { let mut m = a[0]; for &x in a { if x > m { m = x; } } m } fn main() { out(0, most(&[1u32, 5, 3])); out(1, most(&[-1i8, -5]) as u32); out(2, most(&[\'a\', \'c\']) as u32); halt(); }',
  'fn twice<T: Clone>(a: &T) -> (T, T) { (a.clone(), a.clone()) } fn main() { let t = twice(&Q { n: 4 }); out(0, t.0.n + t.1.n); let u = twice(&String::from("abc")); out(1, u.1.len() as u32); out(2, twice(&3u32).0); halt(); }',
  'fn total<T: Size>(a: &[T]) -> u32 { let mut n = 0; for x in a { n += x.size(); } n } fn main() { out(0, total(&[P { x: 2, y: 3 }, P { x: 1, y: 1 }])); out(1, total(&[N { n: 7 }])); halt(); }',
  'fn bigger<T: Size + Copy>(a: T, by: u32) -> T { let mut b = a; b.grow(by); if b.size() > a.size() { b } else { a } } fn main() { out(0, bigger(P { x: 2, y: 3 }, 4).x); halt(); }',
  'fn build<T: Make + Size>(n: u32) -> u32 { let a = T::make(n); let b: T = T::make(n + 1); if a.same(&b) { 0 } else { a.size() + b.size() } } fn main() { out(0, build::<P>(4)); halt(); }',
  'struct Stack<T> { all: Vec<T> } impl<T: Clone> Stack<T> { fn new() -> Stack<T> { Stack { all: Vec::new() } } fn push(&mut self, t: T) { self.all.push(t); } fn double(&mut self) { let t = self.all[self.all.len() - 1].clone(); self.push(t); } fn len(&self) -> u32 { self.all.len() as u32 } } fn main() { let mut s = Stack::new(); s.push(Q { n: 3 }); s.double(); out(0, s.len() + s.all[1].n); halt(); }',
  'struct Pair<A, B> { a: A, b: B } impl<A: Size, B: PartialEq> Pair<A, B> { fn has(&self, b: &B) -> u32 { if self.b == *b { self.a.size() } else { 0 } } fn flip(self) -> Pair<B, A> { Pair { a: self.b, b: self.a } } } fn main() { let p = Pair { a: N { n: 6 }, b: 2u8 }; out(0, p.has(&2) + p.has(&3)); let q = p.flip(); out(1, q.b.n + q.a as u32); halt(); }',
  'struct W<T> { t: T } impl<T: Size> Size for W<T> { fn size(&self) -> u32 { self.t.size() + 1 } fn grow(&mut self, by: u32) { self.t.grow(by * 2); } } fn s<T: Size>(mut t: T) -> u32 { t.grow(3); t.size() } fn main() { out(0, s(W { t: W { t: N { n: 1 } } })); halt(); }',
  'fn sum<I: Iterator<Item = u32>>(it: I) -> u32 { let mut n = 0; for x in it { n += x; } n } fn main() { out(0, sum(0..5u32)); out(1, sum([1u32, 2].iter().map(|x| x * 3))); out(2, sum(vec![4u32].into_iter())); halt(); }',
  'fn every<I: Iterator>(it: I) -> u32 where I::Item: PartialEq + Copy { let mut last = None; let mut n = 0; for x in it { if let Some(y) = last { if x == y { n += 1; } } last = Some(x); } n } fn main() { out(0, every([1u32, 1, 2, 2].iter().copied())); out(1, every("hello".chars())); halt(); }',
  'fn all<I: IntoIterator<Item = T>, T: Copy + PartialOrd>(it: I, than: T) -> u32 { it.into_iter().filter(|x| *x > than).count() as u32 } fn main() { out(0, all(vec![1u32, 5, 6], 4)); out(1, all(0..9u8, 6)); halt(); }',
  'fn ends<I: DoubleEndedIterator<Item = u32> + ExactSizeIterator>(mut it: I) -> u32 { let n = it.len() as u32; let a = it.next().unwrap(); let b = it.next_back().unwrap(); n * 100 + a * 10 + b } fn main() { out(0, ends([1u32, 2, 3].iter().copied())); out(1, ends(vec![4u32, 5].into_iter())); halt(); }',
  'fn back<T: Copy, I: DoubleEndedIterator<Item = T>>(it: I) -> Vec<T> { let mut v = Vec::new(); for x in it.rev() { v.push(x); } v } fn main() { let v = back([1u32, 2, 3].iter().copied()); out(0, v[0] * 10 + v[2]); halt(); }',
  'fn map<A, B, F: Fn(A) -> B>(v: Vec<A>, f: F) -> Vec<B> { let mut to = Vec::new(); for a in v { to.push(f(a)); } to } fn main() { let v = map(vec![1u32, 2], |x| x as u8 + 1); out(0, v[1] as u32); let w = map(vec![N { n: 3 }], |n| n.n); out(1, w[0]); halt(); }',
  'fn go<F: FnMut(u32) -> bool>(mut f: F) -> u32 { let mut n = 0; while f(n) { n += 1; } n } fn main() { let mut k = 0; out(0, go(|n| { k += n; k < 20 })); out(1, k); out(2, go(|n| n < 4)); halt(); }',
  'fn once<T, F: FnOnce() -> T>(f: F) -> T { f() } fn main() { let s = String::from("moved"); out(0, once(move || s).len() as u32); out(1, once(|| 5u32)); halt(); }',
  'fn both<F: Fn(u32) -> u32 + Copy>(f: F) -> u32 { let g = f; g(1) + f(2) } fn main() { let k = 10; out(0, both(|x| x + k)); halt(); }',
  'fn find<T, F: Fn(&T) -> bool>(a: &[T], f: F) -> Option<&T> { for x in a { if f(x) { return Some(x); } } None } fn main() { out(0, find(&[N { n: 1 }, N { n: 8 }], |x| x.n > 2).map_or(0, |x| x.n)); halt(); }',
  'fn with(a: impl Size, f: impl Fn(u32) -> u32) -> u32 { f(a.size()) } fn main() { out(0, with(P { x: 2, y: 5 }, |x| x + 1)); halt(); }',
  'fn sorted<T: Ord + Clone>(a: &[T]) -> Vec<T> { let mut v = a.to_vec(); v.sort(); v } fn main() { let v = sorted(&[3u32, 1, 2]); out(0, v[0] * 100 + v[1] * 10 + v[2]); halt(); }',
  'fn top<T: Ord>(a: T, b: T, c: T) -> T { a.max(b).min(c) } fn main() { out(0, top(3u32, 9, 5)); halt(); }',
  'fn has<T: PartialEq>(v: &Vec<T>, t: T) -> bool { v.contains(&t) } fn main() { out(0, has(&vec![1u32, 2], 2) as u32); out(1, has(&vec![Q { n: 1 }], Q { n: 2 }) as u32); halt(); }',
  'fn best<T, K: Ord, F: Fn(&T) -> K>(v: Vec<T>, f: F) -> Option<T> { v.into_iter().max_by_key(|x| f(x)) } fn main() { out(0, best(vec![N { n: 3 }, N { n: 7 }, N { n: 2 }], |x| x.n).unwrap().n); halt(); }',
  'fn copies<T: Clone>(t: T, n: usize) -> Vec<T> { let mut v = vec![t; n]; let w = v.clone(); v.extend(w); v } fn main() { out(0, copies(Q { n: 2 }, 3).len() as u32); halt(); }',
  'enum Tree<T> { Leaf, Node(Box<Tree<T>>, T, Box<Tree<T>>) } impl<T: PartialOrd + Copy> Tree<T> { fn add(self, t: T) -> Tree<T> { match self { Tree::Leaf => Tree::Node(Box::new(Tree::Leaf), t, Box::new(Tree::Leaf)), Tree::Node(a, x, b) => if t < x { Tree::Node(Box::new(a.add(t)), x, b) } else { Tree::Node(a, x, Box::new(b.add(t))) } } } fn has(&self, t: T) -> bool { match self { Tree::Leaf => false, Tree::Node(a, x, b) => if t == *x { true } else if t < *x { a.has(t) } else { b.has(t) } } } } fn main() { let t = Tree::Leaf.add(5u32).add(2).add(9); out(0, t.has(2) as u32 * 10 + t.has(3) as u32); halt(); }',
  'fn swap<T>(a: &mut T, b: T) -> T { let mut b = b; let c = &mut b; let d = a; std_swap(d, c); b } fn std_swap<T>(a: &mut T, b: &mut T) {} fn main() { let mut a = 1u32; out(0, swap(&mut a, 4)); halt(); }',
  'fn first<\'a, T: PartialEq>(a: &\'a [T], b: &\'a [T]) -> &\'a T { if a[0] == b[0] { &a[0] } else { &b[0] } } fn main() { out(0, *first(&[1u32], &[2])); halt(); }',
  'fn call<T: Size>(t: &T) -> u32 { deeper(t) + deeper(&*t) } fn deeper<T: Size>(t: &T) -> u32 { t.size() } fn main() { out(0, call(&N { n: 4 })); halt(); }',
  'fn ids<T: Eq + Clone>(a: &[T]) -> Vec<T> { let mut v: Vec<T> = Vec::new(); for x in a { if !v.contains(x) { v.push(x.clone()); } } v } fn main() { out(0, ids(&[1u32, 2, 1]).len() as u32); out(1, ids(&[P { x: 1, y: 1 }, P { x: 1, y: 1 }]).len() as u32); halt(); }',
  'struct Evens<I> { iter: I } impl<I: Iterator<Item = u32>> Iterator for Evens<I> { type Item = u32; fn next(&mut self) -> Option<u32> { while let Some(x) = self.iter.next() { if x % 2 == 0 { return Some(x); } } None } } fn main() { out(0, Evens { iter: 1..9u32 }.map(|x| x * x).sum()); halt(); }',
  'struct Twice<I: Iterator> { iter: I, again: Option<I::Item> } impl<I: Iterator> Iterator for Twice<I> where I::Item: Clone { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { if let Some(x) = self.again.take() { return Some(x); } let x = self.iter.next()?; self.again = Some(x.clone()); Some(x) } } fn twice<I: Iterator>(iter: I) -> Twice<I> { Twice { iter, again: None } } fn main() { out(0, twice(1..4u32).sum()); halt(); }',
];
// rustc says what these are: none of them says what its body needs
export const wrong = [
  'fn f<T>(a: T, b: T) -> bool { a == b } fn main() { out(0, f(1u32, 1) as u32); halt(); }',
  'fn f<T>(a: T, b: T) -> T { a + b } fn main() { out(0, f(1u32, 1)); halt(); }',
  'fn f<T>(a: T) -> (T, T) { (a, a) } fn main() { out(0, f(1u32).0); halt(); }',
  'fn f<T>(a: &T) -> T { *a } fn main() { out(0, f(&1u32)); halt(); }',
  'fn f<T>(a: &T) -> T { a.clone() } fn main() { out(0, f(&1u32)); halt(); }',
  'fn f<T: PartialEq>(a: T, b: T) -> bool { a < b } fn main() { out(0, f(1u32, 1) as u32); halt(); }',
  'fn f<I: Iterator>(it: I) -> u32 { let mut n = 0; for x in it { n += x; } n } fn main() { out(0, f(0..4u32)); halt(); }',
  'fn f<I: Iterator>(it: I) -> u32 { let mut n = 0; for x in it.rev() { n += 1; } n } fn main() { out(0, f(0..4u32)); halt(); }',
  'fn f<I: Iterator>(it: I) -> usize { let a = it.len(); a } fn main() { out(0, f(0..4u32) as u32); halt(); }',
  'fn f<I: Iterator>(it: I) -> I { let a = it.clone(); a } fn main() { out(0, f(0..4u32).count() as u32); halt(); }',
  'struct S { n: u32 } impl S { fn go(&self) -> u32 { self.n } } fn f<T>(t: T) -> u32 { t.go() } fn main() { out(0, f(S { n: 3 })); halt(); }',
  'fn f<T>(a: T) -> u32 { a as u32 } fn main() { out(0, f(3u8)); halt(); }',
  'fn f<T>(a: T) -> T { a.wrapping_add(1) } fn main() { out(0, f(3u32)); halt(); }',
  'fn f<T>(a: T) -> u32 { a } fn main() { out(0, f(3u32)); halt(); }',
  'fn f<T>(a: &[T]) -> Vec<T> { a.iter().cloned().collect() } fn main() { out(0, f(&[3u32])[0]); halt(); }',
  'fn f<T>(a: Vec<T>) -> T { let m = a.into_iter().max(); m.unwrap() } fn main() { out(0, f(vec![3u32])); halt(); }',
  'fn f<T>() -> T { 5 } fn main() { out(0, f::<u32>()); halt(); }',
];
export const later = [
  'struct Twice<I: Iterator> { iter: I, again: Option<I::Item> } impl<I: Iterator> Iterator for Twice<I> where I::Item: Clone { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { if let Some(x) = self.again.take() { return Some(x); } let x = self.iter.next()?; self.again = Some(x.clone()); Some(x) } } fn main() { out(0, Twice { iter: 1..4u32, again: None }.sum()); halt(); }',
  'fn f<T>(v: Vec<T>) -> usize where Vec<T>: Clone { v.clone().len() } fn main() { out(0, f(vec![1u32]) as u32); halt(); }',
  'fn f<T: Clone + ?Sized>(t: &T) -> T { t.clone() } fn main() { out(0, f(&3u32)); halt(); }',
];

// Every bound in these left out, and changed for others.
const others = ['Copy', 'Clone', 'PartialEq', 'PartialOrd', 'Ord', 'Eq', 'Size', 'Make', 'Iterator', 'IntoIterator<Item = u32>', 'Default'];
export function changed(text) {
  const all = new Set(), bound = /([:+]) ((?:Copy|Clone|PartialEq|PartialOrd|Ord|Eq|Size|Make|DoubleEndedIterator|ExactSizeIterator|IntoIterator|Iterator|FnMut|FnOnce|Fn)\b(?:<(?:[^<>]|<[^<>]*>)*>|\([^)]*\)(?: -> \w+)?)?)/g;
  for (const m of text.matchAll(bound)) {
    const put = t => all.add(text.slice(0, m.index) + t + text.slice(m.index + m[0].length)), after = text.slice(m.index + m[0].length);
    if (m[1] === '+') put(''); else if (after.startsWith(' +')) all.add(text.slice(0, m.index) + ':' + after.slice(2)); else if (!/ (Iterator|Into|Double|Fn)/.test(m[0]) || 1) put('');
    if (/^Fn/.test(m[2])) for (const k of ['Fn', 'FnMut', 'FnOnce']) put(m[1] + ' ' + m[2].replace(/^\w+/, k));
    else for (const o of others) put(m[1] + ' ' + o);
    put(m[0] + ' + Copy'); put(m[0] + ' + Ord');
    if (m[2].includes('<Item')) put(m[0].replace(/<.*/, ''));
  }
  all.delete(text);
  return [...all];
}
