// This has to panic.
#[path = "../machine.rs"]
mod machine;
use machine::*;

fn main() {
    let n = load(0xD100) as i16 + 200;
    store(0xD001, (n * 200) as u32);
    halt();
}
