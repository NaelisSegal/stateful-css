use os::*;

// Draw with the arrows. Space lifts the
// pen or puts it down. Esc stops.
struct Pen {
    x: u16,
    y: u16,
    down: bool,
}

fn main() {
    clear();
    let mut p = Pen {
        x: 40,
        y: 20,
        down: true,
    };
    loop {
        dot(p.x, p.y, true);
        let k = key();
        if !p.down {
            dot(p.x, p.y, false);
        }
        match k {
            LEFT if p.x > 0 => p.x -= 1,
            RIGHT if p.x < 79 => p.x += 1,
            UP if p.y > 0 => p.y -= 1,
            DOWN if p.y < 39 => p.y += 1,
            32 => p.down = !p.down,
            ESCAPE => break,
            _ => {}
        }
    }
    go(0, 19);
}
