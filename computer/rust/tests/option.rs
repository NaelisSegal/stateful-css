// Option and Result, which come from the prelude, and ? on them.
#[path = "../machine.rs"]
mod machine;
use machine::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Wrong {
    Zero,
    TooBig(u16),
}

struct Big {
    a: u16,
    b: u16,
}

fn find(list: &[u16; 5], want: u16) -> Option<usize> {
    for i in 0..5 {
        if list[i] == want {
            return Some(i);
        }
    }
    None
}

fn half(n: u16) -> Result<u16, Wrong> {
    if n == 0 {
        return Err(Wrong::Zero);
    }
    if n > 100 {
        Err(Wrong::TooBig(n))
    } else {
        Ok(n / 2)
    }
}

fn quarter(n: u16) -> Result<u16, Wrong> {
    let h = half(n)?;
    let q = half(h)?;
    Ok(q)
}

fn first_two(list: &[u16; 5], a: u16, b: u16) -> Option<usize> {
    let x = find(list, a)?;
    let y = find(list, b)?;
    Some(x + y)
}

fn make(n: u16) -> Option<Big> {
    if n == 0 {
        None
    } else {
        Some(Big { a: n, b: n + 1 })
    }
}

fn code(r: Result<u16, Wrong>) -> u16 {
    match r {
        Ok(n) => n,
        Err(Wrong::Zero) => 1000,
        Err(Wrong::TooBig(n)) => 2000 + n,
    }
}

fn main() {
    let list = [5u16, 8, 13, 21, 34];
    let at = find(&list, 13);
    match at {
        Some(i) => store(0xD000, i as u16),
        None => store(0xD000, 99),
    }
    if let Some(i) = find(&list, 34) {
        store(0xD001, i as u16);
    }
    store(0xD002, find(&list, 4).unwrap_or(77) as u16);
    store(0xD003, find(&list, 8).unwrap() as u16);
    let none: Option<usize> = None;
    store(0xD004, if none.is_none() { 1 } else { 0 } + if at.is_some() { 2 } else { 0 });
    store(0xD005, code(quarter(40)));
    store(0xD006, code(quarter(0)));
    store(0xD007, code(quarter(200)));
    store(0xD008, code(half(1)));
    store(0xD009, first_two(&list, 8, 34).unwrap() as u16);
    store(0xD00A, if first_two(&list, 8, 35).is_none() { 1 } else { 0 });
    let big = make(7);
    match big {
        Some(b) => store(0xD00B, b.a * b.b),
        None => {}
    }
    let mut slot = Some(3u16);
    let was = slot.take();
    store(0xD00C, was.unwrap() + if slot.is_none() { 10 } else { 0 });
    let was = slot.replace(8);
    store(0xD00D, slot.unwrap() + if was.is_none() { 20 } else { 0 });
    let r: Result<u16, Wrong> = Ok(4);
    store(0xD00E, r.unwrap() + if r.is_ok() { 1 } else { 0 });
    let e: Result<u16, Wrong> = Err(Wrong::TooBig(9));
    store(0xD00F, e.unwrap_or(6) + if e.is_err() { 1 } else { 0 });
    if e.err() == Some(Wrong::TooBig(9)) {
        store(0xD010, 1);
    }
    store(0xD011, r.ok().unwrap());
    let found = find(&list, 5).ok_or(Wrong::Zero);
    store(0xD012, if found == Ok(0) { 1 } else { 0 });
    assert!(list[0] == 5);
    let both = Some(Some(4u16));
    if let Some(Some(n)) = both {
        store(0xD013, n);
    }
    let mut count = 0u16;
    let mut next = Some(3u16);
    while let Some(n) = next {
        count += n;
        next = if n == 0 { None } else { Some(n - 1) };
    }
    store(0xD014, count);
    let b = make(3).unwrap();
    store(0xD015, b.b);
    halt();
}
