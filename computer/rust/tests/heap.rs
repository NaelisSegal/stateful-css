// Box, Vec and String, which come from the prelude, and `for` over what is in an array or a Vec.
#[path = "../machine.rs"]
mod machine;
use machine::*;

struct P {
    x: u16,
    y: u16,
}

impl P {
    fn sum(&self) -> u16 {
        self.x + self.y
    }
    fn grow(&mut self, n: u16) {
        self.x += n;
    }
}

struct Node {
    value: u16,
    next: Option<Box<Node>>,
}

struct List {
    first: Option<Box<Node>>,
    count: u16,
}

impl List {
    fn push(&mut self, value: u16) {
        let old = self.first.take();
        self.first = Some(Box::new(Node { value, next: old }));
        self.count += 1;
    }

    fn sum(&self) -> u16 {
        let mut total = 0;
        let mut at = &self.first;
        while let Some(node) = at {
            total += node.value;
            at = &node.next;
        }
        total
    }
}

fn total(v: &Vec<u16>) -> u16 {
    let mut t = 0;
    for i in 0..v.len() {
        t += v[i];
    }
    t
}

fn fill(v: &mut Vec<u16>, n: u16) {
    for i in 0..n {
        v.push(i);
    }
}


fn sum(v: &Vec<u16>) -> u16 {
    let mut t = 0;
    for x in v {
        t += *x;
    }
    t
}

fn double(v: &mut Vec<u16>) {
    for x in v {
        *x *= 2;
    }
}

fn first() {
    let mut v: Vec<u16> = Vec::new();
    for i in 0..10 {
        v.push(i * 3);
    }
    store(0xD040, v.len() as u16);
    store(0xD041, v[7]);
    v[2] = 100;
    store(0xD042, v[2] + v[9]);
    store(0xD043, v.pop().unwrap());
    store(0xD044, v.len() as u16);
    let mut ps: Vec<P> = Vec::new();
    ps.push(P { x: 1, y: 2 });
    ps.push(P { x: 3, y: 4 });
    ps[0].y = 9;
    store(0xD045, ps[0].x + ps[0].y + ps[1].x * ps[1].y);
    let b = Box::new(P { x: 5, y: 6 });
    store(0xD046, b.x + b.y);
    let mut n = Box::new(7u16);
    *n += 1;
    store(0xD047, *n);
    let mut s = String::from("ab");
    s.push('c');
    s.push_str("def");
    store(0xD048, s.len() as u16);
    store(0xD049, s.as_bytes()[4] as u16);
}

fn loops() {
    let a = [3u16, 4, 5];
    let mut t = 0;
    for x in a {
        t += x;
    }
    for x in &a {
        t += *x * 10;
    }
    store(0xD080, t);
    let mut v: Vec<u16> = Vec::new();
    for i in 0..7 {
        v.push(i + 1);
    }
    double(&mut v);
    store(0xD081, sum(&v));
    let mut n = 0;
    for x in &v {
        if *x == 6 {
            continue;
        }
        if *x > 10 {
            break;
        }
        n += *x;
    }
    store(0xD082, n);
    let mut ps: Vec<P> = Vec::new();
    ps.push(P { x: 1, y: 2 });
    ps.push(P { x: 3, y: 4 });
    for p in &mut ps {
        p.x += 10;
    }
    let mut w = 0;
    for p in &ps {
        w += p.x * p.y;
    }
    store(0xD083, w);
    let mut grid = [[0u16; 3]; 2];
    for row in &mut grid {
        for cell in row {
            *cell = 7;
        }
    }
    store(0xD084, grid[1][2] + grid[0][0]);
    let mut total = 0;
    for p in ps {
        total += p.x + p.y;
    }
    store(0xD085, total);
    let words = [String::from("a"), String::from("bcd")];
    let mut len = 0;
    for s in &words {
        len += s.len();
    }
    store(0xD086, len as u16);
    let e: Vec<u16> = Vec::new();
    for x in &e {
        store(0xD087, *x);
    }
    let mut b = [1u16, 2, 3];
    for x in &mut b {
        *x += 1;
    }
    store(0xD088, b[0] + b[1] + b[2]);
}

fn main() {
    first();
    loops();
    let mut b = Box::new(P { x: 5, y: 6 });
    b.grow(10);
    b.y = 1;
    store(0xD000, b.sum());
    let mut list = List { first: None, count: 0 };
    list.push(3);
    list.push(4);
    list.push(5);
    store(0xD001, list.sum() + list.count * 100);
    let mut v: Vec<u16> = Vec::new();
    fill(&mut v, 20);
    store(0xD002, total(&v));
    let mut rows: Vec<Vec<u16>> = Vec::new();
    for i in 0..3 {
        let mut row: Vec<u16> = Vec::new();
        fill(&mut row, i + 2);
        rows.push(row);
    }
    store(0xD003, total(&rows[2]) + rows[1].len() as u16 * 100 + rows.len() as u16 * 1000);
    rows[0].push(50);
    store(0xD004, rows[0][2]);
    let mut names: Vec<String> = Vec::new();
    names.push(String::from("one"));
    names.push(String::from("three"));
    names[0].push('!');
    store(0xD005, names[0].len() as u16 * 10 + names[1].len() as u16);
    store(0xD006, names[1].as_bytes()[2] as u16);
    v.swap(1, 18);
    store(0xD007, v[1] * 100 + v[18]);
    store(0xD008, v.remove(0) + v.remove(0));
    v.insert(1, 77);
    store(0xD009, v[0] + v[1] + v[2] + v.len() as u16 * 1000);
    v.truncate(3);
    store(0xD00A, v.len() as u16 + *v.last().unwrap());
    match v.get(1) {
        Some(n) => store(0xD00B, *n),
        None => store(0xD00B, 1),
    }
    store(0xD00C, if v.get(5).is_none() { 1 } else { 0 });
    let mut ps: Vec<P> = Vec::with_capacity(1);
    ps.push(P { x: 1, y: 2 });
    ps.push(P { x: 3, y: 4 });
    ps.push(P { x: 5, y: 6 });
    let last = ps.pop().unwrap();
    store(0xD00D, last.sum() + ps.len() as u16 * 100 + ps[1].sum() * 1000);
    ps[0].grow(8);
    store(0xD00E, ps[0].x);
    let s = String::from("hello");
    let t = s.clone();
    store(0xD00F, if t.as_str() == "hello" { 1 } else { 0 } + if s.len() == 5 { 2 } else { 0 });
    let mut e: Vec<u16> = Vec::new();
    store(0xD010, if e.is_empty() && e.pop().is_none() { 1 } else { 0 });
    e.push(1);
    e.clear();
    store(0xD011, e.len() as u16);
    halt();
}
