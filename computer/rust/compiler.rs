// A compiler for a small part of Rust, for the computer in CSS.
//
// It reads the source with text(), and writes machine code to memory from OUT. It goes over the
// source twice: once to note every const and the parameters of every fn, once to write the code.
// There is no syntax tree. Code is written as each expression is read.
//
// This file is meant to compile itself one day. So it uses little of Rust: numbers are u16,
// there is nothing from the standard library, and nothing grows.

mod machine;
use machine::*;

const OUT: u16 = 0x8000; // where the code is put
const DATA: u16 = 0x6000; // where a program's main keeps its arrays
const DATA_END: u16 = 0xD000;
const ERROR: u16 = 0x7FF0; // the error's number, its place in the source, and the code's length

const NAMES: usize = 1024;
const BUCKETS: usize = 256;
const TYPES: usize = 128;
const FNS: usize = 256;
const PARAMS: usize = 1024;
const LOCALS: usize = 128;

// Every compiled program starts with these four words:
//   0  CX main
//   2  HL
//   3  0000      which is not an instruction: where a panic goes
const PANIC: u16 = 3;

// Registers. R0 is always zero. R1 to R3 are for a moment's use. Values that an expression is
// still working on are in R4 to RD, the first in R4. Arguments and results travel there too.
const FIRST: u16 = 4;
const LAST: u16 = 13;
const SP: u16 = 14;
const LINK: u16 = 15;

// Instructions: the word with its registers left out.
const HL: u16 = 0x0001;
const RT: u16 = 0x0003;
const CP: u16 = 0x0004;
const JX: u16 = 0x0006;
const CX: u16 = 0x0007;
const LW: u16 = 0x0010;
const LN: u16 = 0x0020;
const PU: u16 = 0x0060;
const PO: u16 = 0x0070;
const MV: u16 = 0x0100;
const LT: u16 = 0x0200;
const AN: u16 = 0x0400;
const OR: u16 = 0x0500;
const XR: u16 = 0x0600;
const SH: u16 = 0x0700;
const SR: u16 = 0x0800;
const NT: u16 = 0x0900;
const TX: u16 = 0x0A00;
const BE: u16 = 0x0B00;
const EQ: u16 = 0x0C00;
const BN: u16 = 0x0D00;
const BL: u16 = 0x0E00;
const BA: u16 = 0x0F00;
const LI: u16 = 0x1000;
const AI: u16 = 0x3000;
const LD: u16 = 0x4000;
const ST: u16 = 0x5000;
const AD: u16 = 0x6000;
const SU: u16 = 0x7000;
const MU: u16 = 0x8000;
const DV: u16 = 0x9000;
const MD: u16 = 0xA000;
const JP: u16 = 0xD000;
const IE: u16 = 0xF000;
const NOT: u16 = 0x0080; // in IE: jump if it is not equal

#[derive(Clone, Copy, PartialEq)]
enum Tok {
    End, Name, Num, Char, Str,
    As, Bool, Break, CharType, Const, Continue, Else, False, Fn, For, If, In, Let, Loop, Mod, Mut,
    Return, True, U16, Use, Usize, While,
    LParen, RParen, LBrace, RBrace, LBracket, RBracket, Comma, Semi, Colon, PathSep, Arrow, DotDot, Hash,
    Plus, Minus, Star, Slash, Percent, And, Or, Xor, Shl, Shr, AndAnd, OrOr, Not,
    Assign, PlusSet, MinusSet, StarSet, SlashSet, PercentSet, AndSet, OrSet, XorSet, ShlSet, ShrSet,
    Same, NotSame, Less, LessSame, More, MoreSame,
}

#[derive(Clone, Copy, PartialEq)]
enum Why {
    None, Character, Number, Expected, Item, Type, Expression, Unknown, Twice, Mismatch, NotMut, NotPlace,
    NotConst, Arguments, Index, Zero, Break, TooDeep, TooManyVariables, TooMuchData, TooLong,
    TooMany, NoMain, NotYet,
}

// Types are numbers. These come first. Arrays and references get the next ones as they turn up.
const UNIT: u16 = 0;
const U16: u16 = 1;
const BOOL: u16 = 2;
const CHAR: u16 = 3;
const NEVER: u16 = 4; // what comes after it is not reached
const USIZE: u16 = 5; // 16 bits here
const NUM: u16 = 6; // a number that could still be either: goes wherever u16 or usize is wanted
const FIRST_TYPE: u16 = 7;

#[derive(Clone, Copy, PartialEq)]
enum Shape { Word, Array, Ref, RefMut }

#[derive(Clone, Copy, PartialEq)]
enum Global { Nothing, Const, Fn }

// Where a value is.
#[derive(Clone, Copy)]
enum Val {
    Unit,
    Const(u16),
    Reg(u16),
    Local(u16),   // memory at SP + n
    Fixed(u16),   // memory at n
    At(u16, u16), // memory at register + n
    Test(u16),    // a bool not worked out yet: true if this jump would be taken
}

// What reading an expression gives. For a bool, `yes` and `no` are jumps already written, to be
// pointed at the code for true and for false. Each jump's second word holds the place of the
// next in the list, and 0 ends it.
#[derive(Clone, Copy)]
struct Expr {
    val: Val,
    ty: u16,
    can_set: bool,
    yes: u16,
    no: u16,
}

fn plain(val: Val, ty: u16) -> Expr {
    Expr { val, ty, can_set: false, yes: 0, no: 0 }
}

fn not_jump(w: u16) -> u16 {
    if w >= IE {
        return w ^ NOT;
    }
    let regs = w & 0xFF;
    let op = w & 0xFF00;
    if op == BE { BN | regs } else if op == BN { BE | regs } else if op == BL { BA | regs } else { BL | regs }
}

fn is_digit(c: u16) -> bool {
    c >= '0' as u16 && c <= '9' as u16
}

fn is_letter(c: u16) -> bool {
    c >= 'a' as u16 && c <= 'z' as u16 || c >= 'A' as u16 && c <= 'Z' as u16 || c == '_' as u16
}

// the value of a hex digit, or 16
fn digit(c: u16) -> u16 {
    if is_digit(c) {
        c - '0' as u16
    } else if c >= 'a' as u16 && c <= 'f' as u16 {
        c - 'a' as u16 + 10
    } else if c >= 'A' as u16 && c <= 'F' as u16 {
        c - 'A' as u16 + 10
    } else {
        16
    }
}

struct Compiler {
    // the source: the token being looked at, where it starts, and where the next one might
    tok: Tok,
    num: u16, // a number's value, or a name's number
    at: u16,
    next: u16,

    // names
    names: u16,
    name_at: [u16; NAMES],
    name_len: [u16; NAMES],
    name_next: [u16; NAMES],
    buckets: [u16; BUCKETS],
    global: [Global; NAMES],
    global_val: [u16; NAMES], // a const's value, or a fn's number
    global_ty: [u16; NAMES],

    types: u16,
    shape: [Shape; TYPES],
    inner: [u16; TYPES],
    count: [u16; TYPES],

    main: u16,
    fns: u16,
    fn_first: [u16; FNS], // its parameters in param_ty
    fn_params: [u16; FNS],
    fn_result: [u16; FNS],
    fn_place: [u16; FNS], // 0 until it is written
    fn_calls: [u16; FNS], // calls written before that
    params: u16,
    param_ty: [u16; PARAMS],

    // the code
    pc: u16,

    // the fn being written
    in_main: bool,
    result: u16,
    returns: u16, // jumps to its end
    forward: bool, // this statement has written a jump that is in some list
    top: u16,      // the last register in use
    frame: u16,   // words of the stack in use, and the most there were
    frame_most: u16,
    data: u16, // words of DATA in use
    locals: u16,
    local_name: [u16; LOCALS],
    local_ty: [u16; LOCALS],
    local_val: [Val; LOCALS],
    local_mut: [bool; LOCALS],

    // the loop being written
    in_loop: bool,
    breaks: u16,
    continues: u16,
    broke: bool,
}

impl Compiler {
    fn fail(&self, why: Why) -> ! {
        store(ERROR, why as u16);
        store(ERROR + 1, self.at);
        halt()
    }

    // ---- reading the source ----

    fn advance(&mut self) {
        loop {
            let c = text(self.next);
            if c == ' ' as u16 || c == 10 || c == 13 || c == 9 {
                self.next += 1;
            } else if c == '/' as u16 && text(self.next + 1) == '/' as u16 {
                while text(self.next) != 10 && self.next < text_len() {
                    self.next += 1;
                }
            } else {
                break;
            }
        }
        self.at = self.next;
        if self.next >= text_len() {
            self.tok = Tok::End;
            return;
        }
        let c = text(self.next);
        if is_letter(c) {
            self.read_name();
        } else if is_digit(c) {
            self.read_number();
        } else if c == '\'' as u16 {
            self.read_char();
        } else if c == '"' as u16 {
            self.read_string();
        } else {
            self.read_sign(c);
        }
    }

    fn read_name(&mut self) {
        let mut hash = 0;
        loop {
            let c = text(self.next);
            if !is_letter(c) && !is_digit(c) {
                break;
            }
            hash = (hash * 31 + c) & 0xFFF;
            self.next += 1;
        }
        self.tok = self.keyword();
        if self.tok == Tok::Name {
            self.find_name(hash as usize % BUCKETS);
        }
    }

    // Is the name just read this one?
    fn is(&self, word: &str) -> bool {
        self.same(self.at, self.next - self.at, word)
    }

    fn same(&self, at: u16, len: u16, word: &str) -> bool {
        if len as usize != word.len() {
            return false;
        }
        let mut i = 0;
        while i < len {
            if text(at + i) != word.as_bytes()[i as usize] as u16 {
                return false;
            }
            i += 1;
        }
        true
    }

    fn keyword(&self) -> Tok {
        let c = text(self.at);
        if c == 'a' as u16 {
            if self.is("as") { return Tok::As; }
        } else if c == 'b' as u16 {
            if self.is("bool") { return Tok::Bool; }
            if self.is("break") { return Tok::Break; }
        } else if c == 'c' as u16 {
            if self.is("const") { return Tok::Const; }
            if self.is("char") { return Tok::CharType; }
            if self.is("continue") { return Tok::Continue; }
        } else if c == 'e' as u16 {
            if self.is("else") { return Tok::Else; }
        } else if c == 'f' as u16 {
            if self.is("fn") { return Tok::Fn; }
            if self.is("for") { return Tok::For; }
            if self.is("false") { return Tok::False; }
        } else if c == 'i' as u16 {
            if self.is("if") { return Tok::If; }
            if self.is("in") { return Tok::In; }
        } else if c == 'l' as u16 {
            if self.is("let") { return Tok::Let; }
            if self.is("loop") { return Tok::Loop; }
        } else if c == 'm' as u16 {
            if self.is("mut") { return Tok::Mut; }
            if self.is("mod") { return Tok::Mod; }
        } else if c == 'r' as u16 {
            if self.is("return") { return Tok::Return; }
        } else if c == 't' as u16 {
            if self.is("true") { return Tok::True; }
        } else if c == 'u' as u16 {
            if self.is("u16") { return Tok::U16; }
            if self.is("use") { return Tok::Use; }
            if self.is("usize") { return Tok::Usize; }
        } else if c == 'w' as u16 {
            if self.is("while") { return Tok::While; }
        }
        Tok::Name
    }

    // Names are numbered from 1, so that the same name is the same number.
    fn find_name(&mut self, bucket: usize) {
        let len = self.next - self.at;
        let mut n = self.buckets[bucket];
        while n != 0 {
            if self.name_len[n as usize] == len {
                let at = self.name_at[n as usize];
                let mut i = 0;
                while i < len && text(at + i) == text(self.at + i) {
                    i += 1;
                }
                if i == len {
                    self.num = n;
                    return;
                }
            }
            n = self.name_next[n as usize];
        }
        self.names += 1;
        let n = self.names;
        if n as usize >= NAMES {
            self.fail(Why::TooMany);
        }
        self.name_at[n as usize] = self.at;
        self.name_len[n as usize] = len;
        self.name_next[n as usize] = self.buckets[bucket];
        self.buckets[bucket] = n;
        self.num = n;
    }

    fn name_is(&self, name: u16, word: &str) -> bool {
        self.same(self.name_at[name as usize], self.name_len[name as usize], word)
    }

    fn read_number(&mut self) {
        let mut base = 10;
        if text(self.next) == '0' as u16 {
            let c = text(self.next + 1);
            if c == 'x' as u16 {
                base = 16;
            } else if c == 'b' as u16 {
                base = 2;
            }
            if base != 10 {
                self.next += 2;
            }
        }
        let mut n = 0;
        let mut digits = 0;
        loop {
            let c = text(self.next);
            if c != '_' as u16 {
                let d = digit(c);
                if d >= base {
                    break;
                }
                // too big for a word?
                if n > (65535 - d) / base {
                    self.fail(Why::Number);
                }
                n = n * base + d;
                digits += 1;
            }
            self.next += 1;
        }
        if digits == 0 || is_letter(text(self.next)) && !self.suffix() {
            self.fail(Why::Number);
        }
        self.tok = Tok::Num;
        self.num = n;
    }

    fn suffix(&mut self) -> bool {
        if self.same(self.next, 3, "u16") && !is_letter(text(self.next + 3)) && !is_digit(text(self.next + 3)) {
            self.next += 3;
            return true;
        }
        false
    }

    fn read_char(&mut self) {
        let mut c = text(self.next + 1);
        self.next += 2;
        if c == '\\' as u16 {
            c = text(self.next);
            self.next += 1;
            if c == 'n' as u16 {
                c = 10;
            } else if c == 't' as u16 {
                c = 9;
            } else if c == 'r' as u16 {
                c = 13;
            } else if c == '0' as u16 {
                c = 0;
            } else if c != '\\' as u16 && c != '\'' as u16 && c != '"' as u16 {
                self.fail(Why::Character);
            }
        }
        if text(self.next) != '\'' as u16 || c > 126 {
            self.fail(Why::Character);
        }
        self.next += 1;
        self.tok = Tok::Char;
        self.num = c;
    }

    // Only skipped so far: attributes have them.
    fn read_string(&mut self) {
        self.next += 1;
        while text(self.next) != '"' as u16 {
            if text(self.next) == '\\' as u16 {
                self.next += 1;
            }
            self.next += 1;
            if self.next >= text_len() {
                self.fail(Why::Character);
            }
        }
        self.next += 1;
        self.tok = Tok::Str;
    }

    // Take one more character if it is this one.
    fn also(&mut self, c: char) -> bool {
        if text(self.next) == c as u16 {
            self.next += 1;
            return true;
        }
        false
    }

    fn read_sign(&mut self, c: u16) {
        self.next += 1;
        self.tok = if c == '(' as u16 { Tok::LParen }
            else if c == ')' as u16 { Tok::RParen }
            else if c == '{' as u16 { Tok::LBrace }
            else if c == '}' as u16 { Tok::RBrace }
            else if c == '[' as u16 { Tok::LBracket }
            else if c == ']' as u16 { Tok::RBracket }
            else if c == ',' as u16 { Tok::Comma }
            else if c == ';' as u16 { Tok::Semi }
            else if c == '#' as u16 { Tok::Hash }
            else if c == ':' as u16 { if self.also(':') { Tok::PathSep } else { Tok::Colon } }
            else if c == '.' as u16 && self.also('.') { Tok::DotDot }
            else if c == '+' as u16 { if self.also('=') { Tok::PlusSet } else { Tok::Plus } }
            else if c == '-' as u16 { if self.also('=') { Tok::MinusSet } else if self.also('>') { Tok::Arrow } else { Tok::Minus } }
            else if c == '*' as u16 { if self.also('=') { Tok::StarSet } else { Tok::Star } }
            else if c == '/' as u16 { if self.also('=') { Tok::SlashSet } else { Tok::Slash } }
            else if c == '%' as u16 { if self.also('=') { Tok::PercentSet } else { Tok::Percent } }
            else if c == '^' as u16 { if self.also('=') { Tok::XorSet } else { Tok::Xor } }
            else if c == '!' as u16 { if self.also('=') { Tok::NotSame } else { Tok::Not } }
            else if c == '=' as u16 { if self.also('=') { Tok::Same } else { Tok::Assign } }
            else if c == '&' as u16 { if self.also('&') { Tok::AndAnd } else if self.also('=') { Tok::AndSet } else { Tok::And } }
            else if c == '|' as u16 { if self.also('|') { Tok::OrOr } else if self.also('=') { Tok::OrSet } else { Tok::Or } }
            else if c == '<' as u16 {
                if self.also('=') { Tok::LessSame }
                else if self.also('<') { if self.also('=') { Tok::ShlSet } else { Tok::Shl } }
                else { Tok::Less }
            }
            else if c == '>' as u16 {
                if self.also('=') { Tok::MoreSame }
                else if self.also('>') { if self.also('=') { Tok::ShrSet } else { Tok::Shr } }
                else { Tok::More }
            }
            else { self.fail(Why::Character) };
    }

    fn take(&mut self, tok: Tok) -> bool {
        if self.tok == tok {
            self.advance();
            return true;
        }
        false
    }

    fn expect(&mut self, tok: Tok) {
        if !self.take(tok) {
            self.fail(Why::Expected);
        }
    }

    fn expect_name(&mut self) -> u16 {
        let name = self.num;
        self.expect(Tok::Name);
        name
    }

    // ---- types ----

    fn make_type(&mut self, shape: Shape, inner: u16, count: u16) -> u16 {
        let mut t = FIRST_TYPE;
        while t < self.types {
            if self.shape[t as usize] == shape && self.inner[t as usize] == inner && self.count[t as usize] == count {
                return t;
            }
            t += 1;
        }
        if t as usize >= TYPES {
            self.fail(Why::TooMany);
        }
        self.types += 1;
        self.shape[t as usize] = shape;
        self.inner[t as usize] = inner;
        self.count[t as usize] = count;
        t
    }

    fn read_type(&mut self) -> u16 {
        if self.take(Tok::U16) {
            U16
        } else if self.take(Tok::Usize) {
            USIZE
        } else if self.take(Tok::Bool) {
            BOOL
        } else if self.take(Tok::CharType) {
            CHAR
        } else if self.take(Tok::And) {
            let shape = if self.take(Tok::Mut) { Shape::RefMut } else { Shape::Ref };
            let inner = self.read_type();
            self.make_type(shape, inner, 0)
        } else if self.take(Tok::LBracket) {
            let inner = self.read_type();
            self.expect(Tok::Semi);
            let count = self.const_word();
            self.expect(Tok::RBracket);
            self.array_type(inner, count)
        } else if self.take(Tok::LParen) {
            self.expect(Tok::RParen);
            UNIT
        } else if self.take(Tok::Not) {
            NEVER
        } else {
            self.fail(Why::Type)
        }
    }

    fn array_type(&mut self, inner: u16, count: u16) -> u16 {
        let size = self.size(inner);
        if size == 0 || count > 0x7FFF / size {
            self.fail(Why::TooMuchData);
        }
        self.make_type(Shape::Array, inner, count)
    }

    // how many words
    fn size(&self, ty: u16) -> u16 {
        if ty == UNIT || ty == NEVER {
            0
        } else if self.is_array(ty) {
            self.count[ty as usize] * self.size(self.inner[ty as usize])
        } else {
            1
        }
    }

    fn is_array(&self, ty: u16) -> bool {
        self.shape[ty as usize] == Shape::Array
    }

    fn is_ref(&self, ty: u16) -> bool {
        self.shape[ty as usize] == Shape::Ref || self.shape[ty as usize] == Shape::RefMut
    }

    // Can a value of type `is` go where `want` is wanted?
    fn fits(&self, is: u16, want: u16) -> bool {
        if is == want || is == NEVER {
            return true;
        }
        if is == NUM || want == NUM {
            return self.is_number(is) && self.is_number(want);
        }
        let a = self.shape[is as usize];
        let b = self.shape[want as usize];
        // a &mut can be used as a &
        if a == Shape::Word || a != b && !(a == Shape::RefMut && b == Shape::Ref) {
            return false;
        }
        self.count[is as usize] == self.count[want as usize]
            && self.fits(self.inner[is as usize], self.inner[want as usize])
    }

    fn check(&self, is: u16, want: u16) {
        if !self.fits(is, want) {
            self.fail(Why::Mismatch);
        }
    }

    fn is_number(&self, ty: u16) -> bool {
        ty == U16 || ty == USIZE || ty == NUM
    }

    // the type of two values that have to be the same
    fn both(&self, a: u16, b: u16) -> u16 {
        if a == NEVER || a == NUM && b != NEVER {
            self.check(a, b);
            return b;
        }
        self.check(b, a);
        a
    }

    // ---- writing code ----

    fn emit(&mut self, w: u16) {
        if self.pc >= DATA {
            self.fail(Why::TooLong);
        }
        store(OUT + self.pc, w);
        self.pc += 1;
    }

    fn emit_a(&mut self, op: u16, a: u16, low: u16) {
        self.emit(op | a << 8 | low & 0xFF);
    }

    fn emit_bc(&mut self, op: u16, b: u16, c: u16) {
        self.emit(op | b << 4 | c);
    }

    fn emit_abc(&mut self, op: u16, a: u16, b: u16, c: u16) {
        self.emit(op | a << 8 | b << 4 | c);
    }

    fn number(&mut self, reg: u16, n: u16) {
        if n < 256 {
            self.emit_a(LI, reg, n);
        } else {
            self.emit(LW | reg);
            self.emit(n);
        }
    }

    // Write a jump and add it to a list. Gives the new list.
    fn jump(&mut self, w: u16, list: u16) -> u16 {
        self.emit(w);
        self.emit(list);
        self.pc - 1
    }

    // Point every jump in the list at the next instruction.
    fn land(&mut self, list: u16) {
        self.point(list, self.pc);
    }

    fn point(&mut self, list: u16, place: u16) {
        let mut at = list;
        while at != 0 {
            let next = load(OUT + at);
            store(OUT + at, place);
            at = next;
        }
    }

    // Join two lists.
    fn join(&mut self, a: u16, b: u16) -> u16 {
        if a == 0 {
            return b;
        }
        let mut at = a;
        while load(OUT + at) != 0 {
            at = load(OUT + at);
        }
        store(OUT + at, b);
        a
    }

    fn jump_back(&mut self, place: u16) {
        let distance = self.pc + 1 - place;
        if distance <= 2048 {
            self.emit(JP | 4096 - distance);
        } else {
            self.emit(JX);
            self.emit(place);
        }
    }

    fn new_reg(&mut self) -> u16 {
        if self.top >= LAST {
            self.fail(Why::TooDeep);
        }
        self.top += 1;
        self.top
    }

    // ---- values ----

    // The address register + n, so that n fits an instruction. May use R1.
    fn near(&mut self, reg: u16, n: u16) -> Val {
        if n < 16 {
            return Val::At(reg, n);
        }
        self.number(1, n);
        self.emit_abc(AD, 1, reg, 1);
        Val::At(1, 0)
    }

    fn reach(&mut self, val: Val) -> Val {
        match val {
            Val::Local(n) => self.near(SP, n),
            Val::At(reg, n) => self.near(reg, n),
            Val::Fixed(n) => {
                self.number(1, n);
                Val::At(1, 0)
            }
            _ => self.fail(Why::NotPlace),
        }
    }

    // Read the word at a place into a register.
    fn fetch(&mut self, reg: u16, val: Val) {
        if let Val::At(base, n) = self.reach(val) {
            self.emit_abc(LD, reg, base, n);
        }
    }

    fn put(&mut self, reg: u16, val: Val) {
        if let Val::At(base, n) = self.reach(val) {
            self.emit_abc(ST, reg, base, n);
        }
    }

    // Get the value into the next register, or leave it in the one it has. Gives the register.
    fn to_reg(&mut self, e: Expr) -> u16 {
        match e.val {
            Val::Reg(r) => r,
            Val::Const(n) => {
                let r = self.new_reg();
                self.number(r, n);
                r
            }
            Val::At(base, _) => {
                self.fetch(base, e.val);
                base
            }
            Val::Test(w) => {
                let r = self.new_reg();
                if e.yes == 0 && e.no == 0 && w & 0xF0 == r << 4 && (w & 0xFF00 == BL || w & 0xFF00 == BE) {
                    self.emit(if w & 0xFF00 == BL { LT } else { EQ } | w & 0xFF);
                    return r;
                }
                let yes = self.jump(w, e.yes);
                self.land(e.no);
                self.emit_a(LI, r, 0);
                let end = self.jump(JX, 0);
                self.land(yes);
                self.emit_a(LI, r, 1);
                self.land(end);
                r
            }
            Val::Unit => self.fail(Why::Mismatch),
            _ => {
                let r = self.new_reg();
                self.fetch(r, e.val);
                r
            }
        }
    }

    // A copy of the value that later code can't change.
    fn hold(&mut self, e: Expr) -> Expr {
        match e.val {
            Val::Const(_) | Val::Unit => e,
            _ => {
                if self.size(e.ty) != 1 || self.is_array(e.ty) {
                    self.fail(Why::NotYet);
                }
                plain(Val::Reg(self.to_reg(e)), e.ty)
            }
        }
    }

    // The address of a place, in a register.
    fn address(&mut self, val: Val) -> u16 {
        match val {
            Val::Local(n) => {
                let r = self.new_reg();
                self.address_to(r, SP, n);
                r
            }
            Val::Fixed(n) => {
                let r = self.new_reg();
                self.number(r, n);
                r
            }
            Val::At(reg, n) => {
                self.address_to(reg, reg, n);
                reg
            }
            _ => self.fail(Why::NotPlace),
        }
    }

    fn address_to(&mut self, reg: u16, base: u16, n: u16) {
        if n < 128 {
            if reg != base {
                self.emit_bc(MV, reg, base);
            }
            if n != 0 {
                self.emit_a(AI, reg, n);
            }
        } else {
            self.number(1, n);
            self.emit_abc(AD, reg, base, 1);
        }
    }

    // Make a bool a jump not yet written.
    fn test(&mut self, e: Expr) -> Expr {
        self.check(e.ty, BOOL);
        match e.val {
            Val::Test(_) | Val::Const(_) | Val::Unit => e,
            _ => {
                let r = self.to_reg(e);
                self.top = r - 1;
                plain(Val::Test(IE | r << 8 | NOT), BOOL)
            }
        }
    }

    // Write the jump for when it is false, and let true run on. Gives the jumps for false.
    fn unless(&mut self, e: Expr) -> u16 {
        let e = self.test(e);
        let no = match e.val {
            Val::Test(w) => self.jump(not_jump(w), e.no),
            Val::Const(0) => self.jump(JX, e.no),
            _ => e.no,
        };
        self.land(e.yes);
        no
    }

    fn when(&mut self, e: Expr) -> u16 {
        let e = self.test(e);
        let yes = match e.val {
            Val::Test(w) => self.jump(w, e.yes),
            Val::Const(1) => self.jump(JX, e.yes),
            _ => e.yes,
        };
        self.land(e.no);
        yes
    }

    // ---- memory for variables ----

    // Arrays in main have fixed places, as main runs only once. The rest is on the stack.
    fn new_place(&mut self, ty: u16) -> Val {
        let size = self.size(ty);
        if self.in_main && self.is_array(ty) {
            return self.new_data(size);
        }
        self.new_local(size)
    }

    fn new_data(&mut self, size: u16) -> Val {
        if size > DATA_END - DATA - self.data {
            self.fail(Why::TooMuchData);
        }
        self.data += size;
        Val::Fixed(DATA + self.data - size)
    }

    fn new_local(&mut self, size: u16) -> Val {
        // the frame is made and dropped with AI, which can add up to 127
        if size > 127 - self.frame {
            self.fail(Why::TooManyVariables);
        }
        self.frame += size;
        if self.frame > self.frame_most {
            self.frame_most = self.frame;
        }
        Val::Local(self.frame - size)
    }

    fn declare(&mut self, name: u16, ty: u16, val: Val, can_set: bool) {
        let n = self.locals as usize;
        if n >= LOCALS {
            self.fail(Why::TooManyVariables);
        }
        self.local_name[n] = name;
        self.local_ty[n] = ty;
        self.local_val[n] = val;
        self.local_mut[n] = can_set;
        self.locals += 1;
    }

    // Copy a value into a place. Uses R1 to R3 and the registers after the ones in use.
    fn set(&mut self, place: Val, e: Expr) {
        let size = self.size(e.ty);
        if self.is_array(e.ty) {
            let from = self.address(e.val);
            let to = self.address(place);
            self.emit_bc(MV, 1, from);
            self.emit_bc(MV, 2, to);
            self.number(3, size);
            self.emit(CP);
        } else if size == 1 {
            let r = self.to_reg(e);
            self.put(r, place);
        }
    }

    // ---- expressions ----

    fn expr(&mut self) -> Expr {
        self.binary(1)
    }

    // how tightly an operator binds, or 0
    fn strength(&self) -> u16 {
        match self.tok {
            Tok::OrOr => 1,
            Tok::AndAnd => 2,
            Tok::Same | Tok::NotSame | Tok::Less | Tok::LessSame | Tok::More | Tok::MoreSame => 3,
            Tok::Or => 4,
            Tok::Xor => 5,
            Tok::And => 6,
            Tok::Shl | Tok::Shr => 7,
            Tok::Plus | Tok::Minus => 8,
            Tok::Star | Tok::Slash | Tok::Percent => 9,
            _ => 0,
        }
    }

    fn binary(&mut self, least: u16) -> Expr {
        let mut left = self.cast();
        loop {
            let strength = self.strength();
            if strength < least || strength == 0 {
                return left;
            }
            let op = self.tok;
            self.advance();
            if op == Tok::AndAnd {
                let no = self.unless(left);
                let right = self.binary(strength + 1);
                let right = self.test(right);
                left = self.logic(right, 0, no);
            } else if op == Tok::OrOr {
                let yes = self.when(left);
                let right = self.binary(strength + 1);
                let right = self.test(right);
                left = self.logic(right, yes, 0);
            } else {
                left = self.hold(left);
                let right = self.binary(strength + 1);
                if strength == 3 {
                    left = self.compare(op, left, right);
                    if self.strength() == 3 {
                        self.fail(Why::Expression);
                    }
                } else {
                    left = self.arithmetic(op, left, right);
                }
            }
        }
    }

    // The right side of && or ||, with the jumps that skip it.
    fn logic(&mut self, right: Expr, yes: u16, no: u16) -> Expr {
        let mut e = right;
        e.ty = BOOL;
        e.can_set = false;
        if yes == 0 && no == 0 {
            return e;
        }
        // with jumps to join there has to be a test at the end
        match e.val {
            Val::Test(_) => {}
            Val::Const(n) => e.val = Val::Test(if n == 0 { BN } else { BE }), // R0 with R0
            _ => e.val = Val::Test(BE),
        }
        e.yes = self.join(e.yes, yes);
        e.no = self.join(e.no, no);
        e
    }

    fn word_type(&self, ty: u16) {
        if !self.is_number(ty) {
            self.fail(Why::Mismatch);
        }
    }

    fn compare(&mut self, op: Tok, left: Expr, right: Expr) -> Expr {
        self.both(left.ty, right.ty);
        if self.size(left.ty) != 1 || self.is_array(left.ty) || self.is_ref(left.ty) {
            self.fail(Why::Mismatch);
        }
        if let Val::Const(a) = left.val {
            if let Val::Const(b) = right.val {
                let yes = match op {
                    Tok::Same => a == b,
                    Tok::NotSame => a != b,
                    Tok::Less => a < b,
                    Tok::LessSame => a <= b,
                    Tok::More => a > b,
                    _ => a >= b,
                };
                return plain(Val::Const(yes as u16), BOOL);
            }
        }
        // == and != with a small number are one instruction
        if op == Tok::Same || op == Tok::NotSame {
            let not = if op == Tok::Same { 0 } else { NOT };
            if let Val::Const(n) = right.val {
                if n < 128 {
                    let r = self.to_reg(left);
                    self.top = r - 1;
                    return plain(Val::Test(IE | r << 8 | not | n), BOOL);
                }
            }
            if let Val::Const(n) = left.val {
                if n < 128 {
                    let r = self.to_reg(right);
                    self.top = r - 1;
                    return plain(Val::Test(IE | r << 8 | not | n), BOOL);
                }
            }
        }
        let before = self.in_use_before(left, right);
        // a number goes in last, as reading the other side may use R1
        let mut a = 0;
        if let Val::Reg(r) = left.val {
            a = r;
        }
        let b = self.operand(right);
        if let Val::Const(_) = left.val {
            a = self.operand(left);
        }
        self.top = before;
        let w = match op {
            Tok::Same => BE | a << 4 | b,
            Tok::NotSame => BN | a << 4 | b,
            Tok::Less => BL | a << 4 | b,
            Tok::MoreSame => BA | a << 4 | b,
            Tok::More => BL | b << 4 | a,
            _ => BA | b << 4 | a,
        };
        plain(Val::Test(w), BOOL)
    }

    // The registers that were in use before these two values.
    fn in_use_before(&self, left: Expr, right: Expr) -> u16 {
        if let Val::Reg(r) = left.val {
            return r - 1;
        }
        match right.val {
            Val::Reg(r) | Val::At(r, _) => r - 1,
            _ => self.top,
        }
    }

    // One side of an instruction: a small number goes in R1, at no cost in registers. Only one
    // side can be a number.
    fn operand(&mut self, e: Expr) -> u16 {
        if let Val::Const(n) = e.val {
            if n == 0 {
                return 0;
            }
            self.number(1, n);
            return 1;
        }
        self.to_reg(e)
    }

    fn arithmetic(&mut self, op: Tok, left: Expr, right: Expr) -> Expr {
        let shift = op == Tok::Shl || op == Tok::Shr;
        let bits = op == Tok::And || op == Tok::Or || op == Tok::Xor;
        if !(bits && left.ty == BOOL) {
            self.word_type(left.ty);
        }
        let ty = if shift {
            self.word_type(right.ty);
            left.ty
        } else {
            self.both(left.ty, right.ty)
        };
        if let Val::Const(b) = right.val {
            if b == 0 && (op == Tok::Slash || op == Tok::Percent) {
                self.fail(Why::Zero);
            }
            if b > 15 && shift {
                self.fail(Why::Number);
            }
            if let Val::Const(a) = left.val {
                return plain(Val::Const(self.fold(op, a, b)), ty);
            }
            if b < 128 && op == Tok::Plus || b >= 65408 && op == Tok::Plus {
                let r = self.to_reg(left);
                if b != 0 {
                    self.emit_a(AI, r, b);
                }
                return plain(Val::Reg(r), ty);
            }
            if b <= 128 && op == Tok::Minus {
                let r = self.to_reg(left);
                if b != 0 {
                    self.emit_a(AI, r, 256 - b);
                }
                return plain(Val::Reg(r), ty);
            }
        }
        if let Val::Const(a) = left.val {
            // the right side may be a bool still to be worked out
            let r = self.to_reg(right);
            if op == Tok::Plus && a < 128 {
                if a != 0 {
                    self.emit_a(AI, r, a);
                }
                return plain(Val::Reg(r), ty);
            }
            self.number(1, a);
            if op == Tok::Slash || op == Tok::Percent {
                self.not_zero(r);
            }
            if shift {
                self.emit_bc(if op == Tok::Shl { SH } else { SR }, 1, r);
                self.emit_bc(MV, r, 1);
            } else {
                self.calculate(op, r, 1, r);
            }
            return plain(Val::Reg(r), ty);
        }
        let a = self.to_reg(left);
        let known = match right.val {
            Val::Const(_) => true,
            _ => false,
        };
        let b = self.operand(right);
        if !known && (op == Tok::Slash || op == Tok::Percent) {
            self.not_zero(b);
        }
        self.calculate(op, a, a, b);
        self.top = a;
        plain(Val::Reg(a), ty)
    }

    fn not_zero(&mut self, r: u16) {
        self.emit_a(IE, r, 0);
        self.emit(PANIC);
    }

    // a = b op c. Where an instruction has only two registers, a is b or c.
    fn calculate(&mut self, op: Tok, a: u16, b: u16, c: u16) {
        match op {
            Tok::Plus => self.emit_abc(AD, a, b, c),
            Tok::Minus => self.emit_abc(SU, a, b, c),
            Tok::Star => self.emit_abc(MU, a, b, c),
            Tok::Slash => self.emit_abc(DV, a, b, c),
            Tok::Percent => self.emit_abc(MD, a, b, c),
            _ => {
                let other = if a == b { c } else { b };
                let w = match op {
                    Tok::And => AN,
                    Tok::Or => OR,
                    Tok::Xor => XR,
                    Tok::Shl => SH,
                    _ => SR,
                };
                self.emit_bc(w, a, other);
            }
        }
    }

    // A sum of two numbers in the source. Overflow is an error in Rust, so it is here.
    fn fold(&self, op: Tok, a: u16, b: u16) -> u16 {
        match op {
            Tok::Plus => {
                if a > 65535 - b {
                    self.fail(Why::Number);
                }
                a + b
            }
            Tok::Minus => {
                if a < b {
                    self.fail(Why::Number);
                }
                a - b
            }
            Tok::Star => {
                if b != 0 && a > 65535 / b {
                    self.fail(Why::Number);
                }
                a * b
            }
            Tok::Slash => a / b,
            Tok::Percent => a % b,
            Tok::And => a & b,
            Tok::Or => a | b,
            Tok::Xor => a ^ b,
            Tok::Shl => a << b,
            _ => a >> b,
        }
    }

    fn cast(&mut self) -> Expr {
        let mut e = self.unary();
        while self.take(Tok::As) {
            if self.size(e.ty) != 1 || self.is_array(e.ty) || self.is_ref(e.ty) {
                self.fail(Why::Mismatch);
            }
            if e.ty == BOOL {
                e = self.hold(e);
            }
            if self.take(Tok::Usize) {
                e.ty = USIZE;
            } else {
                self.expect(Tok::U16);
                e.ty = U16;
            }
            e.can_set = false;
        }
        e
    }

    fn unary(&mut self) -> Expr {
        if self.take(Tok::Not) {
            let e = self.unary();
            return self.not(e);
        }
        if self.take(Tok::Star) {
            let e = self.unary();
            return self.follow(e);
        }
        if self.tok == Tok::And || self.tok == Tok::AndAnd {
            let twice = self.tok == Tok::AndAnd;
            self.advance();
            let change = self.take(Tok::Mut);
            let e = self.unary();
            if change && !e.can_set {
                self.fail(Why::NotMut);
            }
            if twice {
                self.fail(Why::NotYet);
            }
            let r = match e.val {
                Val::Const(_) | Val::Reg(_) | Val::Test(_) => {
                    // not in memory yet
                    let place = self.new_local(1);
                    let r = self.to_reg(e);
                    self.put(r, place);
                    self.top = r - 1;
                    self.address(place)
                }
                _ => self.address(e.val),
            };
            let ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
            return plain(Val::Reg(r), ty);
        }
        let e = self.primary();
        self.postfix(e)
    }

    fn not(&mut self, e: Expr) -> Expr {
        if self.is_number(e.ty) {
            if let Val::Const(n) = e.val {
                return plain(Val::Const(!n), e.ty);
            }
            let r = self.to_reg(e);
            self.emit_bc(NT, r, r);
            return plain(Val::Reg(r), e.ty);
        }
        let mut e = self.test(e);
        e.val = match e.val {
            Val::Test(w) => Val::Test(not_jump(w)),
            Val::Const(n) => Val::Const(1 - n),
            _ => e.val,
        };
        let yes = e.yes;
        e.yes = e.no;
        e.no = yes;
        e
    }

    // what a reference points to
    fn follow(&mut self, e: Expr) -> Expr {
        if !self.is_ref(e.ty) {
            self.fail(Why::Mismatch);
        }
        let r = self.to_reg(e);
        let mut to = plain(Val::At(r, 0), self.inner[e.ty as usize]);
        to.can_set = self.shape[e.ty as usize] == Shape::RefMut;
        to
    }

    fn postfix(&mut self, start: Expr) -> Expr {
        let mut e = start;
        while self.take(Tok::LBracket) {
            while self.is_ref(e.ty) {
                e = self.follow(e);
            }
            if !self.is_array(e.ty) {
                self.fail(Why::Mismatch);
            }
            let i = self.index();
            self.expect(Tok::RBracket);
            e = self.element(e, i);
        }
        e
    }

    // An index is a usize in Rust, so a u16 is written `x as usize`.
    fn index(&mut self) -> Expr {
        let i = self.expr();
        self.check(i.ty, USIZE);
        i
    }

    fn element(&mut self, e: Expr, i: Expr) -> Expr {
        let inner = self.inner[e.ty as usize];
        let count = self.count[e.ty as usize];
        let size = self.size(inner);
        let mut to = e;
        to.ty = inner;
        if let Val::Const(n) = i.val {
            if n >= count {
                self.fail(Why::Index);
            }
            to.val = match e.val {
                Val::Local(at) => Val::Local(at + n * size),
                Val::Fixed(at) => Val::Fixed(at + n * size),
                Val::At(r, at) => Val::At(r, at + n * size),
                _ => self.fail(Why::NotPlace),
            };
            return to;
        }
        let r = self.to_reg(i);
        self.number(1, count);
        self.emit_bc(BA, r, 1);
        self.emit(PANIC);
        if size != 1 {
            self.number(1, size);
            self.emit_abc(MU, r, r, 1);
        }
        to.val = match e.val {
            Val::Local(at) => {
                self.emit_abc(AD, r, r, SP);
                Val::At(r, at)
            }
            Val::Fixed(at) => {
                self.number(1, at);
                self.emit_abc(AD, r, r, 1);
                Val::At(r, 0)
            }
            Val::At(base, at) => {
                self.emit_abc(AD, base, base, r);
                self.top = base;
                Val::At(base, at)
            }
            _ => self.fail(Why::NotPlace),
        };
        to
    }

    fn primary(&mut self) -> Expr {
        let n = self.num;
        if self.take(Tok::Num) {
            plain(Val::Const(n), NUM)
        } else if self.take(Tok::Char) {
            plain(Val::Const(n), CHAR)
        } else if self.take(Tok::True) {
            plain(Val::Const(1), BOOL)
        } else if self.take(Tok::False) {
            plain(Val::Const(0), BOOL)
        } else if self.take(Tok::Name) {
            self.name(n)
        } else if self.take(Tok::LParen) {
            if self.take(Tok::RParen) {
                return plain(Val::Unit, UNIT);
            }
            let e = self.expr();
            self.expect(Tok::RParen);
            e
        } else if self.take(Tok::LBracket) {
            self.array()
        } else if self.tok == Tok::LBrace {
            self.block()
        } else if self.take(Tok::If) {
            self.if_expr()
        } else if self.take(Tok::While) {
            self.while_expr()
        } else if self.take(Tok::Loop) {
            self.loop_expr()
        } else if self.take(Tok::For) {
            self.for_expr()
        } else if self.take(Tok::Return) {
            self.return_expr()
        } else if self.take(Tok::Break) {
            if !self.in_loop {
                self.fail(Why::Break);
            }
            if !self.ends() {
                self.fail(Why::NotYet);
            }
            self.broke = true;
            self.breaks = self.jump(JX, self.breaks);
            self.forward = true;
            plain(Val::Unit, NEVER)
        } else if self.take(Tok::Continue) {
            if !self.in_loop {
                self.fail(Why::Break);
            }
            self.continues = self.jump(JX, self.continues);
            self.forward = true;
            plain(Val::Unit, NEVER)
        } else {
            self.fail(Why::Expression)
        }
    }

    // Is there nothing more to this expression?
    fn ends(&self) -> bool {
        self.tok == Tok::Semi || self.tok == Tok::RBrace || self.tok == Tok::RParen || self.tok == Tok::Comma
    }

    fn name(&mut self, name: u16) -> Expr {
        let mut i = self.locals;
        while i > 0 {
            i -= 1;
            if self.local_name[i as usize] == name {
                let mut e = plain(self.local_val[i as usize], self.local_ty[i as usize]);
                e.can_set = self.local_mut[i as usize];
                return e;
            }
        }
        let val = self.global_val[name as usize];
        match self.global[name as usize] {
            Global::Const => plain(Val::Const(val), self.global_ty[name as usize]),
            Global::Fn => self.call(val),
            Global::Nothing => self.machine_call(name),
        }
    }

    // ---- calls ----

    // Registers in use are kept in the frame while the fn runs, as its arguments take their place.
    fn call(&mut self, f: u16) -> Expr {
        if f == self.main {
            self.fail(Why::NotYet);
        }
        let top = self.top;
        let frame = self.frame;
        let mut r = FIRST;
        while r <= top {
            let place = self.new_local(1);
            self.put(r, place);
            r += 1;
        }
        self.top = FIRST - 1;
        self.expect(Tok::LParen);
        let first = self.fn_first[f as usize];
        let params = self.fn_params[f as usize];
        let mut n = 0;
        while self.tok != Tok::RParen {
            if n == params {
                self.fail(Why::Arguments);
            }
            let e = self.expr();
            self.check(e.ty, self.param_ty[(first + n) as usize]);
            if self.is_array(e.ty) {
                self.fail(Why::NotYet);
            }
            self.to_reg(e);
            n += 1;
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen);
        if n != params {
            self.fail(Why::Arguments);
        }
        let place = self.fn_place[f as usize];
        if place == 0 {
            self.fn_calls[f as usize] = self.jump(CX, self.fn_calls[f as usize]);
            self.forward = true;
        } else {
            self.emit(CX);
            self.emit(place);
        }
        self.top = top;
        let ty = self.fn_result[f as usize];
        if ty == NEVER {
            self.frame = frame;
            return plain(Val::Unit, NEVER);
        }
        let mut result = Val::Unit;
        if ty != UNIT {
            let r = self.new_reg();
            if r != FIRST {
                self.emit_bc(MV, r, FIRST);
            }
            result = Val::Reg(r);
        }
        r = FIRST;
        while r <= top {
            self.fetch(r, Val::Local(frame + r - FIRST));
            r += 1;
        }
        // a reference may be to something made for this call
        if !self.is_ref(ty) {
            self.frame = frame;
        }
        plain(result, ty)
    }

    fn machine_call(&mut self, name: u16) -> Expr {
        if self.tok != Tok::LParen {
            self.fail(Why::Unknown);
        }
        if self.name_is(name, "text") {
            let r = self.one_argument();
            self.emit_bc(TX, r, r);
            plain(Val::Reg(r), U16)
        } else if self.name_is(name, "load") {
            let r = self.one_argument();
            self.emit_abc(LD, r, r, 0);
            plain(Val::Reg(r), U16)
        } else if self.name_is(name, "store") {
            self.advance();
            let top = self.top;
            let at = self.expr();
            self.check(at.ty, U16);
            let at = self.hold(at);
            self.expect(Tok::Comma);
            let word = self.expr();
            self.check(word.ty, U16);
            let word = self.to_reg(word);
            let place = match at.val {
                Val::Const(n) => Val::Fixed(n),
                Val::Reg(r) => Val::At(r, 0),
                _ => self.fail(Why::Mismatch),
            };
            self.put(word, place);
            self.top = top;
            self.take(Tok::Comma);
            self.expect(Tok::RParen);
            plain(Val::Unit, UNIT)
        } else if self.name_is(name, "text_len") {
            self.advance();
            self.expect(Tok::RParen);
            let r = self.new_reg();
            self.emit(LN | r);
            plain(Val::Reg(r), U16)
        } else if self.name_is(name, "halt") {
            self.advance();
            self.expect(Tok::RParen);
            self.emit(HL);
            plain(Val::Unit, NEVER)
        } else {
            self.fail(Why::Unknown)
        }
    }

    fn one_argument(&mut self) -> u16 {
        self.advance();
        let e = self.expr();
        self.check(e.ty, U16);
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        self.to_reg(e)
    }

    fn return_expr(&mut self) -> Expr {
        let top = self.top;
        let mut ty = UNIT;
        if !self.ends() {
            let e = self.expr();
            ty = e.ty;
            self.give(e);
        }
        self.check(ty, self.result);
        self.returns = self.jump(JX, self.returns);
        self.forward = true;
        self.top = top;
        plain(Val::Unit, NEVER)
    }

    // Put a fn's result where its caller looks for it.
    fn give(&mut self, e: Expr) {
        let e = self.leave(e);
        if self.size(e.ty) != 0 {
            let r = self.to_reg(e);
            if r != FIRST {
                self.emit_bc(MV, FIRST, r);
            }
        }
    }

    // ---- arrays ----

    fn array(&mut self) -> Expr {
        if self.tok == Tok::RBracket {
            self.fail(Why::NotYet);
        }
        let top = self.top;
        let items = self.count_items();
        let first = self.expr();
        let size = self.size(first.ty);
        let mut ty = first.ty;
        if self.take(Tok::Semi) {
            let count = self.const_word();
            self.expect(Tok::RBracket);
            let ty = self.array_type(first.ty, count);
            let place = self.new_place(ty);
            if count != 0 {
                self.fill(place, first, count);
            }
            self.top = top;
            return self.temporary(place, ty);
        }
        let all = self.array_type(ty, items);
        let place = self.new_place(all);
        let mut e = first;
        let mut n = 0;
        loop {
            let to = match place {
                Val::Local(at) => Val::Local(at + n * size),
                Val::Fixed(at) => Val::Fixed(at + n * size),
                _ => place,
            };
            self.set(to, e);
            self.top = top;
            n += 1;
            if !self.take(Tok::Comma) || self.tok == Tok::RBracket {
                break;
            }
            e = self.expr();
            ty = self.both(ty, e.ty);
        }
        self.expect(Tok::RBracket);
        let all = self.array_type(ty, items);
        self.temporary(place, all)
    }

    fn temporary(&self, place: Val, ty: u16) -> Expr {
        let mut e = plain(place, ty);
        e.can_set = true;
        e
    }

    // Look ahead to count the values up to the ], as their place is needed before the first is put.
    fn count_items(&mut self) -> u16 {
        let tok = self.tok;
        let num = self.num;
        let at = self.at;
        let next = self.next;
        let mut n = 1;
        let mut depth = 0;
        loop {
            if self.tok == Tok::End {
                self.fail(Why::Expected);
            }
            if self.tok == Tok::LBracket || self.tok == Tok::LParen || self.tok == Tok::LBrace {
                depth += 1;
            }
            if self.tok == Tok::RBracket || self.tok == Tok::RParen || self.tok == Tok::RBrace {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            let comma = self.tok == Tok::Comma && depth == 0;
            self.advance();
            if comma && self.tok != Tok::RBracket {
                n += 1;
            }
        }
        self.go_to(tok, num, at, next);
        n
    }

    // Read the source again from here.
    fn go_to(&mut self, tok: Tok, num: u16, at: u16, next: u16) {
        self.tok = tok;
        self.num = num;
        self.at = at;
        self.next = next;
    }

    // Put `count` copies of a value in a place.
    fn fill(&mut self, place: Val, e: Expr, count: u16) {
        let size = self.size(e.ty);
        if size == 1 && count <= 8 {
            let r = self.to_reg(e);
            let to = self.address(place);
            let mut n = 0;
            while n < count {
                self.emit_abc(ST, r, to, n);
                n += 1;
            }
            return;
        }
        // the first one, then copy all there is until it is full: each copy doubles it
        self.set(place, e);
        let to = self.address(place);
        let left = self.new_reg();
        self.emit_bc(MV, 1, to);
        self.number(3, size);
        let start = self.pc;
        self.emit_abc(AD, 2, 1, 3);
        self.number(left, size * count);
        self.emit_abc(SU, left, left, 3);
        let last = self.jump(BA | 3 << 4 | left, 0);
        self.emit(CP);
        self.emit_abc(AD, 3, 3, 3);
        self.jump_back(start);
        self.land(last);
        self.emit_bc(MV, 3, left);
        self.emit(CP);
    }

    // ---- blocks and statements ----

    // The end of an expression whose value isn't used.
    fn drop(&mut self, e: Expr) {
        self.land(e.yes);
        self.land(e.no);
    }

    // A value on its way out of a block: a number, or in a register.
    fn leave(&mut self, e: Expr) -> Expr {
        if self.is_array(e.ty) {
            self.fail(Why::NotYet);
        }
        if self.size(e.ty) == 0 {
            self.drop(e);
            return plain(Val::Unit, e.ty);
        }
        self.hold(e)
    }

    fn block(&mut self) -> Expr {
        self.expect(Tok::LBrace);
        let locals = self.locals;
        let frame = self.frame;
        let data = self.data;
        let top = self.top;
        let outside = self.forward;
        let mut jumped = false;
        let mut ended = false;
        let mut value = plain(Val::Unit, UNIT);
        let mut more = true;
        while more && !self.take(Tok::RBrace) {
            self.forward = false;
            if self.take(Tok::Let) {
                ended = self.let_statement() || ended;
            } else if !self.take(Tok::Semi) {
                let e = self.statement();
                if self.take(Tok::RBrace) {
                    value = self.leave(e);
                    more = false;
                } else {
                    self.drop(e);
                }
                ended = ended || e.ty == NEVER;
            }
            jumped = jumped || self.forward;
            if more {
                self.top = top;
            }
        }
        self.forward = outside || jumped;
        self.locals = locals;
        if !self.is_ref(value.ty) {
            self.frame = frame;
            self.data = data;
        }
        if ended && value.ty == UNIT {
            value.ty = NEVER;
        }
        value
    }

    // Returns true if what comes after it is not reached.
    fn let_statement(&mut self) -> bool {
        let can_set = self.take(Tok::Mut);
        let name = self.expect_name();
        let mut ty = NEVER;
        if self.take(Tok::Colon) {
            ty = self.read_type();
        }
        if self.take(Tok::Semi) {
            if ty == NEVER {
                self.fail(Why::NotYet);
            }
            // it can be set later, once, which is for rustc to check
            let place = self.new_place(ty);
            self.declare(name, ty, place, true);
            return false;
        }
        self.expect(Tok::Assign);
        let frame = self.frame;
        let data = self.data;
        let made_here = self.tok == Tok::LBracket;
        let e = self.expr();
        self.expect(Tok::Semi);
        if ty == NEVER {
            ty = e.ty;
        }
        self.check(e.ty, ty);
        if e.ty == NEVER || ty == UNIT {
            self.drop(e);
            self.declare(name, ty, Val::Unit, can_set);
            return e.ty == NEVER;
        }
        if self.is_array(ty) {
            // an array just written out already has a place of its own
            let mut place = e.val;
            let own = match e.val {
                Val::Local(_) | Val::Fixed(_) => made_here,
                _ => false,
            };
            if !own {
                place = self.new_place(ty);
                self.set(place, e);
            }
            self.declare(name, ty, place, can_set);
            return false;
        }
        if !can_set {
            if let Val::Const(_) = e.val {
                self.declare(name, ty, e.val, false);
                return false;
            }
        }
        let r = self.to_reg(e);
        // what a reference points to may have been made in this statement
        if !self.is_ref(ty) {
            self.frame = frame;
            self.data = data;
        }
        let place = self.new_local(1);
        self.put(r, place);
        self.declare(name, ty, place, can_set);
        false
    }

    // An expression or an assignment, and its ; if it has one.
    fn statement(&mut self) -> Expr {
        let frame = self.frame;
        let data = self.data;
        let top = self.top;
        let pc = self.pc;
        let tok = self.tok;
        let num = self.num;
        let at = self.at;
        let next = self.next;
        if tok == Tok::If || tok == Tok::While || tok == Tok::Loop || tok == Tok::For || tok == Tok::LBrace {
            let e = self.primary();
            if self.take(Tok::Semi) {
                self.drop(e);
                return plain(Val::Unit, if e.ty == NEVER { NEVER } else { UNIT });
            }
            if self.tok != Tok::RBrace {
                self.check(e.ty, UNIT);
            }
            return e;
        }
        let mut place = self.expr();
        let op = self.set_operator();
        if op == Tok::End {
            if self.take(Tok::Semi) {
                let ty = if place.ty == NEVER { NEVER } else { UNIT };
                self.drop(place);
                self.frame = frame;
                self.data = data;
                return plain(Val::Unit, ty);
            }
            if self.tok != Tok::RBrace {
                self.fail(Why::Expected);
            }
            return place;
        }
        if !place.can_set {
            self.fail(Why::NotMut);
        }
        self.advance();
        // Rust works out the value first and the place after it. If the place took any code,
        // drop that code and read the place again after the value.
        let again = self.pc != pc;
        if again {
            if self.forward {
                self.fail(Why::NotYet);
            }
            self.pc = pc;
            self.top = top;
            self.frame = frame;
        }
        let mut e = self.expr();
        if e.ty == NEVER {
            self.take(Tok::Semi);
            return e;
        }
        if op != Tok::Assign || again && !self.is_array(e.ty) {
            e = self.hold(e);
        }
        if again {
            let end_tok = self.tok;
            let end_num = self.num;
            let end_at = self.at;
            let end_next = self.next;
            self.go_to(tok, num, at, next);
            place = self.expr();
            self.go_to(end_tok, end_num, end_at, end_next);
        }
        if op == Tok::Assign {
            self.check(e.ty, place.ty);
            self.set(place.val, e);
        } else {
            let r = self.new_reg();
            self.fetch(r, place.val);
            let sum = self.arithmetic(op, plain(Val::Reg(r), place.ty), e);
            let r = self.to_reg(sum);
            self.put(r, place.val);
        }
        if !self.is_ref(place.ty) {
            self.frame = frame;
            self.data = data;
        }
        if self.tok != Tok::RBrace {
            self.expect(Tok::Semi);
        }
        plain(Val::Unit, UNIT)
    }

    // For `+=` this is `+`, for `=` it is `=`, and for anything else it is the end.
    fn set_operator(&self) -> Tok {
        match self.tok {
            Tok::Assign => Tok::Assign,
            Tok::PlusSet => Tok::Plus,
            Tok::MinusSet => Tok::Minus,
            Tok::StarSet => Tok::Star,
            Tok::SlashSet => Tok::Slash,
            Tok::PercentSet => Tok::Percent,
            Tok::AndSet => Tok::And,
            Tok::OrSet => Tok::Or,
            Tok::XorSet => Tok::Xor,
            Tok::ShlSet => Tok::Shl,
            Tok::ShrSet => Tok::Shr,
            _ => Tok::End,
        }
    }

    fn if_expr(&mut self) -> Expr {
        let top = self.top;
        let no = self.condition();
        let yes = self.block();
        let yes = self.branch(yes);
        if !self.take(Tok::Else) {
            self.check(yes.ty, UNIT);
            self.land(no);
            self.top = top;
            return plain(Val::Unit, UNIT);
        }
        let mut end = 0;
        if yes.ty != NEVER {
            end = self.jump(JX, 0);
        }
        self.land(no);
        self.top = top;
        let other = if self.take(Tok::If) { self.if_expr() } else { self.block() };
        let other = self.branch(other);
        self.land(end);
        let ty = self.both(yes.ty, other.ty);
        self.top = top;
        if self.size(ty) == 0 {
            return plain(Val::Unit, ty);
        }
        plain(Val::Reg(self.new_reg()), ty)
    }

    // Both sides of an if leave their value in the same register.
    fn branch(&mut self, e: Expr) -> Expr {
        if self.size(e.ty) == 0 {
            return e;
        }
        plain(Val::Reg(self.to_reg(e)), e.ty)
    }

    // Read a condition. Gives the jumps for when it is false.
    fn condition(&mut self) -> u16 {
        let frame = self.frame;
        let top = self.top;
        let e = self.expr();
        let no = self.unless(e);
        self.frame = frame;
        self.top = top;
        no
    }

    fn while_expr(&mut self) -> Expr {
        let start = self.pc;
        let no = self.condition();
        self.body(start, no, Val::Unit);
        plain(Val::Unit, UNIT)
    }

    fn loop_expr(&mut self) -> Expr {
        let start = self.pc;
        if self.body(start, 0, Val::Unit) {
            return plain(Val::Unit, UNIT);
        }
        plain(Val::Unit, NEVER)
    }

    fn for_expr(&mut self) -> Expr {
        let top = self.top;
        let locals = self.locals;
        let frame = self.frame;
        let can_set = self.take(Tok::Mut);
        let name = self.expect_name();
        self.expect(Tok::In);
        let from = self.expr();
        let from = self.hold(from);
        self.expect(Tok::DotDot);
        let to = self.expr();
        let ty = self.both(from.ty, to.ty);
        self.word_type(ty);
        let to = self.hold(to);
        let r = self.to_reg(from);
        // the body may change its own copy, so the count is kept apart
        let count = self.new_local(1);
        self.put(r, count);
        let mut limit = to;
        if let Val::Reg(r) = to.val {
            limit.val = self.new_local(1);
            self.put(r, limit.val);
        }
        self.top = top;
        let start = self.pc;
        let r = self.new_reg();
        self.fetch(r, count);
        let all = self.compare(Tok::Less, plain(Val::Reg(r), ty), limit);
        let no = self.unless(all);
        let mut own = count;
        if can_set {
            own = self.new_local(1);
            self.put(r, own);
        }
        self.top = top;
        self.declare(name, ty, own, can_set);
        self.body(start, no, count);
        self.locals = locals;
        self.frame = frame;
        plain(Val::Unit, UNIT)
    }

    // The body of a loop, and the way back to its start. `no` are the jumps out. A for loop has
    // a count that goes up. Says if there was a break.
    fn body(&mut self, start: u16, no: u16, count: Val) -> bool {
        let in_loop = self.in_loop;
        let breaks = self.breaks;
        let continues = self.continues;
        let broke = self.broke;
        self.in_loop = true;
        self.breaks = 0;
        self.continues = 0;
        self.broke = false;
        let top = self.top;
        let e = self.block();
        self.check(e.ty, UNIT);
        self.top = top;
        match count {
            Val::Unit => self.point(self.continues, start),
            _ => {
                self.land(self.continues);
                let r = self.new_reg();
                self.fetch(r, count);
                self.emit_a(AI, r, 1);
                self.put(r, count);
                self.top = top;
            }
        }
        self.jump_back(start);
        self.land(no);
        self.land(self.breaks);
        let left = self.broke;
        self.in_loop = in_loop;
        self.breaks = breaks;
        self.continues = continues;
        self.broke = broke;
        left
    }

    // ---- the whole file ----

    // A number known now, for a const or the length of an array.
    fn const_word(&mut self) -> u16 {
        let e = self.expr();
        self.check(e.ty, USIZE);
        self.const_value(e)
    }

    fn const_value(&mut self, e: Expr) -> u16 {
        match e.val {
            Val::Const(n) => n,
            _ => self.fail(Why::NotConst),
        }
    }

    fn skip_to(&mut self, tok: Tok) {
        while self.tok != tok {
            if self.tok == Tok::End {
                self.fail(Why::Expected);
            }
            self.advance();
        }
        self.advance();
    }

    fn skip_braces(&mut self) {
        self.expect(Tok::LBrace);
        let mut depth = 1;
        while depth != 0 {
            if self.tok == Tok::End {
                self.fail(Why::Expected);
            }
            if self.tok == Tok::LBrace {
                depth += 1;
            } else if self.tok == Tok::RBrace {
                depth -= 1;
            }
            self.advance();
        }
    }

    // Go over the file. The first time, note what there is. The second time, write the code.
    fn items(&mut self, write: bool) {
        self.next = 0;
        self.advance();
        while self.tok != Tok::End {
            if self.take(Tok::Hash) {
                self.take(Tok::Not);
                self.skip_to(Tok::RBracket);
            } else if self.take(Tok::Mod) || self.take(Tok::Use) {
                self.skip_to(Tok::Semi);
            } else if self.take(Tok::Const) {
                if write {
                    self.skip_to_end_of_const();
                } else {
                    self.note_const();
                }
            } else if self.take(Tok::Fn) {
                if write {
                    self.write_fn();
                } else {
                    self.note_fn();
                }
            } else {
                self.fail(Why::Item);
            }
        }
    }

    // A type like [u16; 4] has a ; too.
    fn skip_to_end_of_const(&mut self) {
        self.skip_to(Tok::Assign);
        self.skip_to(Tok::Semi);
    }

    fn new_global(&mut self, kind: Global) -> usize {
        let name = self.expect_name() as usize;
        if self.global[name] != Global::Nothing {
            self.fail(Why::Twice);
        }
        self.global[name] = kind;
        name
    }

    fn note_const(&mut self) {
        let name = self.num as usize;
        self.expect_name();
        if self.global[name] != Global::Nothing {
            self.fail(Why::Twice);
        }
        self.expect(Tok::Colon);
        let ty = self.read_type();
        self.expect(Tok::Assign);
        let e = self.expr();
        self.check(e.ty, ty);
        let n = self.const_value(e);
        self.expect(Tok::Semi);
        self.global[name] = Global::Const;
        self.global_val[name] = n;
        self.global_ty[name] = ty;
    }

    fn note_fn(&mut self) {
        let is_main = self.tok == Tok::Name && self.is("main");
        let f = self.fns;
        if f as usize >= FNS {
            self.fail(Why::TooMany);
        }
        self.fns += 1;
        let name = self.new_global(Global::Fn);
        self.global_val[name] = f;
        self.fn_first[f as usize] = self.params;
        self.expect(Tok::LParen);
        while self.tok != Tok::RParen {
            self.take(Tok::Mut);
            self.expect_name();
            self.expect(Tok::Colon);
            let ty = self.read_type();
            if self.size(ty) != 1 || self.is_array(ty) {
                self.fail(Why::NotYet);
            }
            if self.params as usize >= PARAMS || self.params - self.fn_first[f as usize] > LAST - FIRST {
                self.fail(Why::TooMany);
            }
            self.param_ty[self.params as usize] = ty;
            self.params += 1;
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen);
        self.fn_params[f as usize] = self.params - self.fn_first[f as usize];
        let mut ty = UNIT;
        if self.take(Tok::Arrow) {
            ty = self.read_type();
            if self.is_array(ty) {
                self.fail(Why::NotYet);
            }
        }
        self.fn_result[f as usize] = ty;
        if is_main {
            if self.fn_params[f as usize] != 0 || ty != UNIT {
                self.fail(Why::NotYet);
            }
            self.main = f;
        }
        self.skip_braces();
    }

    fn write_fn(&mut self) {
        let name = self.expect_name();
        let f = self.global_val[name as usize] as usize;
        let start = self.pc;
        self.fn_place[f] = start;
        self.land(self.fn_calls[f]);
        self.in_main = f == self.main as usize;
        self.result = self.fn_result[f];
        self.returns = 0;
        self.top = FIRST - 1;
        self.frame = 0;
        self.frame_most = 0;
        self.data = 0;
        self.locals = 0;
        self.in_loop = false;
        self.emit(PU | LINK);
        self.emit_a(AI, SP, 0); // the size of the frame goes in at the end
        self.expect(Tok::LParen);
        let mut n = 0;
        while !self.take(Tok::RParen) {
            let can_set = self.take(Tok::Mut);
            let name = self.expect_name();
            self.expect(Tok::Colon);
            let ty = self.read_type();
            let place = self.new_local(1);
            self.put(FIRST + n, place);
            self.declare(name, ty, place, can_set);
            n += 1;
            self.take(Tok::Comma);
        }
        if self.take(Tok::Arrow) {
            self.read_type();
        }
        let e = self.block();
        self.check(e.ty, self.result);
        self.give(e);
        self.land(self.returns);
        self.emit_a(AI, SP, self.frame_most);
        self.emit(PO | LINK);
        self.emit(RT);
        store(OUT + start + 1, AI | SP << 8 | (256 - self.frame_most) & 0xFF);
    }

    fn compile(&mut self) {
        self.items(false);
        if self.main as usize >= FNS {
            self.fail(Why::NoMain);
        }
        self.emit(CX);
        self.emit(0);
        self.emit(HL);
        self.emit(0);
        self.items(true);
        store(OUT + 1, self.fn_place[self.main as usize]);
        store(ERROR, 0);
        store(ERROR + 2, self.pc);
    }
}

fn main() {
    let mut c = Compiler {
        tok: Tok::End, num: 0, at: 0, next: 0,
        names: 0, name_at: [0; NAMES], name_len: [0; NAMES], name_next: [0; NAMES], buckets: [0; BUCKETS],
        global: [Global::Nothing; NAMES], global_val: [0; NAMES], global_ty: [0; NAMES],
        types: FIRST_TYPE, shape: [Shape::Word; TYPES], inner: [0; TYPES], count: [0; TYPES],
        main: FNS as u16, fns: 0, fn_first: [0; FNS], fn_params: [0; FNS], fn_result: [0; FNS], fn_place: [0; FNS], fn_calls: [0; FNS],
        params: 0, param_ty: [0; PARAMS],
        pc: 0,
        in_main: false, result: 0, returns: 0, forward: false, top: FIRST - 1, frame: 0, frame_most: 0, data: 0,
        locals: 0, local_name: [0; LOCALS], local_ty: [0; LOCALS], local_val: [Val::Unit; LOCALS], local_mut: [false; LOCALS],
        in_loop: false, breaks: 0, continues: 0, broke: false,
    };
    c.compile();
    halt();
}
