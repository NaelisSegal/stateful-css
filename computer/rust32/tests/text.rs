#[path = "../machine.rs"]
mod machine;
use machine::*;

const HELLO: &str = "Hello, \"world\"\n";

struct Screen { at: u32 }

impl Screen {
    fn print(&mut self, s: &str) {
        let b = s.as_bytes();
        for i in 0..b.len() {
            self.put(b[i]);
        }
    }

    fn put(&mut self, c: u8) {
        store(self.at, c as u32);
        self.at += 1;
    }

    fn number(&mut self, n: u32) {
        if n >= 10 {
            self.number(n / 10);
        }
        self.put(b'0' + (n % 10) as u8);
    }
}

fn same(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a.as_bytes()[i] != b.as_bytes()[i] {
            return false;
        }
        i += 1;
    }
    true
}

fn day(n: u32) -> &'static str {
    match n {
        0 => "Monday",
        1 => "Tuesday",
        _ => "some other day",
    }
}

fn main() {
    let mut s = Screen { at: 0xD000 };
    s.print(HELLO);
    s.print("one \
             line\t'");
    s.number(60105);
    s.print(day(1));
    s.print(day(7));
    s.print("");
    store(0xD100, same("abc", "abc") as u32 + same("abc", "abd") as u32 * 2 + same("ab", "abc") as u32 * 4);
    store(0xD101, HELLO.len() as u32);
    let mut b = 250u8;
    b = b.wrapping_add(10);
    store(0xD102, b as u32);
    b = b.wrapping_sub(5);
    store(0xD103, b as u32 + (b.wrapping_mul(2)) as u32 + (b << 3) as u32 + !b as u32);
    store(0xD104, (300 + b as u32) as u8 as u32);
    let c = b as char;
    store(0xD105, (c > 'a') as u32 + (b > b'a') as u32);
    let bytes = [b'x', b'\n', 7];
    store(0xD106, bytes[0] as u32 * 100 + bytes[2] as u32);
    store(0xFFFF, s.at);
    halt();
}
