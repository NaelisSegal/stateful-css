// Consts, structs, enums, traits and functions: the first time, note what there is, and the
// second time, write the code.
use super::*;

impl Compiler {
    // The words before the first fn start main, and are where a panic and halt() go. Alone, that
    // is the end. A program at another place was called, so it goes back, with 1 in R4 if it
    // panicked. Gives the word that wants the address of main.
    fn way_in(&mut self) -> u16 {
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
        for r in LAST + 1..VARS + 1 {
            self.emit(PO | r);
        }
        self.emit(PO | LINK);
        self.emit(RT);
        let mut r = VARS;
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

    pub fn halt_at(&self) -> u16 {
        2
    }

    pub fn panic_at(&self) -> u16 {
        3
    }

    pub fn compile(&mut self) {
        // the first file says which others there are
        let mut file = 0;
        while file < self.files {
            self.open_file(file);
            self.note_items();
            file += 1;
        }
        if self.library {
            self.read_library();
        }
        self.check_types();
        self.noted = true;
        if self.main as usize >= FNS {
            self.fail(Why::NoMain);
        }
        self.fn_taken[self.fns as usize] = self.taken;
        self.const_strings = self.strings;
        let main = self.way_in();
        let mut f = 0;
        for file in 0..self.files {
            self.open_file(file);
            f = self.write_items(f);
        }
        self.write_copier();
        store(OUT + main, ORIGIN + self.fn_place[self.main as usize]);
        for i in 0..self.fixes {
            let at = OUT + self.fix[i as usize];
            store(at, load(at) + ORIGIN + self.pc);
        }
        store(REPORT, 0);
        store(REPORT + 3, self.pc);
        store(REPORT + 4, self.data_most);
        // after the code, where each fn is
        if self.pc < MOST - FNS as u16 {
            for f in 0..self.fns {
                store(OUT + self.pc + f, ORIGIN + self.fn_place[f as usize]);
            }
        }
    }

    // What `use os::*` brings in was compiled before. A text file has a line for each function:
    // what it is called with, and its address. A fn of the program's own goes before it.
    fn read_library(&mut self) {
        self.open_file(LIBRARY);
        while self.tok != Tok::End {
            self.expect(Tok::Fn);
            let name = self.num as usize;
            self.note_fn(UNIT);
            self.expect(Tok::Assign);
            let f = self.fns - 1;
            self.fn_place[f as usize] = self.num - ORIGIN;
            self.fn_ready[f as usize] = true;
            if self.global[name] == Global::Nothing {
                self.global[name] = Global::Fn;
                self.global_val[name] = f;
            }
            self.expect(Tok::Num);
            self.expect(Tok::Semi);
        }
    }

    // ---- what there is ----

    fn note_items(&mut self) {
        while self.tok != Tok::End {
            let tok = self.tok;
            let at = self.at;
            self.advance();
            match tok {
                Tok::Hash => self.attribute(),
                Tok::Pub => {}
                Tok::Use => {
                    if self.is(N_MACHINE) {
                        self.machine |= 2;
                    } else if self.is(N_OS) {
                        if self.machine & 4 == 0 {
                            if LIBRARY == 0 {
                                self.fail(Why::Unknown);
                            }
                            self.library = true;
                        }
                        self.machine |= 3;
                    }
                    self.skip_to(Tok::Semi);
                }
                Tok::Mod => {
                    let name = self.expect_name();
                    self.expect(Tok::Semi);
                    if name == N_MACHINE {
                        self.machine |= 1;
                    } else {
                        if name == N_OS {
                            self.machine |= 4;
                        }
                        if self.file != 0 || LIBRARY != 0 {
                            self.fail(Why::NotYet);
                        }
                        self.files += 1;
                    }
                }
                Tok::Const => self.note_const(),
                Tok::Struct => self.struct_item(),
                Tok::Enum => self.enum_item(),
                Tok::Trait => self.trait_item(),
                Tok::Impl => self.impl_item(),
                Tok::Fn => {
                    let name = self.num;
                    self.note_fn(UNIT);
                    if self.global[name as usize] != Global::Nothing {
                        self.fail(Why::Twice);
                    }
                    self.global[name as usize] = Global::Fn;
                    self.global_val[name as usize] = self.fns - 1;
                    if name == N_MAIN {
                        let f = self.fns as usize - 1;
                        if self.fn_params[f] != 0 || self.fn_result[f] != UNIT {
                            self.fail(Why::NotYet);
                        }
                        self.main = f as u16;
                    }
                    self.skip_braces();
                }
                _ => self.fail_at(Why::Item, at),
            }
        }
    }

    // After the #. Only derive means anything here.
    fn attribute(&mut self) {
        self.take(Tok::Not);
        self.expect(Tok::LBracket);
        if self.take_name(N_DERIVE) {
            self.derives = 0;
            self.expect(Tok::LParen);
            while !self.take(Tok::RParen) {
                match self.num {
                    N_COPY_TRAIT => self.derives |= 1,
                    N_PARTIAL_EQ => self.derives |= 2,
                    N_CLONE => {}
                    _ => self.fail(Why::NotYet),
                }
                self.expect_name();
                self.take(Tok::Comma);
            }
        }
        self.skip_to(Tok::RBracket);
    }

    fn skip_to(&mut self, tok: Tok) {
        while !self.take(tok) {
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
        if self.global[name] != Global::Nothing {
            self.fail(Why::Twice);
        }
        self.expect(Tok::Colon);
        let ty = self.read_type();
        self.expect(Tok::Assign);
        if ty == STR && self.tok == Tok::Str {
            self.global_val[name] = self.strings;
            self.string_at[self.strings as usize] = self.num;
            self.string_file[self.strings as usize] = self.file;
            self.strings += 1;
            if self.strings as usize >= STRINGS {
                self.fail(Why::TooMany);
            }
            self.advance();
        } else {
            let e = self.expr();
            self.check_value(e, ty);
            self.global_val[name] = self.const_value(e);
        }
        self.expect(Tok::Semi);
        self.global[name] = Global::Const;
        self.global_ty[name] = ty;
    }

    // A number known now, for the length of an array.
    pub fn const_word(&mut self) -> u16 {
        let e = self.expr();
        self.check_value(e, USIZE);
        self.const_value(e)
    }

    pub fn const_value(&mut self, e: Expr) -> u16 {
        match e.val {
            Val::Const(n) => n,
            _ => self.fail(Why::NotConst),
        }
    }

    // `trait A { fn f(&self) -> T; }`
    fn trait_item(&mut self) {
        let name = self.expect_name();
        if self.global[name as usize] != Global::Nothing || name <= N_LAST {
            self.fail(Why::Twice);
        }
        self.global[name as usize] = Global::Trait;
        self.global_val[name as usize] = self.fns;
        self.this = SELF;
        self.expect(Tok::LBrace);
        while !self.take(Tok::RBrace) {
            self.expect(Tok::Fn);
            self.note_fn(UNIT);
            self.expect(Tok::Semi);
        }
        self.global_ty[name as usize] = self.fns;
        self.this = UNIT;
    }

    // `impl A {`, or `impl Trait for A {`
    fn impl_item(&mut self) {
        let name = self.num;
        let mut from = 0;
        let mut to = 0;
        if self.tok == Tok::Name && self.global[name as usize] == Global::Trait {
            self.advance();
            self.expect(Tok::For);
            from = self.global_val[name as usize];
            to = self.global_ty[name as usize];
        }
        let is_trait = to != 0;
        let ty = self.read_type();
        if !is_trait && self.shape[ty as usize] == Shape::Word || ty == UNIT || self.is_ref(ty) {
            self.fail(Why::NotYet);
        }
        self.this = ty;
        let first = self.fns;
        self.expect(Tok::LBrace);
        while !self.take(Tok::RBrace) {
            self.take(Tok::Pub);
            self.expect(Tok::Fn);
            let at = self.at;
            let name = self.num;
            self.note_fn(ty);
            self.add_member(ty, name, Member::Method, self.fns - 1);
            if is_trait && !self.in_trait(self.fns - 1, from, to, ty) {
                self.fail_at(Why::Mismatch, at);
            }
            self.skip_braces();
        }
        if is_trait && self.fns - first != to - from {
            self.fail(Why::Missing);
        }
        self.this = UNIT;
    }

    // Is this fn of an impl like the one with its name in the trait?
    fn in_trait(&self, f: u16, from: u16, to: u16, this: u16) -> bool {
        for t in from..to {
            if self.fn_name[t as usize] == self.fn_name[f as usize] {
                let f = f as usize;
                let t = t as usize;
                if self.fn_params[f] != self.fn_params[t] || self.fn_self[f] != self.fn_self[t]
                    || !self.like(self.fn_result[t], self.fn_result[f], this) {
                    return false;
                }
                for i in 0..self.fn_params[f] {
                    let a = self.param_ty[(self.fn_first[t] + i) as usize];
                    let b = self.param_ty[(self.fn_first[f] + i) as usize];
                    if !self.like(a, b, this) {
                        return false;
                    }
                }
                return true;
            }
        }
        false
    }

    // The same type, where Self in the trait is the type of the impl.
    fn like(&self, a: u16, b: u16, this: u16) -> bool {
        if a == SELF {
            return b == this;
        }
        a == b || self.shape[a as usize] == self.shape[b as usize] && (self.is_ref(a) || self.is_array(a))
            && self.count[a as usize] == self.count[b as usize]
            && self.like(self.inner[a as usize], self.inner[b as usize], this)
    }

    // A fn's name, parameters and result. `of` is the type of its impl.
    fn note_fn(&mut self, of: u16) {
        let f = self.fns as usize;
        if f + 1 >= FNS {
            self.fail(Why::TooMany);
        }
        self.fns += 1;
        let name = self.expect_name();
        if name < N_MAIN && of == UNIT {
            self.fail(Why::Expected);
        }
        self.fn_name[f] = name;
        self.fn_first[f] = self.params;
        self.fn_taken[f] = self.taken;
        self.expect(Tok::LParen);
        if self.this != UNIT {
            self.self_param(f);
        }
        while self.tok != Tok::RParen {
            self.take(Tok::Mut);
            self.expect_name();
            self.expect(Tok::Colon);
            let ty = self.read_type();
            if ty == UNIT || ty == NEVER {
                self.fail(Why::NotYet);
            }
            self.add_param(ty);
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen);
        self.fn_params[f] = self.params - self.fn_first[f];
        let mut ty = UNIT;
        if self.take(Tok::Arrow) {
            ty = self.read_type();
        }
        self.fn_result[f] = ty;
        // the last register for arguments is the last one for values and variables
        let wide = if self.one[ty as usize] { 0 } else { 1 };
        if self.fn_params[f] + wide > VARS - FIRST + 1 {
            self.fail(Why::TooMany);
        }
    }

    fn add_param(&mut self, ty: u16) {
        if self.params as usize >= PARAMS {
            self.fail(Why::TooMany);
        }
        self.param_ty[self.params as usize] = ty;
        self.params += 1;
    }

    // `self`, `&self` or `&mut self`
    fn self_param(&mut self, f: usize) {
        let mark = self.mark();
        let by_ref = self.take(Tok::And);
        let change = self.take(Tok::Mut);
        if !self.take_name(N_SELF) {
            self.reread(&mark);
            return;
        }
        let mut ty = self.this;
        if by_ref {
            ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, ty, 0);
        }
        self.add_param(ty);
        self.fn_self[f] = true;
        self.take(Tok::Comma);
    }

    // ---- the code ----

    // `first` is the number of the next fn. Gives the one after the last.
    fn write_items(&mut self, first: u16) -> u16 {
        let mut f = first;
        while self.tok != Tok::End {
            let tok = self.tok;
            self.advance();
            match tok {
                Tok::Fn => {
                    self.write_fn(f);
                    f += 1;
                }
                Tok::Trait => {
                    f = self.global_ty[self.num as usize];
                    self.skip_past_braces();
                }
                Tok::Struct | Tok::Enum => self.skip_past_braces(),
                Tok::Const => {
                    // a type like [u16; 4] has a ; too
                    self.skip_to(Tok::Assign);
                    self.skip_to(Tok::Semi);
                }
                Tok::Hash => self.skip_to(Tok::RBracket),
                Tok::Use | Tok::Mod => self.skip_to(Tok::Semi),
                Tok::Impl => {
                    if self.global[self.num as usize] == Global::Trait {
                        self.skip_to(Tok::For);
                    }
                    self.this = self.read_type();
                    self.expect(Tok::LBrace);
                    while !self.take(Tok::RBrace) {
                        self.take(Tok::Pub);
                        self.expect(Tok::Fn);
                        self.write_fn(f);
                        f += 1;
                    }
                    self.this = UNIT;
                }
                _ => {}
            }
        }
        f
    }

    // There are no braces inside these.
    fn skip_past_braces(&mut self) {
        self.skip_to(Tok::RBrace);
    }

    fn write_fn(&mut self, f: u16) {
        let i = f as usize;
        let types = self.types;
        self.f = f;
        self.in_main = f == self.main;
        self.result = self.fn_result[i];
        self.strings = self.const_strings;
        self.last = LAST;
        self.vars = VARS + 1;
        let start = self.here();
        let mark = self.mark();
        self.body_of(i);
        // If it calls nothing, and has few variables, do it again with its variables in the
        // registers for values that it has no use for. Then it has none to save.
        let vars = VARS + 1 - self.vars_most;
        let light = !self.calls && vars != 0 && vars <= LAST - self.top_most && self.arguments(i) < ARGS - 1;
        if light {
            self.check_open(types);
            self.types = types;
            self.returns = 0;
            self.last = self.top_most;
            self.vars = LAST + 1;
            self.go_back(&mark);
            self.body_of(i);
            if self.calls {
                self.fail(Why::TooDeep);
            }
        }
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
            let mut r = if light { 0 } else { VARS };
            while r >= self.vars_most {
                self.emit(PU | r);
                r -= 1;
            }
            if self.frame_most != 0 {
                self.emit_a(AI, SP, 256 - self.frame_most);
            }
            self.jump_back(start);
        }
        self.fn_place[i] = place;
        self.fn_ready[i] = true;
        self.point(self.fn_calls[i], place);
        self.check_open(types);
        self.types = types;
    }

    // The parameters and the body.
    fn body_of(&mut self, i: usize) {
        self.result_at = Val::Unit;
        self.returns = 0;
        self.top = FIRST - 1;
        self.top_most = FIRST - 1;
        self.vars_most = self.vars;
        self.frame = 0;
        self.frame_most = 0;
        self.calls = false;
        self.locals = 0;
        self.in_loop = false;
        self.no_struct = false;
        self.expect_name();
        self.expect(Tok::LParen);
        self.params_in(i);
        if self.take(Tok::Arrow) {
            self.read_type();
        }
        let e = self.block();
        self.give(e);
        self.land(self.returns);
    }

    fn end_of_fn(&mut self, light: bool) {
        if self.result == NEVER {
            return;
        }
        self.add_number(SP, self.frame_most);
        if !light {
            for r in self.vars_most..VARS + 1 {
                self.emit(PO | r);
            }
        }
        if self.calls {
            self.emit(PO | LINK);
        }
        self.emit(RT);
    }

    // How many arguments it gets, with the address for its result.
    fn arguments(&self, i: usize) -> u16 {
        let result = self.fn_result[i];
        let wide = !self.one[result as usize] && result != UNIT && result != NEVER;
        self.fn_params[i] + if wide { 1 } else { 0 }
    }

    // Take the arguments out of the registers they came in.
    fn params_in(&mut self, i: usize) {
        let all = self.arguments(i);
        let wide = all != self.fn_params[i];
        let mut n = 0;
        while !self.take(Tok::RParen) {
            let by_ref = self.take(Tok::And);
            let can_set = self.take(Tok::Mut);
            let name = self.expect_name();
            if self.take(Tok::Colon) {
                self.read_type();
            }
            let ty = self.param_ty[(self.fn_first[i] + n) as usize];
            let from = FIRST + n;
            let mut place = Val::Unit;
            let mut pointer = Val::Unit;
            if self.one[ty as usize] {
                // the last arguments came in the registers that are for variables
                place = if all > ARGS { self.new_local(1) } else { self.new_home(name, ty) };
                self.put_argument(from, place);
            } else {
                // it can stay where it is, if there is a register for its address
                if !can_set && all <= ARGS {
                    pointer = self.new_home(0, U16);
                    self.put_argument(from, pointer);
                }
                if let Val::Var(r) = pointer {
                    self.declare(name, ty, Val::At(r, 0), false);
                    n += 1;
                    self.take(Tok::Comma);
                    continue;
                }
                place = self.new_place(ty);
                self.copy_words(place, Val::At(from, 0), self.size[ty as usize]);
            }
            self.declare(name, ty, place, can_set && !by_ref);
            n += 1;
            self.take(Tok::Comma);
        }
        if wide {
            self.result_at = if all > ARGS { self.new_local(1) } else { self.new_home(0, U16) };
            self.put_argument(FIRST + n, self.result_at);
        }
    }

    fn put_argument(&mut self, from: u16, place: Val) {
        if let Val::Var(r) = place {
            self.emit_bc(MV, r, from);
        } else {
            self.put(from, place);
        }
    }

    fn write_strings(&mut self) {
        let mark = self.mark();
        for i in self.const_strings as usize..self.strings as usize {
            store(OUT + self.string_use[i], ORIGIN + self.pc);
            let start = self.pc;
            self.emit(0);
            self.choose(self.string_file[i]);
            self.next = self.string_at[i];
            let mut c = self.string_char();
            while c != 65535 {
                self.emit(c);
                c = self.string_char();
            }
            store(OUT + start, self.pc - start - 1);
        }
        self.choose(self.file);
        self.reread(&mark);
    }
}
