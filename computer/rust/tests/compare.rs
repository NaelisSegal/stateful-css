// Option and Result inside other types, ? on what is in a struct, and == on structs, arrays
// and enums that hold something.
#[path = "../machine.rs"]
mod machine;
use machine::*;

#[derive(Clone, Copy, PartialEq)]
struct P {
    x: u16,
    y: u16,
}

#[derive(Clone, Copy)]
enum E {
    A(u16, Option<u16>, u16),
    B(Option<P>),
    C,
}

struct Holder {
    first: Option<P>,
    list: [Option<u16>; 3],
    last: Result<P, u16>,
}

fn show(e: E) -> u16 {
    match e {
        E::A(a, Some(b), c) => a + b + c,
        E::A(a, None, c) => a * c,
        E::B(Some(p)) => p.x * p.y,
        E::B(None) => 7,
        E::C => 9,
    }
}

fn pick(h: &Holder, i: usize) -> Option<u16> {
    let p = h.first?;
    let n = h.list[i]?;
    Some(p.x + n)
}

fn both(h: &Holder) -> Result<u16, u16> {
    let p = h.last?;
    Ok(p.x + p.y)
}

fn main() {
    store(0xD000, show(E::A(1, Some(2), 3)));
    store(0xD001, show(E::A(4, None, 5)));
    store(0xD002, show(E::B(Some(P { x: 6, y: 7 }))));
    store(0xD003, show(E::B(None)));
    store(0xD004, show(E::C));
    let mut h = Holder { first: Some(P { x: 10, y: 20 }), list: [Some(1), None, Some(3)], last: Ok(P { x: 3, y: 4 }) };
    store(0xD005, pick(&h, 0).unwrap_or(99));
    store(0xD006, pick(&h, 1).unwrap_or(99));
    store(0xD007, pick(&h, 2).unwrap_or(99));
    store(0xD008, both(&h).unwrap_or(98));
    h.last = Err(55);
    store(0xD009, match both(&h) { Ok(n) => n, Err(e) => e + 1 });
    h.first = None;
    store(0xD00A, pick(&h, 0).unwrap_or(99));
    let a = P { x: 1, y: 2 };
    let b = P { x: 1, y: 2 };
    let c = P { x: 1, y: 3 };
    store(0xD00B, if a == b { 1 } else { 0 } + if a != c { 2 } else { 0 } + if a == c { 4 } else { 0 });
    let arr = [1u16, 2, 3];
    let brr = [1u16, 2, 3];
    store(0xD00C, if arr == brr { 1 } else { 0 });
    let s1 = Some(a);
    store(0xD00D, if s1 == Some(b) { 1 } else { 0 } + if s1 != None { 2 } else { 0 } + if h.first == None { 4 } else { 0 });
    if let Some(p) = s1 {
        if p == a && true {
            store(0xD00E, 1);
        }
    }
    let ok: Result<P, u16> = Ok(a);
    let bad: Result<P, u16> = Err(3);
    store(0xD00F, if ok == Ok(b) { 1 } else { 0 } + if bad == Err(3) { 2 } else { 0 } + if bad == ok { 4 } else { 0 });
    let big: Result<u16, P> = Ok(1);
    let big2: Result<u16, P> = Ok(1);
    store(0xD010, if big == big2 { 1 } else { 0 });
    halt();
}
