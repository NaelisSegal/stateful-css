// What a borrow checker has to find, for rust32.mjs. rustc says which of these are right.
export const start = `fn ext() -> u32 { load(0xD000) + 1 }
struct N(u32);
fn mk() -> N { N(ext()) }
fn id<T>(t: T) -> T { t }
fn use_<T>(t: T) {}
`;
export const programs = [
  'fn main() { let mut t: (u32, u32); t.0 = 1; t.1 = 2; use_(t); }',
  'fn f(v: &mut Vec<u32>) -> &mut u32 { if let Some(x) = v.first_mut() { return x; } v.push(1); &mut v[0] } fn main() {}',
  'fn main() { let mut a = 1; let mut p = (&a, 0); a = 2; p.1 = 5; }',
  'fn f(a: &mut u32, b: u32) {} fn main() { let mut a = 1; f(&mut a, a); }',
  'fn main() { let mut x = ext(); match x { 1 if { x = 2; true } => {} _ => {} } }',
  'fn main() { let mut x = ext(); match (x, 1) { (1, _) if { x = 2; true } => {} _ => {} } }',
  'fn main() { let n = mk(); match ext() { 1 if { use_(n); true } => {} _ => {} } }',
  'fn main() { let x; if true { x = 1; } use_(x); }',
  'fn main() { let mut v = [1usize, 2]; let a = v[{ v = [2, 3]; 0 }]; }',
  'fn main() { let mut v = [1usize, 2]; v[v.len() - 1] = v[0]; }',
  'fn main() { let r = { &mk() }; use_(r); }',
  'fn main() { let r = id(&mk()); use_(r); }',
  'fn main() { let r = if ext() == 1 { &mk() } else { &mk() }; use_(r); }',
  'fn main() { let r = match ext() { 1 => &mk(), _ => &mk() }; use_(r); }',
  'fn main() { let r = Some(&mk()); use_(r); }',
  'fn main() { let r = (&mk(), 1); use_(r); }',
  'fn main() { let n = mk(); let _ = n; use_(n); }',
  'fn main() { let x; loop { x = 1; break; } use_(x); }',
  'fn main() { let n = Some(mk()); match n { None => {} Some(_) => {} } use_(n); }',
  'fn main() { let t = (mk(), mk()); use_(t.0); use_(t.1); }',
  'fn main() { let mut t = (mk(), mk()); use_(t.0); t.0 = mk(); use_(t); }',
  "fn f() -> &'static Option<u32> { &Some(3) } fn main() { f(); }",
  "fn f() -> &'static N { &N(3) } fn main() { f(); }",
  "fn f() -> &'static u32 { &(1 + 2) } fn main() { f(); }",
  "fn f() -> &'static (u32, [u32; 2]) { &(1, [2, 3]) } fn main() { f(); }",
  'fn main() { let n = mk(); use_(n); n = mk(); }',
  'fn main() { let mut p = &0; let z = 5; for i in 0..3 { let a = i; if i == 1 { p = &a; } } use_(p); }',
  'fn main() { let n = mk(); n; use_(n); }',
  'fn main() { let n = mk(); use_(n); return; use_(n); }',
  'fn main() { let x; while true { x = 1; break; } use_(x); }',
  'fn f(s: &[u32]) -> &u32 { &s[s.len() - 1] } fn main() {}',
  'fn f(s: &[u32]) -> &u32 { &s[0] } fn main() {}',
  'fn f(s: &[u32], i: usize) -> &u32 { &s[i + 1] } fn main() {}',
  'fn f(s: &[u32], at: usize) -> &[u32] { &s[at..] } fn main() {}',
  'fn f(s: &[u32], at: usize) -> (&[u32], &[u32]) { (&s[..at], &s[at..]) } fn main() {}',
  'fn f(s: &[u32]) -> Option<&u32> { Some(&s[s.len() - 1]) } fn main() {}',
  'fn f(s: &Vec<u32>) -> Option<&u32> { Some(&s[s.len() - 1]) } fn main() {}',
  'fn main() { let mut v = Vec::new(); v.push(3u32); v.last(); }',
  'fn main() { let v = [1u32]; v.last(); }',
  'struct S<T> { a: [T; 3] } impl<T> S<T> { fn len(&self) -> usize { 3 } fn last(&self) -> Option<&T> { if self.len() == 0 { None } else { Some(&self.a[self.len() - 1]) } } } fn main() { let s = S { a: [1u32; 3] }; s.last(); }',
  'fn last<T>(s: &[T]) -> &T { &s[s.len() - 1] } fn main() { last(&[1u32]); }',
  'fn last(s: &[u32]) -> Option<&u32> { if s.len() == 0 { None } else { Some(&s[s.len() - 1]) } } fn main() { last(&[1u32]); }',
  'fn last(s: &[u32]) -> Option<&u32> { if s.len() == 0 { None } else { Some(&s[0]) } } fn main() { last(&[1u32]); }',
  'fn len(s: &[u32]) -> usize { 1 } fn last(s: &[u32]) -> Option<&u32> { if len(s) == 0 { None } else { Some(&s[0]) } } fn main() { last(&[1u32]); }',
  'fn last(s: &[u32]) -> Option<&u32> { if true { None } else { Some(&s[0]) } } fn main() { last(&[1u32]); }',
  "fn f<'a>(a: &'a u32, b: &u32) -> &'a u32 { b } fn main() {}",
  "fn f<'a>(a: &'a u32, b: &u32) -> &'a u32 { a } fn main() { let x = 1; let r; { let y = 2; r = f(&x, &y); } use_(*r); }",
  "fn f<'a>(a: &'a u32, b: &'a u32) -> &'a u32 { a } fn main() { let x = 1; let r; { let y = 2; r = f(&x, &y); } use_(*r); }",
  'fn f(a: &u32) -> &u32 { let x = 1; &x } fn main() {}',
  'fn f() -> &\'static str { "a" } fn main() { let s = f(); use_(s); }',
  "struct S<'a> { t: &'a u32 } fn main() { let s; { let x = 1; s = S { t: &x }; } use_(s.t); }",
  "struct S<'a> { t: &'a u32 } impl<'a> S<'a> { fn get(&self) -> &'a u32 { self.t } } fn main() { let x = 1; let r; { let s = S { t: &x }; r = s.get(); } use_(r); }",
  "struct S<'a> { t: &'a u32 } impl<'a> S<'a> { fn get(&self) -> &u32 { self.t } } fn main() { let x = 1; let r; { let s = S { t: &x }; r = s.get(); } use_(r); }",
  'fn main() { let mut v = Vec::new(); let x = 1; v.push(&x); { let y = 2; v.push(&y); } use_(v.len()); }',
  'fn main() { let mut v = Vec::new(); let x = 1; v.push(&x); { let y = 2; v.push(&y); } }',
  'fn main() { let mut a = 1; let r = &a; a = 2; use_(r); }',
  'fn main() { let mut a = 1; let r = &a; use_(r); a = 2; }',
  'fn main() { let mut a = 1; let r = &mut a; let q = &mut a; *r = 1; *q = 2; }',
  'fn main() { let mut a = 1; let r = &mut a; let q = &mut *r; *q = 1; *r = 2; a = 3; }',
  'fn main() { let mut a = 1; let r = &mut a; let q = &mut *r; *r = 1; *q = 2; }',
  'fn main() { let mut a = (1, 2); let r = &mut a.0; let q = &mut a.1; *r = 1; *q = 2; }',
  'fn main() { let mut a = [1, 2]; let r = &mut a[0]; let q = &mut a[1]; *r = 1; *q = 2; }',
  'fn main() { let x: u32; if ext() == 1 { x = 1; } else { x = 2; } use_(x); }',
  'fn main() { let x: u32; if ext() == 1 { x = 1; } use_(x); }',
  'fn main() { let x; loop { x = 1; if ext() == 1 { break; } } use_(x); }',
  'fn main() { let mut x; loop { x = 1; if ext() == 1 { break; } } use_(x); }',
  'fn main() { let n = mk(); for i in 0..2 { use_(n); } }',
  'fn main() { let mut n = mk(); for i in 0..2 { use_(n); n = mk(); } }',
  'fn main() { let n = mk(); if ext() == 1 { use_(n); } else { use_(n); } }',
  'fn main() { let n = mk(); if ext() == 1 { use_(n); } use_(n); }',
  'fn main() { let n = mk(); if ext() == 1 { use_(n); return; } use_(n); }',
  'fn main() { let n = mk(); let r = &n; use_(n); use_(r); }',
  'fn main() { let n = mk(); let r = &n; use_(r); use_(n); }',
  'struct L { next: Option<Box<L>>, v: u32 } fn last(l: &mut L) -> &mut L { let mut at = l; while at.next.is_some() { at = at.next.as_mut().unwrap(); } at } fn main() {}',
  'struct L { next: Option<Box<L>>, v: u32 } fn sum(l: &L) -> u32 { let mut at = l; let mut n = 0; loop { n += at.v; match &at.next { Some(x) => at = x, None => break } } n } fn main() {}',
  "fn pick<'a, 'b>(a: &'a u32, b: &'b u32) -> &'a u32 { if ext() == 1 { a } else { b } } fn main() {}",
  'fn f<T>(v: &mut Vec<T>, t: T) { v.push(t); } fn main() { let mut v = Vec::new(); { let x = 1; f(&mut v, &x); } use_(v.len()); }',
  'fn f<T>(v: &mut Vec<T>, t: T) { v.push(t); } fn main() { let x = 1; let mut v = Vec::new(); f(&mut v, &x); use_(v.len()); }',
  "fn f<'a>(v: &mut Vec<&'a u32>, t: &'a u32) { v.push(t); } fn main() { let x = 1; let mut v = Vec::new(); f(&mut v, &x); use_(v.len()); }",
  'fn f(v: &mut Vec<&u32>, t: &u32) { v.push(t); } fn main() { }',
  'fn main() { let mut s = "a"; { let t = String::from("b"); s = t.as_str(); } use_(s); }',
  'fn main() { let t = String::from("b"); let s = t.as_str(); let u = t; use_(s); }',
  'fn main() { let mut a = [1, 2, 3]; for x in &a { a[0] = 2; } }',
  'fn main() { let mut v = Vec::new(); v.push(1); for x in &v { v.push(2); } }',
  'fn main() { let mut v = Vec::new(); v.push(1); for x in &mut v { *x = 2; } v.push(3); }',
  'fn f(a: &mut u32) -> &mut u32 { a } fn main() { let mut x = 1; let r = f(&mut x); x = 2; *r = 3; }',
  'fn f(a: &mut u32) -> &mut u32 { a } fn main() { let mut x = 1; *f(&mut x) = 3; x = 2; }',
  'struct P { a: N, b: N } fn main() { let p = P { a: mk(), b: mk() }; use_(p.a); use_(p.b); }',
  'struct P { a: N, b: N } fn main() { let p = P { a: mk(), b: mk() }; use_(p.a); use_(p); }',
  'struct P { a: N, b: N } fn main() { let p = P { a: mk(), b: mk() }; let r = &p; use_(r.a); }',
  'fn main() { let x = Some(mk()); if let Some(n) = x { use_(n); } use_(x); }',
  'fn main() { let x = Some(mk()); if let Some(n) = &x { use_(n); } use_(x); }',
  'fn main() { let x = Box::new(mk()); let n = *x; use_(n); }',
  'fn main() { let x = Box::new(mk()); let n = *x; use_(x); }',
  'fn f(a: &mut Option<N>) -> N { a.take().unwrap() } fn main() { let mut o = Some(mk()); use_(f(&mut o)); use_(o); }',
  'fn f(a: &mut Option<N>) -> N { a.unwrap() } fn main() { }',
  "fn main() { let a = 1; let r: &'static u32 = &a; use_(r); }",
  "fn main() { let r: &'static u32 = &1; use_(r); }",
  'fn main() { let x = 5; let f: &u32; f = &x; use_(f); let y; y = f; use_(*y); }',
  'fn main() { let mut x = 5; let y = &x; let z = y; x = 6; use_(z); }',
  'fn main() { let mut a = [0u32; 4]; let (l, r) = a.split_at(2); a[0] = 1; use_(r); }',
  "struct M<'a> { t: &'a mut u32 } impl<'a> M<'a> { fn at(&mut self) -> &mut u32 { self.t } } fn main() {}",
  "struct M<'a> { t: &'a mut u32 } fn at<'a>(m: &'a mut M) -> &'a mut u32 { if ext() == 1 { return m.t; } m.t } fn main() {}",
  "struct P { a: N, c: u32 } fn f<'a>() -> &'a u32 { let mut v2 = &P { a: mk(), c: ext() }; &v2.c } fn main() {}",
  "struct P { a: N, c: u32 } fn f<'a>() -> &'a u32 { let v2 = &mk(); &v2.0 } fn main() {}",
  "fn f<'a>() -> &'a N { let v2 = &mk(); v2 } fn main() {}",
  "fn f<'a>() -> &'a u32 { &5 } fn main() {}",
  'fn main() { let mut x = 1; let r = &mut x; { let o: Option<&mut u32> = Some(r); } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let o = Some(r); } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let o: (&mut u32, u32) = (r, 1); } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let o: [&mut u32; 1] = [r]; } *r = 2; }',
  'struct G<T> { t: T } fn main() { let mut x = 1; let r = &mut x; { let o: G<&mut u32> = G { t: r }; } *r = 2; }',
  'struct G<T> { t: T } fn main() { let mut x = 1; let r = &mut x; { let o = G { t: r }; } *r = 2; }',
  "enum E<'a> { A(&'a mut u32) } fn main() { let mut x = 1; let r = &mut x; { let o = E::A(r); } *r = 2; }",
  "struct G<'a>(&'a mut u32); fn main() { let mut x = 1; let r = &mut x; { let o = G(r); } *r = 2; }",
  'fn f(o: Option<&mut u32>) {} fn main() { let mut x = 1; let r = &mut x; f(Some(r)); *r = 2; }',
  'struct G<T>(T); fn main() { let mut x = 1; let r = &mut x; { let o: G<&mut u32> = G(r); } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let o: Option<&mut u32>; o = Some(r); } *r = 2; }',
  "struct M<'a> { t: &'a mut u32 } fn main() { let mut x = 1; let r = &mut x; { let o = M { t: r }; } *r = 2; }",
  "fn f<'a>(r: &'a mut u32) -> Option<&'a mut u32> { if ext() == 1 { return Some(r); } *r = 1; None } fn main() { }",
  'fn main() { let mut x = 1; let r = &mut x; { let q = { r }; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let q: &mut u32 = { r }; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let q: &mut u32 = if ext() == 1 { r } else { r }; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let q: &mut u32 = match ext() { 1 => r, _ => r }; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let q: &u32 = r; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let (a, b): (&mut u32, u32) = (r, 1); } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let a = [&mut 5, r]; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let a = loop { break r; }; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let a: &mut u32 = loop { break r; }; } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let mut v = Vec::new(); v.push(r); } *r = 2; }',
  'fn main() { let mut x = 1; let r = &mut x; { let mut v: Vec<&mut u32> = Vec::new(); v.push(r); } *r = 2; }',
  'fn f<T>(t: T) {} fn main() { let mut x = 1; let r = &mut x; { f(r); } *r = 2; }',
  'fn f<T>(t: &mut T) {} fn main() { let mut x = 1; let r = &mut x; { f(r); } *r = 2; }',
  'fn main() { loop { let v: &mut [u32] = &mut [1, 2]; use_(v); if ext() == 1 { break; } } }',
  'fn main() { if ext() == 1 { let v: &mut [u32] = &mut [1, 2]; use_(&v); } }',
  'fn main() { match ext() { 1 => { let v: &mut [u32] = &mut [1, 2]; use_(&v); } _ => {} } }',
  'fn main() { let v: &mut [u32] = &mut [1, 2]; use_(&v); }',
  'fn main() { match Some(1) { Some(a) => {} None => { let v: &mut [u32; 2] = &mut [1, 2]; use_(&v); } } }',
  'fn main() { match Some(1) { Some(a) => {} None => { let v: &mut [u32] = &mut [1, 2]; use_(&v); } } }',
  'fn main() { let a = [1u32]; let v: &[u32] = if ext() == 1 { &a } else { &a[..] }; let w: &[u32] = match ext() { 1 => &[1], _ => &[1, 2] }; let x: &[u32] = loop { break &a; }; use_(v); }',
  'fn f(v1: &u32) { match Some(1) { Some(v3) => { } None => { if ext() == 1 { let mut v4: &mut [u32] = &mut [1, 2]; use_(&v4); } } } use_(&v1); } fn main() {}',
  'fn f() { let mut v1: &N; v1 = if ext() == 1 { &mk() } else { &mk() } } fn main() {}',
  'fn f() { *if ext() == 1 { &mut 5 } else { &mut 7 } += 1; } fn main() {}',
  'fn f(v0: &mut u32) { let mut v = [&1]; v[0] = peek(v0); } fn peek(a: &mut u32) -> &u32 { a } fn main() {}',
  "fn f<'a>(v0: &'a mut u32, v1: &mut [&'a u32]) { v1[0] = peek(v0); } fn peek(a: &mut u32) -> &u32 { a } fn main() {}",
  "fn f<'a>(v0: &'a u32, v1: &mut Vec<&'a u32>) { v1[0] = same(v0); } fn same<T>(a: T) -> T { a } fn main() {}",
  "fn f<'a>(v0: &'a mut N) -> Option<&'a mut u32> { Some(if ext() == 1 { &mut v0.0 } else { &mut v0.0 }) } fn main() {}",
  'fn f(mut v0: (u32, u32)) -> u32 { let v2 = &mut v0; let v3 = if ext() == 1 { &mut v0.0 } else { &mut v2.0 }; v0.0 } fn main() {}',
  'fn f(mut v0: (u32, u32)) -> u32 { let v2 = &mut v0; let v3 = if ext() == 1 { &mut v0.0 } else { &mut v2.0 }; *v3 = 1; v0.0 } fn main() {}',
  'fn f(mut a: [u32; 4], i: usize) { a.fill(a[i % a.len()]); } fn main() {}',
  'fn f(mut v: Vec<u32>) { v.push(v[v.len() - 1]); } fn main() {}',
  'fn f(a: &mut [u32], i: usize) { a.fill(a[i % a.len()]); } fn main() {}',
  "struct M<'a> { t: &'a mut u32 } fn f(mut v0: (u32, N)) -> N { let mut v2 = &mut v0; let mut v2 = M { t: if ext() == 1 { &mut v0.0 } else { &mut v2.0 } }; v0.1 } fn main() {}",
  "struct M<'a> { t: &'a mut u32 } fn f(mut v0: (u32, N)) -> N { let mut v2 = &mut v0; let mut v3 = M { t: if ext() == 1 { &mut v0.0 } else { &mut v2.0 } }; v0.1 } fn main() {}",
  "struct M<'a> { t: &'a mut u32 } fn f(mut v0: (u32, u32)) -> u32 { let v2 = &mut v0; let v3 = M { t: if ext() == 1 { &mut v0.0 } else { &mut v2.0 } }; v0.1 } fn main() {}",
  "enum E<'a> { A(&'a u32), B } fn f<'a>(e: &E<'a>) -> &'a u32 { match e { E::A(x) => x, E::B => &0 } } fn main() { let x = 1; let r; { let e = E::A(&x); r = f(&e); } use_(r); }",
  "enum E<'a> { A(&'a u32), B } fn f<'a>(e: &'a E) -> &'a u32 { match e { E::A(x) => x, E::B => &0 } } fn main() { let x = 1; let r; { let e = E::A(&x); r = f(&e); } use_(r); }",
  "struct S<'a, 'b> { a: &'a u32, b: &'b u32 } fn f<'a, 'b>(s: S<'a, 'b>) -> &'a u32 { s.b } fn main() { }",
  "struct S<'a> { a: &'a mut Vec<u32> } impl<'a> S<'a> { fn add(&mut self, n: u32) { self.a.push(n); } fn len(&self) -> usize { self.a.len() } } fn main() { let mut v = Vec::new(); { let mut s = S { a: &mut v }; s.add(1); s.add(s.len() as u32); } v.push(2); }",
  "struct S<'a> { a: &'a mut Vec<u32> } impl<'a> S<'a> { fn add(&mut self, n: u32) { self.a.push(n); } } fn main() { let mut v = Vec::new(); let mut s = S { a: &mut v }; s.add(1); v.push(2); s.add(3); }",
  'fn f(o: Option<&u32>) -> Option<u32> { let x = o?; Some(*x) } fn main() { let a = 1; use_(f(Some(&a))); }',
  "fn f<'a>(o: Option<&'a u32>) -> Option<&'a u32> { let x = o?; Some(x) } fn main() { let r; { let a = 1; r = f(Some(&a)); } use_(r); }",
  "fn f<'a>(o: Result<u32, &'a u32>, b: &u32) -> Result<u32, &'a u32> { let x = o?; if x == 1 { return Err(b); } Ok(x) } fn main() { }",
  "fn f<'a>(o: Result<u32, &'a u32>) -> Result<u32, &'static u32> { let x = o?; Ok(x) } fn main() { }",
  'struct L { v: u32, next: Option<Box<L>> } fn push(l: &mut L, v: u32) { let mut at = l; loop { match &mut at.next { Some(n) => at = n, None => break } } at.next = Some(Box::new(L { v, next: None })); } fn main() {}',
  'struct L { v: u32, next: Option<Box<L>> } fn sum(l: &L) -> u32 { let mut at = Some(l); let mut n = 0; while let Some(x) = at { n += x.v; at = match &x.next { Some(y) => Some(y), None => None }; } n } fn main() {}',
  'fn swap<T>(a: &mut T, b: &mut T) {} fn main() { let mut x = 1; let mut y = 2; swap(&mut x, &mut y); swap(&mut x, &mut x); }',
  'fn swap<T>(a: &mut T, b: &mut T) {} fn main() { let mut x = [1, 2]; let (a, b) = (&mut x[0], 3); *a = b; swap(a, &mut 4); use_(x); }',
  'trait T { fn get(&self) -> &u32; fn set(&mut self, n: u32); } impl T for N { fn get(&self) -> &u32 { &self.0 } fn set(&mut self, n: u32) { self.0 = n; } } fn main() { let mut n = mk(); let r = n.get(); n.set(2); use_(r); }',
  'trait T { fn get(&self) -> &u32; fn set(&mut self, n: u32); } impl T for N { fn get(&self) -> &u32 { &self.0 } fn set(&mut self, n: u32) { self.0 = n; } } fn f<A: T>(a: &mut A) -> u32 { let x = *a.get(); a.set(x + 1); *a.get() } fn main() { use_(f(&mut mk())); }',
  "trait T { fn get(&self) -> &u32; } struct R<'a> { r: &'a u32 } impl<'a> T for R<'a> { fn get(&self) -> &u32 { self.r } } fn main() { let x = 1; let s; { let r = R { r: &x }; s = r.get(); } use_(s); }",
  'struct P { a: N, b: N } fn main() { let p = P { a: mk(), b: mk() }; let q = P { a: mk(), ..p }; use_(p.a); use_(q); }',
  'struct P { a: N, b: N } fn main() { let p = P { a: mk(), b: mk() }; let q = P { a: mk(), ..p }; use_(p.b); use_(q); }',
  "fn main() { let r; 'a: { let x = 1; if ext() == 1 { r = 1; break 'a; } r = 2; } use_(r); }",
  "fn main() { let r = 'a: { let x = 1; if ext() == 1 { break 'a &x; } &2 }; use_(r); }",
  "fn main() { let x = 1; let r = 'a: { if ext() == 1 { break 'a &x; } &2 }; use_(r); }",
  'fn main() { let mut v = Vec::new(); v.push(mk()); let a = &v[0]; let b = &v[1]; use_(a); use_(b); v.push(mk()); }',
  'fn main() { let mut v = Vec::new(); v.push(mk()); let a = &mut v[0]; v.push(mk()); a.0 = 1; }',
  'fn main() { let mut v = Vec::new(); v.push(mk()); let a = v[0]; }',
  'fn main() { let mut v = Vec::new(); v.push(String::from("a")); for s in &v { use_(s); } for s in v { use_(s); } }',
  'fn main() { let mut v = Vec::new(); v.push(String::from("a")); for s in v { use_(s); } use_(v); }',
  'fn main() { let a = [mk(), mk()]; for n in a { use_(n); } use_(a); }',
  'fn f(s: &mut String) -> &str { s.push_str("a"); s.as_str() } fn main() { let mut s = String::new(); let t = f(&mut s); s.push_str("b"); use_(t); }',
  'fn f<\'a>(a: &\'a str, b: &\'a str) -> &\'a str { if a.len() > b.len() { a } else { b } } fn main() { let r; { let s = String::from("ab"); r = f("a", &s); } use_(r); }',
  "const C: [u32; 2] = [1, 2]; fn f() -> &'static u32 { &C[0] } fn main() { use_(f()); }",
  'const C: &str = "ab"; fn f() -> &\'static str { C } fn main() { use_(f()); }',
  'fn main() { let mut a = [0u32; 4]; let i = 1; let r = &mut a[i]; *r = 1; a[i] = 2; let q = &a; use_(q[0]); }',
  'fn main() { let mut x = 1; let mut f = &mut x; let g = &mut f; **g = 2; *f = 3; x = 4; }',
  'fn main() { let mut x = 1; let mut f = &mut x; let g = &mut f; *f = 3; **g = 2; }',
  'fn main() { let mut x = 1; let mut y = 2; let mut f = &mut x; let g = &mut f; *g = &mut y; *f = 3; x = 4; y = 5; }',
  'fn main() { let mut x = 1; let mut f = &mut x; { let mut y = 2; let g = &mut f; *g = &mut y; } *f = 3; }',
  "fn f<'a>(a: &mut &'a u32, b: &'a u32) { *a = b; } fn main() { let x = 1; let mut r = &x; { let y = 2; f(&mut r, &y); } use_(r); }",
  "fn f<'a>(a: &mut &'a u32, b: &'a u32) { *a = b; } fn main() { let x = 1; let mut r = &x; { let y = 2; f(&mut r, &y); } r = &x; use_(r); }",
  'fn f(a: &mut &u32, b: &u32) { *a = b; } fn main() {}',
  'fn f(p: (&u32, &u32)) -> u32 { let (a, b) = p; *a + *b } fn main() {}',
  'fn main() { let n = mk(); let m = match ext() { 1 => n, 2 => mk(), _ => return }; use_(n); }',
  'fn main() { let n = mk(); let m = match ext() { 1 => { use_(n); return; } _ => mk() }; use_(n); }',
  'fn main() { let o = Some(mk()); let n = match o { Some(n) if n.0 == 1 => n, _ => mk() }; use_(n); }',
  'fn main() { let o = Some(mk()); let n = match o { Some(n) if n.0 == 1 => n, _ => mk() }; use_(o); }',
  'fn main() { let mut x; let y; if ext() == 1 { x = 1; y = 2; } else { return; } x += 1; use_(x + y); }',
  'fn main() { let x: u32; let r = &x; }',
  'fn main() { let x; let y = { x = 1; 2 }; use_(x + y); }',
  'fn main() { let x: u32; for i in 0..2 { x = i; } }',
  'fn main() { let x; while ext() == 1 { x = 1; use_(x); break; } }',
  'fn main() { let x: N; if ext() == 1 { x = mk(); use_(x); } else { x = mk(); } }',
  'fn f() -> &u32 { &1 } fn main() {}',
  'struct S { a: &u32 } fn main() {}',
  "fn f<'a>(x: &'b u32) {} fn main() {}",
  "struct S<'a> { t: u32 } fn main() {}",
  "fn f<'a, 'a>(x: &'a u32) {} fn main() {}",
  'fn f(a: &u32, b: &u32) -> &u32 { a } fn main() {}',
  "struct S<'a> { t: &'a u32 } fn f(s: S<'static>) {} fn main() { let x = 1; f(S { t: &x }); }",
  "struct S<'a> { t: &'a u32 } fn f(s: S<'static>) {} fn main() { f(S { t: &1 }); }",
  "struct S<'a> { t: &'a u32 } impl S<'static> { fn f(&self) {} } fn main() { S { t: &1 }.f(); }",
  "struct S<'a> { t: &'a u32 } impl S<'_> { fn f(&self) -> u32 { *self.t } } fn main() { let x = 1; use_(S { t: &x }.f()); }",
  "struct S<'a> { t: &'a u32 } fn f(s: &S) -> u32 { *s.t } fn g(s: S<'_>) -> S<'_> { s } fn main() { let x = 1; let s; { let q = S { t: &x }; s = g(q); } use_(f(&s)); }",
  "struct W<'a> { v: Vec<&'a u32> } impl<'a> W<'a> { fn add(&mut self, a: &'a u32) -> &mut Self { self.v.push(a); self } } fn main() { let a = 1; let mut w = W { v: Vec::new() }; w.add(&a).add(&2); { let b = 1; w.add(&b); } use_(w.v.len()); }",
  'fn main() { let mut x = mk(); let y = Box::new(&mut x); (**y).0 = 1; use_(y); use_(x); }',
  'fn main() { let mut b = Box::new(mk()); let r = &mut b.0; *r = 1; let c = b; use_(c); }',
  'fn main() { let mut b = Box::new(mk()); let r = &mut b.0; let c = b; *r = 1; }',
  'fn main() { let mut b = Box::new((mk(), mk())); let a = b.0; b.0 = mk(); use_(b); use_(a); }',
  'fn main() { let mut b = Box::new((mk(), mk())); let a = b.0; use_(b); use_(a); }',
  'fn main() { let mut v = Vec::new(); v.push(mk()); for s in v { use_(s); } }',
  'fn main() { let mut v = Vec::new(); v.push(mk()); for s in &v { use_(s); } }',
  'fn main() { let a = [mk(), mk()]; for n in a { use_(n); } }',
  'fn main() { let a = [mk(), mk()]; for n in a { let m = n; } }',
  'fn main() { let mut o = Some(mk()); while let Some(n) = o.take() { use_(n); } }',
  'fn main() { let mut v = Vec::new(); v.push(mk()); while let Some(n) = v.pop() { if n.0 == 1 { v.push(n); } else { use_(n); } } }',
  'fn main() { let mut p = None; for i in 0..3 { if let Some(q) = p { use_(q); } p = Some(&i); } }',
  'fn main() { let mut p = None; for i in 0..3 { if let Some(q) = p { use_(q); } let j = i; p = Some(j); } }',
  'fn main() { let a = [1, 2]; let mut p = &0; for x in &a { p = x; } use_(p); }',
  'fn main() { let mut a = [1, 2, 3]; for x in a.iter_mut() { *x += 1; } for x in &a { use_(x); } }',
];
// These are right, and the compiler says it can't do them, or is too strict.
export const later = [
  "fn f() -> &'static mut [u32; 0] { &mut [] } fn main() { f(); }",
  "fn pick<'a, 'b: 'a>(a: &'a u32, b: &'b u32) -> &'a u32 { if ext() == 1 { a } else { b } } fn main() {}",
  'fn main() { let mut a = [0u32; 4]; let (l, r) = a.split_at_mut(2); l[0] = 1; r[0] = 2; use_(a[0]); }',
  "struct G<'a, T> { t: T, u: &'a mut u32 } fn main() { let mut x = 1; let r = &mut x; { let o = G { t: 1, u: r }; } *r = 2; }",
  "struct S<'a, 'b> { a: &'a u32, b: &'b u32 } fn f<'a, 'b>(s: S<'a, 'b>) -> &'a u32 { s.a } fn main() { let x = 1; let r; { let y = 2; r = f(S { a: &x, b: &y }); } use_(r); }",
  'struct L { v: u32, next: Option<Box<L>> } fn push(l: &mut L, v: u32) { let mut at = l; while let Some(ref mut n) = at.next { at = n; } at.next = Some(Box::new(L { v, next: None })); } fn main() {}',
  'fn f((a, b): (&u32, &mut u32)) { *b = *a; } fn main() { let x = 1; let mut y = 2; f((&x, &mut y)); f((&y, &mut 1)); }',
];

// Random small functions that move, borrow and give back things. Their types are right, so all
// that can be wrong with them is what a borrow checker finds.
export const helpers = `struct N(u32);
struct P { a: N, b: N, c: u32 }
struct S<'a> { t: &'a u32, n: u32 }
struct M<'a> { t: &'a mut u32 }
impl<'a> S<'a> {
    fn get(&self) -> &'a u32 { self.t }
    fn low(&self) -> &u32 { &self.n }
    fn put(&mut self, t: &'a u32) { self.t = t; }
}
impl<'a> M<'a> {
    fn at(&mut self) -> &mut u32 { self.t }
    fn out(self) -> &'a mut u32 { self.t }
}
impl P {
    fn one(&self) -> &N { &self.a }
    fn two(&mut self) -> &mut N { &mut self.b }
    fn low(&mut self) -> &mut u32 { &mut self.c }
    fn take(self) -> N { self.a }
}
fn c() -> bool { load(0xD000) == 1 }
fn word() -> u32 { load(0xD001) }
fn new() -> N { N(word()) }
fn pair() -> P { P { a: new(), b: new(), c: 1 } }
fn maybe() -> Option<N> { if c() { Some(new()) } else { None } }
fn none() -> Option<N> { None }
fn no<'a>() -> Option<&'a u32> { None }
fn eat<T>(t: T) {}
fn same<T>(t: T) -> T { t }
fn first<'a>(a: &'a u32, b: &u32) -> &'a u32 { a }
fn both<'a>(a: &'a u32, b: &'a u32) -> &'a u32 { if c() { a } else { b } }
fn change(a: &mut u32) -> &mut u32 { a }
fn peek(a: &mut u32) -> &u32 { a }
fn keep<'a>(v: &mut Vec<&'a u32>, a: &'a u32) { v.push(a); }
fn hold<'a>(a: &'a u32) -> S<'a> { S { t: a, n: 2 } }
fn grab(a: &mut u32) -> M { M { t: a } }
fn cut(a: &[u32]) -> &[u32] { &a[1..] }
fn cutm(a: &mut [u32]) -> &mut [u32] { &mut a[1..] }
fn some<'a>(a: Option<&'a u32>, b: &'a u32) -> &'a u32 { match a { Some(x) => x, None => b } }
fn fill(a: &mut Option<N>) -> &mut N { if let None = a { *a = Some(new()); } a.as_mut().unwrap() }
struct G<T> { t: T, n: u32 }
impl<T> G<T> {
    fn of(t: T) -> G<T> { G { t, n: 1 } }
    fn get(&self) -> &T { &self.t }
    fn set(&mut self, t: T) -> &mut u32 { self.t = t; &mut self.n }
    fn out(self) -> T { self.t }
}
fn within(a: &N) -> &u32 { &a.0 }
fn inner(a: &mut N) -> &mut u32 { &mut a.0 }
fn run_Fn<F: Fn()>(f: F) { f(); f(); }
fn run_FnMut<F: FnMut()>(mut f: F) { f(); f(); }
fn run_FnOnce<F: FnOnce()>(f: F) { f(); }
`;
const texts = { u: 'u32', N: 'N', P: 'P', r: '&u32', m: '&mut u32', S: 'S', M: 'M', O: 'Option<N>', Q: 'Option<&u32>', R: '&P', X: '&mut P', V: 'Vec<u32>', W: 'Vec<&u32>', n: '&N', T: '(N, u32)', U: '(&u32, &u32)', A: '[u32; 3]', B: 'Box<N>', L: '&[u32]', K: '&mut [u32]', D: 'Vec<N>', F: '&mut Option<N>', G: 'G<&u32>', H: 'G<N>', J: 'Box<&u32>', E: '[N; 2]', Z: '&str', Y: 'String' };
export function borrows(seed, closures, iterators) {
  let s = Math.imul(seed, 2654435761) >>> 0;
  const rnd = n => { s = Math.imul(s ^ s >>> 15, 2246822519) + 0x9E3779B9 >>> 0; const t = Math.imul(s ^ s >>> 13, 3266489917) >>> 0; return ((t ^ t >>> 16) >>> 0) % n; };
  const pick = list => list[rnd(list.length)], often = n => rnd(100) < n;
  let vars = [], count = 0, loops = [], result = null;
  const all = () => Object.keys(texts);
  const have = (t, can = () => true) => vars.filter(v => v.t === t && can(v));
  const named = (t, d) => have(t).length && (d <= 0 || often(75)) ? pick(have(t)).name : null;
  // a place that has a type, as [text, can it be changed]
  function place(t) {
    const from = [];
    for (const v of vars) {
      if (v.t === t) from.push(v.name);
      if (t === 'u') { if (v.t === 'P' || v.t === 'R' || v.t === 'X') from.push(v.name + '.c'); if (v.t === 'r' || v.t === 'm') from.push('*' + v.name); if (v.t === 'N' || v.t === 'n') from.push(v.name + '.0'); if (v.t === 'S') from.push(v.name + '.n', `*${v.name}.t`); if (v.t === 'M') from.push(`*${v.name}.t`); if (v.t === 'V') from.push(v.name + '[0]', v.name + '[word() as usize]', v.name + `[${v.name}.len() - 1]`, v.name + `[${vars[0].t === 'u' ? vars[0].name : '1'} as usize]`); if (v.t === 'T') from.push(v.name + '.1'); if (v.t === 'U') from.push(`*${v.name}.0`); if (v.t === 'A' || v.t === 'L' || v.t === 'K') from.push(v.name + '[0]', v.name + '[word() as usize]'); if (v.t === 'B') from.push(v.name + '.0'); if (v.t === 'D' || v.t === 'E') from.push(v.name + '[0].0'); if (v.t === 'G' || v.t === 'H') from.push(v.name + '.n'); if (v.t === 'J') from.push('**' + v.name); }
      if (t === 'N') { if (v.t === 'P' || v.t === 'X' || v.t === 'R') from.push(v.name + '.a', v.name + '.b'); if (v.t === 'T') from.push(v.name + '.0'); if (v.t === 'B') from.push('*' + v.name); if (v.t === 'D' || v.t === 'E') from.push(v.name + '[1]', v.name + '[word() as usize]'); if (v.t === 'H') from.push(v.name + '.t'); }
      if (t === 'O' && v.t === 'F') from.push('*' + v.name);
      if (t === 'r') { if (v.t === 'S') from.push(v.name + '.t'); if (v.t === 'U') from.push(v.name + '.0', v.name + '.1'); if (v.t === 'W') from.push(v.name + '[0]'); if (v.t === 'G') from.push(v.name + '.t'); if (v.t === 'J') from.push('*' + v.name); }
      if (t === 'P' && (v.t === 'X' || v.t === 'R')) from.push('*' + v.name);
    }
    return from.length ? pick(from) : null;
  }
  const ref = (t, d, change) => { const p = place(t); return p ? (change ? '&mut ' : '&') + p : (change ? '&mut ' : '&') + value(t, d - 1); };
  function value(t, d) {
    if (t === 'I') return '[4u32].iter()';
    const old = named(t, d); if (old && (d <= 0 || often(45))) return old;
    if (d > 0 && often(7)) return `if c() { ${value(t, d - 1)} } else { ${value(t, d - 1)} }`;
    if (d > 0 && often(4)) return `same(${value(t, d - 1)})`;
    switch (t) {
      case 'u': return pick([() => String(rnd(9)), () => place('u') ?? 'word()', () => d > 0 ? `*${value('r', 0)}` : '5', () => d > 0 && have('V').length ? pick(have('V')).name + '.len() as u32' : 'word()'])();
      case 'N': return pick([() => 'new()', () => place('N') ?? 'new()', () => d > 0 && have('P').length ? pick(have('P')).name + '.take()' : 'new()'])();
      case 'P': return pick(['pair()', `P { a: ${value('N', d - 1)}, b: new(), c: ${value('u', 0)} }`]);
      case 'r': return pick([() => ref('u', d), () => ref('u', d), () => ref('u', d), () => d > 0 ? `first(${value('r', d - 1)}, ${value('r', d - 1)})` : ref('u', 0), () => d > 0 ? `both(${value('r', d - 1)}, ${value('r', d - 1)})` : ref('u', 0), () => d > 0 ? `peek(${value('m', d - 1)})` : ref('u', 0),
        () => have('S').length ? pick(have('S')).name + pick(['.get()', '.low()', '.t']) : ref('u', 0), () => have('G').length ? pick(have('G')).name + pick(['.t', '.out()']) : ref('u', 0), () => have('G').length ? `*${pick(have('G')).name}.get()` : ref('u', 0), () => have('Q').length && d > 0 ? `some(${pick(have('Q')).name}, ${value('r', d - 1)})` : ref('u', 0), () => have('N').length ? `within(&${pick(have('N')).name})` : ref('u', 0), () => have('m').length ? `&*${pick(have('m')).name}` : ref('u', 0)])();
      case 'm': return pick([() => ref('u', d, true), () => ref('u', d, true), () => d > 0 ? `change(${value('m', d - 1)})` : ref('u', 0, true), () => have('F').length ? `inner(fill(${pick(have('F')).name}))` : ref('u', 0, true), () => have('G').length ? `${pick(have('G')).name}.set(${value('r', 0)})` : ref('u', 0, true), () => have('M').length ? pick(have('M')).name + pick(['.at()', '.out()', '.t']) : ref('u', 0, true), () => have('P').length || have('X').length ? pick([...have('P'), ...have('X')]).name + '.low()' : ref('u', 0, true), () => have('m').length ? `&mut *${pick(have('m')).name}` : ref('u', 0, true)])();
      case 'S': return pick([() => `S { t: ${value('r', d - 1)}, n: ${value('u', 0)} }`, () => `hold(${value('r', d - 1)})`])();
      case 'M': return pick([() => `M { t: ${value('m', d - 1)} }`, () => `grab(${value('m', d - 1)})`])();
      case 'O': return pick([() => 'maybe()', () => 'none()', () => `Some(${value('N', d - 1)})`, () => have('O').length ? pick(have('O')).name + '.take()' : 'maybe()'])();
      case 'Q': return pick([() => 'no()', () => `Some(${value('r', d - 1)})`, () => have('V').length ? pick(have('V')).name + pick(['.first()', '.last()', '.get(1)']) : `Some(${value('r', d - 1)})`])();
      case 'R': return ref('P', d);
      case 'X': return ref('P', d, true);
      case 'n': return pick([() => ref('N', d), () => have('P').length ? pick(have('P')).name + '.one()' : ref('N', d)])();
      case 'V': return 'Vec::new()';
      case 'W': return 'Vec::new()';
      case 'A': return pick(['[1, 2, 3]', '[word(); 3]', `[${value('u', 0)}, 1, 2]`]);
      case 'B': return `Box::new(${value('N', d - 1)})`;
      case 'J': return `Box::new(${value('r', d - 1)})`;
      case 'L': return pick([() => have('A').length ? `&${pick(have('A')).name}` + pick(['', '[1..]', '[..]']) : '&[1, 2]', () => have('V').length ? `&${pick(have('V')).name}` + pick(['', '[1..]']) : '&[1, 2]', () => d > 0 ? `cut(${value('L', d - 1)})` : '&[3]'])();
      case 'K': return pick([() => have('A').length ? `&mut ${pick(have('A')).name}` + pick(['', '[1..]', '[..]']) : '&mut [1, 2]', () => have('V').length ? `&mut ${pick(have('V')).name}` + pick(['', '[1..]']) : '&mut [1, 2]', () => d > 0 ? `cutm(${value('K', d - 1)})` : '&mut [3]'])();
      case 'D': return 'Vec::new()';
      case 'E': return `[${value('N', d - 1)}, new()]`;
      case 'F': return pick([() => ref('O', d, true), () => ref('O', d, true)])();
      case 'G': return pick([() => `G { t: ${value('r', d - 1)}, n: 1 }`, () => `G::of(${value('r', d - 1)})`])();
      case 'H': return pick([() => `G { t: ${value('N', d - 1)}, n: 1 }`, () => `G::of(${value('N', d - 1)})`])();
      case 'Z': return pick([() => '"ab"', () => have('Y').length ? pick(have('Y')).name + '.as_str()' : '"c"', () => have('Y').length ? '&' + pick(have('Y')).name : '"d"'])();
      case 'Y': return 'String::from("x")';
      case 'T': return `(${value('N', d - 1)}, ${value('u', 0)})`;
      case 'U': return `(${value('r', d - 1)}, ${value('r', d - 1)})`;
    }
  }
  const usual = ['u', 'u', 'N', 'N', 'P', 'r', 'r', 'r', 'r', 'm', 'm', 'm', 'S', 'M', 'O', 'Q', 'R', 'X', 'n', 'V', 'W', 'T', 'U', ...(seed & 1 ? ['A', 'A', 'B', 'L', 'K', 'D', 'F', 'G', 'H', 'J', 'E', 'Z', 'Y'] : [])];
  const add = (t, name) => { vars.push({ t, name }); return name; };
  const fresh = () => often(8) && vars.length ? pick(vars).name : 'v' + count++;
  function some(n, depth) { const before = vars; vars = [...vars]; let t = ''; for (let i = 0; i < n; i++) t += statement(depth) + ' '; vars = before; return t; }
  // a closure, which is called and passed on
  function closure(depth) {
    const old = { vars, loops, result }, name = 'v' + count++, takes = pick(['', '', 'u', 'r', 'm']), x = 'v' + count++, gives = pick(['', '', 'u', 'N', 'r']);
    loops = []; result = null; if (takes) vars = [...vars, { t: takes, name: x }];
    const inside = gives && often(50) ? value(gives, 2) : `{ ${some(1 + rnd(2), depth - 1).replaceAll('return;', 'return RETURN;')}${gives ? value(gives, 1) : ''} }`.replaceAll('return RETURN;', gives ? 'eat(1);' : 'return;');
    ({ vars, loops, result } = old); const call = () => `${name}(${takes ? value(takes, 1) : ''})`, sort = pick(['Fn', 'FnMut', 'FnMut', 'FnOnce']);
    const written = `${often(25) ? 'move ' : ''}|${takes ? `${x}: ${texts[takes]}` : ''}| ${inside}`;
    if (!takes && !gives && often(40)) return `run_${sort}(${written});`;
    let t = `let ${often(80) ? 'mut ' : ''}${name} = ${written}; `;
    for (let i = rnd(3); i >= 0; i--) { if (often(30)) t += statement(depth - 1) + ' '; t += often(80) ? `eat(${call()}); ` : !takes && !gives ? `run_${sort}(${pick(['', '', '&mut '])}${name}); ` : `eat(${name}); `; }
    return t;
  }
  // an iterator, which is kept or used up at once. Its items are &u32, u32, N or &mut u32
  function iterating(depth) {
    const over = pick([...have('V'), ...have('A'), ...have('L'), ...have('V'), ...have('K')].length ? [...have('V'), ...have('A'), ...have('L'), ...have('K')] : [{ name: '[1u32, 2, 3]' }]).name, x = 'v' + count++, name = 'v' + count++;
    const plain = () => `${over}.iter()${pick(['', '', '.rev()', '.skip(1)', '.take(2)', `.filter(|${x}| **${x} > ${value('u', 0)})`, `.chain(${have('L').length ? pick(have('L')).name : '&[5u32]'})`, '.step_by(2)'])}`;
    const inside = (t, n = 1) => { const before = vars; vars = [...vars, { t, name: x }]; loops.push(1); const b = some(n, depth - 1); loops.pop(); vars = before; return b; };
    const kept = have('I'), D = have('D'), W = have('W'), made = [], add = (t, name) => { made.push({ t, name }); return name; };
    const text = pick([
      () => `let mut ${add('I', name)} = ${plain()};`, () => `let mut ${add('I', name)} = ${plain()};`, () => `for ${x} in ${plain()} { eat(${x}); ${inside('r')}}`,
      () => `for ${x} in ${over}.iter_mut()${pick(['', '.rev()', '.skip(1)'])} { *${x} = ${value('u', 0)}; ${inside('m')}}`, () => D.length ? `for ${x} in ${pick(D).name}${pick(['', '.into_iter()', '.into_iter().rev()'])} { eat(${x}); ${inside('N')}}` : '',
      () => D.length ? `for ${x} in ${pick(D).name}.iter() { ${inside('n', 2)}}` : '', () => `let ${add('Q', name)} = ${plain()}.${pick(['next()', 'max()', 'last()', `find(|${x}| **${x} == ${value('u', 0)})`])};`,
      () => `let mut ${add('W', name)}: Vec<&u32> = ${plain()}.collect();`, () => `let mut ${add('V', name)}: Vec<u32> = ${plain()}.map(|${x}| *${x} + ${value('u', 1)}).collect();`,
      () => W.length ? pick([() => `${pick(W).name}.extend(${plain()});`, () => `${plain()}.for_each(|${x}| ${pick(W).name}.push(${x}));`])() : '', () => `let ${add('u', name)}: u32 = ${plain()}.${pick(['sum()', `map(|${x}| *${x} ^ ${value('u', 0)}).sum()`, 'copied().sum()'])};`,
      () => kept.length ? `let ${add('Q', name)} = ${pick(kept).name}.next();` : '', () => kept.length ? `for ${x} in ${pick(['', '&mut '])}${pick(kept).name} { ${inside('r', 2)}}` : '', () => kept.length ? `let mut ${add('W', name)}: Vec<&u32> = ${pick(kept).name}.collect();` : '',
      () => W.length ? `let ${add('r', name)} = ${pick(W).name}.iter().${pick(['copied()', 'map(|q| *q)', 'cloned()'])}.next().unwrap();` : '', () => have('D').length ? `let ${add('n', name)} = ${pick(have('D')).name}.iter().find(|${x}| ${x}.0 == ${value('u', 0)}).unwrap();` : '',
      () => D.length ? `let mut ${add('D', name)}: Vec<N> = ${pick(D).name}.into_iter().filter(|${x}| ${x}.0 != ${value('u', 0)}).collect();` : `let mut ${add('D', name)}: Vec<N> = (0..3).map(|${x}| N(${x})).collect();`,
      () => have('O').length ? `for ${x} in ${pick(['', '&'])}${pick(have('O')).name} { eat(${x}); }` : '', () => `for (${x}, ${name}) in ${plain()}.enumerate() { eat(${x}); ${W.length ? `${pick(W).name}.push(${name}); ` : ''}}`,
      () => `for ${x} in ${plain()} { if *${x} > ${value('u', 0)} { ${result === 'r' && often(60) ? `return ${x};` : 'break;'} } }`,
    ])();
    vars.push(...made);
    return text;
  }
  function statement(depth) {
    if (iterators && depth > 0 && often(22)) return iterating(depth);
    const k = rnd(100);
    if (k < 34 || vars.length < 2) {
      const t = pick(usual), name = fresh(), mut = often(70) ? 'mut ' : '';
      if (often(8) && !/[VWDY]/.test(t)) { vars = vars.filter(v => v.name !== name); add(t, name); return `let ${mut}${name}: ${texts[t]};`; }
      const e = /[VWD]/.test(t) && often(70) ? null : value(t, 2); vars = vars.filter(v => v.name !== name); add(t, name);
      if (e === null) return `let ${mut}${name}: ${texts[t]} = Vec::new();`;
      return `let ${mut}${name}${often(50) || /[VWQODFLKGHJZ]/.test(t) ? ': ' + texts[t] : ''} = ${e};`;
    }
    if (k < 50) { const v = pick(vars), p = often(60) ? null : place(v.t); return `${p ?? v.name} = ${value(v.t, 2)};`; }
    if (k < 64) { const v = pick(vars); return pick([() => `eat(${v.name});`, () => `eat(&${v.name});`, () => `eat(&${v.name});`, () => `eat(${value(v.t, 1)});`])(); }
    if (k < 70) { const V = have('V'), W = have('W'), M = have('S'); return V.length && often(40) ? `${pick(V).name}.push(${value('u', 1)});` : W.length ? pick([() => `${pick(W).name}.push(${value('r', 1)});`, () => `keep(&mut ${pick(W).name}, ${value('r', 1)});`])() : M.length ? `${pick(M).name}.put(${value('r', 1)});` : `*${value('m', 1)} += 1;`; }
    if (k < 72 && have('D').length) return `${pick(have('D')).name}.push(${value('N', 1)});`;
    if (k < 73) { const m = have('m'); return m.length ? `*${pick(m).name} = ${value('u', 1)};` : `${place('u') ?? 'let z'} = 1;`; }
    if (depth <= 0) return `eat(&${pick(vars).name});`;
    if (k < 79) return `if c() { ${some(1 + rnd(3), depth - 1)}} ${often(50) ? `else { ${some(1 + rnd(2), depth - 1)}}` : ''}`;
    if (k < 85) { loops.push(1); const t = pick([() => have('V').length ? `for x in &${pick(['', 'mut '])}${pick(have('V')).name} { eat(x); ${some(1, depth - 1)}}` : 'while c() { }', () => have('O').length ? `while let Some(q) = ${pick(have('O')).name}.take() { ${pick(['eat(q);', 'eat(&q);'])} ${some(1, depth - 1)}}` : 'while c() { }', () => have('E').length ? `for q in ${pick(['', '&', '&mut '])}${pick(have('E')).name} { eat(q); ${some(1, depth - 1)}}` : 'while c() { }', () => `while c() { ${some(1 + rnd(3), depth - 1)}}`, () => `loop { ${some(1 + rnd(2), depth - 1)}if c() { break; } ${some(rnd(2), depth - 1)}}`, () => `for i in 0..3u32 { ${some(1 + rnd(3), depth - 1)}}`])(); loops.pop(); return t; }
    if (k < 89 && closures && often(70)) return closure(depth);
    if (k < 89) return `{ ${some(1 + rnd(3), depth - 1)}}`;
    if (k < 96) {
      const before = vars, o = pick(['O', 'Q']), name = 'v' + count++, from = have(o).length ? pick(have(o)).name : value(o, 1), how = pick(o === 'O' ? ['', '&', '&mut '] : ['']);
      const t = o === 'Q' ? 'r' : how === '' ? 'N' : how === '&' ? 'n' : null; vars = [...vars]; if (t) add(t, name);
      const inside = some(1 + rnd(2), depth - 1); vars = before;
      return often(50) ? `if let Some(${name}) = ${how}${from} { ${t ? '' : `${name}.0 = 1; `}${inside}}` : `match ${how}${from} { Some(${name}) => { ${t ? '' : `eat(${name}); `}${inside}} None => { ${some(1, depth - 1)}} }`;
    }
    if (k < 98 && loops.length) return `if c() { ${pick(['break', 'continue'])}; }`;
    return result ? `if c() { return ${value(result, 1)}; }` : 'if c() { return; }';
  }
  // the function: what it is given, and what it gives
  const lives = ["'a", "'b"], given = [], own = t => { let n = 0; const life = () => pick(["'a ", "'a ", "'b ", '']); return { r: () => `&${life()}u32`, m: () => `&${life()}mut u32`, R: () => `&${life()}P`, X: () => `&${life()}mut P`, n: () => `&${life()}N`, S: () => `S<${pick(lives)}>`, W: () => `Vec<&${pick(lives)} u32>` }[t]?.() ?? texts[t]; };
  for (let i = rnd(4); i > 0; i--) { const t = pick(['r', 'r', 'm', 'X', 'R', 'S', 'P', 'N', 'W', 'n']); given.push(`${often(50) ? 'mut ' : ''}${add(t, 'v' + count++)}: ${own(t)}`); }
  let gives = ''; if (given.length && often(60)) { result = pick(['r', 'r', 'm', 'n', 'S', 'N']); gives = { r: "&'a u32", m: "&'a mut u32", n: "&'a N", S: "S<'a>", N: 'N' }[result]; }
  let body = ''; const n = 1 + rnd(4); for (let i = 0; i < n; i++) body += '    ' + statement(2) + '\n';
  if (result) body += '    ' + value(result, 1) + '\n';
  return { before: `<'a, 'b>(${given.join(', ')})${gives ? ' -> ' + gives : ''} {\n`, body: body + '}\n' };
}
