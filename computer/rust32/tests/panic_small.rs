// This has to panic.
#[path = "../machine.rs"]
mod machine;
use machine::*;

fn main() {
    let mut n = 250;
    let k = load(0xD100) as u8;
    n += 6;
    store(0xD001, (n + k) as u32);
    halt();
}
