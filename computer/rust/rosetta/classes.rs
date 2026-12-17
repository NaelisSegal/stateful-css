use os::*;

// Rosetta Code: Classes
struct Counter {
    count: u16,
    step: u16,
}

impl Counter {
    fn new(step: u16) -> Counter {
        Counter { count: 0, step: step }
    }

    fn tick(&mut self) -> u16 {
        self.count += self.step;
        self.count
    }
}

trait Shape {
    fn area(&self) -> u16;
    fn name(&self) -> &'static str;
}

struct Square {
    side: u16,
}

struct Rect {
    w: u16,
    h: u16,
}

impl Shape for Square {
    fn area(&self) -> u16 {
        self.side * self.side
    }
    fn name(&self) -> &'static str {
        "square"
    }
}

impl Shape for Rect {
    fn area(&self) -> u16 {
        self.w * self.h
    }
    fn name(&self) -> &'static str {
        "rectangle"
    }
}

fn main() {
    let mut c = Counter::new(3);
    c.tick();
    c.tick();
    number(c.tick());
    put('\n');
    let s = Square { side: 7 };
    let r = Rect { w: 3, h: 5 };
    print(s.name());
    put(' ');
    number(s.area());
    put('\n');
    print(r.name());
    put(' ');
    number(r.area());
    put('\n');
}
