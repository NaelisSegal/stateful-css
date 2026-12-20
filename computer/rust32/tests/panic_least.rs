// This has to panic.
#[path = "../machine.rs"]
mod machine;
use machine::*;

fn main() {
    let n = load(0xD100) as i32 - 1;
    store(0xD001, (i32::MIN / n) as u32);
    halt();
}
