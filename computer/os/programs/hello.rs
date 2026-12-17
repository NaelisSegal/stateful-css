use os::*;

fn main() {
    print("Hello from Rust!\n");
    for i in 1..11 {
        number(i * i);
        put(' ');
    }
}
