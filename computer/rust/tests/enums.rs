#[path = "../machine.rs"]
mod machine;
use machine::*;

#[derive(Clone, Copy, PartialEq)]
enum Op { Plus, Minus, Times }

#[derive(Clone, Copy)]
struct Span { from: u16, len: u16 }

#[derive(Clone, Copy)]
enum Token {
    End,
    Number(u16),
    Sign(Op),
    Word(Span, bool),
    Pair(u16, u16),
}

enum Place { Nowhere, At(u16), Inside(Token) }

const TEN: u16 = 10;

fn size(t: &Token) -> u16 {
    match t {
        Token::End => 0,
        Token::Number(n) if *n > 999 => 4,
        Token::Number(n) => if *n > 9 { 2 } else { 1 },
        Token::Sign(Op::Times) => 7,
        Token::Sign(_) => 1,
        Token::Word(span, true) => span.len + 100,
        Token::Word(span, _) => span.len,
        Token::Pair(a, b) => a + b,
    }
}

fn grow(t: &mut Token) {
    match t {
        Token::Number(n) => *n += 1,
        Token::Word(span, loud) => {
            span.len *= 2;
            *loud = !*loud;
        }
        Token::Pair(_, b) => *b = 9,
        _ => *t = Token::Pair(1, 2),
    }
}

fn kind(n: u16) -> u16 {
    match n {
        0 => 1,
        2 | 3 | 500 => 2,
        TEN => 3,
        11..=99 | 200..=299 => 4,
        x if x % 2 == 0 => x / 2,
        _ => 5,
    }
}

fn letter(c: char) -> u16 {
    match c {
        'a'..='z' => 1,
        'A'..='Z' => 2,
        '_' | '$' => 3,
        _ => 0,
    }
}

fn apply(op: Op, a: u16, b: u16) -> u16 {
    match op {
        Op::Plus => a + b,
        Op::Minus => a - b,
        Op::Times => a * b,
    }
}

fn next(n: u16) -> Token {
    match n % 5 {
        0 => Token::End,
        1 => Token::Number(n * 10),
        2 => {
            let len = n + 1;
            Token::Word(Span { from: n, len }, n > 5)
        }
        3 => return Token::Sign(if n > 5 { Op::Times } else { Op::Minus }),
        _ => Token::Pair(n, n),
    }
}

fn look(p: &Place) -> u16 {
    if let Place::At(n) = p {
        return *n;
    }
    match p {
        Place::Nowhere => 11,
        Place::At(_) => 12,
        Place::Inside(Token::Number(5)) => 13,
        Place::Inside(t) => size(t) + 1000,
    }
}

impl Token {
    fn is_end(self) -> bool {
        if let Token::End = self { true } else { false }
    }
}

fn main() {
    for i in 0..10 {
        let mut t = next(i);
        store(0xD000 + i, size(&t));
        grow(&mut t);
        store(0xD010 + i, size(&t) + t.is_end() as u16 * 1000);
        let u = t;
        grow(&mut t);
        store(0xD020 + i, size(&u) * 100 + size(&t));
    }
    let mut at = 0xD030;
    for n in [0, 1, 2, 3][3]..13 {
        store(at, kind(n));
        at += 1;
    }
    store(at, kind(500) + kind(250) * 10 + kind(99) * 100 + kind(100) * 1000);
    store(0xD040, letter('q') + letter('Q') * 4 + letter('$') * 16 + letter('-') * 64 + letter('z') * 256);
    store(0xD041, apply(Op::Plus, 5, 3) + apply(Op::Minus, 50, 30) * 10 + apply(Op::Times, 20, 30));
    store(0xD042, look(&Place::Nowhere) + look(&Place::At(5)) * 10);
    store(0xD043, look(&Place::Inside(Token::Number(5))) + look(&Place::Inside(next(7))) * 10);
    let mut n = 0;
    let mut left = 0;
    while let Token::Pair(a, _) = next(n * 5 + 4) {
        left = left * 3 + a;
        n += 1;
        if n == 4 { break; }
    }
    store(0xD044, left);
    let s = Span { from: 3, len: 4 };
    let w = Token::Word(s, true);
    if let Token::Word(part, loud) = w {
        store(0xD045, part.from * 10 + part.len + loud as u16);
    }
    store(0xFFFF, size(&w));
    halt();
}
