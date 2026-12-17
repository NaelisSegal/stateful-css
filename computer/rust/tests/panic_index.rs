#[path = "../machine.rs"]
mod machine;
use machine::*;

fn main() {
    let a = [1, 2, 3];
    for i in 0..5 {
        store(0xD000 + i, a[i as usize]);
    }
    halt();
}
