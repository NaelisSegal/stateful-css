use os::*;

// Rosetta Code: Bitmap/Bezier curves/Cubic, on the screen's 80 by 40 dots.
const STEPS: u16 = 200;

// a point between a and b, k steps of STEPS from a
fn lerp(a: u16, b: u16, k: u16) -> u16 {
    if b >= a {
        a + (b - a) * k / STEPS
    } else {
        a - (a - b) * k / STEPS
    }
}

fn main() {
    clear();
    let xs = [2u16, 20, 70, 77];
    let ys = [37u16, 0, 0, 37];
    for k in 0..STEPS + 1 {
        let mut x = xs;
        let mut y = ys;
        // de Casteljau: three rounds of points between points
        for round in 0..3 {
            for i in 0..3 - round {
                x[i] = lerp(x[i], x[i + 1], k);
                y[i] = lerp(y[i], y[i + 1], k);
            }
        }
        dot(x[0], y[0], true);
    }
    go(0, 19);
}
