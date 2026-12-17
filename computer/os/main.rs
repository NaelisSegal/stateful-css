// A small operating system for the computer in CSS. It has named files that are kept in memory,
// an editor, and a Rust compiler, and it runs one program at a time.
//
//   0000   this system, and its own memory
//   1300   POOL, the files: for each its length, its characters, and two zeros
//   2800   COMPILER, with its own memory up to 9AF0, where it leaves its report
//   9B00   PROGRAM, what the compiler made, with its memory up to DCB0
//   DCE0   the screen
//   E000   the stack, down from the top
#[path = "../rust/machine.rs"]
mod machine;
mod os;
use os::*;

const POOL: u16 = 0x1300;
const POOL_END: u16 = 0x2800;
const COMPILER: u16 = 0x2800;
const REPORT: u16 = 0x9AF0; // what went wrong, where, in which file, and how long the program is
const SOURCE: u16 = 0x9AF5; // the text to compile
const PROGRAM: u16 = 0x9B00;
const PROGRAM_END: u16 = 0xDCB0;

const FILES: usize = 24;
const NAME: usize = 12; // letters in a name
const NONE: u16 = 0xFFFF;
const ROWS: u16 = 19; // of text in the editor
const WIDEST: u16 = 39; // characters in a line of a file

struct System {
    // the files. `place` is an address in the pool, or a number below 16 for a text that came
    // with the page
    names: [[u16; NAME]; FILES],
    place: [u16; FILES],
    files: u16,
    free: u16, // the first word of the pool that isn't used
    made: u16, // the file that the program in memory is from, or NONE

    // what was typed, and how much
    line: [u16; 40],
    long: u16,

    // The editor. It works on the last file of the pool, so there is room after it. These are
    // addresses: where its text starts and ends, and the character at the cursor.
    text: u16,
    end: u16,
    at: u16,
    row: u16,
    col: u16,
    rows: [u16; ROWS as usize], // how long the line in each row is, or NONE after the end
}

// The files that come with the page: their names, and the number of their text.
fn supplied(n: u16) -> &'static str {
    match n {
        0 => "hello",
        1 => "guess",
        2 => "draw",
        3 => "primes",
        _ => "",
    }
}

fn reason(why: u16) -> &'static str {
    match why {
        1 => "I don't know this character",
        2 => "This number doesn't fit",
        3 => "Something else should be here",
        4 => "This can't be outside a function",
        5 => "I don't know this type",
        6 => "This isn't a value",
        7 => "I don't know this name",
        8 => "This name is taken",
        9 => "The types don't match",
        10 => "This isn't mut",
        11 => "This can't be changed",
        12 => "This has to be a constant",
        13 => "Not the right number of arguments",
        14 => "This is past the end of the array",
        15 => "This divides by zero",
        16 => "There is no loop here",
        21 => "The program is too long",
        23 => "There is no fn main",
        24 => "I can't compile this yet",
        25 => "Something is missing",
        26 => "This can't be copied",
        27 => "Please write the type of this number",
        _ => "This is too much for me",
    }
}

fn cell(row: u16) -> u16 {
    SCREEN + row * WIDE
}

impl System {
    // ---- files ----

    fn supply(&mut self) {
        loop {
            let name = supplied(self.files).as_bytes();
            if name.len() == 0 {
                return;
            }
            let i = self.files as usize;
            for j in 0..name.len() {
                self.names[i][j] = name[j] as u16;
            }
            // text 1 is the list of the system's functions
            self.place[i] = if i == 0 { 0 } else { self.files + 1 };
            self.files += 1;
        }
    }

    // The file whose name was typed after the command, or NONE.
    fn find(&self, from: u16) -> u16 {
        for i in 0..self.files {
            let mut j = 0;
            while j < NAME && self.names[i as usize][j] == self.typed(from + j as u16) {
                j += 1;
            }
            if j == NAME {
                return i;
            }
        }
        NONE
    }

    fn typed(&self, at: u16) -> u16 {
        if at < self.long { self.line[at as usize] } else { 0 }
    }

    // Gives how long it is.
    fn print_name(&self, file: u16) -> u16 {
        for j in 0..NAME {
            let c = self.names[file as usize][j];
            if c == 0 {
                return j as u16;
            }
            put(c as u8 as char);
        }
        NAME as u16
    }

    // A new file, with what most programs start with.
    fn create(&mut self, from: u16) -> u16 {
        if self.files as usize == FILES || self.free + 80 > POOL_END || self.long - from > NAME as u16 {
            return NONE;
        }
        let i = self.files;
        for j in 0..NAME {
            self.names[i as usize][j] = self.typed(from + j as u16);
        }
        self.files += 1;
        self.place[i as usize] = self.free;
        let start = "use os::*;\n\nfn main() {\n    \n}\n".as_bytes();
        store(self.free, start.len() as u16);
        for j in 0..start.len() {
            store(self.free + 1 + j as u16, start[j] as u16);
        }
        self.finish(self.free + 1 + start.len() as u16);
        i
    }

    // This is where the last file of the pool ends.
    fn finish(&mut self, end: u16) {
        store(end, 0);
        store(end + 1, 0);
        self.free = end + 2;
    }

    // Take a file's words out of the pool.
    fn remove(&mut self, file: u16) {
        let place = self.place[file as usize];
        if place < 16 {
            return;
        }
        let size = load(place) + 3;
        copy(place + size, place, self.free - place - size);
        self.free -= size;
        for i in 0..self.files as usize {
            if self.place[i] > place {
                self.place[i] -= size;
            }
        }
    }

    // Make it the last file of the pool. False if there is no room.
    fn bring_last(&mut self, file: u16) -> bool {
        let place = self.place[file as usize];
        if place < 16 {
            text_file(place);
            let size = text_len();
            if size + 10 > POOL_END - self.free {
                return false;
            }
            let to = self.free + 1;
            store(self.free, size);
            for i in 0..size {
                store(to + i, text(i));
            }
            self.place[file as usize] = self.free;
            self.finish(to + size);
            return true;
        }
        let size = load(place) + 3;
        if place + size != self.free {
            if size + 10 > POOL_END - self.free {
                return false;
            }
            copy(place, self.free, size);
            self.free += size;
            self.remove(file);
            self.place[file as usize] = self.free - size;
        }
        true
    }

    // ---- commands ----

    fn read_line(&mut self) {
        print("> ");
        self.long = 0;
        loop {
            let c = read_key();
            if c == ENTER {
                put('\n');
                return;
            }
            if c == BACKSPACE && self.long > 0 {
                self.long -= 1;
                back();
            }
            if c >= 32 && self.long < 36 {
                self.line[self.long as usize] = c;
                self.long += 1;
                put(c as u8 as char);
            }
        }
    }

    fn command(&mut self) {
        self.read_line();
        let first = self.typed(0);
        let mut at = 0;
        while at < self.long && self.line[at as usize] != 32 {
            at += 1;
        }
        while self.typed(at) == 32 {
            at += 1;
        }
        // the first letter of a command is enough
        if first == 0 {
            return;
        }
        if first == 'h' as u16 {
            help();
            return;
        }
        if first == 'l' as u16 {
            self.list();
            return;
        }
        if first == 'c' as u16 {
            clear();
            return;
        }
        if first != 'e' as u16 && first != 'r' as u16 && first != 'd' as u16 {
            print("There is no such command. Try help\n");
            return;
        }
        if at == self.long {
            print("Which file? Try list\n");
            return;
        }
        let mut file = self.find(at);
        if file == NONE && first == 'e' as u16 {
            file = self.create(at);
            if file == NONE {
                print("There is no room, or the name is long\n");
                return;
            }
        }
        if file == NONE {
            print("There is no such file. Try list\n");
        } else if first == 'e' as u16 {
            self.edit(file);
        } else if first == 'r' as u16 {
            self.run(file);
        } else {
            self.delete(file);
        }
    }

    fn list(&self) {
        let mut long = 0;
        for i in 0..self.files {
            // does the longest name still fit, with its spaces?
            if long > WIDE - NAME as u16 - 3 {
                put('\n');
                long = 0;
            }
            long += self.print_name(i) + 2;
            print("  ");
        }
        put('\n');
        number(POOL_END - self.free);
        print(" letters free\n");
    }

    fn delete(&mut self, file: u16) {
        self.made = NONE;
        self.remove(file);
        self.files -= 1;
        self.names[file as usize] = self.names[self.files as usize];
        self.place[file as usize] = self.place[self.files as usize];
    }

    fn run(&mut self, file: u16) {
        if self.made == file {
            self.start();
            return;
        }
        self.made = NONE;
        print("Compiling...\n");
        let source = self.place[file as usize];
        store(SOURCE, source);
        if call(COMPILER) != 0 {
            print("The compiler stopped\n");
            return;
        }
        let why = load(REPORT);
        if why != 0 {
            let mut line = 1;
            text_file(source);
            for i in 0..load(REPORT + 1) {
                if text(i) == 10 {
                    line += 1;
                }
            }
            print("Line ");
            number(line);
            print(": ");
            print(reason(why));
            end_line();
            return;
        }
        if load(REPORT + 3) + load(REPORT + 4) > PROGRAM_END - PROGRAM {
            print("It needs too much memory\n");
            return;
        }
        self.made = file;
        self.start();
    }

    fn start(&self) {
        if call(PROGRAM) != 0 {
            end_line();
            print("The program panicked");
        }
        end_line();
    }

    // ---- the editor ----

    fn edit(&mut self, file: u16) {
        self.made = NONE;
        if !self.bring_last(file) {
            print("There is no room\n");
            return;
        }
        let place = self.place[file as usize];
        clear();
        go(0, ROWS);
        print("Esc to leave   ");
        self.print_name(file);
        self.text = place + 1;
        self.end = self.text + load(place);
        // a line end after the last line, so that every line has one
        store(self.end, 10);
        self.at = self.text;
        self.row = 0;
        self.col = 0;
        let mut p = self.text;
        for r in 0..ROWS {
            p = self.draw_row(r, p);
        }
        loop {
            go(self.col, self.row);
            let c = read_key();
            match c {
                ESCAPE => break,
                LEFT => self.left(),
                RIGHT => self.right(),
                UP => if !self.up(self.col) {
                    self.at -= self.col;
                    self.col = 0;
                },
                DOWN => {
                    self.down();
                }
                ENTER => self.new_line(),
                BACKSPACE => if self.col > 0 { self.erase(1) } else { self.join() },
                32..=126 => {
                    // a } goes back to where its block started
                    if c == '}' as u16 && self.col >= 4 && self.spaces() == self.col {
                        self.erase(4);
                    }
                    self.insert(c, 1);
                }
                _ => {}
            }
        }
        store(place, self.end - self.text);
        self.finish(self.end);
        clear();
    }

    // Show the line that starts at an address, or nothing if that is 0. Gives the next one's.
    fn draw_row(&mut self, row: u16, start: u16) -> u16 {
        clear_row(row);
        if start == 0 {
            self.rows[row as usize] = NONE;
            return 0;
        }
        let mut p = start;
        while load(p) != 10 {
            p += 1;
        }
        self.rows[row as usize] = p - start;
        copy(start, cell(row), p - start);
        if p == self.end { 0 } else { p + 1 }
    }

    fn left(&mut self) {
        if self.col > 0 {
            self.col -= 1;
            self.at -= 1;
        } else {
            self.up(WIDEST);
        }
    }

    fn right(&mut self) {
        if self.col < self.rows[self.row as usize] {
            self.col += 1;
            self.at += 1;
        } else {
            let col = self.col;
            self.col = 0;
            self.at -= col;
            if !self.down() {
                self.col = col;
                self.at += col;
            }
        }
    }

    // To the line above, in this column or at its end. False if there is none.
    fn up(&mut self, col: u16) -> bool {
        let start = self.at - self.col;
        if start == self.text {
            return false;
        }
        if self.row == 0 {
            copy(SCREEN, cell(1), cell(ROWS - 1) - SCREEN);
            self.open_row(0);
            let mut p = start - 1;
            while p > self.text && load(p - 1) != 10 {
                p -= 1;
            }
            self.draw_row(0, p);
        } else {
            self.row -= 1;
        }
        let long = self.rows[self.row as usize];
        self.col = if col > long { long } else { col };
        self.at = start - 1 - long + self.col;
        true
    }

    fn down(&mut self) -> bool {
        let end = self.at - self.col + self.rows[self.row as usize];
        if end == self.end {
            return false;
        }
        if self.row == ROWS - 1 {
            self.scroll();
            self.draw_row(ROWS - 1, end + 1);
        }
        self.row += 1;
        let long = self.rows[self.row as usize];
        if self.col > long {
            self.col = long;
        }
        self.at = end + 1 + self.col;
        true
    }

    // Move everything up a row. The last row stays.
    fn scroll(&mut self) {
        copy(cell(1), SCREEN, cell(ROWS - 1) - SCREEN);
        self.close_row(0);
        self.row -= 1;
    }

    // The same for the lengths of the rows, from one of them on: make room for a row, or take
    // one out.
    fn open_row(&mut self, row: u16) {
        let mut r = ROWS as usize - 1;
        while r > row as usize {
            self.rows[r] = self.rows[r - 1];
            r -= 1;
        }
    }

    fn close_row(&mut self, row: u16) {
        for r in row as usize..ROWS as usize - 1 {
            self.rows[r] = self.rows[r + 1];
        }
    }

    // How many spaces the line starts with, up to the cursor.
    fn spaces(&self) -> u16 {
        let start = self.at - self.col;
        let mut n = 0;
        while n < self.col && load(start + n) == 32 {
            n += 1;
        }
        n
    }

    // Put some of the same character in the line.
    fn insert(&mut self, c: u16, n: u16) {
        let long = self.rows[self.row as usize] + n;
        if long > WIDEST || self.end + n + 4 > POOL_END {
            return;
        }
        let to = cell(self.row) + self.col;
        copy(self.at, self.at + n, self.end + 1 - self.at);
        copy(to, to + n, WIDE - n - self.col);
        for i in 0..n {
            store(self.at + i, c);
            store(to + i, c);
        }
        self.rows[self.row as usize] = long;
        self.end += n;
        self.at += n;
        self.col += n;
    }

    // Take out some characters before the cursor, in the same line.
    fn erase(&mut self, n: u16) {
        let from = cell(self.row) + self.col;
        let long = self.rows[self.row as usize];
        copy(self.at, self.at - n, self.end + 1 - self.at);
        copy(from, from - n, long - self.col);
        for i in 0..n {
            store(cell(self.row) + long - 1 - i, 0);
        }
        self.rows[self.row as usize] = long - n;
        self.end -= n;
        self.at -= n;
        self.col -= n;
    }

    fn new_line(&mut self) {
        if self.end + 5 > POOL_END {
            return;
        }
        // start the new line as far in as this one, or further after a {
        let mut far = self.spaces();
        if self.col > 0 && load(self.at - 1) == '{' as u16 {
            far += 4;
        }
        copy(self.at, self.at + 1, self.end + 1 - self.at);
        store(self.at, 10);
        self.end += 1;
        if self.row == ROWS - 1 {
            self.scroll();
        }
        let row = self.row;
        let rest = self.rows[row as usize] - self.col;
        let from = cell(row) + self.col;
        let next = cell(row + 1);
        copy(next, next + WIDE, cell(ROWS - 1) - next);
        self.open_row(row + 1);
        clear_row(row + 1);
        copy(from, next, rest);
        for i in 0..rest {
            store(from + i, 0);
        }
        self.rows[row as usize] = self.col;
        self.rows[row as usize + 1] = rest;
        self.row += 1;
        self.col = 0;
        self.at += 1;
        if far > 0 {
            self.insert(32, far);
        }
    }

    // Take out the line end before the cursor.
    fn join(&mut self) {
        let start = self.at;
        let rest = self.rows[self.row as usize];
        if !self.up(WIDEST) {
            return;
        }
        if self.col + rest > WIDEST {
            // it doesn't fit
            self.at -= self.col;
            self.col = 0;
            self.down();
            return;
        }
        let row = self.row;
        let below = cell(row + 1);
        copy(start, self.at, self.end + 1 - start);
        self.end -= 1;
        copy(below, cell(row) + self.col, rest);
        self.rows[row as usize] = self.col + rest;
        copy(below + WIDE, below, cell(ROWS - 1) - below);
        self.close_row(row + 1);
        // the line that comes up into the last row
        let mut p = self.at - self.col;
        for r in row..ROWS - 1 {
            let long = self.rows[r as usize];
            if long == NONE {
                p = self.end + 1;
                break;
            }
            p += long + 1;
        }
        self.draw_row(ROWS - 1, if p > self.end { 0 } else { p });
    }
}

fn help() {
    print("list            the files\n");
    print("edit name       change or make a file\n");
    print("run name        compile and run it\n");
    print("delete name\n");
    print("clear           empty the screen\n");
    print("One letter is enough: r hello\n");
}

fn main() {
    let mut s = System {
        names: [[0; NAME]; FILES],
        place: [0; FILES],
        files: 0,
        free: POOL,
        made: NONE,
        line: [0; 40],
        long: 0,
        text: 0,
        end: 0,
        at: 0,
        row: 0,
        col: 0,
        rows: [0; ROWS as usize],
    };
    clear();
    print("Cascade C12. Type help and Enter.\n");
    s.supply();
    loop {
        s.command();
    }
}
