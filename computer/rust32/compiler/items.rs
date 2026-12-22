// Consts, structs, enums, traits and functions: the first time, note what there is, and the
// second time, write the code.
use super::*;
use read::*;
use borrow::*;
use check::*;

const PATH: u32 = 1; // what was before an item
const DERIVE: u32 = 2;
const OTHER: u32 = 4;
const PUBLIC: u32 = 8;
const OF_FN: u32 = 16; // what only a fn can have
const OF_VALUE: u32 = 32; // or a fn, struct or enum

// What the type parameters stand for that aren't named, in fn_type_params.
pub const NAMED: u32 = 0; // only their lives are wanted
pub const NOT_KNOWN: u32 = 1;
pub const KNOWN_NOW: u32 = 2; // it is in `bind`

impl Compiler {
    // The words before the first fn start main, and are where a panic and halt() go. Alone, that
    // is the end. A program at another place was called, so it goes back, with 1 in R4 if it
    // panicked. Gives the word that wants the address of main.
    fn way_in(&mut self) -> u32 {
        if ORIGIN == 0 {
            self.emit(CX);
            self.emit(0);
            self.emit(HL);
            self.emit(0);
            return 1;
        }
        self.emit(JP | 13);
        self.emit(0); // the stack pointer goes here
        self.emit(JP | 22);
        self.emit_a(LI, FIRST, 1);
        self.number(1, ORIGIN + 1);
        self.emit_abc(LD, SP, 1, 0);
        for r in LAST + 1..THIS + 1 {
            self.emit(PO | r);
        }
        self.emit(PO | LINK);
        self.emit(RT);
        let mut r = THIS;
        self.emit(PU | LINK);
        while r > LAST {
            self.emit(PU | r);
            r -= 1;
        }
        self.number(1, ORIGIN + 1);
        self.emit_abc(ST, SP, 1, 0);
        self.emit(CX);
        self.emit(0);
        let main = self.pc - 1;
        self.number(FIRST, 0);
        self.jump_back(4);
        main
    }

    pub fn halt_at(&self) -> u32 {
        2
    }

    pub fn panic_at(&self) -> u32 {
        3
    }

    // Gives false if it was only checked.
    pub fn compile(&mut self) -> bool {
        self.clear_notes();
        // the first file says which others there are
        let mut file = 0;
        while file < self.files {
            self.open_file(file);
            self.note_items();
            file += 1;
        }
        self.check_types();
        self.check_aliases();
        self.noted = true;
        if self.main as usize >= FNS {
            self.fail(Why::NoMain);
        }
        self.fn_taken[self.fns as usize] = self.taken;
        for f in 0..self.fns as usize {
            if self.fn_at[f] != TEMPLATE {
                self.settle_lives(f);
            }
        }
        self.const_strings = self.strings;
        let main = self.way_in();
        let mut f = 0;
        self.checking = self.checking && self.check_templates();
        if !self.checking {
            for file in 0..self.files {
                self.open_file(file);
                f = self.write_items(f);
            }
        }
        // the ones that were made for the types they are used with, which can make more
        f = 0;
        while f < self.fns {
            if self.fn_taken[f as usize] >= MADE && self.fn_taken[f as usize] < CLOSURE {
                self.write_made(f);
            }
            f += 1;
        }
        if self.checking {
            return false;
        }
        self.write_copier();
        for k in 5..25 {
            if self.saves[k] != 0 {
                self.point(self.saves[k], self.pc);
                self.save(k as u32 / 5, k as u32 % 5);
                self.emit(RT);
            }
        }
        let mut start = self.fn_at[self.main as usize] - PLACED - ORIGIN;
        if self.heaps != 0 {
            // The program has a heap. It starts after main's memory, with a word that says where
            // the free part begins: the word after it, at first.
            let to = start;
            start = self.pc;
            self.heaps = self.jump(LW | 1, self.heaps);
            self.emit_bc(MV, 2, 1);
            self.emit_a(AI, 2, 1);
            self.emit_abc(ST, 2, 1, 0);
            self.jump_back(to);
            self.point(self.heaps, self.pc + self.data_most);
        }
        store(OUT + main, ORIGIN + start);
        for i in 0..self.fixes {
            let at = OUT + self.fix[i as usize];
            store(at, load(at) + ORIGIN + self.pc);
        }
        store(REPORT, 0);
        store(REPORT + 3, self.pc);
        store(REPORT + 4, self.data_most);
        // after the code, where each fn is
        if self.pc < MOST - FNS as u32 {
            for f in 0..self.fns {
                store(OUT + self.pc + f, self.fn_at[f as usize].wrapping_sub(PLACED));
            }
        }
        true
    }

    // The prelude is a file of Rust that has Option, Vec and the like. It is read when a name
    // turns up that nothing else has, which can be in the middle of anything.
    pub fn load_prelude(&mut self) {
        self.prelude = true;
        let mark = self.mark();
        let file = self.file;
        let this = self.this;
        let tps = self.tps;
        let base = self.tp_base;
        let end = self.tp_end;
        let impl_at = self.impl_at;
        let impl_tps = self.impl_tps;
        let binding = self.binding;
        let making = self.making;
        let want = self.want;
        let want_at = self.want_at;
        let hint = self.hint;
        let lives = (self.life_base, self.life_end, self.impl_lives);
        let read = (self.life_outer, self.life_inner, self.life_named);
        self.life_base = self.life_end;
        self.impl_lives = self.life_end;
        let is_pub = self.is_pub;
        let is_static = self.is_static;
        let derives = self.derives;
        self.this = UNIT;
        self.impl_at = 0;
        self.derives = 0;
        self.binding = false;
        self.making = false;
        self.go_to(PRELUDE, 0);
        self.note_items();
        self.life_base = lives.0;
        self.life_end = lives.1;
        self.impl_lives = lives.2;
        self.life_outer = read.0;
        self.life_inner = read.1;
        self.life_named = read.2;
        self.this = this;
        self.tps = tps;
        self.tp_base = base;
        self.tp_end = end;
        self.impl_at = impl_at;
        self.impl_tps = impl_tps;
        self.binding = binding;
        self.making = making;
        self.come_back(&mark, file);
        self.want = want;
        self.want_at = want_at;
        self.hint = hint;
        self.is_pub = is_pub;
        self.is_static = is_static;
        self.derives = derives;
        self.keep = self.types;
    }

    // What `use os::*` brings in was compiled before. A text file has a line for each constant and
    // function: what it is, and its number or address. All lines are as long, and have the name
    // at the same place, so it only takes a moment to look for one.
    fn look_up(&mut self, name: u32) -> u32 {
        let n = name as usize;
        let len = self.name_link[n] >> 16;
        self.spell(n, len);
        text_file(LIBRARY);
        let end = text_len();
        let mut at = NAME_AT;
        while at < end {
            if text(at) == self.word[0] && self.is_there(len, at) {
                self.read_line(n, at - NAME_AT);
                return self.global_ty[n] & KIND;
            }
            at += LINE;
        }
        self.choose(self.file);
        NOTHING
    }

    fn is_there(&self, len: u32, at: u32) -> bool {
        for i in 1..len {
            if text(at + i) != self.word[i as usize] {
                return false;
            }
        }
        let c = text(at + len);
        !is_letter(c) && !is_digit(c)
    }

    fn read_line(&mut self, n: usize, at: u32) {
        let mark = self.mark();
        let this = self.this;
        let file = self.file;
        let end = self.end;
        self.this = UNIT;
        self.file = LIBRARY;
        self.choose(LIBRARY);
        self.end = text_len();
        self.next = at;
        self.advance();
        if self.take(Tok::Const) {
            self.expect_name();
            self.expect(Tok::Colon);
            self.global_ty[n] = self.read_type() | IS_CONST;
            self.expect(Tok::Assign);
            self.global_val[n] = self.num;
        } else {
            self.expect(Tok::Fn);
            let f = self.note_fn(UNIT);
            self.expect(Tok::Assign);
            // a place this far from the program can't be kept
            if self.num >= PLACED {
                self.fail(Why::NotYet);
            }
            self.fn_at[f as usize] = PLACED | self.num;
            self.global_val[n] = f;
            self.global_ty[n] = IS_FN;
        }
        self.this = this;
        self.file = file;
        self.choose(file);
        self.end = end;
        self.reread(&mark);
    }

    // What a name is, outside types.
    pub fn what_is(&mut self, name: u32) -> u32 {
        let kind = self.global_ty[name as usize] & KIND;
        if LIBRARY != 0 && kind == NOTHING && self.library && name > N_LAST {
            return self.look_up(name);
        }
        kind
    }

    // ---- what there is ----

    fn note_items(&mut self) {
        let mut before = 0;
        let mut first = true;
        while self.tok != Tok::End {
            let tok = self.tok;
            let at = self.at;
            let word = self.num;
            self.advance();
            if tok == Tok::Hash && before & PUBLIC == 0 {
                if self.take(Tok::Not) {
                    if !first {
                        self.fail(Why::Expected);
                    }
                    if self.attribute() != OTHER {
                        self.fail(Why::NotYet);
                    }
                } else {
                    before |= self.attribute();
                    first = false;
                }
                continue;
            }
            first = false;
            if tok == Tok::Pub && before & PUBLIC == 0 {
                before |= PUBLIC;
                continue;
            }
            if before & DERIVE != 0 && tok != Tok::Struct && tok != Tok::Enum || before & PATH != 0 && tok != Tok::Mod
                || before & PUBLIC != 0 && tok == Tok::Impl
                || before & OF_FN != 0 && tok != Tok::Fn || before & OF_VALUE != 0 && tok != Tok::Fn && tok != Tok::Struct && tok != Tok::Enum {
                self.fail_at(Why::Item, at);
            }
            self.is_pub = before & PUBLIC != 0;
            before = 0;
            if self.file == PRELUDE {
                // What the program has under this name is the program's, and this isn't noted.
                let mark = self.mark();
                self.skip_angles();
                let has = if self.tok == Tok::LBracket { 0 } else { self.global_ty[self.num as usize] };
                let known = has & KIND != NOTHING && (has & KIND != IS_TYPE || self.shape[self.global_val[self.num as usize] as usize] != Shape::Named
                    && (tok != Tok::Impl || has >> HOME & 15 != PRELUDE));
                self.reread(&mark);
                if known {
                    self.until_brace();
                    self.skip_braces();
                    continue;
                }
            }
            match tok {
                Tok::Use => self.use_item(),
                Tok::Mod => self.mod_item(),
                Tok::Const => self.note_const(),
                Tok::Struct => self.struct_item(),
                Tok::Enum => self.enum_item(),
                Tok::Trait => self.trait_item(),
                Tok::Impl => self.impl_item(),
                Tok::Fn => {
                    let name = self.num;
                    if self.global_ty[name as usize] & KIND != NOTHING {
                        self.fail(Why::Twice);
                    }
                    self.global_ty[name as usize] = IS_FN | self.home();
                    let f = self.note_fn(UNIT) as usize;
                    self.global_val[name as usize] = f as u32;
                    if name == N_MAIN {
                        if self.file != 0 || self.fn_params[f] != 0 || self.fn_result[f] != UNIT || self.fn_at[f] != 0 {
                            self.fail(Why::NotYet);
                        }
                        self.main = f as u32;
                    }
                    self.skip_braces();
                }
                Tok::Name => if word == N_TYPE { self.alias() } else { self.fail_at(Why::Item, at) },
                _ => self.fail_at(Why::Item, at),
            }
        }
        if before != 0 {
            self.fail(Why::Expected);
        }
    }

    // After the #, and the ! if there is one.
    fn attribute(&mut self) -> u32 {
        self.expect(Tok::LBracket);
        let kind = self.num;
        self.expect_name();
        if kind == N_PATH {
            // which file it is was settled before
            self.expect(Tok::Assign);
            self.expect(Tok::Str);
            self.expect(Tok::RBracket);
            return PATH;
        }
        if kind == N_INLINE || kind == N_MUST_USE {
            if self.tok == Tok::LParen && kind == N_INLINE {
                self.skip_round();
            }
            self.expect(Tok::RBracket);
            return if kind == N_INLINE { OF_FN } else { OF_VALUE };
        }
        if kind != N_DERIVE && kind != N_ALLOW {
            self.fail(Why::NotYet);
        }
        self.expect(Tok::LParen);
        while !self.take(Tok::RParen) {
            let name = self.expect_name();
            if kind == N_DERIVE {
                let bit = match name {
                    N_COPY_TRAIT => 1,
                    N_PARTIAL_EQ => 2,
                    N_CLONE => 4,
                    N_EQ => 16,
                    N_PARTIAL_ORD => 32,
                    N_ORD => 64,
                    N_DEBUG => 128,
                    N_DEFAULT => 256,
                    // the others give nothing that is here to use
                    _ => 0,
                };
                if self.derives & bit != 0 {
                    self.fail(Why::Twice);
                }
                self.derives |= bit;
            }
            if !self.take(Tok::Comma) {
                self.expect(Tok::RParen);
                break;
            }
        }
        self.expect(Tok::RBracket);
        if kind == N_DERIVE { DERIVE } else { OTHER }
    }

    // ---- modules ----

    fn mod_item(&mut self) {
        let name = self.expect_name();
        if self.tok != Tok::Semi || self.file != 0 || LIBRARY != 0 || self.traits || self.files > 14 {
            self.fail(Why::NotYet);
        }
        self.advance();
        if name == N_MACHINE {
            if self.machine {
                self.fail(Why::Twice);
            }
            self.machine = true;
            return;
        }
        if self.global_ty[name as usize] & KIND == IS_TYPE || self.find_module(name) != 0 {
            self.fail(Why::Twice);
        }
        self.modules[self.files as usize] = name;
        self.files += 1;
    }

    // The number of a module's file, 15 for the machine, or 0 if there is no such module yet.
    pub fn find_module(&self, name: u32) -> u32 {
        if name == N_MACHINE {
            return if self.machine { 15 } else { 0 };
        }
        for k in 1..self.files {
            if self.modules[k as usize] == name {
                return k;
            }
        }
        0
    }

    // `use a::*;`, also with crate:: or super:: before it, or `use super::*;`.
    fn use_item(&mut self) {
        let file = self.file as usize;
        let mut k = 0;
        let from_root = self.take_name(N_CRATE) || file != 0 && self.take_name(N_SUPER);
        if from_root {
            self.expect(Tok::PathSep);
        }
        if !from_root || file == 0 || self.tok != Tok::Star {
            let name = self.expect_name();
            if name == N_STD && !from_root && self.find_module(name) == 0 {
                if self.is_pub {
                    self.fail(Why::NotYet);
                }
                self.expect(Tok::PathSep);
                self.use_std(N_STD);
                self.expect(Tok::Semi);
                return;
            }
            if LIBRARY != 0 && name == N_OS && !from_root {
                self.library = true;
                k = 15;
            } else {
                k = self.find_module(name);
            }
            // a module's name is only known in the first file, or after a `use super::*`
            if k == 0 || !from_root && file != 0 && self.uses[file] & 1 == 0 {
                self.fail(Why::Unknown);
            }
            self.expect(Tok::PathSep);
        }
        if self.tok != Tok::Star || k == 0 && self.is_pub {
            self.fail(Why::NotYet);
        }
        self.advance();
        self.expect(Tok::Semi);
        self.uses[file] |= 1 << k;
        if self.is_pub {
            self.shares[file] |= 1 << k;
        }
        self.look_around();
    }

    // Which modules' names are known in this file? Everything that the first file uses is also
    // there for who uses that one.
    pub fn look_around(&mut self) {
        let mut sees = self.uses[self.file as usize];
        if sees & 1 != 0 {
            sees |= self.uses[0];
        }
        for k in 1..self.files {
            if sees >> k & 1 != 0 {
                sees |= self.shares[k as usize];
            }
        }
        self.sees = sees;
    }

    // To keep with a name: where it is, and if it is pub.
    pub fn home(&self) -> u32 {
        self.file << HOME | if self.is_pub { PUB } else { 0 }
    }

    // Can something with this home be used by its name here?
    pub fn check_seen(&mut self, home: u32) {
        let k = home >> HOME & 15;
        if k != self.file && (k != 0 && home & PUB == 0 || self.sees >> k & 1 == 0 && k != PRELUDE) {
            self.fail(Why::Unknown);
        }
    }

    // A field or method. Everything in the first file is there for the others.
    pub fn check_member(&mut self, m: u32) {
        let home = self.payloads_of(m as usize);
        let k = home & 15;
        if m == 0 || k != self.file && k != 0 && home & 16 == 0 {
            self.fail(Why::Unknown);
        }
    }

    fn skip_to(&mut self, tok: Tok) {
        while !self.take(tok) {
            if self.tok == Tok::End {
                self.fail(Why::Expected);
            }
            self.advance();
        }
    }

    // Go on to the next {.
    pub fn until_brace(&mut self) {
        self.until_brace_or(Tok::LBrace);
    }

    pub fn until_brace_or(&mut self, tok: Tok) {
        while self.tok != Tok::LBrace && self.tok != tok {
            if self.tok == Tok::End {
                self.fail(Why::Expected);
            }
            self.advance();
        }
    }

    fn skip_braces(&mut self) {
        if self.tok != Tok::LBrace {
            self.fail(Why::Expected);
        }
        self.skip_body();
    }

    fn note_const(&mut self) {
        let name = self.num as usize;
        self.expect_name();
        if self.global_ty[name] & KIND != NOTHING {
            self.fail(Why::Twice);
        }
        self.expect(Tok::Colon);
        let ty = self.read_type();
        if self.file != PRELUDE {
            self.clear_notes();
        }
        self.expect(Tok::Assign);
        let array = self.is_array(ty);
        if ty == STR && self.tok == Tok::Str || array {
            self.global_val[name] = self.strings;
            self.string_at[self.strings as usize] = if array { self.at } else { self.num };
            self.string_file[self.strings as usize] = self.file | if array { ITEMS } else { 0 };
            self.strings += 1;
            if self.strings as usize >= STRINGS {
                self.fail(Why::TooMany);
            }
            if array {
                if self.tok != Tok::LBracket {
                    self.fail(Why::NotYet);
                }
                self.locals = 0;
                let is = self.items(self.inner[ty as usize], false);
                if is == UNIT {
                    self.fail(Why::NotConst);
                }
                self.check(is, ty);
            } else {
                self.advance();
            }
        } else {
            let e = self.expr();
            self.check_value(e, ty);
            self.global_val[name] = self.const_value(e);
        }
        self.expect(Tok::Semi);
        self.global_ty[name] = IS_CONST | ty | self.home();
    }

    // `type A = B;`: one more name for a type.
    fn alias(&mut self) {
        let name = self.num as usize;
        self.expect_name();
        if self.global_ty[name] & KIND != NOTHING || name as u32 <= N_LAST {
            self.fail(Why::Twice);
        }
        self.expect(Tok::Assign);
        let ty = self.read_type();
        if ty == UNIT || ty == NEVER || self.shape[ty as usize] == Shape::Slice {
            self.fail(Why::NotYet);
        }
        self.expect(Tok::Semi);
        self.global_ty[name] = IS_TYPE | ALIAS | self.home();
        self.global_val[name] = ty;
    }

    // The lifetimes in a type don't show in another name for it. Only now is it known if there are any.
    // A name that a file has of std can't be one of its own as well.
    fn check_aliases(&mut self) {
        for i in N_DEBUG..N_0 {
            let has = self.global_ty[i as usize];
            if has & KIND != NOTHING && self.brought[(i - N_DEBUG) as usize] >> (has >> HOME & 15) & 1 != 0 {
                self.file = has >> HOME & 15;
                self.fail_at(Why::Twice, self.name_at[i as usize]);
            }
        }
        for i in 1..self.names as usize + 1 {
            let has = self.global_ty[i];
            if has & ALIAS != 0 && self.has_life[self.real(self.global_val[i]) as usize] {
                self.file = has >> HOME & 15;
                self.fail_at(Why::NotYet, self.name_at[i]);
            }
        }
    }

    // `const N: u32 = 5;` in a trait or an impl, after the `const`. In a trait it can be without a
    // value. Gives its name, its type and its value, and if it has one.
    fn its_const(&mut self) -> (u32, u32, u32, bool) {
        let name = self.expect_name();
        self.expect(Tok::Colon);
        let ty = self.read_type();
        if self.impl_at != 0 || ty == SELF {
            self.fail(Why::NotYet);
        }
        let mut value = 0;
        let has = self.take(Tok::Assign);
        if has {
            self.clear_notes();
            let e = self.expr();
            self.check_value(e, ty);
            value = self.const_value(e);
        } else if !self.one[ty as usize] || self.has_ref[ty as usize] {
            self.fail(Why::NotYet);
        }
        self.expect(Tok::Semi);
        (name, ty, value, has)
    }

    pub fn add_const(&mut self, of: u32, name: u32, ty: u32, value: u32) {
        let m = self.add_member(of, name, Member::Const, value) as usize;
        self.member_ty[m] = ty;
        self.member_stays[m] = false;
        self.member_link[m] |= self.home();
    }

    // A number known now, for the length of an array.
    pub fn const_word(&mut self) -> u32 {
        let e = self.expr();
        self.check_value(e, USIZE);
        self.const_value(e)
    }

    pub fn const_value(&mut self, e: Expr) -> u32 {
        match e.val {
            Val::Const(n) => n,
            _ => self.fail(Why::NotConst),
        }
    }

    // `trait A { fn f(&self) -> T; }`
    fn trait_item(&mut self) {
        let name = self.expect_name();
        if self.global_ty[name as usize] & KIND != NOTHING || name <= N_LAST {
            self.fail(Why::Twice);
        }
        if self.files > 1 {
            self.fail(Why::NotYet);
        }
        self.traits = true;
        let head = self.bare_fn(0, self.at, UNIT);
        if self.take(Tok::Colon) {
            // What else a type with this trait has to have is looked at where it is used. A trait
            // of the program has to be there by now, so that they can't go round.
            loop {
                let other = self.expect_name();
                if !self.is_trait(other) {
                    match other {
                        N_COPY_TRAIT | N_CLONE | N_PARTIAL_EQ | N_EQ | N_PARTIAL_ORD | N_ORD | N_DEBUG | N_DISPLAY | N_SIZED => {}
                        _ => self.fail(Why::Order),
                    }
                }
                if !self.take(Tok::Plus) {
                    break;
                }
            }
        }
        self.this = SELF;
        self.expect(Tok::LBrace);
        while !self.take(Tok::RBrace) {
            if self.take(Tok::Const) {
                let is = self.its_const();
                self.new_in_trait(head, is.0);
                let f = self.bare_fn(is.0, is.2, is.1);
                self.fn_at[f] = ITS_CONST;
                self.fn_params[f] = is.3 as u32;
                continue;
            }
            self.expect(Tok::Fn);
            self.new_in_trait(head, self.num);
            let mark = self.mark();
            let f = self.note_fn(UNIT) as usize;
            if self.tok == Tok::LBrace {
                self.reread(&mark);
                self.in_trait = true;
                self.fn_at[f] = self.note_fn(UNIT);
                self.in_trait = false;
                self.skip_braces();
            } else {
                self.expect(Tok::Semi);
            }
        }
        self.global_val[name as usize] = head as u32;
        self.global_ty[name as usize] = IS_TRAIT | self.fns;
        self.this = UNIT;
    }

    // This name can be only once in the trait that starts at `head`.
    fn new_in_trait(&mut self, head: usize, name: u32) {
        for f in head..self.fns as usize {
            if self.fn_name[f] == name {
                self.fail(Why::Twice);
            }
        }
    }

    // `impl A {`, or `impl Trait for A {`. With `impl<T> A<T> {`, its functions belong to every
    // type that is made from A, and each is made when it is used.
    fn impl_item(&mut self) {
        let lives = self.life_base;
        self.life_base = self.life_end;
        if self.only_lives() {
            self.life_params();
        } else if self.tok == Tok::Less {
            self.impl_at = self.at;
            self.skip_angles();
        }
        self.impl_lives = self.life_end;
        let name = self.impl_trait();
        let mut from = 0;
        let mut to = 0;
        if self.is_trait(name) {
            from = self.global_val[name as usize] + 1;
            to = self.global_ty[name as usize] - IS_TRAIT;
        }
        let iterator = name == N_ITERATOR;
        if iterator && !self.prelude {
            self.load_prelude();
        }
        let is_trait = name != 0;
        let of_std = if iterator || to != 0 { 0 } else { name };
        let rhs_at = self.bound_at;
        let mut ty = 0;
        if self.impl_at != 0 {
            let mut name = self.num;
            if self.file == PRELUDE && self.take(Tok::LBracket) {
                // `impl<T> [T]`
                name = N_SLICE;
                self.skip_to(Tok::RBracket);
            } else {
                self.expect_name();
            }
            ty = self.named_type(name);
            if self.shape[ty as usize] != Shape::Template {
                self.fail(Why::NotYet);
            }
            self.skip_angles();
            if self.is(N_WHERE) {
                self.until_brace();
            }
        } else if self.file == PRELUDE && self.take_name(N_STR) {
            ty = STR;
        } else {
            ty = self.read_type();
        }
        if self.file != PRELUDE && !is_trait && self.shape[ty as usize] == Shape::Word || ty == UNIT || self.is_ref(ty) {
            self.fail(Why::NotYet);
        }
        self.this = ty;
        if is_trait {
            // for one with type parameters: where they are
            let m = self.add_member(ty, name, Member::Trait, self.impl_at) as usize;
            self.member_link[m] |= self.home();
        }
        self.op = of_std;
        let mut rhs = ty;
        if of_std != 0 {
            rhs = self.start_std(ty, of_std, rhs_at);
            self.op = of_std;
        }
        let first = self.fns;
        let members = self.members;
        self.expect(Tok::LBrace);
        while !self.take(Tok::RBrace) {
            while self.take(Tok::Hash) {
                if self.attribute() & (PATH | DERIVE) != 0 || self.tok != Tok::Hash && self.tok != Tok::Pub && self.tok != Tok::Fn {
                    self.fail(Why::Item);
                }
            }
            self.is_pub = self.take(Tok::Pub);
            if is_trait && self.is_pub {
                self.fail(Why::Expected);
            }
            if iterator || of_std != 0 {
                self.is_pub = true;
                if self.take_name(N_TYPE) {
                    self.item_type(ty, of_std);
                    continue;
                }
            }
            if self.take(Tok::Const) {
                let is = self.its_const();
                let mut good = is.3 && !iterator && of_std == 0 && (!is_trait || is.1 != STR);
                if to != 0 {
                    let f = self.of_trait(is.0, from, to);
                    good &= f != 0 && self.fn_at[f] == ITS_CONST && self.fn_result[f] == is.1;
                }
                if !good {
                    self.fail(Why::Mismatch);
                }
                self.add_const(ty, is.0, is.1, is.2);
                continue;
            }
            self.expect(Tok::Fn);
            let at = self.at;
            let name = self.fmt_name(self.num);
            let f = self.note_fn(ty);
            let m = self.add_member(ty, name, Member::Method, f);
            self.member_link[m as usize] |= self.home();
            if iterator {
                if name != N_NEXT || self.impl_at == 0 && !self.is_next(f, ty) {
                    self.fail_at(Why::Mismatch, at);
                }
            } else if of_std != 0 {
                if name != method_of(of_std) {
                    self.fail_at(Why::NotYet, at);
                }
                if self.impl_at == 0 && !self.is_like_std(f, ty, of_std, rhs) {
                    self.fail_at(Why::Mismatch, at);
                }
            } else if is_trait && self.impl_at == 0 && !self.in_trait(f, from, to, ty) {
                self.fail_at(Why::Mismatch, at);
            }
            self.skip_braces();
        }
        if iterator && (self.fns - first != 1 || self.find_member(ty, N_ITEM, Member::Type) == 0) {
            self.fail(Why::Missing);
        }
        if of_std != 0 && (self.fns - first != if of_std == N_EQ { 0 } else { 1 } || has_output(of_std) && self.find_member(ty, of_std, Member::Type) == 0) {
            self.fail(Why::Missing);
        }
        self.op = 0;
        if to != 0 {
            self.is_pub = true;
            let more = self.members - members;
            if self.from_trait(ty, from, to, members) != more {
                self.fail(Why::Mismatch);
            }
        }
        self.this = UNIT;
        self.impl_at = 0;
        self.life_end = self.life_base;
        self.life_base = lives;
        self.impl_lives = self.life_end;
    }

    // The fn or const of a trait with this name, or 0.
    fn of_trait(&self, name: u32, from: u32, to: u32) -> usize {
        for f in from as usize..to as usize {
            if self.fn_name[f] == name {
                return f;
            }
        }
        0
    }

    // What an impl of a trait doesn't have itself is as the trait says. Gives how much of what the
    // trait has is in the impl, whose members come after `members`.
    fn from_trait(&mut self, ty: u32, from: u32, to: u32, members: u32) -> u32 {
        let mut n = 0;
        for f in from as usize..to as usize {
            let at = self.fn_at[f];
            let name = self.fn_name[f];
            if at == TEMPLATE {
                continue;
            }
            let is_const = at == ITS_CONST;
            let m = self.find_member(ty, name, if is_const { Member::Const } else { Member::Method });
            if m > members {
                n += 1;
            } else if is_const && self.fn_params[f] != 0 {
                self.add_const(ty, name, self.fn_result[f], self.fn_first[f]);
            } else if !is_const && at != 0 {
                let m = self.add_member(ty, name, Member::Method, at) as usize;
                self.member_link[m] |= self.home();
            } else {
                self.fail(Why::Missing);
            }
        }
        n
    }

    // `type Item = T;` in an impl of Iterator, or `type Output = T;` in one of `op`, which it is
    // noted under. If that has type parameters, only where the T is gets noted.
    fn item_type(&mut self, of: u32, op: u32) {
        if !self.is(if op == 0 { N_ITEM } else { N_OUTPUT }) || op != 0 && !has_output(op) {
            self.fail(Why::Unknown);
        }
        self.advance();
        self.expect(Tok::Assign);
        let mut is = self.at;
        if self.impl_at != 0 {
            self.skip_to(Tok::Semi);
        } else {
            is = self.read_type();
            self.expect(Tok::Semi);
        }
        self.add_member(of, if op == 0 { N_ITEM } else { op }, Member::Type, is);
    }

    // Is it `fn next(&mut self) -> Option<Self::Item>`?
    pub fn is_next(&mut self, f: u32, this: u32) -> bool {
        let i = f as usize;
        let ty = self.fn_result[i];
        let item = self.item_of(this);
        item != NONE && self.takes(i) == 1 && self.has_self(i) && self.shape[self.param_ty[self.fn_first[i] as usize] as usize] == Shape::RefMut
            && self.is_from(ty, N_OPTION) && self.real(self.arg_of(ty, 0)) == self.real(item)
    }

    // Is this fn of an impl like the one with its name in the trait?
    fn in_trait(&self, f: u32, from: u32, to: u32, this: u32) -> bool {
        for t in from..to {
            if self.fn_name[t as usize] == self.fn_name[f as usize] && self.fn_at[t as usize] != ITS_CONST {
                let f = f as usize;
                let t = t as usize;
                if self.fn_params[f] != self.fn_params[t]
                    || !self.like(self.fn_result[t], self.fn_result[f], this) {
                    return false;
                }
                for i in 0..self.takes(f) {
                    let a = self.param_ty[(self.fn_first[t] + i) as usize];
                    let b = self.param_ty[(self.fn_first[f] + i) as usize];
                    if !self.like(a, b, this) {
                        return false;
                    }
                    // and the same lifetimes
                    if self.param_life[(self.fn_first[t] + i) as usize] >> 16 != self.param_life[(self.fn_first[f] + i) as usize] >> 16 {
                        self.fail(Why::NotYet);
                    }
                }
                if self.fn_life[t] >> 16 != self.fn_life[f] >> 16 {
                    self.fail(Why::NotYet);
                }
                return true;
            }
        }
        false
    }

    // The same type, where Self in the trait is the type of the impl.
    fn like(&self, a: u32, b: u32, this: u32) -> bool {
        if a == SELF {
            return b == this;
        }
        let shape = self.shape[a as usize];
        if a == b || shape != self.shape[b as usize] || self.count[a as usize] != self.count[b as usize] {
            return a == b;
        }
        if shape == Shape::Tuple {
            for k in 0..self.count[a as usize] {
                if !self.like(self.tuple_part(a, k), self.tuple_part(b, k), this) {
                    return false;
                }
            }
            return true;
        }
        (self.is_ref(a) || self.is_array(a) || shape == Shape::Slice) && self.like(self.inner[a as usize], self.inner[b as usize], this)
    }

    // A fn's name, parameters and result. `of` is the type of its impl.
    pub fn note_fn(&mut self, of: u32) -> u32 {
        let f = self.fns as usize;
        if f + 1 >= FNS {
            self.fail(Why::TooMany);
        }
        self.fns += 1;
        let start = self.mark();
        let mut name = self.expect_name();
        name = self.fmt_name(name);
        if name < N_MAIN && of == UNIT {
            self.fail(Why::Expected);
        }
        self.fn_name[f] = name;
        self.fn_params[f] = 0;
        self.fn_taken[f] = self.taken;
        if !self.making && (self.tok == Tok::Less && !self.only_lives() || self.impl_at != 0 || self.in_trait || self.file == PRELUDE) {
            self.note_template(f, start.at);
            return f as u32;
        }
        let lives = self.life_end;
        self.life_params();
        if self.making {
            self.implied_params(0, NAMED);
        }
        self.fn_life[f] = 0;
        self.fn_first[f] = self.params;
        self.expect(Tok::LParen);
        if self.this != UNIT {
            self.self_param(f);
        }
        if !self.noted {
            self.locals = 0;
        }
        while self.tok != Tok::RParen {
            let can_set = self.take(Tok::Mut);
            if can_set && self.this == SELF {
                self.fail(Why::Expected);
            }
            let mut name = N_ANY;
            let mark = self.mark();
            // one with a capital can be a pattern like None, and what there is isn't known yet
            let simple = self.tok == Tok::Name && text(self.at) > 94 && { self.advance(); self.tok == Tok::Colon };
            self.reread(&mark);
            if !simple && !can_set {
                if self.this == SELF {
                    self.fail(Why::Expected);
                }
                self.skip_pattern();
            } else {
                name = if can_set { self.expect_name() } else { self.new_name() };
            }
            if !self.noted {
                // its names have to be different
                if self.locals as usize >= LOCALS {
                    self.fail(Why::TooMany);
                }
                self.local_name[self.locals as usize] = name;
                self.locals += 1;
                self.check_names(0);
            }
            self.expect(Tok::Colon);
            let before = self.elided;
            self.implied = if self.making || self.this == SELF { 0 } else { 1 };
            let ty = self.read_type();
            let implied = self.implied;
            self.implied = 0;
            if implied == 2 {
                // it has type parameters after all
                self.params = self.fn_first[f];
                self.life_end = lives;
                self.reread(&start);
                self.advance();
                self.note_template(f, start.at);
                return f as u32;
            }
            if ty == UNIT || ty == NEVER {
                self.fail(Why::NotYet);
            }
            self.add_param(ty);
            self.param_life[self.params as usize - 1] = self.read_lives(before);
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen);
        self.fn_params[f] |= self.params - self.fn_first[f];
        let mut ty = UNIT;
        if self.take(Tok::Arrow) {
            let before = self.elided;
            ty = self.read_type();
            self.fn_life[f] = self.read_lives(before);
        }
        self.life_end = lives;
        self.fn_result[f] = ty;
        // the last register for arguments is the last one for values and variables
        // a fn without self can have an argument in THIS too
        if self.arguments(f) > THIS - FIRST + if self.has_self(f) { 0 } else { 1 } {
            self.fail(Why::TooMany);
        }
        // a struct that isn't there yet can have lifetimes too
        let mut known = !self.is_new(ty);
        for k in self.fn_first[f]..self.params {
            known &= !self.is_new(self.param_ty[k as usize]);
        }
        if known {
            self.settle_lives(f);
        }
        f as u32
    }

    // It has type parameters, or its impl has. Only where it is gets noted: it is made when it is
    // called, for the types it is called with. This is after its name, which is at `at`.
    fn note_template(&mut self, f: usize, at: u32) {
        self.fn_at[f] = TEMPLATE;
        self.fn_first[f] = self.impl_at;
        self.fn_result[f] = at;
        self.fn_name[f] |= self.file << 12;
        self.fn_params[f] = 0;
        self.skip_angles();
        self.expect(Tok::LParen);
        if self.take(Tok::And) && (self.tok == Tok::Life || self.tok == Tok::Static) {
            self.advance();
        }
        self.take(Tok::Mut);
        if self.is(N_SELF) {
            self.fn_params[f] = WITH_SELF;
        }
        self.until_brace();
    }

    // The type parameters of a fn, after its name: those in <...>, and one for each `impl Fn()`
    // in its parameters. `how` says what the last ones stand for.
    pub fn fn_type_params(&mut self, first: u32, n: u32, how: u32) {
        let mut k = 0;
        if self.tok == Tok::Less {
            k = self.type_params(first, n);
        }
        self.implied_params(first + k, how);
        self.tp_end = self.tps;
    }

    fn implied_params(&mut self, first: u32, how: u32) {
        let mark = self.mark();
        let mut depth = 0u32;
        let mut k = 0;
        loop {
            match self.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Impl => {
                    let name = IMPLIED | self.at;
                    self.name_tp(name);
                    self.advance();
                    self.same_lives(name);
                    if how != NAMED {
                        let i = self.tps as usize;
                        if i >= TPS {
                            self.fail(Why::TooMany);
                        }
                        self.tp_name[i] = name;
                        self.tp_ty[i] = if how == KNOWN_NOW { self.bind[(first + k) as usize] } else { NONE };
                        self.tp_bound[i] = self.at;
                        self.tp_file[i] = self.file;
                        self.tps += 1;
                    }
                    k += 1;
                    continue;
                }
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
        self.reread(&mark);
    }

    // What a `where` before the { says of the type parameters from `base` on.
    pub fn find_where(&mut self, base: u32) {
        while self.tok != Tok::LBrace && self.tok != Tok::Semi && !self.is(N_WHERE) {
            if self.tok == Tok::End {
                self.fail(Why::Expected);
            }
            self.advance();
        }
        if !self.take_name(N_WHERE) {
            return;
        }
        while self.tok != Tok::LBrace && self.tok != Tok::Semi {
            let name = self.num;
            if self.take(Tok::Name) && self.take(Tok::Colon) {
                self.same_lives(name);
                for k in base..self.tps {
                    if self.tp_name[k as usize] == name && (self.tp_bound[k as usize] == 0 || self.is_fn_trait()) {
                        self.tp_bound[k as usize] = self.at;
                        self.tp_file[k as usize] = self.file;
                    }
                }
            }
            self.skip_to_comma();
        }
    }

    fn is_new(&self, ty: u32) -> bool {
        match self.shape[ty as usize] {
            Shape::Array | Shape::Ref | Shape::RefMut | Shape::Slice => self.is_new(self.inner[ty as usize]),
            Shape::Named => true,
            _ => false,
        }
    }

    // How many parameters a fn has, self too.
    pub fn takes(&self, f: usize) -> u32 {
        self.fn_params[f] & 0xFF
    }

    pub fn has_self(&self, f: usize) -> bool {
        self.fn_params[f] >= WITH_SELF
    }

    pub fn add_param(&mut self, ty: u32) {
        if self.params as usize >= PARAMS {
            self.fail(Why::TooMany);
        }
        self.param_ty[self.params as usize] = ty;
        self.param_life[self.params as usize] = 0;
        self.params += 1;
    }

    // `self`, `&self` or `&mut self`
    fn self_param(&mut self, f: usize) {
        let mark = self.mark();
        let by_ref = self.take(Tok::And);
        let before = self.elided;
        self.life_outer = if by_ref { self.read_life() } else { 0 };
        let change = self.take(Tok::Mut);
        if !self.take_name(N_SELF) {
            self.reread(&mark);
            return;
        }
        let mut ty = self.this;
        self.life_inner = self.self_lives();
        if self.outer_life(ty) && !by_ref {
            self.life_outer = self.life_inner;
        }
        if by_ref {
            ty = self.ref_to(ty, change);
        }
        self.add_param(ty);
        self.param_life[self.params as usize - 1] = self.read_lives(before);
        self.fn_params[f] = WITH_SELF;
        self.take(Tok::Comma);
    }

    // ---- the code ----

    // `first` is the number of the next fn. Gives the one after the last.
    fn write_items(&mut self, first: u32) -> u32 {
        let mut f = first;
        while self.tok != Tok::End {
            let tok = self.tok;
            self.advance();
            match tok {
                Tok::Fn => {
                    f = self.write_next(f);
                }
                Tok::Trait => {
                    f = self.global_ty[self.num as usize] - IS_TRAIT;
                    self.skip_type();
                }
                Tok::Struct | Tok::Enum => {
                    let t = self.global_val[self.num as usize];
                    if self.shape[t as usize] != Shape::Template {
                        self.check_derives(t);
                    }
                    self.skip_type();
                }
                Tok::Const => {
                    // a type like [u32; 4] has a ; too
                    self.skip_to(Tok::Assign);
                    self.skip_to(Tok::Semi);
                }
                Tok::Hash => self.skip_to(Tok::RBracket),
                Tok::Use | Tok::Mod => self.skip_to(Tok::Semi),
                Tok::Impl => {
                    let only = self.only_lives();
                    let mut name = 0;
                    self.life_base = 0;
                    self.life_end = 0;
                    if only {
                        self.life_params();
                    }
                    self.impl_lives = self.life_end;
                    if self.tok == Tok::Less {
                        // these are made when they are used
                        self.until_brace();
                    } else {
                        name = self.impl_trait();
                        self.this = self.read_type();
                    }
                    self.op = if self.is_trait(name) { 0 } else { name };
                    if name != 0 && name != N_ITERATOR {
                        self.has_others(self.this, name);
                    }
                    self.expect(Tok::LBrace);
                    while !self.take(Tok::RBrace) {
                        if self.take_name(N_TYPE) {
                            self.skip_to(Tok::Semi);
                            continue;
                        }
                        while self.take(Tok::Hash) {
                            self.skip_to(Tok::RBracket);
                        }
                        self.take(Tok::Pub);
                        if self.take(Tok::Const) {
                            self.skip_to(Tok::Assign);
                            self.skip_to(Tok::Semi);
                            continue;
                        }
                        self.expect(Tok::Fn);
                        f = self.write_next(f);
                    }
                    self.life_end = 0;
                    self.impl_lives = 0;
                    self.this = UNIT;
                    self.op = 0;
                }
                _ => {}
            }
        }
        f
    }

    // Skip what comes after the name of a struct, enum or trait.
    pub fn skip_type(&mut self) {
        let mut depth = 0u32;
        loop {
            match self.tok {
                Tok::LBrace | Tok::LParen => depth += 1,
                Tok::RBrace | Tok::RParen => {
                    depth -= 1;
                    if depth == 0 && self.tok == Tok::RBrace {
                        self.advance();
                        return;
                    }
                }
                Tok::Semi => if depth == 0 {
                    self.advance();
                    return;
                },
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
    }

    // A fn that was made from one with type parameters: go to where that is, and say what its
    // type parameters stand for.
    fn write_made(&mut self, g: u32) {
        let i = g as usize;
        let f = (self.fn_taken[i] - MADE) as usize;
        let more = (self.fn_first[i] + self.takes(i)) as usize;
        let file = self.fn_name[f] >> 12;
        let mut first = self.param_ty[more + 1];
        self.this = self.param_ty[more];
        self.tps = 0;
        self.tp_base = 0;
        self.life_base = 0;
        self.life_end = 0;
        if self.fn_first[f] != 0 {
            self.go_to(file, self.fn_first[f]);
            first += self.type_params(first, TPS as u32);
            self.find_where(0);
        }
        self.impl_tps = self.tps;
        self.impl_lives = self.life_end;
        self.made_first = first;
        self.go_to(file, self.fn_result[f]);
        self.op = op_with(self.fn_name[f] & 0xFFF);
        self.write_fn(g);
        self.op = 0;
        self.this = UNIT;
        self.tps = 0;
        self.tp_end = 0;
        self.impl_tps = 0;
        self.life_end = 0;
        self.impl_lives = 0;
    }

    // Write the next fn of the source. The prelude's can be in between, when it was read in the
    // middle of noting what there is.
    fn write_next(&mut self, f: u32) -> u32 {
        let mut f = f;
        while self.fn_at[f as usize] == TEMPLATE && self.fn_name[f as usize] >> 12 == PRELUDE {
            f += 1;
        }
        self.write_fn(f);
        f + 1
    }

    pub fn write_fn(&mut self, f: u32) {
        let i = f as usize;
        if self.fn_at[i] == TEMPLATE {
            self.until_brace();
            self.skip_body();
            return;
        }
        let types = self.types;
        let closure = self.fn_taken[i] >= CLOSURE;
        let mut from = i;
        if self.fn_taken[i] >= MADE && !closure {
            from = (self.fn_taken[i] - MADE) as usize;
        }
        let taken = (self.taken_from, self.taken_to);
        self.taken_from = self.fn_taken[from];
        // They go on to where those of the next fn start. The prelude's functions can come in
        // between, and have none. The one after the last fn of the source can be a made one.
        let mut next = from + 1;
        while next < self.fns as usize && self.fn_at[next] == TEMPLATE && self.fn_name[next] >> 12 == PRELUDE {
            next += 1;
        }
        self.taken_to = self.fn_taken[next];
        if next >= self.fns as usize || self.taken_to >= MADE {
            self.taken_to = self.taken;
        }
        if closure {
            // the names are those of the fn it is in
            self.taken_from = taken.0;
            self.taken_to = taken.1;
        } else if self.fn_name[from] >> 12 == PRELUDE {
            self.taken_to = self.taken_from;
        }
        self.caught_count = 0;
        self.f = f;
        self.in_main = f == self.main;
        self.result = self.fn_result[i];
        self.strings = self.const_strings;
        self.last = LAST;
        self.vars = VARS + 1;
        let start = self.here();
        let mark = self.mark();
        self.long = false;
        self.knowns = 0;
        self.redo = false;
        self.write_body(i, types, &mark);
        self.check_notes();
        // If it calls nothing, and has few variables, do it again with its variables in the
        // registers for values that it has no use for. Then it has none to save.
        let vars = VARS + 1 - self.vars_most;
        let light = !self.calls && !self.this_used && vars != 0 && vars <= LAST - self.top_most && self.arguments(i) < ARGS - 1;
        if light {
            self.drop_types(types);
            self.returns = 0;
            self.last = self.top_most;
            self.vars = LAST + 1;
            self.go_back(&mark);
            self.write_body(i, types, &mark);
            if self.calls {
                self.fail(Why::TooDeep);
            }
        }
        self.quiet = true;
        self.end_of_fn(light);
        self.write_strings();
        // only now is it known what has to be saved, so that comes last
        let saved = self.calls || !light && self.vars_most <= VARS || self.frame_most != 0;
        let mut place = start;
        if saved {
            place = self.here();
            if self.calls {
                self.emit(PU | LINK);
            }
            if self.this_used {
                self.emit(PU | THIS);
            }
            // Many fns start alike: they save the same registers, and take as many arguments.
            // That is written once, and called.
            let count = if light { 0 } else { VARS + 1 - self.vars_most };
            let shared = self.calls && !self.this_used && count + self.moves > 2;
            if shared {
                let k = (count * 5 + self.moves) as usize;
                self.saves[k] = self.jump(CX, self.saves[k]);
            } else {
                self.save(count, self.moves);
            }
            self.add_number(SP, 0u32.wrapping_sub(self.frame_most));
            self.jump_back(start);
        }
        self.point(self.fn_at[i], place);
        self.fn_at[i] = PLACED | (ORIGIN + place);
        if self.closures != 0 {
            self.write_closures(f);
        }
        if !closure {
            self.caps = 0;
            self.closures = 0;
        }
        self.drop_types(types);
    }

    // Save this many registers for variables, and take this many arguments to them.
    fn save(&mut self, count: u32, moves: u32) {
        for n in 0..count {
            self.emit(PU | VARS - n);
        }
        for n in 0..moves {
            self.emit_bc(MV, VARS - n, FIRST + n);
        }
    }

    // The types that a fn made for itself are not needed after it, but for the ones that
    // something else was made from.
    fn drop_types(&mut self, types: u32) {
        self.check_open(types);
        self.types = if self.keep > types { self.keep } else { types };
    }

    // The parameters and the body.
    // Write the body, and again while a jump in it turns out to be too far for one word.
    fn write_body(&mut self, i: usize, types: u32, mark: &Mark) {
        let vars = self.vars;
        let caps = self.caps;
        self.bads = 0;
        loop {
            self.caps = caps;
            self.far = false;
            self.bad_new = NONE;
            self.pass_types = self.types;
            self.body_of(i);
            self.in_body = false;
            if self.draft {
                self.end_draft();
                self.redo = true;
            }
            if self.redo {
                self.redo = false;
                self.renew_types();
                self.bads = 0;
                self.vars = vars;
                self.types = if self.keep > types { self.keep } else { types };
                self.go_back(mark);
                continue;
            }
            if self.far {
                self.long = true;
            } else if self.bad_new == NONE {
                return;
            } else if self.bads < 4 {
                self.bad[self.bads as usize] = self.bad_new;
                self.bads += 1;
            } else {
                self.long = true;
            }
            self.vars = vars;
            self.drop_types(types);
            self.go_back(mark);
        }
    }

    fn body_of(&mut self, i: usize) {
        self.result_at = Val::Unit;
        self.returns = 0;
        self.top = FIRST - 1;
        self.top_most = FIRST - 1;
        self.vars_most = self.vars;
        self.frame = 0;
        self.frame_most = 0;
        self.calls = false;
        self.this_used = false;
        self.moves = 0;
        self.checked = 0;
        self.locals = 0;
        self.clear_notes();
        let closure = self.fn_taken[i] >= CLOSURE;
        if !closure {
            self.life_end = self.impl_lives;
        }
        self.settle_lives(i);
        self.loops = 0;
        self.loop_base = 0;
        self.label = 0;
        self.pats_used = 1;
        self.rows_used = 0;
        self.cells_used = 0;
        self.alt = 0;
        self.no_struct = false;
        if closure {
            self.in_body = true;
            self.closure_params(i);
        } else {
            self.expect_name();
            self.tps = self.impl_tps;
            self.tp_end = self.tps;
            if self.fn_taken[i] >= MADE {
                let mark = self.mark();
                self.fn_type_params(self.made_first, TPS as u32, KNOWN_NOW);
                self.find_where(0);
                self.reread(&mark);
                self.skip_angles();
            } else if self.tok == Tok::Less {
                self.type_params(self.made_first, TPS as u32);
            }
            self.expect(Tok::LParen);
            self.params_in(i, 0, Tok::RParen);
        }
        self.result_lives(i);
        if self.take(Tok::Arrow) {
            self.read_type();
        }
        if !closure && self.is(N_WHERE) {
            self.until_brace();
        }
        self.in_body = true;
        self.wants(self.result);
        let e = if closure { self.assign_or_expr() } else { self.block() };
        self.give(e);
        self.note(LEAVE, 0, 0, 0);
        self.quiet = true;
        self.land(self.returns);
    }

    fn end_of_fn(&mut self, light: bool) {
        if self.result == NEVER {
            return;
        }
        self.add_number(SP, self.frame_most);
        // Many end alike. Go to the end of one before, if it puts back the same registers and
        // is near.
        let first = if light { VARS + 1 } else { self.vars_most };
        let kind = if self.this_used { 2 } else { 0 } + if self.calls { 1 } else { 0 };
        let to = (self.tail[kind] + first).wrapping_sub(VARS + 1);
        if self.tail[kind] != 0 && first >= self.tail_from[kind] && self.pc + 1 - to <= 2048 && (kind != 0 || first <= VARS) {
            self.jump_back(to);
            return;
        }
        for r in first..VARS + 1 {
            self.emit(PO | r);
        }
        self.tail[kind] = self.pc;
        self.tail_from[kind] = first;
        if self.this_used {
            self.emit(PO | THIS);
        }
        if self.calls {
            self.emit(PO | LINK);
        }
        self.emit(RT);
    }

    // How many arguments it gets in registers: self is not one of them, and the address for its
    // result is.
    pub fn arguments(&self, i: usize) -> u32 {
        let result = self.fn_result[i];
        let wide = !self.one[result as usize] && result != UNIT && result != NEVER;
        self.takes(i) + if wide { 1 } else { 0 } - if self.has_self(i) { 1 } else { 0 }
    }

    // Take the arguments out of the registers they came in. This one is the first, and after the
    // last is `end`.
    pub fn params_in(&mut self, i: usize, first: u32, end: Tok) {
        let all = self.arguments(i);
        let mut n = first;
        let mut from = FIRST;
        // the ones that are patterns, for when all are out of the registers
        let mut patterns = [no_mark(); 3];
        let mut their = [0u32; 3];
        let mut many = 0;
        while end != Tok::End && !self.take(end) {
            let mark = self.mark();
            let mut by_ref = false;
            let mut can_set = false;
            let mut name = N_ANY;
            let mut simple = self.tok == Tok::Mut || self.is(N_SELF) || self.is_simple(end);
            if !simple && end == Tok::RParen && self.tok == Tok::And {
                self.advance();
                if self.tok == Tok::Life || self.tok == Tok::Static {
                    self.advance();
                }
                self.take(Tok::Mut);
                simple = self.is(N_SELF);
                self.reread(&mark);
            }
            if simple {
                by_ref = self.take(Tok::And);
                if self.tok == Tok::Life || self.tok == Tok::Static {
                    self.advance();
                }
                can_set = self.take(Tok::Mut);
                name = if self.take_name(N_SELF) { N_SELF } else { self.new_name() };
            } else {
                if many == 3 {
                    self.fail(Why::TooMany);
                }
                patterns[many] = mark;
                their[many] = self.locals;
                many += 1;
                if end == Tok::Or { self.skip_parameter() } else { self.skip_pattern() }
            }
            if self.take(Tok::Colon) {
                self.read_type();
            }
            let ty = self.param_ty[(self.fn_first[i] + n) as usize];
            let mut place = Val::Unit;
            let mut pointer = Val::Unit;
            n += 1;
            if name == N_SELF {
                // it is in THIS, and stays there unless the fn may change it
                place = if self.one[ty as usize] { Val::Var(THIS) } else { Val::At(THIS, 0) };
                if can_set && !by_ref {
                    if self.one[ty as usize] {
                        place = self.new_home(name, ty);
                        self.put_argument(THIS, place);
                    } else {
                        place = self.new_place(ty);
                        self.copy_words(place, Val::At(THIS, 0), self.size[ty as usize]);
                    }
                }
                self.declare(name, ty, place, can_set && !by_ref, 0);
                self.param_lives(i, n - 1);
                self.take(Tok::Comma);
                continue;
            }
            from += 1;
            let from = from - 1;
            if self.one[ty as usize] {
                // the last arguments came in the registers that are for variables
                place = if all > ARGS { self.new_local(1) } else { self.new_home(name, ty) };
                self.put_argument(from, place);
            } else {
                // it can stay where it is, if there is a register for its address
                if !can_set && all <= ARGS {
                    pointer = self.new_home(0, U32);
                    self.put_argument(from, pointer);
                }
                if let Val::Var(r) = pointer {
                    self.declare(name, ty, Val::At(r, 0), false, 0);
                    self.param_lives(i, n - 1);
                    self.check_names(0);
                    self.take(Tok::Comma);
                    continue;
                }
                place = self.new_place(ty);
                self.copy_words(place, Val::At(from, 0), self.size[ty as usize]);
            }
            self.declare(name, ty, place, can_set && !by_ref, 0);
            self.param_lives(i, n - 1);
            self.check_names(0);
            self.take(Tok::Comma);
        }
        if from - FIRST != all {
            self.result_at = if all > ARGS { self.new_local(1) } else { self.new_home(0, U32) };
            self.put_argument(from, self.result_at);
        }
        let mark = self.mark();
        for k in 0..many {
            self.take_apart(&patterns[k], their[k] as usize, 0);
            if end == Tok::RParen && self.tok != Tok::Colon {
                self.fail(Why::Expected);
            }
        }
        self.reread(&mark);
    }

    // Is a parameter only a name?
    pub fn is_simple(&mut self, end: Tok) -> bool {
        let mark = self.mark();
        let simple = self.is_any() || self.is_new_name() && { self.advance(); self.tok == Tok::Colon || self.tok == Tok::Comma || self.tok == end };
        self.reread(&mark);
        simple
    }

    // A parameter that is a pattern, which is at `mark`: variable `i` has its value. The names of
    // the variables from `first` on have to be different.
    pub fn take_apart(&mut self, mark: &Mark, i: usize, first: u32) {
        let top = self.top;
        self.reread(mark);
        let mut e = plain(self.local_val[i], self.real(self.local_ty[i]));
        e.owner = Owner::Fresh;
        e.from = self.mention(i, self.at);
        let s = self.matched(e);
        self.pat_first = first;
        let no = self.one_pattern(&s);
        if self.tok != Tok::Colon && self.tok != Tok::Comma && self.tok != Tok::Or {
            self.fail(Why::Expected);
        }
        if !self.always(e.ty) {
            self.fail(Why::Missing);
        }
        self.land(no);
        self.top = top;
    }

    fn put_argument(&mut self, from: u32, place: Val) {
        if let Val::Var(r) = place {
            // The first argument to the first register for variables, and so on: that is done
            // where the fn starts, which is written after it.
            if r + from == VARS + FIRST && r > LAST && self.moves == from - FIRST {
                self.moves += 1;
                return;
            }
            self.emit_bc(MV, r, from);
        } else {
            self.put(from, place);
        }
    }

    // The letters of a name, as a string.
    fn write_name(&mut self, name: u32) {
        let n = name as usize;
        let start = self.pc;
        self.emit(0);
        if n == 0 {
            return;
        }
        self.choose(self.name_member[n] >> 12);
        let mut at = self.name_at[n];
        while is_letter(text(at)) || is_digit(text(at)) {
            self.emit(text(at));
            at += 1;
        }
        store(OUT + start, self.pc - start - 1);
    }

    // What comes after a fn: the strings in it, and numbers that it has references to.
    fn write_strings(&mut self) {
        let mark = self.mark();
        let this_file = self.file;
        for i in self.const_strings as usize..self.strings as usize {
            let mut k = i;
            let place = ORIGIN + self.pc;
            if self.string_file[i] == CONST {
                // it may be there by now
                k = self.string_at[i] as usize;
                if self.string_use[k] != 0 {
                    store(OUT + self.string_use[i], self.string_use[k]);
                    continue;
                }
                self.string_use[k] = place;
            }
            store(OUT + self.string_use[i], place);
            let file = self.string_file[k];
            if file == NAME {
                self.write_name(self.string_at[k]);
            } else if file == WORD {
                self.emit(self.string_at[k]);
            } else if file & ITEMS != 0 {
                let want = self.want_at;
                self.go_to(file - ITEMS, self.string_at[k]);
                let types = self.types;
                let locals = self.locals;
                self.locals = 0;
                let is = self.items(NONE, true);
                self.locals = locals;
                if is == UNIT {
                    self.fail(Why::NotConst);
                }
                self.types = types;
                self.come_back(&mark, this_file);
                self.want_at = want;
            } else {
                let start = self.pc;
                let piece = file & PIECE != 0;
                self.emit(0);
                self.choose(file & 15);
                self.next = self.string_at[k];
                let mut c = self.string_char();
                while c != 4294967295 {
                    if piece && (c == 123 || c == 125) {
                        // two of them are one
                        if text(self.next) != c {
                            break;
                        }
                        self.next += 1;
                    }
                    self.emit_utf8(c);
                    c = self.string_char();
                }
                store(OUT + start, self.pc - start - 1);
            }
        }
        self.choose(self.file);
        self.reread(&mark);
    }
}
