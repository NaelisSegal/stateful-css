// Blocks, statements, if, match and loops.
use super::*;
use code::*;
use borrow::*;
use expr::*;

// What `loop_kind` can be.
const LOOP: u32 = 0;
pub const WHILE: u32 = 1; // or for: a break in it has no value
const BLOCK: u32 = 2; // only a break with its label leaves it

// For `+=` this is `+`, for `=` it is `=`, and for anything else it is the end.
pub fn set_operator(tok: Tok) -> Tok {
    match tok {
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

// A for loop: its variable, or the pattern for it.
pub struct Loop {
    pub label: u32,
    pub name: u32,
    pub can_set: bool,
    pub simple: bool,
    pub pattern: Mark,
    pub before: Mark, // where it starts
}

impl Compiler {
    pub fn flow(&mut self) -> Expr {
        let want = self.wanted();
        self.longer = self.at == self.extend_at;
        let mut label = 0;
        if self.tok == Tok::Life {
            label = self.num;
            self.advance();
            self.expect(Tok::Colon);
        }
        let tok = self.tok;
        if label != 0 && tok == Tok::LBrace {
            return self.labelled_block(label, want);
        }
        self.advance();
        match tok {
            Tok::While => self.while_expr(label),
            Tok::Loop => self.loop_expr(label, want),
            Tok::For => self.for_expr(label),
            Tok::If => if label == 0 { self.if_expr(want) } else { self.fail(Why::Expected) },
            Tok::Match => if label == 0 { self.match_expr(want) } else { self.fail(Why::Expected) },
            _ => self.fail(Why::Expected),
        }
    }

    // ---- values that leave a block ----

    // A block, or a side of an if or match, is over. Put its value where all of them put theirs:
    // in the next register, or in the first free place of the frame as it was before.
    fn settle_value(&mut self, e: Expr, before: &Mark) -> Expr {
        // which number it is isn't known any more after this, so it is checked now
        let ty = self.open_value(e);
        let ty = self.real(ty);
        if self.size[ty as usize] == 0 && !self.is_array(ty) {
            self.drop_value(e);
            return plain(Val::Unit, ty);
        }
        let from = self.as_value(e);
        if self.one[ty as usize] {
            let r = self.to_reg(e);
            let mut value = plain(Val::Reg(r), ty);
            value.from = from;
            return value;
        }
        self.frame = before.frame;
        self.data = before.data;
        let mut value = plain(self.new_place(ty), ty);
        if e.owner != Owner::Fresh || !same_place(e.val, value.val) {
            self.move_words(value.val, e.val, self.size[ty as usize]);
        }
        value.from = from;
        value.owner = Owner::Fresh;
        value.can_set = true;
        value
    }

    // After all the sides: the value that each of them left, which has these lives.
    fn joined(&mut self, ty: u32, before: &Mark, lives: (u32, u32)) -> Expr {
        let ty = self.real(ty);
        self.top = before.top;
        if self.size[ty as usize] == 0 && !self.is_array(ty) {
            return plain(Val::Unit, ty);
        }
        let from = self.carry(lives);
        if self.one[ty as usize] {
            let mut value = plain(Val::Reg(self.new_reg()), ty);
            value.from = from;
            return value;
        }
        self.frame = before.frame;
        self.data = before.data;
        let place = self.new_place(ty);
        let mut value = self.temporary(place, ty);
        value.from = from;
        value
    }

    // ---- blocks and statements ----

    // What is wanted of the expression that starts here, if anything is.
    fn wanted(&self) -> u32 {
        if self.at == self.want_at { self.want } else { NONE }
    }

    pub fn block(&mut self) -> Expr {
        let want = self.wanted();
        let longer = self.at == self.extend_at;
        self.expect(Tok::LBrace);
        let before = self.mark();
        self.deep += 1;
        let no_struct = self.no_struct;
        self.no_struct = false;
        let locals = self.locals;
        let vars = self.vars;
        let mut ended = false;
        let mut value = plain(Val::Unit, UNIT);
        while !self.take(Tok::RBrace) {
            let start = self.homes;
            if self.take(Tok::Let) {
                if self.let_statement() {
                    ended = true;
                }
            } else if !self.take(Tok::Semi) {
                self.wants(want);
                if longer {
                    self.extend_at = self.at;
                }
                let e = self.statement();
                if e.ty == NEVER {
                    ended = true;
                }
                if self.tok == Tok::RBrace {
                    // what it made is there until the end of the statement that this block is in
                    for h in start..self.homes {
                        if self.home_is[h as usize] == TEMP && self.home_deep[h as usize] == self.deep {
                            self.home_deep[h as usize] = self.deep - 1;
                        }
                    }
                    let e = self.at_end(e, want);
                    value = if let Val::Const(_) = e.val { plain(e.val, e.ty) } else { self.settle_value(e, &before) };
                    self.advance();
                    break;
                }
                self.drop_value(e);
            }
            self.top = before.top;
        }
        self.leave(locals, vars, before.homes);
        self.forget(before.pc);
        self.no_struct = no_struct;
        if self.one[value.ty as usize] && !self.has_ref[value.ty as usize] || value.ty == UNIT || value.ty == NEVER {
            self.frame = before.frame;
            self.data = before.data;
        }
        if ended && value.ty == UNIT {
            value.ty = NEVER;
        }
        value
    }

    // The variables of a block are gone.
    pub fn leave(&mut self, locals: u32, vars: u32, homes: u32) {
        self.locals = locals;
        self.vars = vars;
        self.gone(homes, self.deep);
        self.deep -= 1;
    }

    fn gone(&mut self, homes: u32, deep: u32) {
        if self.homes > homes {
            self.note(ENDS, homes, deep, 0);
        }
    }

    // Returns true if what comes after it is not reached.
    fn let_statement(&mut self) -> bool {
        if !self.is_variable() {
            return self.let_pattern();
        }
        let homes = self.homes;
        let can_set = self.take(Tok::Mut);
        let name = if can_set { self.expect_name() } else { self.new_name() };
        let mut ty = NEVER;
        let typed = self.take(Tok::Colon);
        let mut said = (0, 0);
        if typed {
            ty = self.read_type();
            said = (self.life_outer, self.life_inner);
        }
        if self.tok == Tok::Semi {
            // it gets its value further on
            if !typed {
                ty = self.unknown(0);
            }
            if name == N_ANY || ty == UNIT || ty == NEVER {
                self.fail(Why::NotYet);
            }
            self.advance();
            ty = self.real(ty);
            let home = self.new_home(name, ty);
            self.declare(name, ty, home, can_set, if can_set { 0 } else { LATE });
            let h = self.homes as usize - 1;
            self.home_guess[h] = !typed;
            self.note(BEGINS, self.home_path[h], 0, 0);
            self.said_lives(said.0, said.1);
            return false;
        }
        let start = self.at;
        self.expect(Tok::Assign);
        let frame = self.frame;
        let data = self.data;
        if typed {
            self.wants(ty);
        }
        self.guess = false;
        let mut e = self.let_value();
        let guess = self.guess;
        if self.tok == Tok::Else {
            self.else_after();
            // a name always matches
            let on = self.jump_on(0);
            let other = self.block();
            if other.ty != NEVER {
                self.fail(Why::Mismatch);
            }
            self.land(on);
        }
        self.expect(Tok::Semi);
        if typed {
            e = self.suit(e, ty);
            e = self.lend_again(e, ty, false);
        } else {
            let end = self.at;
            self.at = start;
            ty = self.open_value(e);
            ty = self.real(ty);
            self.at = end;
        }
        if name == N_ANY {
            // a value that is somewhere stays there
            self.unread(e);
            self.drop_value(e);
            self.temps_end(homes);
            return e.ty == NEVER;
        }
        if e.ty == NEVER || ty == UNIT {
            self.drop_value(e);
            self.declare(name, ty, Val::Unit, can_set, 0);
            return e.ty == NEVER;
        }
        self.used_up(e);
        if !self.one[ty as usize] {
            let mut place = e.val;
            if e.owner != Owner::Fresh {
                place = self.new_place(ty);
                self.set(place, e);
            }
            self.let_done(name, ty, place, can_set, e, said, homes);
            self.home_guess[self.homes as usize - 1] = guess;
            return false;
        }
        if !can_set && !self.is_caught(name) {
            // a number, or a variable that doesn't change either: it is one more name for it
            let same = if let Val::Const(_) = e.val { true } else { e.owner == Owner::Steady && e.in_var() };
            if same {
                self.let_done(name, ty, e.val, false, e, said, homes);
                self.home_guess[self.homes as usize - 1] = guess;
                return false;
            }
        }
        // what a reference points to may have been made in this statement
        if !self.has_ref[ty as usize] {
            self.frame = frame;
            self.data = data;
        }
        let home = self.new_home(name, ty);
        self.set(home, e);
        self.let_done(name, ty, home, can_set, e, said, homes);
        self.home_guess[self.homes as usize - 1] = guess;
        false
    }

    // The new variable has this value. Its type named the lives in `said`.
    fn let_done(&mut self, name: u32, ty: u32, val: Val, can_set: bool, e: Expr, said: (u32, u32), homes: u32) {
        self.declare(name, ty, val, can_set, 0);
        self.first_value(e);
        self.said_lives(said.0, said.1);
        self.temps_end(homes);
    }

    // What comes after the = of a let. What is borrowed at its start stays for as long as the
    // variable does.
    fn let_value(&mut self) -> Expr {
        let at = self.extend_at;
        let deep = self.let_deep;
        self.extend_at = self.at;
        self.let_deep = self.deep;
        let e = self.expr();
        self.extend_at = at;
        self.let_deep = deep;
        e
    }

    // After `let`: is this only a name, or is it a pattern?
    fn is_variable(&mut self) -> bool {
        if self.tok == Tok::Mut || self.tok != Tok::Name {
            return self.tok == Tok::Mut;
        }
        let mark = self.mark();
        self.advance();
        let simple = self.tok == Tok::Colon || self.tok == Tok::Assign || self.tok == Tok::Semi;
        self.reread(&mark);
        simple && (self.is_any() || self.is_new_name())
    }

    // `let (a, b) = e;`, or `let Some(a) = e else { return };`
    fn let_pattern(&mut self) -> bool {
        let mark = self.mark();
        self.skip_pattern();
        let homes = self.homes;
        let typed = self.take(Tok::Colon);
        let mut ty = UNIT;
        if typed {
            ty = self.read_type();
            if (self.life_outer | self.life_inner) & 0xFD != 0 {
                self.fail(Why::NotYet);
            }
        }
        self.expect(Tok::Assign);
        if typed {
            self.wants(ty);
        }
        let mut e = self.let_value();
        if typed {
            e = self.suit(e, ty);
        }
        if e.ty == NEVER {
            self.fail(Why::NotYet);
        }
        let s = self.matched(e);
        let end = self.mark();
        self.reread(&mark);
        let pats = self.pats_now();
        let first = self.locals;
        self.single = true;
        let no = self.pattern(&s);
        if self.tok != Tok::Colon && self.tok != Tok::Assign {
            self.fail(Why::Expected);
        }
        let all = self.always(s.whole.ty);
        self.pats_back(pats);
        self.reread(&end);
        if self.tok == Tok::Else {
            self.else_after();
            // the names mean nothing there
            for i in first..self.locals {
                self.local_name[i as usize] += HIDDEN;
            }
            let on = self.jump_on(0);
            self.land(no);
            let e = self.block();
            if e.ty != NEVER {
                self.fail(Why::Mismatch);
            }
            self.land(on);
            for i in first..self.locals {
                self.local_name[i as usize] -= HIDDEN;
            }
        } else if !all {
            self.fail(Why::Missing);
        } else if no != 0 {
            self.drop_jumps(no);
        }
        self.expect(Tok::Semi);
        self.temps_end(homes);
        false
    }

    // The else of a let. Rust doesn't allow one after a }.
    fn else_after(&mut self) {
        let mut at = self.at - 1;
        while text(at) == 32 || text(at) == 10 {
            at -= 1;
        }
        if text(at) == 125 {
            self.fail(Why::Expected);
        }
        self.advance();
    }

    // These jumps are never taken.
    fn drop_jumps(&mut self, no: u32) {
        self.quiet = true;
        self.land(no);
        self.quiet = false;
    }

    // Up to and with its ; if it has one.
    fn statement(&mut self) -> Expr {
        let frame = self.frame;
        let data = self.data;
        let homes = self.homes;
        let e = match self.tok {
            Tok::If | Tok::Match | Tok::While | Tok::Loop | Tok::For | Tok::LBrace | Tok::Life => {
                let e = if self.tok == Tok::LBrace { self.block() } else { self.flow() };
                if self.tok == Tok::RBrace {
                    return e;
                }
                if self.tok != Tok::Semi {
                    self.check_value(e, UNIT);
                    self.shorten(homes);
                    self.temps_end(homes);
                    return e;
                }
                e
            }
            _ => self.assign_or_expr(),
        };
        if self.tok == Tok::RBrace {
            return e;
        }
        self.expect(Tok::Semi);
        self.drop_value(e);
        self.used_up(e);
        self.shorten(homes);
        self.temps_end(homes);
        self.frame = frame;
        self.data = data;
        plain(Val::Unit, if e.ty == NEVER { NEVER } else { UNIT })
    }

    pub fn assign_or_expr(&mut self) -> Expr {
        let start = self.mark();
        let writes = self.writes + self.var_writes;
        let mut place = self.expr();
        let op = set_operator(self.tok);
        if op == Tok::End {
            return place;
        }
        if !place.can_set || place.owner == Owner::Fresh {
            self.fail(Why::NotMut);
        }
        self.advance();
        let own = if op == Tok::Assign { 0 } else { self.own_op(place, op, true) };
        if own != 0 {
            let e = self.by_method(place, own, start.top, 1);
            self.top = start.top;
            return e;
        }
        let right = self.mark();
        let mut top = self.top;
        if op == Tok::Assign {
            self.unread(place);
            self.wants(place.ty);
        }
        let moves = self.gives_up;
        self.gives_up |= self.is_guess(place.from);
        let mut e = self.expr();
        if self.pc != start.pc && right.pc != start.pc && self.writes + self.var_writes != writes {
            // Rust works out the value first and the place after it. Here the place took some
            // code and one of them changed something, so the order matters. Do it again.
            self.go_back(&start);
            self.reread(&right);
            e = self.expr();
            if self.one[e.ty as usize] {
                e = self.hold(e);
            } else if e.ty != NEVER && e.owner != Owner::Fresh {
                self.fail(Why::NotYet);
            }
            top = self.top;
            let end = self.mark();
            self.reread(&start);
            place = self.expr();
            if op == Tok::Assign {
                self.unread(place);
            }
            if self.top > top {
                top = self.top;
            }
            self.reread(&end);
        }
        if e.ty == NEVER {
            return e;
        }
        if op == Tok::Assign {
            let e = self.suit(e, place.ty);
            let e = self.lend_again(e, place.ty, false);
            self.gives_up = moves;
            self.set(place.val, e);
            self.wrote(place, e);
        } else {
            self.gives_up = moves;
            let e = self.through(e);
            self.change(op, place, e, top);
            self.wrote(place, plain(Val::Unit, UNIT));
        }
        self.top = start.top;
        plain(Val::Unit, UNIT)
    }

    // `place op= e`
    fn change(&mut self, op: Tok, place: Expr, e: Expr, top: u32) {
        let ty = self.real(place.ty);
        if let Val::Var(v) = place.val {
            if let Val::Const(n) = e.val {
                if op == Tok::Plus || op == Tok::Minus {
                    self.check_value(e, ty);
                    if !self.is_number(ty) {
                        self.fail(Why::Mismatch);
                    }
                    let kind = self.kind(ty);
                    if is_small(n, kind) {
                        self.used(ty);
                        self.step(v, op, n, kind, true);
                        self.var_writes += 1;
                        return;
                    }
                }
            }
        }
        let sum = self.arithmetic(op, plain(place.val, ty), e, top, true);
        self.set(place.val, sum);
    }

    // ---- if ----

    // What comes before the { of an if or while. Gives the jumps for when it is false.
    fn condition(&mut self) -> u32 {
        if self.take(Tok::Let) {
            let mark = self.mark();
            self.skip_pattern();
            self.expect(Tok::Assign);
            let s = self.subject();
            let end = self.mark();
            self.reread(&mark);
            let pats = self.pats_now();
            let no = self.pattern(&s);
            self.pats_back(pats);
            self.expect(Tok::Assign);
            self.reread(&end);
            return no;
        }
        let e = self.before_brace();
        self.check_value(e, BOOL);
        if let Val::Const(1) = e.val {
            if e.no == 0 && self.file != PRELUDE {
                // To rustc this may be false too, for what has a value after it. The jump for
                // that is never taken: R0 is the same as R0.
                return self.jump(BN, 0);
            }
        }
        self.unless(e)
    }

    // Skip a pattern that comes before the value it is about, up to the = or : or `in`.
    pub fn skip_pattern(&mut self) {
        let mut depth = 0u32;
        if self.tok == Tok::Assign || self.tok == Tok::Colon || self.tok == Tok::In {
            self.fail(Why::Expected);
        }
        while depth != 0 || self.tok != Tok::Assign && self.tok != Tok::Colon && self.tok != Tok::In {
            match self.tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    if depth == 0 {
                        self.fail(Why::Expected);
                    }
                    depth -= 1;
                }
                Tok::End | Tok::Semi => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
    }

    fn if_expr(&mut self, want: u32) -> Expr {
        let before = self.mark();
        let locals = self.locals;
        let vars = self.vars;
        let longer = self.longer;
        self.longer = false;
        self.deep += 1;
        let no = self.condition();
        self.top = before.top;
        self.wants(want);
        if longer {
            self.extend_at = self.at;
        }
        let e = self.block();
        let yes = self.settle_value(e, &before);
        self.leave(locals, vars, before.homes);
        self.frame = before.frame;
        self.data = before.data;
        if !self.take(Tok::Else) {
            self.check(yes.ty, UNIT);
            self.land(no);
            self.top = before.top;
            return plain(Val::Unit, UNIT);
        }
        let mut end = 0;
        let mut lives = (0, 0);
        if yes.ty != NEVER {
            lives = self.side(yes, lives);
            end = self.jump_on(0);
        }
        self.land(no);
        self.top = before.top;
        self.wants(want);
        if longer {
            self.extend_at = self.at;
        }
        let homes = self.homes;
        self.deep += 1;
        let other = if self.take(Tok::If) {
            self.longer = longer;
            self.if_expr(want)
        } else {
            self.block()
        };
        let other = self.settle_value(other, &before);
        self.gone(homes, self.deep);
        self.deep -= 1;
        if other.ty != NEVER {
            lives = self.side(other, lives);
        }
        self.land(end);
        let ty = self.both(yes.ty, other.ty);
        self.joined(ty, &before, lives)
    }

    // ---- match ----

    fn match_expr(&mut self, want: u32) -> Expr {
        let before = self.mark();
        let longer = self.longer;
        self.longer = false;
        let mut s = self.subject();
        let start = self.mark();
        self.expect(Tok::LBrace);
        if self.tok != Tok::And && self.tok != Tok::AndAnd {
            self.look_through(&mut s);
        }
        let top = self.top;
        let pats = self.pats_now();
        let locals = self.locals;
        let vars = self.vars;
        let mut seen = no_seen();
        let mut ty = NEVER;
        let mut end = 0;
        let mut lives = (0, 0);
        let homes = self.homes;
        let mut last = 0;
        while !self.take(Tok::RBrace) {
            self.deep += 1;
            let mut no = self.pattern(&s);
            if self.tok != Tok::If {
                self.note_arm(&mut seen);
            }
            if self.take(Tok::If) {
                let top = self.top;
                let first = self.notes;
                let e = self.before_brace();
                self.check_guard(s.whole, first);
                let more = self.unless(e);
                self.top = top;
                no = self.join(more, no);
            }
            self.expect(Tok::FatArrow);
            self.top = before.top;
            let no_struct = self.no_struct;
            self.no_struct = false;
            let braces = self.tok == Tok::LBrace;
            self.wants(want);
            if longer {
                self.extend_at = self.at;
            }
            let e = if braces { self.block() } else { self.assign_or_expr() };
            self.no_struct = no_struct;
            let e = self.at_end(e, want);
            let e = self.settle_value(e, &start);
            ty = self.both(ty, e.ty);
            self.leave(locals, vars, homes);
            if e.ty != NEVER {
                lives = self.side(e, lives);
            }
            self.forget(start.pc);
            self.frame = start.frame;
            self.data = start.data;
            if !self.take(Tok::Comma) && !braces && self.tok != Tok::RBrace {
                self.fail(Why::Expected);
            }
            if e.ty != NEVER && self.tok != Tok::RBrace {
                end = self.jump_on(end);
            }
            if self.tok == Tok::RBrace {
                last = no;
            } else {
                self.land(no);
            }
            self.top = top;
        }
        self.drop_jumps(last);
        self.land(end);
        if !self.is_all(s.e.ty, &seen, pats.1) {
            self.fail(Why::Missing);
        }
        self.pats_back(pats);
        let mut place = start;
        place.top = before.top;
        self.joined(ty, &place, lives)
    }

    // ---- loops ----

    fn while_expr(&mut self, label: u32) -> Expr {
        let locals = self.locals;
        let vars = self.vars;
        let before = self.mark();
        let start = self.here();
        let head = self.note_head();
        self.deep += 1;
        let no = self.condition();
        self.top = before.top;
        self.enter_loop(label, WHILE, NONE, &before);
        self.body(start, no, Val::Unit, plain(Val::Unit, UNIT), head);
        self.leave(locals, vars, before.homes);
        self.frame = before.frame;
        self.data = before.data;
        plain(Val::Unit, UNIT)
    }

    fn loop_expr(&mut self, label: u32, want: u32) -> Expr {
        let before = self.mark();
        let start = self.here();
        let head = self.note_head();
        self.deep += 1;
        self.enter_loop(label, LOOP, want, &before);
        let ty = self.body(start, 0, Val::Unit, plain(Val::Unit, UNIT), head);
        self.deep -= 1;
        self.joined(ty, &before, self.loop_lives[self.loops as usize + 1])
    }

    // `'a: { ... }`
    fn labelled_block(&mut self, label: u32, want: u32) -> Expr {
        let before = self.mark();
        self.deep += 1;
        self.enter_loop(label, BLOCK, want, &before);
        let i = self.loops as usize;
        self.wants(want);
        let e = self.block();
        let mut ty = e.ty;
        if ty != NEVER {
            let e = self.settle_value(e, &before);
            ty = e.ty;
            self.loop_lives[i] = self.side(e, self.loop_lives[i]);
        }
        let ty = self.both(self.loop_ty[i], ty);
        self.land(self.loop_breaks[i]);
        self.loops -= 1;
        self.deep -= 1;
        self.joined(ty, &before, self.loop_lives[i])
    }

    // ---- leaving a loop ----

    // `before` is where it began, with what was in use there.
    pub fn enter_loop(&mut self, label: u32, kind: u32, want: u32, before: &Mark) {
        self.loops += 1;
        let i = self.loops as usize;
        if i >= LOOPS {
            self.fail(Why::TooMany);
        }
        self.loop_label[i] = label;
        self.loop_kind[i] = kind;
        self.loop_breaks[i] = 0;
        self.loop_continues[i] = 0;
        self.loop_lives[i] = (0, 0);
        self.loop_deep[i] = self.deep;
        self.loop_ty[i] = NEVER;
        self.loop_want[i] = want;
        self.loop_mark[i] = *before;
    }

    // The loop that a break or continue is about: the one with the label that is next, or the
    // innermost one.
    fn which_loop(&mut self) -> usize {
        let labelled = self.tok == Tok::Life;
        let label = self.num;
        if labelled {
            self.advance();
        }
        let mut i = self.loops as usize;
        while i != self.loop_base as usize && if labelled { self.loop_label[i] != label } else { self.loop_kind[i] == BLOCK } {
            i -= 1;
        }
        if i == self.loop_base as usize {
            self.fail(Why::Break);
        }
        i
    }

    pub fn continue_expr(&mut self) -> Expr {
        let i = self.which_loop();
        if self.loop_kind[i] == BLOCK {
            self.fail(Why::Break);
        }
        self.gone(self.loop_mark[i].homes, self.loop_deep[i]);
        self.loop_continues[i] = self.jump_on(self.loop_continues[i]);
        plain(Val::Unit, NEVER)
    }

    pub fn break_expr(&mut self) -> Expr {
        let i = self.which_loop();
        let top = self.top;
        let frame = self.frame;
        let data = self.data;
        let mut ty = UNIT;
        if !ends(self.tok) {
            if self.loop_kind[i] == WHILE {
                self.fail(Why::Mismatch);
            }
            self.wants(self.loop_want[i]);
            let e = self.expr();
            if e.ty == NEVER {
                return e;
            }
            let mark = self.loop_mark[i];
            let e = self.at_end(e, self.loop_want[i]);
            let from = self.as_value(e);
            let mut e = if self.one[self.real(e.ty) as usize] {
                // it goes in the register that is next where the loop began
                let mut e = e;
                e.ty = self.open_value(e);
                let r = self.any_reg(e);
                self.top = mark.top;
                let to = self.new_reg();
                self.send(to, r);
                e
            } else {
                self.settle_value(e, &mark)
            };
            e.from = from;
            self.loop_lives[i] = self.side(e, self.loop_lives[i]);
            ty = e.ty;
        }
        self.loop_ty[i] = self.both(self.loop_ty[i], ty);
        self.gone(self.loop_mark[i].homes, self.loop_deep[i]);
        self.loop_breaks[i] = self.jump_on(self.loop_breaks[i]);
        self.top = top;
        self.frame = frame;
        self.data = data;
        plain(Val::Unit, NEVER)
    }

    // `for i in a..b`, or `for x in v`: each of what is in an array or a Vec, or a reference to
    // each if v is one. That is a count too, which is not seen.
    fn for_expr(&mut self, label: u32) -> Expr {
        let before = self.mark();
        let locals = self.locals;
        let vars = self.vars;
        let no_struct = self.no_struct;
        let pattern = self.mark();
        let simple = self.tok == Tok::Mut || self.is_any() || self.is_new_name();
        let can_set = simple && self.take(Tok::Mut);
        let mut name = 0;
        if simple {
            name = if can_set { self.expect_name() } else { self.new_name() };
        }
        // anything but a name is a pattern for a variable without one
        let simple = simple && self.tok == Tok::In;
        if !simple {
            name = 0;
            self.reread(&pattern);
            self.skip_pattern();
        }
        self.expect(Tok::In);
        let l = Loop { label, name, can_set, simple, pattern, before };
        let start = self.at;
        self.no_range = true;
        let mut from = self.before_brace();
        let mark = self.mark();
        let from_here = self.take(Tok::DotDot) && self.tok == Tok::LBrace;
        self.reread(&mark);
        if self.tok == Tok::DotDotSame || from_here {
            self.no_struct = true;
            from = self.range_value(from, before.top);
        }
        let each = self.tok != Tok::DotDot;
        // an Option, or what is only known to become an iterator
        let into = self.find_member(self.real(from.ty), N_INTO_ITER_TYPE, Member::Type) != 0;
        if each && (into || self.holds_option(from.ty)) {
            self.bare = true;
            self.want = NONE;
            from = self.method(from, N_INTO_ITER, before.top);
        }
        let mut to = from;
        if each && self.iterates(from.ty) {
            self.no_struct = no_struct;
            self.for_iterator(from, &l);
            self.after_for(&l, locals, vars);
            return plain(Val::Unit, UNIT);
        }
        let mut first = Val::Unit;
        let mut lives = (0, 0);
        let mut inner = USIZE;
        let mut shape = Shape::Named;
        if each {
            let note = self.as_value(from);
            from.from = note;
            lives = self.lives_of(from);
            if self.is_ref(from.ty) {
                shape = self.shape[self.real(from.ty) as usize];
                from = self.follow(from);
                // a reference to a reference isn't something to go over
                if self.is_ref(from.ty) {
                    self.fail(Why::Mismatch);
                }
            }
            from.ty = self.real(from.ty);
            let all = from.ty as usize;
            to.val = Val::Const(self.count[all]);
            // where the first one is. A Vec has its length there, and they come after it.
            first = self.new_home(0, USIZE);
            if self.is_from(from.ty, N_VEC) {
                inner = self.arg_of(all as u32, 0);
                from.ty = USIZE;
                let r = self.any_reg(from);
                to.val = self.new_home(0, USIZE);
                self.emit_abc(LD, 2, r, 0);
                self.put(2, to.val);
                self.emit_a(AI, r, 1);
                self.put(r, first);
            } else if self.shape[all] == Shape::Slice {
                inner = self.inner[all];
                self.fetch(2, from.val);
                self.put(2, first);
                to.val = self.new_home(0, USIZE);
                self.fetch(2, offset(from.val, 1));
                self.put(2, to.val);
            } else {
                if !self.is_array(from.ty) {
                    self.fail(Why::Mismatch);
                }
                inner = self.inner[all];
                let r = self.address(from.val);
                self.put(r, first);
            }
            from.val = Val::Const(0);
            from.ty = USIZE;
            to.ty = USIZE;
        } else {
            from = self.hold(from);
            self.expect(Tok::DotDot);
            to = self.before_brace();
            to = self.hold(to);
        }
        self.no_struct = no_struct;
        let mut ty = self.both(from.ty, to.ty);
        if !self.is_number(ty) {
            self.fail(Why::Mismatch);
        }
        if ty == NUM || ty == NEG {
            let end = self.at;
            self.at = start;
            ty = self.open(ty);
            self.at = end;
        }
        self.check_value(from, ty);
        self.check_value(to, ty);
        // if the body may change its variable, the count is kept apart
        let count = self.new_home(if can_set || each { 0 } else { name }, ty);
        self.set(count, plain(from.val, ty));
        if let Val::Reg(_) = to.val {
            let home = self.new_home(0, ty);
            self.set(home, to);
            to = plain(home, ty);
        }
        to.ty = ty;
        self.top = before.top;
        let began = self.mark();
        self.deep += 1;
        let all = self.compare_less(count, to);
        let no = self.unless(all);
        self.top = before.top;
        let start = self.here();
        let head = self.note_head();
        if lives.0 | lives.1 != 0 {
            // what it goes over is used each time
            self.note(USES, 0, lives.0, lives.1);
        }
        let mut value = plain(count, ty);
        let mut own = count;
        if each {
            // the place of this one
            let size = self.size[inner as usize];
            let r = self.new_reg();
            self.fetch(r, count);
            if size != 1 {
                self.number(1, size);
                self.emit_abc(MU, r, r, 1);
            }
            self.fetch(1, first);
            self.emit_abc(AD, r, r, 1);
            let mut item = plain(Val::At(r, 0), inner);
            if shape != Shape::Named {
                item.val = Val::Reg(r);
                item.ty = self.make_type(shape, inner, 0);
            } else {
                // without the reference around it
                lives = (if self.outer_life(inner) { lives.1 } else { 0 }, if self.inner_life(inner) { lives.1 } else { 0 });
            }
            item.from = self.carry(lives);
            item.owner = Owner::Fresh;
            self.each_one(item, &l);
        } else {
            if can_set {
                own = self.new_home(name, ty);
                self.set(own, plain(count, ty));
            }
            self.declare(name, ty, own, can_set, 0);
            self.first_value(value);
            if !simple {
                self.take_it(ty, own, &l);
            }
        }
        if !can_set && !each {
            // in the body it is below the limit
            if let Val::Const(n) = to.val {
                self.note_below(steady_key(Expr { val: own, ty, can_set: false, owner: Owner::Steady, yes: 0, no: 0, from: 0 }), n);
            }
        }
        self.enter_loop(label, WHILE, NONE, &began);
        self.body(start, no, count, to, head);
        self.after_for(&l, locals, vars);
        plain(Val::Unit, UNIT)
    }

    fn after_for(&mut self, l: &Loop, locals: u32, vars: u32) {
        self.forget(l.before.pc);
        self.leave(locals, vars, l.before.homes);
        self.frame = l.before.frame;
        self.data = l.before.data;
    }

    // The variable of a for loop gets its next value.
    pub fn each_one(&mut self, item: Expr, l: &Loop) {
        let own = self.new_home(l.name, item.ty);
        self.set(own, item);
        self.top = l.before.top;
        self.declare(l.name, item.ty, own, l.can_set, 0);
        self.first_value(item);
        if !l.simple {
            self.take_it(item.ty, own, l);
        }
    }

    // and that is taken apart, before the body.
    fn take_it(&mut self, ty: u32, own: Val, l: &Loop) {
        let body = self.mark();
        self.reread(&l.pattern);
        let mut item = plain(own, ty);
        item.owner = Owner::Fresh;
        item.from = self.mention(self.locals as usize - 1, self.at);
        let s = self.matched(item);
        let pats = self.pats_now();
        let no = self.pattern(&s);
        if self.tok != Tok::In {
            self.fail(Why::Expected);
        }
        if !self.always(ty) {
            self.fail(Why::Missing);
        }
        self.drop_jumps(no);
        self.pats_back(pats);
        self.top = l.before.top;
        self.reread(&body);
    }

    // The body of a loop, and the way back to its start. `no` are the jumps out. A for loop has
    // a count that goes up to a limit. `head` is the note of its start. Gives
    // the type of what its breaks give, NEVER if there is none.
    pub fn body(&mut self, start: u32, no: u32, count: Val, limit: Expr, head: u32) -> u32 {
        let i = self.loops as usize;
        let top = self.top;
        let e = self.block();
        self.check_value(e, UNIT);
        self.top = top;
        // the next time round its variables are new ones
        self.gone(self.loop_mark[i].homes, self.loop_deep[i]);
        if let Val::Unit = count {
            self.lead(self.loop_continues[i], head);
            self.lead_back(head);
            self.point(self.loop_continues[i], start);
            self.jump_back(start);
        } else {
            self.land(self.loop_continues[i]);
            if let Val::Var(v) = count {
                self.emit_a(AI, v, 1);
                self.var_writes += 1;
            } else {
                self.fetch(2, count);
                self.emit_a(AI, 2, 1);
                self.put(2, count);
            }
            let more = self.compare_less(count, limit);
            let more = self.when(more);
            self.lead(more, head);
            self.point(more, start);
            self.top = top;
        }
        self.land(no);
        self.land(self.loop_breaks[i]);
        self.loops -= 1;
        self.loop_ty[i]
    }
}
