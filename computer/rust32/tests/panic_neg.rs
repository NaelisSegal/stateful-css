// This has to panic.
#[path = "../machine.rs"]
mod machine;
use machine::*;

fn main() {
    let n = load(0xD100) as i32 + i32::MIN;
    store(0xD001, (-n) as u32);
    halt();
}
