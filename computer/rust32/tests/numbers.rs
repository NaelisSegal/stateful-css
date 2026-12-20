#[path = "../machine.rs"]
mod machine;
use machine::*;

const BASE: u32 = 0xD000;
const BIG: u32 = BASE + 0x0F00 / 3 * 2;
const YES: bool = !false;

// the results go from D000 on
fn note(n: u32, v: u32) {
    store(BASE + n, v);
}

fn main() {
    let a: u32 = 1234;
    let mut b: u32 = 77;
    note(0, a + b);
    note(1, a - b);
    note(2, a * b);
    note(3, a / b);
    note(4, a % b);
    note(5, b.wrapping_sub(a));
    note(6, a & b | 0x8000 ^ b);
    note(7, b << 3 | b >> 2);
    note(8, !b);
    note(9, 40000 + b * 1000);
    note(10, 5000 / b);
    note(11, 1 << (b & 7));
    note(12, ((a + 1) * (b - 1)).wrapping_sub((a - 1) * (b + 1)));
    b += 300;
    note(13, b);
    b -= 7;
    b *= 3;
    note(14, b);
    b /= 4;
    b %= 100;
    note(15, b);
    b |= 0x700;
    b ^= 0x111;
    b &= 0xFF0;
    b <<= 2;
    b >>= 1;
    note(16, b);
    note(17, BIG);
    note(18, (b < a) as u32 + (b == b) as u32 * 2 + (b != b) as u32 * 4 + (b >= a) as u32 * 8);
    note(19, (YES && b > 3 || a == 0) as u32);
    note(20, (!(b > 3 && a < 3) && !(a == 1234 && b == 0)) as u32);
    let c = b > 3 && a > 3;
    note(21, (c & YES | false ^ c) as u32);
    note(22, 'a' as u32 + '\n' as u32 + '\'' as u32);
    note(23, 300 - b % 256);
    note(24, 0b1010_1010 + 1_000u32);
    note(25, (300 < b) as u32 + (b < 300) as u32 * 2 + (1000 >= b) as u32 * 4);
    let d = 'x';
    note(26, (d == 'x' && d != 'y' && d > 'a') as u32);
    store(0xFFFF, a + b);
    halt();
}
