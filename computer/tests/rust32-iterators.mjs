// Iterators, for rust32.mjs: programs that rustc says are right or wrong, and random chains of
// adaptors that have to give the same here.
export const start = 'fn out(n: u32, v: u32) { store(0xD000 + n, v); }\n';
// These are right: what they leave in memory is compared
export const runs = [
  'struct C { n: u32 } impl Iterator for C { type Item = u32; fn next(&mut self) -> Option<u32> { if self.n < 5 { self.n += 1; Some(self.n) } else { None } } } fn main() { let mut s = 0; for x in (C { n: 0 }) { s = s * 10 + x; } out(0, s); halt(); }',
  'fn main() { let mut s = 0; for x in 3..=6 { s = s * 10 + x; } out(0, s); let r = 1..4; for i in r { s += i; } out(1, s); halt(); }',
  'fn main() { let v = [3u32, 4, 5]; let mut s = 0; for x in v.iter() { s = s * 10 + *x; } out(0, s); for x in v.iter().rev() { s = s * 10 + x; } out(1, s); halt(); }',
  'fn main() { let v = [3u32, 4, 5]; let mut s = 0; for x in v.iter().map(|x| x * 2) { s = s * 10 + x; } out(0, s); halt(); }',
  'fn main() { let s: u32 = (1..10).filter(|x| x % 2 == 1).map(|x| x * x).sum(); out(0, s); halt(); }',
  'fn main() { let v: Vec<u32> = (1..5).map(|x| x * 3).collect(); out(0, v[3]); out(1, v.len() as u32); let w = v.iter().map(|x| x + 1).collect::<Vec<_>>(); out(2, w[0]); halt(); }',
  'fn main() { let mut v = [3u32, 4, 5]; for x in v.iter_mut() { *x += 1; } for (i, x) in v.iter().enumerate() { out(i as u32, *x); } halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let b = vec(); for (x, y) in a.iter().zip(b.iter()) { out(*x, *y); } for (x, y) in a.iter().zip(&b) { out(*x + 10, *y); } halt(); } fn vec() -> Vec<u32> { let mut v = Vec::new(); v.push(7); v.push(8); v }',
  'fn main() { let a = [4u32, 9, 2, 9]; out(0, *a.iter().max().unwrap()); out(1, *a.iter().min().unwrap()); out(2, a.iter().position(|x| *x == 9).unwrap() as u32); out(3, a.iter().any(|x| *x == 2) as u32); out(4, a.iter().all(|&x| x > 2) as u32); out(5, a.iter().copied().fold(0, |a, b| a * 2 + b)); halt(); }',
  'fn total<I: Iterator<Item = u32>>(it: I) -> u32 { let mut n = 0; for x in it { n += x; } n } fn main() { out(0, total(1..4)); out(1, total([1u32, 2].iter().map(|x| x * 5))); halt(); }',
  'fn total(it: impl Iterator<Item = u32>) -> u32 { it.map(|x| x + 1).sum() } fn main() { out(0, total(1..4)); halt(); }',
  'fn main() { let mut it = (1..10).skip(2).step_by(3); out(0, it.next().unwrap()); out(1, it.next().unwrap()); out(2, it.next().unwrap()); out(3, it.next().is_none() as u32); let mut p = [1u32, 2].iter().peekable(); while let Some(x) = p.next() { if let Some(y) = p.peek() { out(10 + *x, **y); } } halt(); }',
  'fn main() { let o = Some(4u32); out(0, o.map(|x| x + 1).unwrap()); out(1, o.and_then(|x| if x > 5 { Some(x) } else { None }).unwrap_or_else(|| 9)); let r: Result<u32, u8> = Err(3); out(2, r.map_err(|e| e as u32 * 2).unwrap_err()); halt(); }',
  'fn main() { let mut v: Vec<u32> = (0..10).collect(); v.retain(|x| x % 3 == 0); out(0, v.len() as u32); out(1, v[3]); v.extend(1..3); out(2, v[5]); v.sort_by_key(|x| 20 - *x); out(3, v[0]); for x in v.into_iter().take(2).chain(5..6) { out(4 + x, x); } halt(); }',
  'fn main() { let mut it = 0..10; for x in it.by_ref().take(3) { out(x, x + 1); } out(5, it.next().unwrap()); for x in &mut it { if x == 6 { break; } } out(6, it.next().unwrap()); halt(); }',
  'fn main() { let w = [1u32, 2].iter().map(|x| x + 1).collect::<Vec<_>>(); out(2, w[0]); halt(); }',
  'fn main() { let w: Vec<_> = [1u32, 2].iter().map(|x| x + 1).collect(); out(2, w[0]); halt(); }',
  'fn main() { let w: Vec<u32> = [1u32, 2].iter().map(|x| x + 1).collect(); let y: Vec<&u32> = w.iter().collect(); out(2, *y[0]); halt(); }',
  'fn main() { let w = [1u32, 2].iter().map(|x| x + 1).collect::<Vec<u32>>(); out(2, w[0]); halt(); }',
  'fn main() { let w = Vec::<_>::new(); let mut v = w; v.push(3u8); out(2, v[0] as u32); halt(); }',
  'fn main() { let a = [(3u32, 4u32), (1, 9), (3, 5)]; let m = a.iter().max_by_key(|p| p.0).unwrap(); out(0, m.1); let m = a.iter().min_by_key(|p| p.1).unwrap(); out(1, m.0); halt(); }',
  "fn longest<'a, I: Iterator<Item = &'a str>>(it: I) -> &'a str { let mut b = \"\"; for x in it { if x.len() > b.len() { b = x; } } b } fn main() { let a = [\"ab\", \"abcd\", \"c\"]; out(0, longest(a.iter().map(|x| *x)).len() as u32); out(1, longest(a.iter().copied()).len() as u32); halt(); }",
  'fn main() { let a = [1u32, 2]; let b = [3u32]; let mut v: Vec<&u32> = Vec::new(); v.extend(a.iter()); v.extend(&b); for (i, x) in v.iter().enumerate() { out(i as u32, **x); } for x in a.iter().chain(&b) { out(*x + 5, *x); } halt(); }',
  "fn first<'a>(it: impl Iterator<Item = &'a u32>) -> &'a u32 { let mut m = None; for x in it { m = Some(x); } m.unwrap() } fn main() { let a = [1u32, 2]; let r = first(a.iter()); out(0, *r); halt(); }",
  "fn main() { let s = \"hello world\"; let n = s.chars().filter(|c| *c == 'l').count(); out(0, n as u32); let t: String = s.chars().rev().collect(); out(1, t.len() as u32); for (i, c) in s.chars().enumerate() { out(2 + i as u32, c as u32); } halt(); }",
  'fn main() { let v: Result<u32, u32> = Ok(3); let mut w = Vec::new(); w.push(Some(3u32)); w.push(None); let n: u32 = w.iter().map(|x| x.unwrap_or(7)).sum(); out(0, n); let k: Vec<u32> = w.iter().filter_map(|x| *x).collect(); out(1, k.len() as u32); let z: Vec<u32> = w.into_iter().flatten().collect(); out(2, z.len() as u32); halt(); }',
  'fn main() { let mut n = 0u32; let a = [1u32, 2, 3]; for x in &a { n += x; } for x in a.iter() { n += *x; } let m = a.iter().map(|x| x * x).fold(0, |a, b| a + b); out(0, n); out(1, m); halt(); }',
  'fn main() { let a = [5i32, -3, 8]; let m = a.iter().min().unwrap(); let s: i32 = a.iter().sum(); out(0, *m as u32); out(1, s as u32); let p: i32 = a.iter().product(); out(2, p as u32); halt(); }',
  'fn main() { let a = [1u32, 2, 3, 4]; let e: Vec<&u32> = a.iter().filter(|x| **x % 2 == 0).collect(); out(0, *e[0] + *e[1]); halt(); }',
  'fn main() { let a = [1u32, 2, 3, 4]; let b: Vec<u32> = a.iter().zip(a.iter().skip(1)).map(|(x, y)| x * y).collect(); for (i, x) in b.iter().enumerate() { out(i as u32, *x); } halt(); }',
  '#[derive(Clone, Copy, PartialEq)] struct P { x: u32, y: u32 } fn main() { let a = [P { x: 1, y: 2 }, P { x: 3, y: 4 }]; let s: u32 = a.iter().map(|p| p.x * p.y).sum(); out(0, s); let f = a.iter().find(|p| p.x == 3).unwrap(); out(1, f.y); let i = a.iter().position(|p| *p == P { x: 3, y: 4 }); out(2, i.unwrap() as u32); halt(); }',
  'fn main() { let mut v: Vec<u32> = Vec::new(); for i in (0..5).rev() { v.push(i); } for i in (1..=3).rev() { v.push(i * 10); } for (i, x) in v.iter().enumerate() { out(i as u32, *x); } halt(); }',
  'struct Fib { a: u32, b: u32 } impl Iterator for Fib { type Item = u32; fn next(&mut self) -> Option<Self::Item> { let n = self.a; self.a = self.b; self.b += n; Some(n) } } fn main() { let f = Fib { a: 0, b: 1 }; for (i, x) in f.take(10).enumerate() { out(i as u32, x); } let s: u32 = Fib { a: 0, b: 1 }.take_while(|x| *x < 100).filter(|x| x % 2 == 0).sum(); out(20, s); halt(); }',
  "struct Down<'a> { s: &'a [u32], n: usize } impl<'a> Iterator for Down<'a> { type Item = &'a u32; fn next(&mut self) -> Option<&'a u32> { if self.n == 0 { return None; } self.n -= 1; Some(&self.s[self.n]) } } fn main() { let a = [1u32, 2, 3]; let r; { let mut d = Down { s: &a, n: 3 }; r = d.next().unwrap(); } out(0, *r); for x in (Down { s: &a, n: 2 }) { out(*x, *x); } halt(); }",
  'struct Pair<T> { a: Option<T>, b: Option<T> } impl<T> Iterator for Pair<T> { type Item = T; fn next(&mut self) -> Option<T> { if self.a.is_some() { self.a.take() } else { self.b.take() } } } fn main() { let p = Pair { a: Some(3u32), b: Some(4) }; let v: Vec<u32> = p.collect(); out(0, v[0] * 10 + v[1]); halt(); }',
  'fn main() { let v: Vec<u32> = (1..=4).collect(); let w: Vec<u32> = v.iter().rev().cloned().collect(); let (a, b): (Vec<u32>, Vec<u32>) = v.into_iter().partition(|x| *x > 2); out(0, w[0]); out(1, a.len() as u32); out(2, b[0]); halt(); }',
  'fn main() { let a = [3u32, 1, 2]; let mut v = a.to_vec(); v.sort(); let s: Vec<u32> = v.iter().map(|&x| x).collect(); out(0, s[0] * 100 + s[1] * 10 + s[2]); let w = v.windows(2).map(|p| p[1] - p[0]).sum::<u32>(); out(1, w); for (i, c) in v.chunks(2).enumerate() { out(2 + i as u32, c.len() as u32); } halt(); }',
  "fn main() { let s = \"hello, world\"; out(0, s.chars().filter(|c| *c == 'l').count() as u32); let t: String = s.chars().rev().collect(); out(1, t.as_bytes()[0] as u32); out(2, s.bytes().map(|b| b as u32).sum()); out(3, s.chars().position(|c| c == ',').unwrap() as u32); halt(); }",
  'fn main() { let v = [[1u32, 2], [3, 4]]; let s: u32 = v.iter().flatten().sum(); out(0, s); let k: Vec<u32> = (0..3).flat_map(|i| 0..i).collect(); out(2, k.len() as u32); halt(); }',
  'fn main() { let mut a = [1u32, 2, 3]; for x in a.iter_mut() { *x *= 2; } for x in &mut a { *x += 1; } a.iter_mut().for_each(|x| *x += 1); a.iter_mut().rev().take(1).for_each(|x| *x = 0); for (i, x) in a.iter().enumerate() { out(i as u32, *x); } halt(); }',
  'fn main() { let mut c = 0u32; (0..4).for_each(|x| c += x); out(0, c); let mut it = (0..3).into_iter(); while let Some(x) = it.next() { out(x + 1, x); } halt(); }',
  'fn evens(v: &[u32]) -> Vec<u32> { v.iter().copied().filter(|x| x % 2 == 0).collect() } fn main() { let v = evens(&[1, 2, 3, 4, 6]); out(0, v.len() as u32); out(1, v.iter().max().copied().unwrap()); halt(); }',
  'fn sum_all<I>(it: I) -> u32 where I: Iterator<Item = u32> { let mut s = 0; for x in it { s += x; } s } fn apply<I: IntoIterator<Item = u32>>(it: I) -> u32 { it.into_iter().map(|x| x + 1).sum() } fn main() { out(0, sum_all((1..5).map(|x| x * 2))); let v: Vec<u32> = (1..4).collect(); out(1, apply(v)); out(2, apply(2..4)); halt(); }',
  'fn main() { let a = [1u32, 5, 3]; out(0, a.iter().any(|&x| x == 5) as u32); out(1, a.iter().all(|x| *x < 5) as u32); let mut it = a.iter(); out(2, *it.next().unwrap()); out(3, it.len() as u32); out(4, *it.last().unwrap()); halt(); }',
  'fn main() { let r = 2..7; out(0, r.start); out(1, r.end); out(2, r.contains(&3) as u32); out(3, (1..=5).contains(&6) as u32); let n = r.clone().count(); out(4, n as u32); out(5, r.len() as u32); halt(); }',
  'fn main() { let names = ["b", "a", "ccc"]; let l = names.iter().map(|s| s.len()).max().unwrap(); out(0, l as u32); let j: String = names.iter().flat_map(|s| s.chars()).collect(); out(1, j.len() as u32); halt(); }',
  'fn main() { let o: Option<u32> = Some(4); for x in o { out(0, x); } for x in &o { out(1, *x); } out(2, o.iter().count() as u32); let v: Vec<u32> = [Some(1), None, Some(3)].iter().flatten().copied().collect(); out(3, v[1]); halt(); }',
  'fn main() { let mut v: Vec<u32> = (0..6).collect(); v.retain(|&x| x != 3); let t: u32 = v.iter().step_by(2).sum(); out(0, t); let (mut a, mut b) = (0, 0); for (i, x) in v.iter().enumerate().skip(1).rev() { a = a * 10 + i as u32; b = b * 10 + x; } out(1, a); out(2, b); halt(); }',
  'fn main() { let f = |x: u32| x * 3; let v: Vec<u32> = (0..3).map(f).collect(); out(0, v[2]); halt(); }',
  'fn dbl(x: u32) -> u32 { x * 2 } fn main() { let v: Vec<u32> = (0..3).map(dbl).collect(); out(0, v[2]); halt(); }',
  'fn main() { let v = [1u32, 2, 3, 4, 5]; let mut it = v.iter().peekable(); let mut groups = 0; while let Some(x) = it.next() { while let Some(y) = it.peek() { if **y - *x < 3 { it.next(); } else { break; } } groups += 1; } out(0, groups); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let total = a.iter().map(|x| x + 1).map(|x| x as u8).map(|x| x as u32).fold(1u32, |a, x| a.wrapping_mul(31).wrapping_add(x)); out(0, total); halt(); }',
  'fn main() { let mut v = [5u32, 3, 9, 1]; v.sort_by_key(|x| *x); out(0, v[0]); let i = v.iter().enumerate().max_by_key(|(_, x)| **x).map(|(i, _)| i); out(1, i.unwrap() as u32); halt(); }',
  'struct Grid { c: [[u8; 3]; 2] } impl Grid { fn count(&self) -> usize { self.c.iter().map(|r| r.iter().filter(|x| **x != 0).count()).sum() } } fn main() { let g = Grid { c: [[1, 0, 2], [0, 0, 3]] }; out(0, g.count() as u32); halt(); }',
  'fn main() { let v: Vec<(u32, char)> = (0..3).zip("abc".chars()).collect(); for (n, c) in &v { out(*n, *c as u32); } let (n, c) = v[1]; out(5, n + c as u32); halt(); }',
  'fn main() { let mut n = 10u32; let mut v = Vec::new(); while n != 1 { v.push(n); n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; } out(0, v.iter().max().map_or(0, |x| *x)); out(1, v.len() as u32); let last = v.last().copied().unwrap_or(0); out(2, last); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let b = [1u32, 2, 4]; let same = a.iter().zip(b.iter()).filter(|(x, y)| x == y).count(); out(0, same as u32); let lt = a.iter().zip(&b).all(|(x, y)| x <= y); out(1, lt as u32); halt(); }',
  'fn main() { let x = 5u32; let y = 6u32; let (a, b) = (&x, &y); out(0, a + b); out(1, (a < b) as u32); out(2, (a == b) as u32); let mut n = 1u32; n += a; n *= &y; out(3, n); halt(); }',
  'fn fact(n: u32) -> u32 { (1..=n).product() } fn main() { out(0, fact(5)); out(1, (1..=10u32).filter(|n| n % 3 == 0).map(|n| n * n).sum::<u32>()); halt(); }',
  'fn main() { let v: Vec<String> = ["a", "bb"].iter().map(|s| s.to_string()).collect(); let n: usize = v.iter().map(|s| s.len()).sum(); out(0, n as u32); let t = v.iter().map(|s| s.as_str()).collect::<Vec<&str>>(); out(1, t[1].len() as u32); halt(); }',
  'fn main() { let mut it = [1u32, 2, 3, 4].iter().copied(); let a: u32 = it.by_ref().take(2).sum(); let b: u32 = it.sum(); out(0, a); out(1, b); halt(); }',
  'fn main() { let k = 3u32; let f: Vec<u32> = (0..5).filter_map(|x| if x < k { Some(x * k) } else { None }).collect(); out(0, f.len() as u32); out(1, f.iter().nth(2).copied().unwrap()); out(2, (0..9).skip_while(|x| x * x < 20).next().unwrap()); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; for x in a { out(x, x); } let s: u32 = a.into_iter().sum(); out(5, s); halt(); }',
  'fn main() { let v = vec![1u32, 2, 3]; let z = vec![0u8; 4]; out(0, v.len() as u32 + z.len() as u32); halt(); }',
  "fn f<'a>(v: &'a Vec<String>, k: &str) -> Option<&'a String> { v.iter().find(|s| s.as_str() == k) } fn main() { let mut v = Vec::new(); v.push(String::from(\"x\")); v.push(String::from(\"yy\")); out(0, f(&v, \"yy\").unwrap().len() as u32); halt(); }",
  "fn main() { let mut s = 0u32; 'o: for i in 0..10u32 { for j in (0..i).step_by(3) { if i + j > 12 { break 'o; } s += i * j; } } out(0, s); halt(); }",
  'fn main() { let v = vec![1u32, 2, 3]; let z = vec![7u8; 4]; let e: Vec<u32> = vec![]; let w: Vec<u16> = vec![1, 2]; out(0, v[2]); out(1, z.len() as u32 + z[3] as u32); out(2, e.len() as u32); out(3, w[1] as u32); halt(); }',
  'fn main() { let n = 5; let mut g = vec![vec![0u32; n]; 3]; g[1][2] = 4; g[2][4] = 1; let s: u32 = g.iter().map(|r| r.iter().sum::<u32>()).sum(); out(0, s); out(1, g[0][2]); halt(); }',
  'fn main() { for (i, c) in (1..).zip("ab".chars()) { out(i, c as u32); } let x = (5u32..).find(|x| x % 7 == 0); out(3, x.unwrap()); for i in 0.. { if i > 4 { out(4, i); break; } } halt(); }',
  'fn main() { let a = [String::from("x"), String::from("yy")]; let v: Vec<String> = a.into_iter().rev().collect(); out(0, v[0].len() as u32); halt(); }',
  'fn main() { let v = vec![String::from("x"), String::from("yy")]; for s in &v { out(s.len() as u32, 1); } let k = vec![Some(3u32), None]; out(5, k.len() as u32); out(6, k[0].unwrap()); halt(); }',
  'fn main() { let a = [[1u32, 2], [3, 4]]; for [x, y] in a { out(x, y); } for r in a.iter() { for x in r { out(x + 5, *x); } } halt(); }',
  'fn take(v: Vec<u32>) -> u32 { v.iter().sum() } fn main() { out(0, take(vec![1, 2, 3])); out(1, take(vec![9; 3])); out(2, take(vec![])); halt(); }',
  'struct S { v: Vec<u32> } fn main() { let s = S { v: vec![1, 2] }; let t = (vec![1u8], 3); out(0, s.v.len() as u32 + t.0.len() as u32); halt(); }',
  'fn no() -> Option<usize> { None } fn main() { out(1, no().map_or(50, |v| v as u32)); halt(); }',
  'fn no() -> Option<usize> { None } fn main() { let r = no().map_or(50, |v| v as u32); out(1, r); halt(); }',
  'fn main() { let r = (0..5u32).position(|v| v == 9).map_or(50, |v| v as u32); out(1, r); halt(); }',
  'fn main() { let p = (0..5u32).position(|v| v == 9); let r = p.map_or(50, |v| v as u32); out(1, r); halt(); }',
  'struct Down { n: u32 } impl Iterator for Down { type Item = u32; fn next(&mut self) -> Option<u32> { if self.n < 3 { return None; } self.n -= 3; Some(self.n) } } fn main() { let p = Down { n: 17 }.position(|v| v == 9); out(1, p.is_none() as u32); halt(); }',
  'struct Down { n: u32 } impl Down { fn next(&mut self) -> Option<u32> { if self.n < 3 { return None; } self.n -= 3; Some(self.n) } } fn main() { let mut p = Down { n: 7 }; p.next(); p.next(); p.next(); out(1, p.next().is_none() as u32); halt(); }',
  'struct Down { n: u32 } impl Iterator for Down { type Item = u32; fn next(&mut self) -> Option<u32> { if self.n < 3 { return None; } self.n -= 3; Some(self.n) } } fn main() { let p = Down { n: 17 }.all(|v| v != 9); out(1, p as u32); halt(); }',
  'fn main() { let a = [1u32, 2]; let f = a.iter().find(|p| **p == 2); out(1, *f.unwrap()); halt(); }',
  'fn main() { let a = [1u32, 2]; let mut i = a.iter(); let f = i.find(|p| **p == 2); let g = i.next(); out(1, *f.unwrap()); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let r; { let mut i = a.iter(); r = i.by_ref().next(); } out(0, *r.unwrap()); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let mut i = a.iter(); for x in &mut i { if *x == 1 { break; } } out(0, *i.next().unwrap()); let mut k = i.skip(0); out(1, k.next().is_none() as u32); halt(); }',
  'fn main() { let a = [1u32, 2]; let v: Vec<&u32> = a.iter().collect(); let w = v.clone(); out(0, *w[1]); let x = v[0].clone(); out(1, x); let y = (&v[0]).clone(); out(2, *y); halt(); }',
  'fn dup<T: Clone>(x: &T) -> T { x.clone() } fn main() { let a = 7u32; let r = &a; let s: &u32 = dup(&r); out(0, *s); halt(); }',
  'fn main() { let a = 7u32; let o: Option<&u32> = Some(&a); let p = o.clone(); out(0, *p.unwrap()); let q = [&a, &a]; let r = q.clone(); out(1, *r[1]); halt(); }',
  'fn main() { let a = [1u32, 2]; let v: Vec<&u32> = a.iter().collect(); let w = vec![&a[0]; 3]; out(0, *w[1]); let mut u = vec![&a[1]]; u.extend_from_slice(&v); out(1, *u[1]); let z: Vec<&u32> = v.iter().cloned().collect(); out(2, *z[1]); halt(); }',
  'fn main() { let a = 7u32; let r = &a; let s = &r; let t = s.clone(); out(0, *t); let u: &u32 = s.clone(); out(1, *u); halt(); }',
  'fn main() { let s = "hey"; let r = &s; let t = r.clone(); let u: &str = r.clone(); out(0, t.len() as u32 + u.len() as u32); halt(); }',
  'fn f(v: &Vec<&u32>) -> u32 { let a = v[0].clone(); a } fn main() { let k = 4u32; out(0, f(&vec![&k])); halt(); }',
  'fn main() { let a = 7u32; let r; { let p = &a; let q = &p; r = q.clone(); } out(0, *r); halt(); }',
  'fn main() { let mut a = 7u32; let mut p = &a; let q = &mut p; let r = q.clone(); a = 3; out(0, r); halt(); }',
  'fn main() { let w = vec![String::from("a"), String::from("bcd")]; let v: Vec<&String> = w.iter().collect(); let x: Vec<&String> = v.iter().cloned().collect(); let y: Vec<String> = x.into_iter().cloned().collect(); out(0, y[1].len() as u32); halt(); }',
  'fn main() { let a = [3u32, 4, 5]; let v: Vec<&u32> = a.iter().collect(); let z: u32 = v.windows(2).map(|w| *w[0] * *w[1]).sum(); out(0, z); let m = v.iter().max().unwrap(); out(1, **m); let g = v.iter().map(|x| **x).max().unwrap(); out(2, g); let mut p = v.clone().into_iter().peekable(); out(3, **p.peek().unwrap()); halt(); }',
];
// rustc says what these are
export const programs = [
  'fn main() { let v = vec![1u32, 2u8]; halt(); }',
  'struct N2; fn main() { let v = vec![N2; 3]; halt(); }',
  'fn main() { let a = [String::new()]; let b = a.into_iter(); let c = a.len(); halt(); }',
  'fn main() { let v = vec![]; halt(); }',
  'fn main() { let r = (0..5).filter(|x| *x > 1).enumerate().rev(); halt(); }',
  'fn main() { let s = [String::new()]; let r = s.iter().copied(); halt(); }',
  'fn main() { let a = 1u32; let b = &&a; out(0, (b == &a) as u32); halt(); }',
  'fn main() { let o = Some(3u32); let p = o.copied(); halt(); }',
  'fn main() { let mut v: Vec<&u32> = vec![]; { let x = 3; v.push(&x); } out(0, *v[0]); halt(); }',
  'fn main() { let v; { let x = 3u32; v = vec![&x; 2]; } out(0, *v[0]); halt(); }',
  'fn main() { let v: Vec<u32> = (0..3).collect(); let it; { let w = [1u32, 2]; it = w.iter(); } for x in it { out(*x, 1); } halt(); }',
  'fn main() { let mut v: Vec<u32> = (0..3).collect(); for x in v.iter() { v.push(*x); } halt(); }',
  'fn main() { let v: Vec<u32> = (0..3).collect(); for x in v { out(x, x); } out(5, v.len() as u32); halt(); }',
  'fn main() { let v: Vec<u32> = (0..3).collect(); let w = v.into_iter().map(|x| x + 1); out(0, v[0]); halt(); }',
  "fn f<'a>(v: &'a [u32], w: &[u32]) -> Vec<&'a u32> { w.iter().collect() } fn main() { halt(); }",
  'fn f(v: &[u32]) -> &u32 { let w = v.to_vec(); w.iter().max().unwrap() } fn main() { halt(); }',
  'struct C { n: u32 } impl Iterator for C { type Item = u32; fn next(&mut self) -> Option<u8> { None } } fn main() { halt(); }',
  'struct C { n: u32 } impl Iterator for C { fn next(&mut self) -> Option<u32> { None } } fn main() { halt(); }',
  'struct C { n: u32 } impl Iterator for C { type Item = u32; } fn main() { halt(); }',
  'struct C { n: u32 } impl Iterator for C { type Item = u32; fn next(&self) -> Option<u32> { None } } fn main() { halt(); }',
  'struct C { n: u32 } impl Iterator for C { type Item = u32; fn next(&mut self) -> Option<u32> { None } fn other(&self) {} } fn main() { halt(); }',
  'fn main() { let c = 3u32; for x in c { out(0, x); } halt(); }',
  'fn main() { let s: u8 = [1u32, 2].iter().sum(); out(0, s as u32); halt(); }',
  'fn main() { let v: Vec<u8> = [1u32, 2].iter().copied().collect(); out(0, v[0] as u32); halt(); }',
  'fn main() { let v: Vec<u32> = [1u32, 2].iter().collect(); out(0, v[0]); halt(); }',
  'fn main() { let v = [1u32, 2].iter().collect(); halt(); }',
  'fn main() { let v = [1u32, 2].iter().sum(); halt(); }',
  'fn main() { let mut it = [1u32, 2].iter().map(|x| x + 1); let a = it.len(); let r = it.rev(); it.next(); halt(); }',
  'fn f<I: Iterator<Item = u32>>(it: I) {} fn main() { f([1u32, 2].iter()); halt(); }',
  'fn f<I: Iterator<Item = u32>>(it: I) {} fn main() { f(3u32); halt(); }',
  'fn main() { let it = [1u32].iter(); it.next(); halt(); }',
  'fn main() { let s = [String::new()]; let t: Vec<String> = s.iter().copied().collect(); halt(); }',
  'fn main() { let a = [1u32, 2]; let v: Vec<u32> = a.iter().filter(|x| x % 2 == 0).copied().collect(); halt(); }',
  'fn main() { let a = [1u32, 2]; let n = a.iter().filter(|x| *x > 1).count(); halt(); }',
  'fn main() { let mut n = 0u32; let mut it = (0..3).map(|x| { n += x; n }); n = 5; out(0, it.next().unwrap()); halt(); }',
  'fn main() { let v: Vec<u32> = (0..3).collect(); let m = v.iter().max(); drop_(v); out(0, *m.unwrap()); halt(); } fn drop_(v: Vec<u32>) {}',
  'fn main() { let mut v: Vec<u32> = (0..3).collect(); let a = v.iter_mut().next().unwrap(); let b = v.iter_mut().next().unwrap(); *a = 1; *b = 2; halt(); }',
  'struct C { n: u32 } impl C { fn next_back(&mut self) -> Option<u32> { None } fn len(&self) -> usize { 0 } } impl Iterator for C { type Item = u32; fn next(&mut self) -> Option<u32> { None } } fn main() { for x in (C { n: 0 }).rev() {} halt(); }',
  'fn main() { for x in (0..5).filter(|x| *x > 1).enumerate().rev() {} halt(); }',
  'fn main() { for x in (0..=5u32).enumerate().rev() {} halt(); }',
  'fn main() { let r = 0..3; for x in r {} for x in r {} halt(); }',
  'fn main() { let x = 0..3u8; let y = 300; let z = x.start == y; halt(); }',
  'fn main() { let a = [1u32]; let r = a.iter().map(|x| x + 1).min_by_key(|x| x); halt(); }',
  "fn keep<'a>(v: &mut Vec<&'a u32>, w: &[u32]) { v.extend(w.iter()); } fn main() { halt(); }",
  'fn main() { let mut best: Option<&u32> = None; { let a = [1u32, 2]; best = a.iter().max(); } out(0, *best.unwrap()); halt(); }',
  'fn main() { let a: Vec<String> = Vec::new(); let t: Vec<String> = a.iter().map(|s| *s).collect(); halt(); }',
  'fn main() { let t = (1..4).map(|x| x * 2); out(0, t[0]); halt(); }',
  'fn main() { let x = 1u32; let y = &x; out(0, (y < 2) as u32); halt(); }',
  'fn main() { let x = 1..; halt(); }',
  'fn main() { for i in 0..3.0 {} halt(); }',
  'struct Iterator { x: u32 } impl Iterator for u32 { type Item = u32; fn next(&mut self) -> Option<u32> { None } } fn main() { halt(); }',
  'struct B<T> { t: T } impl<T> Iterator for B<T> { type Item = T; fn next(&mut self) -> Option<u32> { None } } fn main() { let b = B { t: 3u8 }; for x in b {} halt(); }',
  'fn main() { let v: Vec<u32> = (0..3).collect(); let n = v.iter().map(|x| v2.len()).count(); halt(); }',
  'fn main() { let it = (0..3).take_while(|x| x < 2); halt(); }',
  "fn f<'a>(v: &'a [u32], k: &u32) -> Option<&'a u32> { let mut i = v.iter(); i.find(|x| **x == *k) } fn main() { halt(); }",
  'fn main() { let a = [1u32, 2, 3]; let mut i = a.iter(); let b = i.by_ref(); let g = i.next(); let c = b.next(); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let r; { let mut i = a.iter(); r = i.by_ref(); } r.next(); halt(); }',
  'fn main() { let mut a = [vec![], vec![]]; let mut i = a.iter_mut(); { let x = 3u32; for v in i.by_ref() { v.push(&x); } } out(0, a[0].len() as u32); halt(); }',
  'fn main() { let mut a: [Vec<&u32>; 1] = [vec![]]; { let x = 3u32; let mut i = a.iter_mut(); i.by_ref().next().unwrap().push(&x); } out(0, a[0].len() as u32); halt(); }',
  'fn main() { let mut a: [Vec<&u32>; 1] = [vec![]]; { let x = 3u32; a.iter_mut().for_each(|v| v.push(&x)); } out(0, a[0].len() as u32); halt(); }',
  'fn main() { let r; { let a = 7u32; let p = &a; let q = &p; r = q.clone(); } out(0, *r); halt(); }',
  'fn main() { let mut a = 7u32; let p = &a; let q = &p; let r = q.clone(); a = 3; out(0, *r); halt(); }',
  '#[derive(Clone)] struct Q { n: u32 } fn main() { let a = Q { n: 3 }; let p = &a; let q = &p; let r = q.clone(); let s: Q = p.clone(); out(0, r.n + s.n); let t: Q = q.clone(); halt(); }',
  'fn main() { let a = 5u32; let r; { let v = vec![&a]; r = v.iter().next().unwrap(); } out(0, **r); halt(); }',
  // a range as an index borrows before it is worked out
  'fn f(p: &mut [u8]) -> &mut [u8] { &mut p[p.len() / 2..] } fn main() { let mut a = [1u8, 2, 3]; out(0, f(&mut a)[0] as u32); halt(); }',
  'fn main() { let mut a = [1u8, 2, 3, 4]; let p = &mut a[..]; let q = &mut p[p.len() / 2..]; q[0] = 9; out(0, a[2] as u32); halt(); }',
  'fn g(x: &mut [u8], y: u8) { x[0] = y; } fn main() { let mut a = [1u8, 2, 3, 4]; let p = &mut a[..]; g(&mut p[p.len() / 2..], 3); out(0, a[2] as u32); halt(); }',
  'fn main() { let mut v = vec![1u8, 2, 3, 4]; let q = &mut v[v.len() / 2..]; q[0] = 9; out(0, v[2] as u32); halt(); }',
  'fn f(v: &mut Vec<u8>) -> &mut [u8] { &mut v[v.len() / 2..] } fn main() { let mut a = vec![1u8, 2, 3]; out(0, f(&mut a)[0] as u32); halt(); }',
  'fn main() { let mut a = [1u8, 2, 3, 4]; let q = &mut a[a.len() / 2..]; q[0] = 9; out(0, a[2] as u32); halt(); }',
  'fn f(p: &mut [u8; 4]) -> &mut [u8] { &mut p[p.len() / 2..] } fn main() { let mut a = [1u8, 2, 3, 4]; out(0, f(&mut a)[0] as u32); halt(); }',
  'fn main() { let mut v = vec![1u8, 2, 3, 4]; let n = v[v.len() / 2]; v[v.len() / 2] = 9; let i = v.len(); v[i - 1] += 1; out(0, n as u32); halt(); }',
  'fn main() { let mut v = vec![1usize, 2, 3, 4]; v[v[0]] = 9; let r = &v[v[0]..]; out(0, r[0] as u32); halt(); }',
  'fn main() { let mut a = [1usize, 2, 3, 4]; let r = &a[a[0]..]; out(0, r[0] as u32); a[a[0]] = 5; let p = &mut a[..]; let m = p[p.len() - 1]; p[p[0]] = 3; let s = &p[p.len() - 2..]; out(1, s[0] as u32); halt(); }',
  'fn main() { let mut a = [1usize, 2, 3, 4]; a[a.len() / 2..][0] = 9; out(0, a[2] as u32); halt(); }',
  'fn main() { let mut a = [1usize, 2, 3, 4]; a[a.len() / 2..].fill(9); out(0, a[2] as u32); halt(); }',
  'fn main() { let mut a = [1usize, 2, 3, 4]; let q = &mut a[1..a[0] + 2]; q[0] = 9; out(0, a[1] as u32); halt(); }',
  'fn main() { let mut a = [1usize, 2, 3, 4]; a[a.len() / 2..].iter_mut().for_each(|x| *x += 1); out(0, a[2] as u32); halt(); }',
  'fn main() { let mut a = [1usize, 2, 3, 4]; let n = a[a.len() / 2..].len(); out(0, n as u32); let k = a.len(); a[k / 2..].fill(9); halt(); }',
  'fn main() { let mut g = [[1usize, 2], [3, 4]]; let q = &mut g[1][g[0][0]..]; q[0] = 7; out(0, g[1][1] as u32); halt(); }',
];
// and these are right, and can't be done yet
export const later = [
  'fn counter() -> impl Fn(u32) -> u32 { |x| x + 1 } fn main() { halt(); }',
  'fn main() { let v = [[1u32, 2], [3, 4]]; let t: u32 = v.iter().flat_map(|r| r.iter().map(|x| x * 2)).sum(); out(1, t); halt(); }',
  'fn main() { let a = [1u32, 2, 3]; let mut i = a.iter(); let f: Vec<&u32> = i.by_ref().take(1).collect(); let g = i.next(); out(1, *f[0] + *g.unwrap()); halt(); }',
  'fn main() { let mut a: [Vec<&u32>; 1] = [vec![]]; let x = 3u32; { let mut i = a.iter_mut(); i.by_ref().next().unwrap().push(&x); } out(0, a[0].len() as u32); halt(); }',
  "fn f<'a>(v: &'a [u32], k: &u32) -> Option<&'a u32> { v.iter().filter(|s| **s == *k).next() } fn main() { halt(); }",
  'fn main() { let mut v = vec![1u32]; v.extend(&[3u32, 4]); out(0, v[2]); halt(); }',
  'fn main() { let v: Vec<Option<u32>> = (0..3).map(Some).collect(); halt(); }',
  'fn dup<T: Clone>(x: T) -> T { x.clone() } fn main() { let a = 7u32; let s: &u32 = dup(&a); out(0, *s); halt(); }',
  "fn f<'a>(v: Vec<&'a u32>) -> &'a u32 { v.iter().copied().next().unwrap() } fn main() { let a = 5u32; out(0, *f(vec![&a])); halt(); }",
  'fn main() { let a = 5u32; let r; { let v = vec![&a]; r = v.iter().map(|q| *q).next().unwrap(); } out(0, *r); halt(); }',
];

const types = `#[derive(Clone, Copy, PartialEq)]
struct P { x: u16, y: u16 }
struct Down { n: u16, by: u16 }
impl Iterator for Down { type Item = u16; fn next(&mut self) -> Option<u16> { if self.n < self.by { return None; } self.n -= self.by; Some(self.n) } }
struct Each<'a, T> { all: &'a [T], at: usize }
impl<'a, T> Iterator for Each<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<Self::Item> { self.at += 1; self.all.get(self.at - 1) } }
fn total(it: impl Iterator<Item = u32>) -> u32 { it.fold(7, |a, b| a.wrapping_mul(31).wrapping_add(b)) }
fn longest<T, I: Iterator<Item = T>>(it: I) -> usize { let mut n = 0; for _x in it { n += 1; } n }
`;
const numbers = ['u32', 'i32', 'u16', 'i16', 'u8', 'i8', 'usize', 'isize'];
export function chains(seed, type = numbers[seed % 8]) {
  let s = seed * 2654435761 >>> 0 || 1, names = 0;
  const rnd = n => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s % n; };
  const pick = a => a[rnd(a.length)], maybe = (n, of = 10) => rnd(of) < n, v = () => `v${names++}`;
  // What an item can be: how to make one number of it, with `x` the item and not a reference to it
  const num = { name: 'u16', h: x => `(${x} as u32 & 0xFFFF)`, copy: 1, less: 1 }, char = { name: 'char', h: x => `(${x} as u32)`, copy: 1 }, point = { name: 'P', h: x => `(${x}.x as u32 & 0xFF ^ ${x}.y as u32 & 0xFF)`, copy: 1 };
  const byte = { name: 'u8', h: x => `(${x} as u32)`, copy: 1, less: 1 }, size = { name: 'usize', h: x => `(${x} as u32)`, copy: 1, less: 1 }, word = { name: 'u32', h: x => `${x}`, copy: 1, less: 1 };
  const string = { name: 'String', h: x => `(${x}.len() as u32)` };
  const ref = t => ({ name: '&' + t.name, h: x => t.h(`(*${x})`), copy: 1, to: t, less: t.less }), pair = (a, b) => ({ name: `(${a.name}, ${b.name})`, h: x => `(${a.h(x + '.0')}.wrapping_mul(3) ^ ${b.h(x + '.1')})`, copy: a.copy && b.copy, parts: [a, b] });
  const list = t => ({ name: `&[${t.name}]`, h: x => `(${x}.len() as u32 * 5 + ${t.h(x + '[0]')})`, copy: 1 });
  // Where they come from. `back`: it can go backwards, `exact`: it knows how many are left
  const source = (want, d = 1) => {
    const a = `${rnd(9)}`, b = `${rnd(14)}`, all = [
      () => [`a.iter()`, ref(num), 1, 1], () => [`a.iter()`, ref(num), 1, 1], () => ['v.iter()', ref(num), 1, 1], () => ['(&v).into_iter()', ref(num), 1, 1], () => [`a[${rnd(3)}..${3 + rnd(6)}].iter()`, ref(num), 1, 1],
      () => ['v.clone().into_iter()', num, 1, 1], () => ['a.into_iter()', num, 1, 1], () => [`(${a}..${b}u16)`, num, 1, 1], () => [`(${a}..=${b}u16)`, num, 1], () => [`(${a}u16..)`, num, 0, 0, 1],
      () => ['ps.iter()', ref(point), 1, 1], () => ['s.chars()', char, 1], () => ['s.bytes()', byte, 1, 1], () => [`Down { n: ${a}${rnd(9)}, by: ${1 + rnd(3)} }`, num], () => [`Each { all: &ps, at: ${rnd(3)} }`, ref(point)], () => [`Each { all: &v[..], at: 0 }`, ref(num)],
      () => [`v.windows(${1 + rnd(4)})`, list(num)], () => [`a.chunks(${1 + rnd(4)})`, list(num)], () => ['o.iter()', ref(num), 1, 1], () => ['o.into_iter()', num, 1, 1], () => ['names.iter()', ref(string), 1, 1], () => ['names.clone().into_iter()', string, 1, 1],
      () => [`vec![${a}u16, ${b}, 3].into_iter()`, num, 1, 1], () => [`g.iter().flatten()`, ref(num)], () => ['os.iter().flatten()', ref(num)], () => [`vec![${a}u16; ${rnd(5)}].into_iter()`, num, 1, 1],
    ];
    for (let i = 0; ; i++) { const [text, item, back, exact, ever] = pick(all)(); if (!want || item.name === want.name) return { text, item, back, exact, ever }; if (i > 60) return null; }
  };
  const test = (h) => pick([() => `${h} % ${2 + rnd(3)} ${pick(['==', '!='])} ${rnd(2)}`, () => `${h} ${pick(['<', '>', '<=', '>='])} ${rnd(60)}`, () => `${h} & ${1 + rnd(9)} ${pick(['==', '!='])} 0`, () => `(${h} ^ k) & 3 != ${rnd(4)}`])();
  const to = (h) => pick([() => [`${h}.wrapping_mul(${1 + rnd(9)}) as u16`, num], () => [`(${h} ^ k) as u16`, num], () => [`P { x: ${h} as u16, y: ${rnd(9)} }`, point], () => [`(${h} & 7, ${h} > ${rnd(30)})`, pair(word, { name: 'bool', h: x => `(${x} as u32)`, copy: 1 })], () => [`${h} % 100`, word]])();
  // One with more done to it. A closure's parameter is the item, or a reference to it.
  const more = it => {
    const x = v(), y = v(), { item, back, exact, ever } = it, by = item.copy && !item.parts && maybe(4) ? `|&${x}|` : null, h = item.h(by ? x : `(*${x})`), see = by ?? `|${x}|`;
    const then = (text, more = {}) => ({ text: it.text + text, item, back: 0, exact: 0, ever, ...more });
    return pick([
      () => { const [t, i] = to(item.h(x)); return then(`.map(|${x}| ${t})`, { item: i, back, exact }); }, () => { const [t, i] = to(item.h(x)); return then(`.map(|${x}| { n = n.wrapping_add(1); ${t} })`, { item: i, back, exact, sets: 1 }); },
      () => then(`.filter(${see} ${test(h)})`, { back }), () => then(`.filter(${see} ${test(h)})`, { back }), () => then('.enumerate()', { item: pair(size, item), back: back && exact, exact }),
      () => back ? then('.rev()', { back, exact }) : it, () => back ? then('.rev()', { back, exact }) : it, () => then(`.take(${rnd(9)})`, { back: back && exact, exact, ever: 0 }), () => then(`.skip(${rnd(5)})`, { back: back && exact, exact }), () => then(`.step_by(${1 + rnd(4)})`),
      // std doesn't say how often what is before a zip() is asked when the other side ends first
      () => { const o = source(); return /wrapping_add\(1\)|\.inspect/.test(it.text) ? it : then(`.zip(${o.text})`, { item: pair(item, o.item), back: back && exact && o.back && o.exact, exact: exact && o.exact, ever: ever && o.ever }); },
      () => { const o = ever ? null : source(item); return o ? then(`.chain(${o.text})`, { back: back && o.back, ever: o.ever }) : it; },
      () => then(`.take_while(${see} ${test(h)})`), () => ever ? it : then(`.skip_while(${see} ${test(h)})`),
      () => { const [t, i] = to(item.h(x)); return then(`.filter_map(|${x}| if ${test(item.h(x))} { Some(${t}) } else { None })`, { item: i }); },
      () => then(`.flat_map(|${x}| 0..(${item.h(x)} & 3) as u16)`, { item: num }), () => ever ? it : then(`.flat_map(|${x}| vec![${item.h(x)} & 255; 2])`, { item: word }),
      () => item.to?.copy ? then(pick(['.copied()', '.cloned()']), { item: item.to, back, exact }) : item.to ? then('.cloned()', { item: item.to, back, exact }) : it,
      () => then(`.inspect(|${x}| m = m.wrapping_mul(3) ^ ${item.h(`(*${x})`)})`, { sets2: 1 }), () => then('.peekable()'), () => then('.into_iter()', { back, exact }),
      () => item.parts ? then(`.map(|(${x}, ${y})| ${item.parts[0].h(x)} ^ ${item.parts[1].h(y)})`, { item: word, back, exact }) : it,
    ])();
  };
  const chain = (longest = 4) => {
    let it = source(), n = 0, m = 0;
    for (let i = rnd(longest + 1); i > 0; i--) { const t = more(it); if (t === it) continue; if (t.sets && n++ || t.sets2 && m++) continue; it = t; }
    if (it.ever) it = { ...it, text: it.text + `.take(${rnd(12)})`, back: 0, exact: 0 };
    return it;
  };
  const lines = []; let at = 0;
  const put = e => `store(0xD000 + ${at++}, ${e});`;
  const sink = () => {
    const it = chain(), x = v(), y = v(), z = v(), { item, text } = it, h = item.h(x), hr = item.h(`(*${x})`);
    const open = { '(': '(Down', E: '(Each' }, start = /^(Down|Each)/.test(text) ? text.replace(/^(\w+ \{[^}]*\})/, '($1)') : text;
    return pick([
      () => `for ${x} in ${start} { if ${test(h)} { ${pick(['continue', 'break', 'n += 2'])}; } n = n.wrapping_mul(5) ^ ${h}; } ${put('n')}`, () => `for ${x} in ${start} { n = n.wrapping_mul(5) ^ ${h}; } ${put('n')}`,
      () => put(`${text}.count() as u32`), () => put(`${text}.fold(${rnd(9)}, |${y}, ${x}| ${y} * ${1 + rnd(2)} % 10007 + ${h} % 1000)`), () => put(`total(${text}.map(|${x}| ${h}))`), () => put(`longest(${text}) as u32`),
      () => put(`${text}.map(|${x}| ${h} % 500).sum${pick(['::<u32>()', '::<u32>()'])}`), () => { const t = pick(['u32', 'u32']); return `let ${y}: ${t} = ${text}.map(|${x}| ${h} % 3 + 1).take(6).product(); ${put(y)}`; },
      () => put(`${text}.${pick(['max', 'min'])}_by_key(|${x}| ${hr} % 17).map_or(99, |${x}| ${h})`), () => item.less ? put(`${text}.${pick(['max', 'min'])}().map_or(99, |${x}| ${h})`) : '',
      () => `let ${y} = ${text}.${pick(['next()', 'last()', `nth(${rnd(5)})`, `find(|${x}| ${test(hr)})`])}; if let Some(${x}) = ${y} { ${put(h)} }`.replace(/= (\w+ \{[^}]*\})\./, '= ($1).'), () => put(`${text}.${pick(['any', 'all'])}(|${x}| ${test(h)}) as u32`), () => put(`${text}.position(|${x}| ${test(h)}).map_or(50, |${z}| ${z} as u32)`),
      () => `let ${y}: Vec<${item.name.includes('&') ? '_' : pick(['_', item.name])}> = ${text}.collect(); ${put(`${y}.len() as u32`)} for ${x} in ${pick([`&${y}`, `${y}.iter()`])} { n = n.wrapping_mul(7) ^ ${hr}; } for ${x} in ${y} { n = n.wrapping_mul(7) ^ ${h}; } ${put('n')}`,
      () => `let mut ${y} = ${text}; while let Some(${x}) = ${y}.next() { n = n.wrapping_mul(3) ^ ${h}; ${it.back ? `if let Some(${z}) = ${y}.next_back() { n = n.wrapping_mul(11) ^ ${item.h(z)}; }` : maybe(5) ? `if ${test(h)} { ${y}.next(); }` : ''} } ${put('n')}`,
      () => `let mut ${y} = ${text}; n ^= ${y}.by_ref().take(${rnd(4)}).map(|${x}| ${h} % 100).sum::<u32>(); for ${x} in &mut ${y} { if ${test(h)} { break; } } n = n.wrapping_mul(13) ^ ${y}.count() as u32; ${put('n')}`,
      () => `let mut ${y} = ${text}.peekable(); while let Some(${x}) = ${y}.next() { if let Some(${z}) = ${y}.peek() { n = n.wrapping_mul(3) ^ ${item.h(`(*${z})`)}; } n ^= ${h}; } ${put('n')}`,
      () => `let (${y}, ${z}): (Vec<${item.name}>, Vec<${item.name}>) = ${text}.partition(|${x}| ${test(hr)}); ${put(`${y}.len() as u32 * 100 + ${z}.len() as u32`)}`, () => `${text}.for_each(|${x}| b = b.wrapping_mul(3) ^ ${h}); ${put('b')}`,
      () => item.name === 'char' ? `let ${y}: String = ${text}.collect(); ${put(`${y}.len() as u32`)} for ${x} in ${y}.bytes() { n = n.wrapping_mul(3) ^ ${x} as u32; } ${put('n')}` : '',
      () => it.exact ? put(`${text}.len() as u32`) : '', () => `let mut ${y}: Vec<u32> = Vec::new(); ${y}.extend(${text}.map(|${x}| ${h})); ${y}.retain(|${z}| ${z} % 3 != ${rnd(3)}); ${y}.sort(); ${y}.sort_by_key(|${z}| ${z} % 7); for ${z} in ${y}.iter_mut() { *${z} ^= 1; } ${put(`total(${y}.into_iter())`)}`,
      () => `for ${x} in a.iter_mut()${pick(['', '.rev()', `.skip(${rnd(4)})`, `.take(${rnd(9)})`, '.step_by(2)'])} { *${x} = *${x} ^ ${rnd(99)}; } a.iter_mut().zip(v.iter()).for_each(|(${x}, ${y})| *${x} ^= ${y}); ${put('total(a.iter().map(|q| *q as u32 & 0xFF))')}`,
    ])();
  };
  for (let i = 0; i < 7; i++) lines.push('    ' + sink());
  const some = n => Array.from({ length: n }, () => rnd(100)).join(', ');
  return `#[path = "${import.meta.dirname.replace(/tests$/, 'rust32')}/machine.rs"]\nmod machine;\nuse machine::*;\n${types}fn main() {
    let mut a: [u16; 8] = [${some(8)}]; let v: Vec<u16> = vec![${some(1 + rnd(9))}]; let g: [[u16; 3]; 2] = [[${some(3)}], [${some(3)}]];
    let ps = [P { x: ${rnd(99)}, y: ${rnd(99)} }, P { x: 3, y: ${rnd(99)} }, P { x: ${rnd(99)}, y: 1 }]; let s = "${'a quick brown fox'.slice(0, rnd(18))}"; let o: Option<u16> = ${maybe(7) ? `Some(${rnd(99)})` : 'None'};
    let os: [Option<u16>; 3] = [Some(${rnd(99)}), None, Some(${rnd(99)})]; let names = vec![String::from("one"), String::from(s), String::new()]; let k = ${rnd(99)}u32; let mut n = 0u32; let mut m = 0u32; let mut b = 1u32;
${lines.join('\n')}
    store(0xD0FF, n ^ m ^ b);\n    halt();\n}\n`.replaceAll('u16', type);
}
