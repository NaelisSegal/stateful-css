// Numbers with a sign, and numbers whose type is only known later.
#[path = "../machine.rs"]
mod machine;
use machine::*;

const LOW: i32 = -40;
const LEAST: i32 = -2147483648;
const DOWN: i32 = -7 / 2;
const REST: i32 = -7 % 3;
const HALF: i8 = -128;
const ALSO: i16 = -32768i16;
const MASK: i32 = !0;

struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn turn(&self) -> Point {
        Point { x: -self.y, y: self.x }
    }

    fn size(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

fn note(at: u32, n: i32) {
    store(0xD000 + at, n as u32);
}

fn small(n: i8) -> i8 {
    n / 2 - 3
}

fn double(n: u8) -> u8 {
    n * 2
}

fn name(n: i32) -> u32 {
    match n {
        -2147483648 => 1,
        -100..=-10 => 2,
        -9..=-1 => 3,
        0 => 4,
        1..=2147483647 => 5,
        _ => 6,
    }
}

fn first<T: Copy>(a: &[T; 3]) -> T {
    a[0]
}

fn same<T>(a: T) -> T {
    a
}

fn main() {
    note(0, LOW + DOWN * 10 + REST);
    note(1, LEAST);
    note(2, HALF as i32 + ALSO as i32 + MASK);
    let p = Point { x: 3, y: -4 };
    let q = p.turn();
    note(3, q.x * 10 + q.y);
    note(4, p.size() + q.size());
    let names = [-2147483648, -50, -9, 0, 77, -200];
    for i in 0..6 {
        store(0xD010 + i, name(names[i as usize]));
    }

    // these turn out to be something else than an i32 after they are used
    let a = 200;
    let b = a + 50;
    let mut c = 1;
    c += 2;
    c *= 40;
    let d: u8 = b;
    note(5, d as i32);
    note(6, double(c) as i32);
    let mut e = -5;
    e -= 1;
    let f = e / 2;
    note(7, small(f) as i32);
    let mut g = 4000000000;
    g += 5;
    store(0xD008, g);
    let mut h = 1;
    h <<= 31;
    store(0xD009, h);
    let v = [1, 2, 3];
    note(10, first(&v) - 5);
    note(11, same(7) - 9);

    // and these stay i32s
    let mut n = 0;
    for i in -3..4 {
        n = n * 3 + i;
    }
    note(12, n);
    let mut down = 3;
    while down >= 0 {
        down -= 1;
    }
    note(13, down);
    note(14, 7 - 10);
    note(15, if n - 1000 < 0 { 1 } else { 2 });
    note(22, -(n - 1000));
    note(23, -7 >> 1);
    note(24, (-7 as i32 as u32 >> 28) as i32);
    note(25, 250u8 as i8 as i32);
    note(26, -1i32 as u8 as i32);
    let r = &-3;
    note(27, *r);
    let mut s = -1;
    let t = &mut s;
    *t -= 1;
    *t *= -8;
    note(28, s);
    let o: Option<i32> = Some(-4);
    note(29, o.unwrap_or(1));
    note(30, (load(0xD100) as i32 - 1).max(-3).min(8));
    halt();
}
