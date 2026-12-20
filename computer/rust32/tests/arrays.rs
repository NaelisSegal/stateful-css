#[path = "../machine.rs"]
mod machine;
use machine::*;

const SIZE: usize = 100;

fn sum(a: &[u32; SIZE]) -> u32 {
    let mut s = 0;
    let mut i = 0;
    while i < SIZE as u32 {
        s += a[i as usize];
        i += 1;
    }
    s
}

fn sort(a: &mut [u32; SIZE], n: u32) {
    for i in 1..n {
        let v = a[i as usize];
        let mut j = i;
        while j > 0 && a[(j - 1) as usize] > v {
            a[j as usize] = a[(j - 1) as usize];
            j -= 1;
        }
        a[j as usize] = v;
    }
}

fn bump(n: &mut u32) -> u32 {
    *n += 1;
    *n
}

fn swap(a: &mut u32, b: &mut u32) {
    let t = *a;
    *a = *b;
    *b = t;
}

fn pick(a: &[u32; 3], b: &[u32; 3], first: bool) -> u32 {
    let c = if first { a } else { b };
    c[0] * 100 + c[1] * 10 + c[2]
}

fn inside(n: u32) -> u32 {
    let mut t = [[0; 4]; 5];
    let mut k = n;
    for i in 0..5 {
        for j in 0..4 {
            t[i][j] = k;
            k = k.wrapping_mul(5).wrapping_add(1);
        }
    }
    t[4][3] += t[0][1];
    let row = t[2];
    t[2][0] = 9;
    row[0] ^ t[4][3] ^ t[(n % 5) as usize][2]
}

fn main() {
    let mut a = [0u32; SIZE];
    let mut x = 1;
    for i in 0..SIZE {
        x = (x * 75 + 74) % 65537;
        a[i] = x;
    }
    store(0xD000, sum(&a));
    sort(&mut a, SIZE as u32);
    store(0xD001, sum(&a));
    for i in 0..100 {
        store(0xD100 + i, a[i as usize]);
    }
    let b = a;
    a[5] = 7;
    store(0xD002, b[5] + a[5]);
    // the value is worked out before the place
    let mut n = 10;
    a[bump(&mut n) as usize] = bump(&mut n);
    store(0xD003, a[12]);
    store(0xD004, a[11]);
    store(0xD005, n);
    a[n as usize] += 5;
    a[(n + 1) as usize] = { n += 4; 77 };
    store(0xD006, a[12] + a[17]);
    swap(&mut x, &mut n);
    store(0xD007, x);
    store(0xD008, n);
    store(0xD009, pick(&[1, 2, 3], &[4, 5, 6], true) + pick(&[1, 2, 3], &[4, 5, x], false));
    store(0xD00A, inside(3));
    let grid = [[1, 2], [3, 4], [5, 6]];
    let mut t = 0;
    for r in 0..3 {
        for c in 0..2 {
            t = 7u32.wrapping_mul(t).wrapping_add(grid[r][c]);
        }
    }
    store(0xD00B, t);
    let flags = [true, false, x > 3, x < 3 || n == 0];
    store(0xD00C, flags[0] as u32 + flags[1] as u32 * 2 + flags[2] as u32 * 4 + flags[3] as u32 * 8);
    let big = [7; 1000];
    store(0xD00D, big[0] + big[999] + big[(x * 9) as usize]);
    let r = &[5, 6, 7];
    let s = &r[1];
    store(0xD00E, *s + r[2]);
    let empty = [1; 0];
    let _ = empty;
    store(0xFFFF, a[99]);
    halt();
}
