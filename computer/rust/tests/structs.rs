#[path = "../machine.rs"]
mod machine;
use machine::*;

#[derive(Clone, Copy)]
struct Point {
    x: u16,
    y: u16,
}

#[derive(Clone, Copy, PartialEq)]
enum Colour { Red, Green, Blue }

struct Shape {
    corners: [Point; 3],
    colour: Colour,
    name: u16,
    seen: bool,
}

impl Point {
    fn new(x: u16, y: u16) -> Point {
        Point { x, y }
    }

    fn plus(self, other: Point) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y }
    }

    fn mix(&self) -> u16 {
        self.x * 100 + self.y
    }

    fn flip(&mut self) {
        let x = self.x;
        self.x = self.y;
        self.y = x;
    }
}

impl Shape {
    fn centre(&self) -> Point {
        let mut sum = Point::new(0, 0);
        for i in 0..3 {
            sum = sum.plus(self.corners[i]);
        }
        Point { x: sum.x / 3, y: sum.y / 3 }
    }

    fn next(&mut self) -> &mut Point {
        self.name += 1;
        self.seen = !self.seen;
        &mut self.corners[(self.name % 3) as usize]
    }

    fn paint(&mut self, colour: Colour) -> bool {
        let same = self.colour == colour;
        self.colour = colour;
        same
    }
}

trait Width {
    fn width(&self) -> u16;
    fn wider(&self, than: &Self) -> bool;
}

impl Width for Point {
    fn width(&self) -> u16 {
        if self.x > self.y { self.x - self.y } else { self.y - self.x }
    }
    fn wider(&self, than: &Self) -> bool {
        self.width() > than.width()
    }
}

impl Width for Colour {
    fn width(&self) -> u16 {
        match self {
            Colour::Red => 3,
            Colour::Green => 5,
            Colour::Blue => 4,
        }
    }
    fn wider(&self, than: &Colour) -> bool {
        self.width() > than.width()
    }
}

fn change(mut p: Point, by: u16) -> Point {
    p.x += by;
    p.flip();
    p
}

fn pick(a: bool, p: Point, q: Point) -> Point {
    if a { p } else if q.x > 50 { Point { x: 1, y: 2 } } else { q }
}

fn lots(a: Point, b: u16, c: &Point, d: u16, e: Point, f: bool, g: u16) -> Point {
    let h = b + d + g;
    Point { x: a.x + c.x * 2 + e.x * 3 + h, y: if f { a.y } else { e.y + c.y } }
}

fn main() {
    let mut s = Shape {
        corners: [Point { x: 3, y: 10 }, Point { x: 30, y: 40 }, Point::new(9, 7)],
        colour: Colour::Green,
        seen: false,
        name: 4,
    };
    store(0xD000, s.centre().mix());
    s.next().x = 77;
    *s.next() = Point { x: 1, y: 2 };
    s.next().flip();
    for i in 0..3 {
        store(0xD001 + i, s.corners[i as usize].mix());
    }
    store(0xD004, s.name * 2 + s.seen as u16);
    store(0xD005, s.paint(Colour::Blue) as u16 + s.paint(Colour::Blue) as u16 * 2);
    store(0xD006, s.colour as u16);
    let p = change(s.corners[0], 5);
    store(0xD007, p.mix());
    store(0xD008, s.corners[0].mix());
    store(0xD009, pick(true, p, s.corners[1]).mix() + pick(false, p, s.corners[1]).mix());
    store(0xD00A, p.width() * 100 + s.colour.width() * 10 + Colour::Red.width());
    store(0xD00B, p.wider(&s.corners[2]) as u16 + Colour::Green.wider(&s.colour) as u16 * 2);
    let q = lots(p, 1, &s.corners[1], 2, Point { x: 5, y: 6 }, p.x > 3, 3);
    store(0xD00C, q.mix());
    store(0xD00D, lots(q, 1, &p, 2, p, false, q.width()).mix());
    let mut line = [p; 4];
    line[2].y = 500;
    line[3] = line[2].plus(q);
    let copy = line;
    line[0].x = 0;
    store(0xD00E, copy[0].x + copy[3].mix());
    let r = &mut line[1];
    r.x = 8;
    r.flip();
    store(0xD00F, line[1].mix());
    // what is on the right comes first, and can change what is on the left
    let mut n = Point::new(1, 1);
    line[n.x as usize] = { n.x = 3; Point { x: n.x, y: n.y } };
    store(0xD010, line[3].mix() + line[1].mix());
    store(0xFFFF, s.centre().mix());
    halt();
}
