#[path = "../machine.rs"]
mod machine;
use machine::*;

const MOST: usize = 5000;

fn main() {
    let mut crossed = [false; MOST];
    let mut found = 0;
    let mut i = 2;
    while i < MOST {
        if !crossed[i] {
            store(0xD000 + found, i as u16);
            found += 1;
            let mut j = i * 2;
            while j < MOST {
                crossed[j] = true;
                j += i;
            }
        }
        i += 1;
    }
    store(0xFFFF, found);
    halt();
}
