// Every method of every number type, with numbers from the edges of the type.
#[path = "../machine.rs"]
mod machine;
use machine::*;

struct Sum {
    n: u32,
}

impl Sum {
    fn add(&mut self, n: u32) {
        self.n = self.n.wrapping_mul(31).wrapping_add(n);
    }

    fn yes(&mut self, b: bool) {
        self.add(b as u32);
    }
}

fn u8s(s: &mut Sum) {
    let all: [u8; 16] = [0, 1, 2, 3, 7, 8, 127, 128, 254, 255, 85, 51, 10, 100, 16, 60];
    let none: u8 = 77;
    for i in 0..16 {
        let a = all[i];
        s.add(a as u32);
        s.add(a as u8 as u32);
        s.add(a as i8 as u32);
        s.add(a as u16 as u32);
        s.add(a as i16 as u32);
        s.add(a as i32 as u32);
        s.add(!a as u32);
        s.add(a.wrapping_neg() as u32);
        s.add(a.count_ones());
        s.add(a.leading_zeros());
        s.add(a.trailing_zeros());
        s.add(a.count_zeros());
        s.add(a.leading_ones());
        s.add(a.trailing_ones());
        s.add(a.clamp(2, 100) as u32);
        s.add(a.checked_neg().unwrap_or(none) as u32);
        for k in 0..9 {
            s.add(a.wrapping_pow(k) as u32);
            s.add(a.checked_pow(k).unwrap_or(none) as u32);
        }
        if a > 0 {
            s.add(a.ilog2());
        }
        if a >= 0 {
            s.add(a.isqrt() as u32);
        }
        s.yes(a.is_power_of_two());
        if a <= 128 {
            s.add(a.next_power_of_two() as u32);
        }
        for k in 0..70 {
            s.add(a.rotate_left(k) as u32);
            s.add(a.rotate_right(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.add(a.abs_diff(b) as u32);
            s.yes(a.is_multiple_of(b));
            if b != 0 {
                s.add(a.div_ceil(b) as u32);
            }
        }
        for k in 0..8 {
            s.add((a << k) as u32);
            s.add((a >> k) as u32);
        }
        for k in 0..70 {
            s.add(a.wrapping_shl(k) as u32);
            s.add(a.wrapping_shr(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.yes(a < b);
            s.yes(a <= b);
            s.yes(a == b);
            s.yes(a > b);
            s.yes(a >= b);
            s.add(a.min(b) as u32);
            s.add(a.max(b) as u32);
            s.add((a & b | a ^ b) as u32);
            s.add(a.wrapping_add(b) as u32);
            s.add(a.wrapping_sub(b) as u32);
            s.add(a.wrapping_mul(b) as u32);
            s.add(a.checked_add(b).unwrap_or(none) as u32);
            s.add(a.checked_sub(b).unwrap_or(none) as u32);
            s.add(a.checked_mul(b).unwrap_or(none) as u32);
            s.add(a.checked_div(b).unwrap_or(none) as u32);
            s.add(a.checked_rem(b).unwrap_or(none) as u32);
            s.add(a.saturating_add(b) as u32);
            s.add(a.saturating_sub(b) as u32);
            s.add(a.saturating_mul(b) as u32);
            if b != 0 {
                s.add(a.wrapping_div(b) as u32);
                s.add(a.wrapping_rem(b) as u32);
            }
            if let Some(n) = a.checked_div(b) {
                s.add((a / b) as u32);
                s.add((a % b) as u32);
                s.add(a.div_euclid(b) as u32);
                s.add(a.rem_euclid(b) as u32);
                s.add(n as u32);
            }
            match a.checked_add(b) {
                Some(n) => s.yes(n == a + b),
                None => s.add(5),
            }
            match a.checked_sub(b) {
                Some(n) => s.yes(n == a - b),
                None => s.add(6),
            }
            match a.checked_mul(b) {
                Some(n) => s.yes(n == a * b),
                None => s.add(7),
            }
        }
    }
    s.add(u8::MAX as u32);
    s.add(u8::MIN as u32);
    s.add(u8::BITS);
    s.add((3u8).pow(4) as u32);
}

fn i8s(s: &mut Sum) {
    let all: [i8; 16] = [0, 1, 2, 3, 7, 8, 63, 64, 126, 127, -1, -2, -3, -7, -128, -127];
    let none: i8 = -77;
    for i in 0..16 {
        let a = all[i];
        s.add(a as u32);
        s.add(a as u8 as u32);
        s.add(a as i8 as u32);
        s.add(a as u16 as u32);
        s.add(a as i16 as u32);
        s.add(a as i32 as u32);
        s.add(!a as u32);
        s.add(a.wrapping_neg() as u32);
        s.add(a.count_ones());
        s.add(a.leading_zeros());
        s.add(a.trailing_zeros());
        s.add(a.count_zeros());
        s.add(a.leading_ones());
        s.add(a.trailing_ones());
        s.add(a.clamp(2, 100) as u32);
        s.add(a.checked_neg().unwrap_or(none) as u32);
        for k in 0..9 {
            s.add(a.wrapping_pow(k) as u32);
            s.add(a.checked_pow(k).unwrap_or(none) as u32);
        }
        if a > 0 {
            s.add(a.ilog2());
        }
        if a >= 0 {
            s.add(a.isqrt() as u32);
        }
        s.add(a.signum() as u32);
        s.yes(a.is_negative());
        s.yes(a.is_positive());
        if a != i8::MIN {
            s.add(a.abs() as u32);
            s.add((-a) as u32);
        }
        for k in 0..8 {
            s.add((a << k) as u32);
            s.add((a >> k) as u32);
        }
        for k in 0..70 {
            s.add(a.wrapping_shl(k) as u32);
            s.add(a.wrapping_shr(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.yes(a < b);
            s.yes(a <= b);
            s.yes(a == b);
            s.yes(a > b);
            s.yes(a >= b);
            s.add(a.min(b) as u32);
            s.add(a.max(b) as u32);
            s.add((a & b | a ^ b) as u32);
            s.add(a.wrapping_add(b) as u32);
            s.add(a.wrapping_sub(b) as u32);
            s.add(a.wrapping_mul(b) as u32);
            s.add(a.checked_add(b).unwrap_or(none) as u32);
            s.add(a.checked_sub(b).unwrap_or(none) as u32);
            s.add(a.checked_mul(b).unwrap_or(none) as u32);
            s.add(a.checked_div(b).unwrap_or(none) as u32);
            s.add(a.checked_rem(b).unwrap_or(none) as u32);
            s.add(a.saturating_add(b) as u32);
            s.add(a.saturating_sub(b) as u32);
            s.add(a.saturating_mul(b) as u32);
            if b != 0 {
                s.add(a.wrapping_div(b) as u32);
                s.add(a.wrapping_rem(b) as u32);
            }
            if let Some(n) = a.checked_div(b) {
                s.add((a / b) as u32);
                s.add((a % b) as u32);
                s.add(a.div_euclid(b) as u32);
                s.add(a.rem_euclid(b) as u32);
                s.add(n as u32);
            }
            match a.checked_add(b) {
                Some(n) => s.yes(n == a + b),
                None => s.add(5),
            }
            match a.checked_sub(b) {
                Some(n) => s.yes(n == a - b),
                None => s.add(6),
            }
            match a.checked_mul(b) {
                Some(n) => s.yes(n == a * b),
                None => s.add(7),
            }
        }
    }
    s.add(i8::MAX as u32);
    s.add(i8::MIN as u32);
    s.add(i8::BITS);
    s.add((-3i8).pow(4) as u32);
}

fn u16s(s: &mut Sum) {
    let all: [u16; 16] = [0, 1, 2, 3, 7, 16, 32767, 32768, 65534, 65535, 21845, 13107, 10, 100, 32, 60];
    let none: u16 = 77;
    for i in 0..16 {
        let a = all[i];
        s.add(a as u32);
        s.add(a as u8 as u32);
        s.add(a as i8 as u32);
        s.add(a as u16 as u32);
        s.add(a as i16 as u32);
        s.add(a as i32 as u32);
        s.add(!a as u32);
        s.add(a.wrapping_neg() as u32);
        s.add(a.count_ones());
        s.add(a.leading_zeros());
        s.add(a.trailing_zeros());
        s.add(a.count_zeros());
        s.add(a.leading_ones());
        s.add(a.trailing_ones());
        s.add(a.clamp(2, 100) as u32);
        s.add(a.checked_neg().unwrap_or(none) as u32);
        for k in 0..9 {
            s.add(a.wrapping_pow(k) as u32);
            s.add(a.checked_pow(k).unwrap_or(none) as u32);
        }
        if a > 0 {
            s.add(a.ilog2());
        }
        if a >= 0 {
            s.add(a.isqrt() as u32);
        }
        s.yes(a.is_power_of_two());
        if a <= 32768 {
            s.add(a.next_power_of_two() as u32);
        }
        for k in 0..70 {
            s.add(a.rotate_left(k) as u32);
            s.add(a.rotate_right(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.add(a.abs_diff(b) as u32);
            s.yes(a.is_multiple_of(b));
            if b != 0 {
                s.add(a.div_ceil(b) as u32);
            }
        }
        for k in 0..16 {
            s.add((a << k) as u32);
            s.add((a >> k) as u32);
        }
        for k in 0..70 {
            s.add(a.wrapping_shl(k) as u32);
            s.add(a.wrapping_shr(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.yes(a < b);
            s.yes(a <= b);
            s.yes(a == b);
            s.yes(a > b);
            s.yes(a >= b);
            s.add(a.min(b) as u32);
            s.add(a.max(b) as u32);
            s.add((a & b | a ^ b) as u32);
            s.add(a.wrapping_add(b) as u32);
            s.add(a.wrapping_sub(b) as u32);
            s.add(a.wrapping_mul(b) as u32);
            s.add(a.checked_add(b).unwrap_or(none) as u32);
            s.add(a.checked_sub(b).unwrap_or(none) as u32);
            s.add(a.checked_mul(b).unwrap_or(none) as u32);
            s.add(a.checked_div(b).unwrap_or(none) as u32);
            s.add(a.checked_rem(b).unwrap_or(none) as u32);
            s.add(a.saturating_add(b) as u32);
            s.add(a.saturating_sub(b) as u32);
            s.add(a.saturating_mul(b) as u32);
            if b != 0 {
                s.add(a.wrapping_div(b) as u32);
                s.add(a.wrapping_rem(b) as u32);
            }
            if let Some(n) = a.checked_div(b) {
                s.add((a / b) as u32);
                s.add((a % b) as u32);
                s.add(a.div_euclid(b) as u32);
                s.add(a.rem_euclid(b) as u32);
                s.add(n as u32);
            }
            match a.checked_add(b) {
                Some(n) => s.yes(n == a + b),
                None => s.add(5),
            }
            match a.checked_sub(b) {
                Some(n) => s.yes(n == a - b),
                None => s.add(6),
            }
            match a.checked_mul(b) {
                Some(n) => s.yes(n == a * b),
                None => s.add(7),
            }
        }
    }
    s.add(u16::MAX as u32);
    s.add(u16::MIN as u32);
    s.add(u16::BITS);
    s.add((3u16).pow(9) as u32);
}

fn i16s(s: &mut Sum) {
    let all: [i16; 16] = [0, 1, 2, 3, 7, 16, 16383, 16384, 32766, 32767, -1, -2, -3, -7, -32768, -32767];
    let none: i16 = -77;
    for i in 0..16 {
        let a = all[i];
        s.add(a as u32);
        s.add(a as u8 as u32);
        s.add(a as i8 as u32);
        s.add(a as u16 as u32);
        s.add(a as i16 as u32);
        s.add(a as i32 as u32);
        s.add(!a as u32);
        s.add(a.wrapping_neg() as u32);
        s.add(a.count_ones());
        s.add(a.leading_zeros());
        s.add(a.trailing_zeros());
        s.add(a.count_zeros());
        s.add(a.leading_ones());
        s.add(a.trailing_ones());
        s.add(a.clamp(2, 100) as u32);
        s.add(a.checked_neg().unwrap_or(none) as u32);
        for k in 0..9 {
            s.add(a.wrapping_pow(k) as u32);
            s.add(a.checked_pow(k).unwrap_or(none) as u32);
        }
        if a > 0 {
            s.add(a.ilog2());
        }
        if a >= 0 {
            s.add(a.isqrt() as u32);
        }
        s.add(a.signum() as u32);
        s.yes(a.is_negative());
        s.yes(a.is_positive());
        if a != i16::MIN {
            s.add(a.abs() as u32);
            s.add((-a) as u32);
        }
        for k in 0..16 {
            s.add((a << k) as u32);
            s.add((a >> k) as u32);
        }
        for k in 0..70 {
            s.add(a.wrapping_shl(k) as u32);
            s.add(a.wrapping_shr(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.yes(a < b);
            s.yes(a <= b);
            s.yes(a == b);
            s.yes(a > b);
            s.yes(a >= b);
            s.add(a.min(b) as u32);
            s.add(a.max(b) as u32);
            s.add((a & b | a ^ b) as u32);
            s.add(a.wrapping_add(b) as u32);
            s.add(a.wrapping_sub(b) as u32);
            s.add(a.wrapping_mul(b) as u32);
            s.add(a.checked_add(b).unwrap_or(none) as u32);
            s.add(a.checked_sub(b).unwrap_or(none) as u32);
            s.add(a.checked_mul(b).unwrap_or(none) as u32);
            s.add(a.checked_div(b).unwrap_or(none) as u32);
            s.add(a.checked_rem(b).unwrap_or(none) as u32);
            s.add(a.saturating_add(b) as u32);
            s.add(a.saturating_sub(b) as u32);
            s.add(a.saturating_mul(b) as u32);
            if b != 0 {
                s.add(a.wrapping_div(b) as u32);
                s.add(a.wrapping_rem(b) as u32);
            }
            if let Some(n) = a.checked_div(b) {
                s.add((a / b) as u32);
                s.add((a % b) as u32);
                s.add(a.div_euclid(b) as u32);
                s.add(a.rem_euclid(b) as u32);
                s.add(n as u32);
            }
            match a.checked_add(b) {
                Some(n) => s.yes(n == a + b),
                None => s.add(5),
            }
            match a.checked_sub(b) {
                Some(n) => s.yes(n == a - b),
                None => s.add(6),
            }
            match a.checked_mul(b) {
                Some(n) => s.yes(n == a * b),
                None => s.add(7),
            }
        }
    }
    s.add(i16::MAX as u32);
    s.add(i16::MIN as u32);
    s.add(i16::BITS);
    s.add((-3i16).pow(9) as u32);
}

fn u32s(s: &mut Sum) {
    let all: [u32; 16] = [0, 1, 2, 3, 7, 32, 2147483647, 2147483648, 4294967294, 4294967295, 1431655765, 858993459, 10, 100, 64, 60];
    let none: u32 = 77;
    for i in 0..16 {
        let a = all[i];
        s.add(a as u32);
        s.add(a as u8 as u32);
        s.add(a as i8 as u32);
        s.add(a as u16 as u32);
        s.add(a as i16 as u32);
        s.add(a as i32 as u32);
        s.add(!a as u32);
        s.add(a.wrapping_neg() as u32);
        s.add(a.count_ones());
        s.add(a.leading_zeros());
        s.add(a.trailing_zeros());
        s.add(a.count_zeros());
        s.add(a.leading_ones());
        s.add(a.trailing_ones());
        s.add(a.clamp(2, 100) as u32);
        s.add(a.checked_neg().unwrap_or(none) as u32);
        for k in 0..9 {
            s.add(a.wrapping_pow(k) as u32);
            s.add(a.checked_pow(k).unwrap_or(none) as u32);
        }
        if a > 0 {
            s.add(a.ilog2());
        }
        if a >= 0 {
            s.add(a.isqrt() as u32);
        }
        s.yes(a.is_power_of_two());
        if a <= 2147483648 {
            s.add(a.next_power_of_two() as u32);
        }
        for k in 0..70 {
            s.add(a.rotate_left(k) as u32);
            s.add(a.rotate_right(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.add(a.abs_diff(b) as u32);
            s.yes(a.is_multiple_of(b));
            if b != 0 {
                s.add(a.div_ceil(b) as u32);
            }
        }
        for k in 0..32 {
            s.add((a << k) as u32);
            s.add((a >> k) as u32);
        }
        for k in 0..70 {
            s.add(a.wrapping_shl(k) as u32);
            s.add(a.wrapping_shr(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.yes(a < b);
            s.yes(a <= b);
            s.yes(a == b);
            s.yes(a > b);
            s.yes(a >= b);
            s.add(a.min(b) as u32);
            s.add(a.max(b) as u32);
            s.add((a & b | a ^ b) as u32);
            s.add(a.wrapping_add(b) as u32);
            s.add(a.wrapping_sub(b) as u32);
            s.add(a.wrapping_mul(b) as u32);
            s.add(a.checked_add(b).unwrap_or(none) as u32);
            s.add(a.checked_sub(b).unwrap_or(none) as u32);
            s.add(a.checked_mul(b).unwrap_or(none) as u32);
            s.add(a.checked_div(b).unwrap_or(none) as u32);
            s.add(a.checked_rem(b).unwrap_or(none) as u32);
            s.add(a.saturating_add(b) as u32);
            s.add(a.saturating_sub(b) as u32);
            s.add(a.saturating_mul(b) as u32);
            if b != 0 {
                s.add(a.wrapping_div(b) as u32);
                s.add(a.wrapping_rem(b) as u32);
            }
            if let Some(n) = a.checked_div(b) {
                s.add((a / b) as u32);
                s.add((a % b) as u32);
                s.add(a.div_euclid(b) as u32);
                s.add(a.rem_euclid(b) as u32);
                s.add(n as u32);
            }
            match a.checked_add(b) {
                Some(n) => s.yes(n == a + b),
                None => s.add(5),
            }
            match a.checked_sub(b) {
                Some(n) => s.yes(n == a - b),
                None => s.add(6),
            }
            match a.checked_mul(b) {
                Some(n) => s.yes(n == a * b),
                None => s.add(7),
            }
        }
    }
    s.add(u32::MAX as u32);
    s.add(u32::MIN as u32);
    s.add(u32::BITS);
    s.add((3u32).pow(9) as u32);
}

fn i32s(s: &mut Sum) {
    let all: [i32; 16] = [0, 1, 2, 3, 7, 32, 1073741823, 1073741824, 2147483646, 2147483647, -1, -2, -3, -7, -2147483648, -2147483647];
    let none: i32 = -77;
    for i in 0..16 {
        let a = all[i];
        s.add(a as u32);
        s.add(a as u8 as u32);
        s.add(a as i8 as u32);
        s.add(a as u16 as u32);
        s.add(a as i16 as u32);
        s.add(a as i32 as u32);
        s.add(!a as u32);
        s.add(a.wrapping_neg() as u32);
        s.add(a.count_ones());
        s.add(a.leading_zeros());
        s.add(a.trailing_zeros());
        s.add(a.count_zeros());
        s.add(a.leading_ones());
        s.add(a.trailing_ones());
        s.add(a.clamp(2, 100) as u32);
        s.add(a.checked_neg().unwrap_or(none) as u32);
        for k in 0..9 {
            s.add(a.wrapping_pow(k) as u32);
            s.add(a.checked_pow(k).unwrap_or(none) as u32);
        }
        if a > 0 {
            s.add(a.ilog2());
        }
        if a >= 0 {
            s.add(a.isqrt() as u32);
        }
        s.add(a.signum() as u32);
        s.yes(a.is_negative());
        s.yes(a.is_positive());
        if a != i32::MIN {
            s.add(a.abs() as u32);
            s.add((-a) as u32);
        }
        for k in 0..32 {
            s.add((a << k) as u32);
            s.add((a >> k) as u32);
        }
        for k in 0..70 {
            s.add(a.wrapping_shl(k) as u32);
            s.add(a.wrapping_shr(k) as u32);
        }
        for j in 0..16 {
            let b = all[j];
            s.yes(a < b);
            s.yes(a <= b);
            s.yes(a == b);
            s.yes(a > b);
            s.yes(a >= b);
            s.add(a.min(b) as u32);
            s.add(a.max(b) as u32);
            s.add((a & b | a ^ b) as u32);
            s.add(a.wrapping_add(b) as u32);
            s.add(a.wrapping_sub(b) as u32);
            s.add(a.wrapping_mul(b) as u32);
            s.add(a.checked_add(b).unwrap_or(none) as u32);
            s.add(a.checked_sub(b).unwrap_or(none) as u32);
            s.add(a.checked_mul(b).unwrap_or(none) as u32);
            s.add(a.checked_div(b).unwrap_or(none) as u32);
            s.add(a.checked_rem(b).unwrap_or(none) as u32);
            s.add(a.saturating_add(b) as u32);
            s.add(a.saturating_sub(b) as u32);
            s.add(a.saturating_mul(b) as u32);
            if b != 0 {
                s.add(a.wrapping_div(b) as u32);
                s.add(a.wrapping_rem(b) as u32);
            }
            if let Some(n) = a.checked_div(b) {
                s.add((a / b) as u32);
                s.add((a % b) as u32);
                s.add(a.div_euclid(b) as u32);
                s.add(a.rem_euclid(b) as u32);
                s.add(n as u32);
            }
            match a.checked_add(b) {
                Some(n) => s.yes(n == a + b),
                None => s.add(5),
            }
            match a.checked_sub(b) {
                Some(n) => s.yes(n == a - b),
                None => s.add(6),
            }
            match a.checked_mul(b) {
                Some(n) => s.yes(n == a * b),
                None => s.add(7),
            }
        }
    }
    s.add(i32::MAX as u32);
    s.add(i32::MIN as u32);
    s.add(i32::BITS);
    s.add((-3i32).pow(9) as u32);
}

fn main() {
    let mut s = Sum { n: 0 };
    u8s(&mut s);
    store(0xD000 + 0, s.n);
    i8s(&mut s);
    store(0xD000 + 1, s.n);
    u16s(&mut s);
    store(0xD000 + 2, s.n);
    i16s(&mut s);
    store(0xD000 + 3, s.n);
    u32s(&mut s);
    store(0xD000 + 4, s.n);
    i32s(&mut s);
    store(0xD000 + 5, s.n);
    halt();
}
