use os::*;

// Rosetta Code: Last Friday of each month, for 2012
fn leap(y: u16) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

// 0 is Saturday, as in Zeller's congruence
fn weekday(y: u16, m: u16, d: u16) -> u16 {
    let mut yy = y;
    let mut mm = m;
    if mm < 3 {
        mm += 12;
        yy -= 1;
    }
    let k = yy % 100;
    let j = yy / 100;
    (d + 13 * (mm + 1) / 5 + k + k / 4 + j / 4 + 5 * j) % 7
}

fn two(n: u16) {
    if n < 10 {
        put('0');
    }
    number(n);
}

fn main() {
    let y = 2012;
    let days = [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for m in 1..13 {
        let mut d = days[m - 1];
        while weekday(y, m as u16, d) != 6 {
            d -= 1;
        }
        number(y);
        put('-');
        two(m as u16);
        put('-');
        two(d);
        put('\n');
    }
}
