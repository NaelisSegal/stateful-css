// This has to panic.
#[path = "../machine.rs"]
mod machine;
use machine::*;

fn main() {
    let n = load(0xD100) + 32;
    store(0xD001, 1u32 << n);
    halt();
}
