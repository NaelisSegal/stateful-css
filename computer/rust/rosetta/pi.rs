use os::*;

// The first 100 digits of pi, by the spigot of Rabinowitz and Wagon.
const DIGITS: usize = 100;
const LEN: usize = DIGITS * 10 / 3 + 1;

fn main() {
    let mut a = [2u16; LEN];
    let mut nines = 0u16;
    let mut predigit = 0u16;
    let mut first = true;
    for _ in 0..DIGITS {
        let mut q = 0u16;
        let mut i = LEN;
        while i > 0 {
            let x = 10 * a[i - 1] + q * i as u16;
            let d = 2 * i as u16 - 1;
            a[i - 1] = x % d;
            q = x / d;
            i -= 1;
        }
        a[0] = q % 10;
        q /= 10;
        if q == 9 {
            nines += 1;
        } else if q == 10 {
            put((predigit as u8 + 49) as char);
            for _ in 0..nines {
                put('0');
            }
            predigit = 0;
            nines = 0;
        } else {
            if !first {
                put((predigit as u8 + 48) as char);
            }
            if first {
                first = false;
            }
            predigit = q;
            for _ in 0..nines {
                put('9');
            }
            nines = 0;
        }
    }
    put((predigit as u8 + 48) as char);
    put('\n');
}
