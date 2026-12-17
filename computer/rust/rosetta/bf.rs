use os::*;

// A Brainfuck interpreter, running a program that prints Hello World!
fn main() {
    let code = "++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.".as_bytes();
    // where each bracket's partner is
    let mut pair = [0u16; 128];
    let mut stack = [0u16; 16];
    let mut top = 0;
    for i in 0..code.len() {
        if code[i] == b'[' {
            stack[top] = i as u16;
            top += 1;
        } else if code[i] == b']' {
            top -= 1;
            pair[i] = stack[top];
            pair[stack[top] as usize] = i as u16;
        }
    }
    let mut cells = [0u8; 64];
    let mut p = 0;
    let mut pc = 0;
    let mut steps = 0u16;
    while pc < code.len() {
        match code[pc] {
            b'>' => p += 1,
            b'<' => p -= 1,
            b'+' => cells[p] += 1,
            b'-' => cells[p] -= 1,
            b'.' => put(cells[p] as char),
            b'[' => if cells[p] == 0 { pc = pair[pc] as usize; },
            b']' => if cells[p] != 0 { pc = pair[pc] as usize; },
            _ => {}
        }
        pc += 1;
        steps += 1;
    }
    print("\n");
    number(steps);
    print(" steps\n");
}
