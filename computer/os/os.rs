// The screen, the keys and a few other things, for the operating system and for the programs
// that run in it. A program gets all of this with `use os::*;`.
pub use crate::machine::*;

// The screen is 20 rows of 40 words. A word is a character, or 256 and which quarters of the
// cell are filled: 1 and 2 at the top, 4 and 8 below. 512 more puts a line under a character.
pub const SCREEN: u16 = 0xDCE0;
pub const WIDE: u16 = 40;
pub const HIGH: u16 = 20;

// Keys that aren't characters.
pub const BACKSPACE: u16 = 8;
pub const ENTER: u16 = 10;
pub const SHIFT: u16 = 14;
pub const LEFT: u16 = 17;
pub const RIGHT: u16 = 18;
pub const UP: u16 = 19;
pub const DOWN: u16 = 20;
pub const ESCAPE: u16 = 27;

// Kept just below the screen, so that they are the same for everyone.
const BLANK: u16 = 0xDCB0; // 40 zeros, which are spaces
const SEED: u16 = 0xDCDE;
const CURSOR: u16 = 0xDCDF; // where the next character goes, from 0 to 799
const CELLS: u16 = 800;

/// Empty the screen.
pub fn clear() {
    copy(BLANK, SCREEN, WIDE);
    let mut done = WIDE;
    while done < CELLS {
        copy(SCREEN, SCREEN + done, if done < CELLS - done { done } else { CELLS - done });
        done += done;
    }
    store(CURSOR, 0);
}

/// Empty one row.
pub fn clear_row(y: u16) {
    copy(BLANK, SCREEN + y * WIDE, WIDE);
}

/// Choose where the next character goes. Columns and rows count from 0.
pub fn go(x: u16, y: u16) {
    store(CURSOR, y * WIDE + x);
}

/// Put a character on the screen. The screen moves up when it is full.
pub fn put(c: char) {
    let mut at = load(CURSOR);
    if c == '\n' {
        at = at - at % WIDE + WIDE;
    } else {
        store(SCREEN + at, c as u16);
        at += 1;
    }
    if at >= CELLS {
        copy(SCREEN + WIDE, SCREEN, CELLS - WIDE);
        clear_row(HIGH - 1);
        at = CELLS - WIDE;
    }
    store(CURSOR, at);
}

pub fn print(s: &str) {
    let b = s.as_bytes();
    for i in 0..b.len() {
        put(b[i] as char);
    }
}

pub fn number(n: u16) {
    if n > 9 {
        number(n / 10);
    }
    put((b'0' + (n % 10) as u8) as char);
}

/// Take back the last character.
pub fn back() {
    let at = load(CURSOR) - 1;
    store(CURSOR, at);
    store(SCREEN + at, 0);
}

/// Go to a new line, unless this one is still empty.
pub fn end_line() {
    if load(CURSOR) % WIDE != 0 {
        put('\n');
    }
}

/// Fill or empty a dot. There are 80 across and 40 down.
pub fn dot(x: u16, y: u16, on: bool) {
    let cell = SCREEN + y / 2 * WIDE + x / 2;
    let bit = 1 << (x % 2 + y % 2 * 2);
    let mut old = load(cell);
    if old < 256 || old > 271 {
        old = 256;
    }
    store(cell, if on { old | bit } else { old & !bit });
}

/// Wait for a key, with a line under the place where a character would go. Letters are small,
/// unless Shift was pressed before. key() gives the key as it is, and shows nothing.
pub fn read_key() -> u16 {
    let at = SCREEN + load(CURSOR);
    let old = load(at);
    let mut shift = false;
    store(at, if old == 0 { 544 } else { old | 512 });
    loop {
        let mut c = key();
        if c == SHIFT {
            shift = !shift;
            store(at, if shift { 606 } else if old == 0 { 544 } else { old | 512 });
            continue;
        }
        if c >= 65 && c <= 90 {
            if !shift {
                c += 32;
            }
        } else if shift {
            c = match c {
                47 => 63,  // / ?
                54 => 94,  // 6 ^
                52 => 36,  // 4 $
                45 => 126, // - ~
                39 => 96,  // ' `
                _ => c,
            };
        }
        store(at, old);
        store(SEED, load(SEED) * 31 + c);
        return c;
    }
}

/// Wait for a number and Enter.
pub fn read_number() -> u16 {
    let mut n = 0;
    loop {
        let c = read_key();
        if c >= 48 && c <= 57 && n < 6000 {
            n = n * 10 + c - 48;
            put(c as u8 as char);
        } else if c == BACKSPACE && n > 0 {
            n /= 10;
            back();
        } else if c == ENTER {
            put('\n');
            return n;
        }
    }
}

/// A number below n that is hard to guess. The keys that were pressed decide what comes.
pub fn random(n: u16) -> u16 {
    let seed = load(SEED) * 25173 + 13849;
    store(SEED, seed);
    (seed >> 3) % n
}
