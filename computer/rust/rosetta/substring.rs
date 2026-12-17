use os::*;

// Rosetta Code: Substring. Slicing isn't here yet: a start and an end.
fn show(s: &[u8], from: usize, to: usize) {
    for i in from..to {
        put(s[i] as char);
    }
    put('\n');
}

fn find(s: &[u8], what: &[u8]) -> usize {
    let mut i = 0;
    while i + what.len() <= s.len() {
        let mut j = 0;
        while j < what.len() && s[i + j] == what[j] {
            j += 1;
        }
        if j == what.len() {
            return i;
        }
        i += 1;
    }
    s.len()
}

fn main() {
    let s = "abcdefgh".as_bytes();
    let n = 2;
    let m = 3;
    show(s, n, n + m);
    show(s, n, s.len());
    show(s, 0, s.len() - 1);
    let c = find(s, "d".as_bytes());
    show(s, c, c + m);
    let k = find(s, "de".as_bytes());
    show(s, k, k + m);
}
