#[path = "../machine.rs"]
mod machine;
use machine::*;

fn even(n: u16) -> bool {
    if n == 0 { true } else { odd(n - 1) }
}

fn odd(n: u16) -> bool {
    if n == 0 {
        return false;
    }
    even(n - 1)
}

fn fact(n: u16) -> u16 {
    if n < 2 { 1 } else { n * fact(n - 1) }
}

fn gcd(a: u16, b: u16) -> u16 {
    let mut a = a;
    let mut b = b;
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn kind(n: u16) -> u16 {
    if n < 10 {
        1
    } else if n < 100 {
        2
    } else if n < 1000 {
        let m = n / 2;
        m + 3
    } else {
        4
    }
}

fn find(mut n: u16) -> u16 {
    let mut steps = 0;
    loop {
        if n == 1 {
            break;
        }
        steps += 1;
        if n % 2 == 0 {
            n /= 2;
            continue;
        }
        n = 3 * n + 1;
    }
    steps
}

fn stop(n: u16) -> ! {
    store(0xD030, n);
    halt()
}

fn many(a: u16, b: u16, c: u16, d: u16, e: u16, f: u16, g: u16, h: u16, i: u16, j: u16) -> u16 {
    a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h + 9 * i + 10 * j
}

fn main() {
    store(0xD000, even(10) as u16 + odd(7) as u16 * 2 + even(9) as u16 * 4);
    store(0xD001, fact(6));
    store(0xD002, gcd(1071, 462) + 5 * gcd(12, 18) * gcd(gcd(100, 75), 10));
    store(0xD003, kind(5) + kind(50) * 10 + kind(500) * 100 + kind(5000) * 1000);
    store(0xD004, find(27));
    let mut sum = 0;
    for i in 0..10 {
        if i == 3 { continue; }
        if i == 8 { break; }
        for j in i..5 {
            sum += i * j;
        }
    }
    store(0xD005, sum);
    for mut i in 60000..60003 {
        i += 5;
        store(i - 60005 + 0xD006, i);
    }
    let x = 1 + { let y = 3; let z = y * y; z + 1 } * 2;
    store(0xD00A, x);
    let x = x + 1;
    {
        let x = x * 2;
        store(0xD00B, x);
    }
    store(0xD00C, x);
    store(0xD00D, many(1, 2, 3, 4, 5, 6, 7, 8, 9, many(x, 1, 1, 1, 1, 1, 1, 1, 1, 1)));
    let later: u16;
    if x > 5 { later = 7; } else { later = 8; }
    store(0xD00E, later);
    let mut n = 0;
    while n < 100 && fact(n) < 5000 || n == 3 { n += 1; }
    store(0xD00F, n);
    store(0xFFFF, fact(5));
    if n == 8 {
        stop(n + fact(3));
    }
    store(0xD031, 1);
    halt();
}
