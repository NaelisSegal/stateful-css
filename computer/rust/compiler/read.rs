// Characters to tokens, and the table of names.
use super::*;

fn is_digit(c: u16) -> bool {
    c >= 48 && c <= 57
}

fn is_letter(c: u16) -> bool {
    c >= 97 && c <= 122 || c >= 65 && c <= 90 || c == 95
}

// the value of a hex digit, or 16
fn digit(c: u16) -> u16 {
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

fn keyword(n: u16) -> Tok {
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
    pub fn open_file(&mut self, file: u16) {
        self.file = file;
        text_file(file);
        self.end = text_len();
        self.next = 0;
        self.advance();
    }

    pub fn advance(&mut self) {
        let mut at = self.next;
        let mut c = text(at);
        loop {
            if c == 32 || c == 10 || c == 13 || c == 9 {
                at += 1;
                c = text(at);
            } else if c == 47 && text(at + 1) == 47 {
                while c != 10 && at < self.end {
                    at += 1;
                    c = text(at);
                }
            } else {
                break;
            }
        }
        self.at = at;
        self.next = at + 1;
        if is_letter(c) {
            self.read_name(at);
        } else if is_digit(c) {
            self.next = at;
            self.read_number();
        } else if at >= self.end {
            self.next = at;
            self.tok = Tok::End;
        } else {
            self.tok = self.read_sign(c);
        }
    }

    fn read_name(&mut self, start: u16) {
        let mut hash = 0;
        let mut at = start;
        let mut c = text(at);
        while is_letter(c) || is_digit(c) {
            hash = (hash * 31 + c) & 0x7FF;
            at += 1;
            c = text(at);
        }
        self.next = at;
        // b'a' is a byte
        if c == 39 && at == start + 1 && text(start) == 98 {
            self.next = at + 1;
            self.read_char();
            self.tok = Tok::Byte;
            return;
        }
        let n = self.find_name(start, at - start, hash);
        self.num = n;
        self.tok = if n <= KEYWORDS { keyword(n) } else { Tok::Name };
    }

    // Names are numbered from 1, so that the same name is the same number.
    fn find_name(&mut self, start: u16, len: u16, hash: u16) -> u16 {
        if len > 31 {
            self.fail(Why::TooMany);
        }
        let key = len << 11 | hash;
        let mut n = self.buckets[hash as usize % BUCKETS];
        while n != 0 {
            if self.name_key[n as usize] == key {
                let mut at = self.name_at[n as usize];
                let mut i = 0;
                while i < len && self.letters[at as usize] == self.two_letters(start, i, len) {
                    i += 2;
                    at += 1;
                }
                if i >= len {
                    return n;
                }
            }
            n = self.name_next[n as usize];
        }
        let at = self.letter;
        let mut i = 0;
        while i < len {
            self.add_letters(self.two_letters(start, i, len));
            i += 2;
        }
        self.add_name(at, key)
    }

    // The letters of a name are kept two to a word.
    fn two_letters(&self, start: u16, i: u16, len: u16) -> u16 {
        let c = text(start + i);
        if i + 1 < len { c | text(start + i + 1) << 8 } else { c }
    }

    fn add_letters(&mut self, two: u16) {
        if self.letter as usize >= LETTERS {
            self.fail(Why::TooMany);
        }
        self.letters[self.letter as usize] = two;
        self.letter += 1;
    }

    fn add_name(&mut self, at: u16, key: u16) -> u16 {
        self.names += 1;
        let n = self.names as usize;
        if n >= NAMES {
            self.fail(Why::TooMany);
        }
        let bucket = (key & 0x7FF) as usize % BUCKETS;
        self.name_at[n] = at;
        self.name_key[n] = key;
        self.name_next[n] = self.buckets[bucket];
        self.buckets[bucket] = n as u16;
        n as u16
    }

    // Number the words that mean something to the compiler.
    pub fn add_words(&mut self) {
        let words = WORDS.as_bytes();
        let mut hash = 0;
        let mut len = 0;
        let mut at = 0;
        let mut last = 0;
        for i in 0..words.len() {
            let c = words[i] as u16;
            if c == 32 {
                if len & 1 != 0 {
                    self.add_letters(last);
                }
                self.add_name(at, len << 11 | hash);
                at = self.letter;
                hash = 0;
                len = 0;
            } else {
                if len & 1 != 0 {
                    self.add_letters(last | c << 8);
                }
                last = c;
                hash = (hash * 31 + c) & 0x7FF;
                len += 1;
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
        let mut digits: u16 = 0;
        loop {
            let c = text(self.next);
            if c != 95 {
                let d = digit(c);
                if d >= base {
                    break;
                }
                // too big for a word?
                if n > (65535 - d) / base {
                    self.fail(Why::Number);
                }
                n = n * base + d;
                digits = 1;
            }
            self.next += 1;
        }
        // a type can come straight after it, and is left for the next token
        let c = text(self.next);
        if digits == 0 || is_letter(c) && c != 117 || is_digit(c) {
            self.fail(Why::Number);
        }
        self.tok = Tok::Num;
        self.num = n;
    }

    // What a \ and this letter stand for.
    fn escape(&self, c: u16) -> u16 {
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
            c = self.escape(text(self.next));
            self.next += 1;
        } else if c == 39 || c < 32 {
            self.fail(Why::Character);
        }
        if text(self.next) != 39 || c > 126 {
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

    // The character of a string at `next`, which moves on. 65535 is the end of it.
    pub fn string_char(&mut self) -> u16 {
        loop {
            let c = text(self.next);
            self.next += 1;
            if c == 34 {
                return 65535;
            }
            if c != 92 {
                if c > 126 || c < 32 && c != 10 {
                    self.fail(Why::Character);
                }
                return c;
            }
            let c = text(self.next);
            self.next += 1;
            if c != 10 {
                return self.escape(c);
            }
            // a \ at the end of a line skips to the next character that isn't a space
            while text(self.next) == 32 || text(self.next) == 10 || text(self.next) == 9 {
                self.next += 1;
            }
        }
    }

    // Take one more character if it is this one.
    fn also(&mut self, c: u16) -> bool {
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

    fn read_sign(&mut self, c: u16) -> Tok {
        match c {
            46 => if self.also(46) { self.with_set(Tok::DotDotSame, Tok::DotDot) } else { Tok::Dot },
            44 => Tok::Comma,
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
            39 => {
                // 'static is the only lifetime there is here
                if is_letter(text(self.next)) && text(self.next + 1) != 39 {
                    self.read_name(self.next);
                    if self.tok != Tok::Name || self.num != N_STATIC {
                        self.fail(Why::NotYet);
                    }
                    return Tok::Static;
                }
                self.read_char();
                Tok::Char
            }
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

    pub fn expect_name(&mut self) -> u16 {
        let name = self.num;
        self.expect(Tok::Name);
        name
    }

    // Is the token this name?
    pub fn is(&self, name: u16) -> bool {
        self.tok == Tok::Name && self.num == name
    }

    pub fn take_name(&mut self, name: u16) -> bool {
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
