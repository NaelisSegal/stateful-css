// Iterators: chains of adaptors, collecting, going backwards, and writing new ones.
#[path = "../machine.rs"]
mod machine;
use machine::*;
fn out(n: u32, v: u32) { store(0xD000 + n, v); }

#[derive(Clone, Copy)]
struct Planet { name: &'static str, moons: u32, far: u32 }

struct Fib { a: u32, b: u32 }
impl Iterator for Fib {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        let n = self.a;
        self.a = self.b;
        self.b += n;
        Some(n)
    }
}

// The words of a text, which are parts of that text
struct Words<'a> { text: &'a [u8], at: usize }
impl<'a> Iterator for Words<'a> {
    type Item = &'a [u8];
    fn next(&mut self) -> Option<Self::Item> {
        while self.at < self.text.len() && self.text[self.at] == b' ' { self.at += 1; }
        let from = self.at;
        while self.at < self.text.len() && self.text[self.at] != b' ' { self.at += 1; }
        if from == self.at { None } else { Some(&self.text[from..self.at]) }
    }
}

// Only runs the iterator it was given when it is asked to
struct Pairs<I: Iterator> { iter: I }
impl<I: Iterator> Iterator for Pairs<I> {
    type Item = (I::Item, I::Item);
    fn next(&mut self) -> Option<Self::Item> {
        let a = self.iter.next()?;
        let b = self.iter.next()?;
        Some((a, b))
    }
}

fn checksum(it: impl Iterator<Item = u32>) -> u32 { it.fold(17, |a, b| a.wrapping_mul(31) ^ b) }
fn most<'a>(all: &'a [Planet], min: u32) -> Option<&'a Planet> { all.iter().filter(move |p| p.far > min).max_by_key(|p| p.moons) }

fn main() {
    let planets = [
        Planet { name: "earth", moons: 1, far: 10 }, Planet { name: "mars", moons: 2, far: 15 },
        Planet { name: "jupiter", moons: 95, far: 52 }, Planet { name: "venus", moons: 0, far: 7 },
    ];
    out(0, planets.iter().map(|p| p.moons).sum());
    out(1, most(&planets, 9).map_or(0, |p| p.name.len() as u32));
    out(2, most(&planets, 99).is_none() as u32);
    let mut near: Vec<Planet> = planets.iter().copied().filter(|p| p.far < 20).collect();
    near.sort_by_key(|p| p.far);
    let initials: String = near.iter().filter_map(|p| p.name.chars().next()).collect();
    for (i, c) in initials.chars().rev().enumerate() { out(3 + i as u32, c as u32); }

    // Nothing happens until something is asked for
    let mut asked = 0;
    let first = Fib { a: 0, b: 1 }.inspect(|_x| asked += 1).skip_while(|n| *n < 50).step_by(2).nth(1);
    out(10, first.unwrap());
    out(11, asked);
    out(12, checksum(Fib { a: 1, b: 2 }.take_while(|n| *n < 1000).filter(|n| n % 2 == 0)));

    let text = String::from("  the cat  sat on the mat ");
    let words: Vec<&[u8]> = Words { text: text.as_bytes(), at: 0 }.collect();
    out(13, words.len() as u32);
    out(14, words.iter().map(|w| w.len()).max().unwrap() as u32);
    out(15, checksum(words.iter().flat_map(|w| w.iter()).map(|b| *b as u32)));
    out(16, Pairs { iter: 1..=7u32 }.map(|(a, b)| a * b).sum());

    let mut grid = vec![vec![0u32; 4]; 3];
    for (y, row) in grid.iter_mut().enumerate() { for (x, cell) in row.iter_mut().enumerate() { *cell = (x * y) as u32; } }
    out(17, grid.iter().map(|row| row.iter().sum::<u32>()).sum());
    out(18, grid.into_iter().flatten().filter(|n| *n > 1).count() as u32);

    // From both ends, and looking one ahead
    let mut ends = (0..10u32).filter(|n| n % 3 != 0);
    out(19, ends.next().unwrap() * 100 + ends.next_back().unwrap() * 10 + ends.by_ref().take(2).sum::<u32>());
    out(20, ends.count() as u32);
    let mut numbers = "12+340+5".bytes().peekable();
    let mut sum = 0;
    while numbers.peek().is_some() {
        let mut n = 0;
        while let Some(digit) = numbers.next_if(|b| *b != b'+') { n = n * 10 + (digit - b'0') as u32; }
        numbers.next();
        sum += n;
    }
    out(21, sum);

    let (even, odd): (Vec<u32>, Vec<u32>) = (1..10).partition(|n| n % 2 == 0);
    out(22, even.iter().zip(odd.iter().rev()).map(|(a, b)| a * b).sum());
    out(23, even.iter().chain(&odd).position(|n| *n == 7).unwrap() as u32);
    let mut kept = odd;
    kept.extend(even.windows(2).map(|w| w[0] * w[1]));
    kept.retain(|n| n % 3 != 0);
    out(24, checksum(kept.into_iter()));
    halt();
}
