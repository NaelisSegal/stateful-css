// Types and functions with type parameters.
#[path = "../machine.rs"]
mod machine;
use machine::*;

#[derive(Clone, Copy, PartialEq)]
struct Pair<A, B> {
    a: A,
    b: B,
}

impl<A: Copy, B: Copy> Pair<A, B> {
    fn new(a: A, b: B) -> Pair<A, B> {
        Pair { a, b }
    }

    fn swap(&self) -> Pair<B, A> {
        Pair { a: self.b, b: self.a }
    }

    fn first(&self) -> A {
        self.a
    }

    fn with<C: Copy>(&self, c: C) -> Pair<A, C> {
        Pair { a: self.a, b: c }
    }
}

#[derive(Clone, Copy)]
enum Maybe<T> {
    Nothing,
    Just(T),
}

impl<T: Copy> Maybe<T> {
    fn or(self, other: T) -> T {
        match self {
            Maybe::Just(x) => x,
            Maybe::Nothing => other,
        }
    }

    fn is_just(&self) -> bool {
        match self {
            Maybe::Just(_) => true,
            Maybe::Nothing => false,
        }
    }
}

fn same<T>(x: T) -> T {
    x
}

fn pick<T: Copy>(first: bool, a: T, b: T) -> T {
    if first { a } else { b }
}

fn find<T: Copy + PartialEq>(all: &[T; 4], x: T) -> Maybe<usize> {
    for i in 0..4 {
        if all[i] == x {
            return Maybe::Just(i);
        }
    }
    Maybe::Nothing
}

fn twice<T: Copy>(x: T) -> Pair<T, T> {
    Pair::new(x, x)
}

trait Area {
    fn area(&self) -> u16;
}

struct Square {
    side: u16,
}

struct Rect {
    w: u16,
    h: u16,
}

impl Area for Square {
    fn area(&self) -> u16 {
        self.side * self.side
    }
}

impl Area for Rect {
    fn area(&self) -> u16 {
        self.w * self.h
    }
}

fn double_area<T: Area>(shape: &T) -> u16 {
    shape.area() * 2
}

struct Stack<T> {
    items: [T; 4],
    len: usize,
}

impl<T: Copy> Stack<T> {
    fn new(zero: T) -> Self {
        Stack { items: [zero; 4], len: 0 }
    }

    fn push(&mut self, x: T) {
        self.items[self.len] = x;
        self.len += 1;
    }

    fn pop(&mut self) -> Maybe<T> {
        if self.len == 0 {
            return Maybe::Nothing;
        }
        self.len -= 1;
        Maybe::Just(self.items[self.len])
    }
}

fn main() {
    let p = Pair::new(3u16, true);
    store(0xD000, p.first());
    let q = p.swap();
    store(0xD001, q.b);
    store(0xD002, q.a as u16);
    let r = q.with('x');
    store(0xD003, r.b as u16);
    store(0xD004, same(7u16));
    store(0xD005, same(same(true)) as u16);
    store(0xD006, pick(load(0xD000) == 3, 10u16, 20u16));
    store(0xD007, pick::<u16>(false, 10, 20));
    let all = [5u16, 6, 7, 8];
    store(0xD008, find(&all, 7).or(99) as u16);
    store(0xD009, find(&all, 9).or(99) as u16);
    store(0xD00A, find(&[true, true, false, true], false).is_just() as u16);
    let t = twice(4u8);
    store(0xD00B, t.a as u16 + t.b as u16);
    store(0xD00C, double_area(&Square { side: 5 }));
    store(0xD00D, double_area(&Rect { w: 2, h: 7 }));
    let mut s = Stack::new(0u16);
    s.push(11);
    s.push(22);
    store(0xD00E, s.pop().or(1));
    store(0xD00F, s.pop().or(2));
    store(0xD010, s.pop().or(3));
    let mut chars: Stack<char> = Stack::new(' ');
    chars.push('a');
    store(0xD011, chars.pop().or('z') as u16);
    let m: Maybe<Pair<u16, u16>> = Maybe::Just(twice(9));
    store(0xD012, m.or(Pair::new(1, 1)).b);
    let n: Maybe<u16> = Maybe::Nothing;
    store(0xD013, n.or(5));
    halt();
}
