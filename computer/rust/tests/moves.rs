#[path = "../machine.rs"]
mod machine;
use machine::*;

// A value that isn't Copy is in one place only: giving it away moves it.
struct Big {
    a: u16,
    b: u16,
}

#[derive(Clone)]
struct Twin {
    a: u16,
    b: [u16; 3],
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}

fn same<T: Clone>(x: &T) -> T {
    x.clone()
}

struct Pair<A, B> {
    first: A,
    second: B,
}

enum Maybe<T> {
    Just(T),
    Nothing,
}

fn eat(b: Big) -> u16 {
    b.a + b.b
}

fn pass(b: Big) -> Big {
    b
}

impl Big {
    fn sum(self) -> u16 {
        self.a + self.b
    }
    fn grow(mut self, n: u16) -> Big {
        self.a += n;
        self
    }
    fn first(self) -> u16 {
        self.a
    }
}

impl<T> Maybe<T> {
    fn or(self, other: T) -> T {
        match self {
            Maybe::Just(x) => x,
            Maybe::Nothing => other,
        }
    }
}

fn pick(c: bool, x: Big, y: Big) -> Big {
    if c { x } else { y }
}

fn main() {
    let a = Big { a: 1, b: 2 };
    let b = a;
    store(0xD000, eat(b));
    let c = Big { a: 3, b: 4 };
    let d = pass(c);
    let e = pass(d);
    store(0xD001, e.sum());
    let mut f = Big { a: 5, b: 6 };
    let g = f;
    f = Big { a: 7, b: 8 };
    store(0xD002, g.a + f.a);
    f = pass(f);
    store(0xD003, f.b);
    let h = f.grow(10).grow(20);
    store(0xD004, h.first());
    let m = Maybe::Just(Big { a: 9, b: 10 });
    let got = m.or(Big { a: 0, b: 0 });
    store(0xD005, got.b);
    let n: Maybe<Big> = Maybe::Nothing;
    let got = n.or(Big { a: 11, b: 12 });
    store(0xD006, got.b);
    let p = pick(true, Big { a: 13, b: 14 }, got);
    store(0xD007, p.a);
    // moved on one side only, and that side leaves
    let q = Big { a: 15, b: 16 };
    let mut i = 0u16;
    loop {
        if i == 3 {
            store(0xD008, eat(q));
            break;
        }
        i += 1;
    }
    let r = Big { a: 17, b: 18 };
    let s = Big { a: 19, b: 20 };
    let t = if i == 3 { r } else { s };
    store(0xD009, t.a);
    let u = Maybe::Just(Pair { first: Big { a: 21, b: 22 }, second: 23u16 });
    match u {
        Maybe::Just(pair) => {
            let inner = pair.first;
            store(0xD00A, inner.b);
        }
        Maybe::Nothing => store(0xD00A, 0),
    }
    let mut v = Big { a: 1, b: 1 };
    for k in 0..4 {
        let w = v;
        v = Big { a: w.a + k, b: w.b * 2 };
    }
    store(0xD00B, v.a + v.b);
    if let Maybe::Just(z) = Maybe::Just(Big { a: 30, b: 31 }) {
        store(0xD00C, eat(z));
    }
    // clones
    let x = Twin { a: 40, b: [1, 2, 3] };
    let mut y = x.clone();
    y.b[1] = 50;
    let z = same(&y);
    store(0xD00D, x.b[1] + y.b[1] + z.b[1] + z.a);
    let side = Side::Right;
    let other = side.clone();
    if other == side {
        store(0xD00E, same(&7u16) + 5u16.clone());
    }
    // more variables that are given away than there are bits to remember them by
    let b1 = Big { a: 1, b: 0 };
    let b2 = b1;
    let b3 = b2;
    let b4 = b3;
    let b5 = b4;
    let b6 = b5;
    let b7 = b6;
    let b8 = b7;
    let b9 = b8;
    store(0xD00F, b9.a);
    halt();
}
