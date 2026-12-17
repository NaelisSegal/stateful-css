use os::*;

// Rosetta Code: Long multiplication, 2^64 * 2^64
const N: usize = 48;

// decimal digits, the lowest first
fn double(a: &mut [u16; N]) {
    let mut carry = 0;
    for i in 0..N {
        let d = a[i] * 2 + carry;
        a[i] = d % 10;
        carry = d / 10;
    }
}

fn multiply(a: &[u16; N], b: &[u16; N], r: &mut [u16; N]) {
    for i in 0..N {
        let mut carry = 0;
        for j in 0..N - i {
            let d = r[i + j] + a[i] * b[j] + carry;
            r[i + j] = d % 10;
            carry = d / 10;
        }
    }
}

fn show(a: &[u16; N]) {
    let mut i = N - 1;
    while i > 0 && a[i] == 0 {
        i -= 1;
    }
    loop {
        put((a[i] as u8 + 48) as char);
        if i == 0 {
            break;
        }
        i -= 1;
    }
    put('\n');
}

fn main() {
    let mut a = [0u16; N];
    a[0] = 1;
    for _ in 0..64 {
        double(&mut a);
    }
    show(&a);
    let mut p = [0u16; N];
    multiply(&a, &a, &mut p);
    show(&p);
}
