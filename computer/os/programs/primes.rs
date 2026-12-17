use os::*;

// The prime numbers below 200.
fn main() {
    let mut out = [false; 200];
    for n in 2..200 {
        if !out[n] {
            number(n as u16);
            put(' ');
            let mut m = n + n;
            while m < 200 {
                out[m] = true;
                m += n;
            }
        }
    }
}
