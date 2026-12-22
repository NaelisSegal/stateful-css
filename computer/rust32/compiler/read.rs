// Characters to tokens, and the table of names.
use super::*;

pub fn is_digit(c: u32) -> bool {
    c >= 48 && c <= 57
}

pub fn is_letter(c: u32) -> bool {
    c >= 97 && c <= 122 || c >= 65 && c <= 90 || c == 95
}

// the value of a hex digit, or 16
fn digit(c: u32) -> u32 {
    if is_digit(c) {
        c - 48
    } else if c >= 97 && c <= 102 {
        c - 87
    } else if c >= 65 && c <= 70 {
        c - 55
    } else {
        16
    }
}

// The length of a name and 16 bits that depend on all its letters.
fn name_key(hash: u32, len: u32) -> u32 {
    len << 16 | (hash ^ hash >> 8) & 0xFFFF
}

fn keyword(n: u32) -> Tok {
    match n {
        1 => Tok::As,
        2 => Tok::Break,
        3 => Tok::Const,
        4 => Tok::Continue,
        5 => Tok::Else,
        6 => Tok::Enum,
        7 => Tok::False,
        8 => Tok::Fn,
        9 => Tok::For,
        10 => Tok::If,
        11 => Tok::Impl,
        12 => Tok::In,
        13 => Tok::Let,
        14 => Tok::Loop,
        15 => Tok::Match,
        16 => Tok::Mod,
        17 => Tok::Mut,
        18 => Tok::Pub,
        19 => Tok::Return,
        20 => Tok::Struct,
        21 => Tok::Trait,
        22 => Tok::True,
        23 => Tok::Use,
        _ => Tok::While,
    }
}

impl Compiler {
    pub fn open_file(&mut self, file: u32) {
        self.go_to(file, 0);
    }

    // Read a file from this place on.
    pub fn go_to(&mut self, file: u32, at: u32) {
        self.in_file(file);
        self.next = at;
        self.want_at = NONE;
        self.advance();
    }

    // And back to where the mark is, in the file that was read before.
    pub fn come_back(&mut self, mark: &Mark, file: u32) {
        self.in_file(file);
        self.reread(mark);
    }

    fn in_file(&mut self, file: u32) {
        self.file = file;
        self.look_around();
        self.choose(file);
        self.end = text_len();
    }

    // Only the first file can be one in memory.
    pub fn choose(&self, file: u32) {
        text_file(if file == 0 { self.source } else { file });
    }

    // Read the next token. Most of the time goes here, so it doesn't use other functions much.
    pub fn advance(&mut self) {
        let mut at = self.next;
        let mut c = text(at);
        loop {
            while c == 32 || c == 10 {
                at += 1;
                c = text(at);
            }
            if c == 47 && text(at + 1) == 47 {
                at = self.skip_line(at);
            } else if c == 47 && text(at + 1) == 42 {
                at = self.skip_comment(at + 2);
            } else if c == 9 || c == 13 {
                at += 1;
            } else {
                break;
            }
            c = text(at);
        }
        self.at = at;
        if is_letter(c) {
            self.next = at;
            if c == 95 && text(at + 1) == 95 && self.file != PRELUDE {
                // those are the names of what is in the prelude and not in std
                self.fail(Why::NotYet);
            }
            self.read_name(c);
        } else if is_digit(c) {
            self.next = at;
            self.read_number();
        } else if at >= self.end {
            self.next = at;
            self.tok = Tok::End;
        } else {
            self.next = at + 1;
            self.tok = self.read_sign(c);
        }
    }

    fn skip_line(&self, start: u32) -> u32 {
        let mut at = start;
        while text(at) != 10 && at < self.end {
            at += 1;
        }
        at
    }

    // The rest of a /* */, which can have others in it.
    fn skip_comment(&mut self, start: u32) -> u32 {
        let mut at = start;
        let mut depth = 1u32;
        while depth != 0 {
            let two = text(at) << 8 | text(at + 1);
            at += 1;
            if two == 0x2F2A {
                depth += 1;
                at += 1;
            } else if two == 0x2A2F {
                depth -= 1;
                at += 1;
            } else if at > self.end {
                self.at = self.end;
                self.fail(Why::Expected);
            }
        }
        at
    }

    // Its letters go to `word`, where find_name looks at them. Only the place of a name in the
    // source is kept, and not its letters.
    fn read_name(&mut self, first: u32) {
        let mut c = first;
        let start = self.next;
        let mut at = start;
        let mut hash = 0u32;
        loop {
            self.word[(at - start & 31) as usize] = c;
            hash = hash.wrapping_mul(31).wrapping_add(c);
            at += 1;
            c = text(at);
            // small letters are tried first, as most are
            if !(c >= 97 && c <= 122 || is_letter(c) || is_digit(c)) {
                break;
            }
        }
        self.next = at;
        // b'a' is a byte
        if c == 39 && at == start + 1 && first == 98 {
            self.next = at + 1;
            if text(at + 1) == 92 && text(at + 2) == 117 {
                self.fail(Why::Character);
            }
            self.read_char();
            self.tok = Tok::Byte;
            return;
        }
        let len = at - start;
        if len > 31 {
            self.fail(Why::TooMany);
        }
        let n = self.find_name(name_key(hash, len), len, start);
        self.num = n;
        self.tok = if n > KEYWORDS { Tok::Name } else { keyword(n) };
    }

    // The number of the name whose letters are in `word`. Names are numbered from 1, so that the
    // same name is the same number.
    fn find_name(&mut self, key: u32, len: u32, start: u32) -> u32 {
        let mut n = self.buckets[(key & 0xFF) as usize];
        while n != 0 {
            let link = self.name_link[n as usize];
            if link & 0xFFFFF000 == key & 0xFFFFF000 {
                let at = self.name_at[n as usize];
                let mut i = 0;
                self.choose(self.name_member[n as usize] >> 12);
                while i < len && text(at + i) == self.word[i as usize] {
                    i += 1;
                }
                self.choose(self.file);
                if i == len {
                    return n;
                }
            }
            n = link & 0xFFF;
        }
        if self.is_reserved(len) {
            self.fail(Why::Expected);
        }
        let n = self.add_name(start, key);
        self.name_member[n as usize] = self.file << 12;
        n
    }

    // Put the letters of a name in `word`.
    pub fn spell(&mut self, n: usize, len: u32) {
        self.choose(self.name_member[n] >> 12);
        let at = self.name_at[n];
        for i in 0..len {
            self.word[i as usize] = text(at + i);
        }
    }

    // Words that Rust keeps for itself and that mean nothing here.
    fn is_reserved(&self, len: u32) -> bool {
        let words = match self.word[0] {
            97 => "abstract async await ",
            98 => "become box ",
            100 => "do dyn ",
            101 => "extern ",
            102 => "final ",
            109 => "macro ",
            111 => "override ",
            112 => "priv ",
            114 => "ref ",
            116 => "try typeof ",
            117 => "unsafe unsized ",
            118 => "virtual ",
            121 => "yield ",
            _ => return false,
        };
        let words = words.as_bytes();
        let mut same = 0; // letters, or 100 after one that differs
        for i in 0..words.len() {
            let c = words[i] as u32;
            if c == 32 {
                if same == len {
                    return true;
                }
                same = 0;
            } else {
                if same < len && c == self.word[(same & 31) as usize] {
                    same += 1;
                } else {
                    same = 100;
                }
            }
        }
        false
    }

    fn add_name(&mut self, at: u32, key: u32) -> u32 {
        self.names += 1;
        let n = self.names as usize;
        if n >= NAMES {
            self.fail(Why::TooMany);
        }
        let bucket = (key & 0xFF) as usize;
        self.name_at[n] = at;
        self.name_link[n] = key & 0xFFFFF000 | self.buckets[bucket];
        self.buckets[bucket] = n as u32;
        n as u32
    }

    // Is the character before this one a ) or ]? Then an & is an operator.
    fn after_bracket(&self, from: u32) -> bool {
        let mut at = from;
        while text(at) == 32 {
            at -= 1;
        }
        text(at) == 41 || text(at) == 93
    }

    // Skip the rest of a { } without making tokens of it. Note the names after an &: they need
    // an address, so they can't be kept in a register.
    pub fn skip_body(&mut self) {
        let mut at = self.next;
        let mut depth = 1u32;
        while depth != 0 {
            let c = text(at);
            at += 1;
            if c == 32 || c >= 97 && c <= 122 {
                continue;
            }
            match c {
                123 => depth += 1,
                125 => depth -= 1,
                38 => if text(at) == 38 {
                    at += 1;
                } else if !self.after_bracket(at - 2) {
                    self.next = at;
                    self.advance();
                    self.take(Tok::Mut);
                    at = self.at;
                    if self.tok == Tok::Name && !self.noted && self.file != PRELUDE {
                        if self.taken as usize >= TAKEN {
                            self.fail(Why::TooMany);
                        }
                        self.taken_name[self.taken as usize] = self.num;
                        self.taken += 1;
                    }
                },
                47 => if text(at) == 47 { at = self.skip_line(at) } else if text(at) == 42 { at = self.skip_comment(at + 1) },
                34 => {
                    self.next = at;
                    self.read_string();
                    at = self.next;
                }
                39 => {
                    self.next = at;
                    self.read_quote();
                    at = self.next;
                }
                0 => if at > self.end {
                    self.at = self.end;
                    self.fail(Why::Expected);
                },
                _ => {}
            }
        }
        self.next = at;
        self.advance();
    }

    // Number the words that mean something to the compiler.
    pub fn add_words(&mut self) {
        self.choose(PRELUDE);
        let mut hash = 0u32;
        let mut at = 3;
        for i in 3..text_len() {
            let c = text(i);
            if c == 32 || c == 10 {
                let n = self.add_name(at, name_key(hash, i - at));
                self.name_member[n as usize] = PRELUDE << 12;
                if c == 10 {
                    break;
                }
                at = i + 1;
                hash = 0;
            } else {
                hash = hash.wrapping_mul(31).wrapping_add(c);
            }
        }
    }

    fn read_number(&mut self) {
        let mut base = 10;
        if text(self.next) == 48 {
            match text(self.next + 1) {
                120 => base = 16,
                98 => base = 2,
                _ => {}
            }
            if base != 10 {
                self.next += 2;
            }
        }
        let mut n = 0;
        let mut digits: u32 = 0;
        loop {
            let c = text(self.next);
            if c != 95 {
                let d = digit(c);
                if d >= base {
                    break;
                }
                // too big for a word?
                if n > (4294967295 - d) / base {
                    self.fail(Why::Number);
                }
                n = n * base + d;
                digits = 1;
            }
            self.next += 1;
        }
        // a type can come straight after it, and is left for the next token
        let c = text(self.next);
        if digits == 0 || is_letter(c) && c != 117 && c != 105 || is_digit(c) {
            self.fail(Why::Number);
        }
        self.tok = Tok::Num;
        self.num = n;
    }

    // After a ': a character, 'static, or the name of a loop or lifetime.
    fn read_quote(&mut self) -> Tok {
        let c = text(self.next);
        if is_letter(c) && text(self.next + 1) != 39 {
            self.read_name(c);
            if self.tok != Tok::Name {
                self.fail(Why::Expected);
            }
            return if self.num == N_STATIC { Tok::Static } else { Tok::Life };
        }
        self.read_char();
        Tok::Char
    }

    // What comes after a \ stands for this.
    fn escape(&mut self) -> u32 {
        let c = text(self.next);
        self.next += 1;
        let hex = c == 120;
        if hex || c == 117 {
            // \x41 or \u{1F40B}
            if !hex && !self.also(123) {
                self.fail(Why::Character);
            }
            let mut n = 0;
            let mut digits = 0;
            loop {
                let d = digit(text(self.next));
                if d == 16 {
                    break;
                }
                n = n << 4 | d;
                digits += 1;
                self.next += 1;
                if digits == if hex { 2 } else { 6 } {
                    break;
                }
            }
            let good = if hex { digits == 2 && n < 128 } else { digits != 0 && self.also(125) && n < 0x110000 && n >> 11 != 27 };
            if !good {
                self.fail(Why::Character);
            }
            return n;
        }
        match c {
            110 => 10,
            116 => 9,
            114 => 13,
            48 => 0,
            92 | 39 | 34 => c,
            _ => self.fail(Why::Character),
        }
    }

    fn read_char(&mut self) {
        let mut c = text(self.next);
        self.next += 1;
        if c == 92 {
            c = self.escape();
        } else if c == 39 || c < 32 || c > 126 {
            self.fail(Why::Character);
        }
        if text(self.next) != 39 {
            self.fail(Why::Character);
        }
        self.next += 1;
        self.num = c;
    }

    // A string stays in the source. Its token holds where the characters start.
    fn read_string(&mut self) {
        self.num = self.next;
        let mut c = text(self.next);
        while c != 34 {
            if c == 92 {
                self.next += 1;
            }
            self.next += 1;
            if self.next >= self.end {
                self.fail(Why::Character);
            }
            c = text(self.next);
        }
        self.next += 1;
    }

    // The character of a string at `next`, which moves on. 4294967295 is the end of it.
    pub fn string_char(&mut self) -> u32 {
        loop {
            let c = text(self.next);
            self.next += 1;
            if c == 34 {
                return 4294967295;
            }
            if c != 92 {
                if c > 126 || c < 32 && c != 10 {
                    self.fail(Why::Character);
                }
                return c;
            }
            if text(self.next) != 10 {
                return self.escape();
            }
            // a \ at the end of a line skips to the next character that isn't a space
            while text(self.next) == 32 || text(self.next) == 10 || text(self.next) == 9 {
                self.next += 1;
            }
        }
    }

    // A character of a string goes in the program as the bytes of UTF-8.
    pub fn emit_utf8(&mut self, c: u32) {
        if c < 128 {
            self.emit(c);
            return;
        }
        if c < 0x800 {
            self.emit(0xC0 | c >> 6);
        } else {
            if c < 0x10000 {
                self.emit(0xE0 | c >> 12);
            } else {
                self.emit(0xF0 | c >> 18);
                self.emit(0x80 | c >> 12 & 63);
            }
            self.emit(0x80 | c >> 6 & 63);
        }
        self.emit(0x80 | c & 63);
    }

    // Take one more character if it is this one.
    fn also(&mut self, c: u32) -> bool {
        if text(self.next) == c {
            self.next += 1;
            return true;
        }
        false
    }

    // One of two tokens, by whether a = comes next.
    fn with_set(&mut self, with: Tok, without: Tok) -> Tok {
        if self.also(61) { with } else { without }
    }

    fn read_sign(&mut self, c: u32) -> Tok {
        match c {
            46 => if self.also(46) { self.with_set(Tok::DotDotSame, Tok::DotDot) } else { Tok::Dot },
            44 => Tok::Comma,
            64 => Tok::At,
            59 => Tok::Semi,
            40 => Tok::LParen,
            41 => Tok::RParen,
            123 => Tok::LBrace,
            125 => Tok::RBrace,
            91 => Tok::LBracket,
            93 => Tok::RBracket,
            58 => if self.also(58) { Tok::PathSep } else { Tok::Colon },
            61 => if self.also(62) { Tok::FatArrow } else { self.with_set(Tok::Same, Tok::Assign) },
            35 => Tok::Hash,
            63 => Tok::Question,
            39 => self.read_quote(),
            34 => {
                self.read_string();
                Tok::Str
            }
            43 => self.with_set(Tok::PlusSet, Tok::Plus),
            45 => if self.also(62) { Tok::Arrow } else { self.with_set(Tok::MinusSet, Tok::Minus) },
            42 => self.with_set(Tok::StarSet, Tok::Star),
            47 => self.with_set(Tok::SlashSet, Tok::Slash),
            37 => self.with_set(Tok::PercentSet, Tok::Percent),
            94 => self.with_set(Tok::XorSet, Tok::Xor),
            33 => self.with_set(Tok::NotSame, Tok::Not),
            38 => if self.also(38) { Tok::AndAnd } else { self.with_set(Tok::AndSet, Tok::And) },
            124 => if self.also(124) { Tok::OrOr } else { self.with_set(Tok::OrSet, Tok::Or) },
            60 => if self.also(60) { self.with_set(Tok::ShlSet, Tok::Shl) } else { self.with_set(Tok::LessSame, Tok::Less) },
            62 => if self.also(62) { self.with_set(Tok::ShrSet, Tok::Shr) } else { self.with_set(Tok::MoreSame, Tok::More) },
            _ => self.fail(Why::Character),
        }
    }

    pub fn take(&mut self, tok: Tok) -> bool {
        if self.tok == tok {
            self.advance();
            return true;
        }
        false
    }

    pub fn expect(&mut self, tok: Tok) {
        if !self.take(tok) {
            self.fail(Why::Expected);
        }
    }

    pub fn expect_name(&mut self) -> u32 {
        let name = self.num;
        if (name >= N_SELF && name <= N_ANY || name == N_MOVE || name == N_WHERE || name == N_TYPE) && self.tok == Tok::Name {
            self.fail(Why::Expected);
        }
        self.expect(Tok::Name);
        name
    }

    // The name of a new variable. It can be _, which is never found again.
    pub fn new_name(&mut self) -> u32 {
        if self.take_name(N_ANY) {
            return N_ANY;
        }
        self.expect_name()
    }

    // Is the token this name?
    pub fn is(&self, name: u32) -> bool {
        self.tok == Tok::Name && self.num == name
    }

    pub fn take_name(&mut self, name: u32) -> bool {
        if self.is(name) {
            self.advance();
            return true;
        }
        false
    }

    pub fn mark(&self) -> Mark {
        Mark {
            tok: self.tok, num: self.num, at: self.at, next: self.next,
            pc: self.pc, top: self.top, frame: self.frame, data: self.data,
            strings: self.strings, fixes: self.fixes,
            notes: self.notes, paths: self.paths, homes: self.homes, regions: self.regions, flows: self.flows,
        }
    }

    // Read the source from there again, and keep the code.
    pub fn reread(&mut self, mark: &Mark) {
        self.tok = mark.tok;
        self.num = mark.num;
        self.at = mark.at;
        self.next = mark.next;
    }
}
