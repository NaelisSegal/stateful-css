#[path = "../machine.rs"]
mod machine;
use machine::*;

fn over(a: u16, b: u16) -> u16 {
    a / b
}

fn main() {
    store(0xD000, over(10, 3));
    store(0xD001, over(10, 0));
    store(0xD002, 1);
    halt();
}
