use os::*;

// Rosetta Code: Execute HQ9+
fn bottles(n: u16) {
    if n == 0 {
        print("No more bottles");
    } else {
        number(n);
        print(if n == 1 { " bottle" } else { " bottles" });
    }
}

fn run(program: &str) {
    let code = program.as_bytes();
    let mut acc = 0u16;
    for i in 0..code.len() {
        match code[i] {
            b'H' | b'h' => print("Hello, world!\n"),
            b'Q' | b'q' => {
                print(program);
                put('\n');
            }
            b'9' => {
                let mut n = 99;
                while n > 0 {
                    bottles(n);
                    print(" of beer on the wall\n");
                    bottles(n);
                    print(" of beer\nTake one down, pass it around\n");
                    n -= 1;
                    bottles(n);
                    print(" of beer on the wall\n\n");
                }
            }
            b'+' => acc += 1,
            _ => {}
        }
    }
    print("Accumulator: ");
    number(acc);
    put('\n');
}

fn main() {
    run("HQ+9+");
}
