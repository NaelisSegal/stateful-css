// Blocks, statements, if, match and loops.
use super::*;
use code::*;
use expr::*;

// For `+=` this is `+`, for `=` it is `=`, and for anything else it is the end.
fn set_operator(tok: Tok) -> Tok {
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

impl Compiler {
    pub fn flow(&mut self) -> Expr {
        let tok = self.tok;
        let want = self.wanted();
        self.advance();
        match tok {
            Tok::If => self.if_expr(want),
            Tok::Match => self.match_expr(want),
            Tok::While => self.while_expr(),
            Tok::Loop => self.loop_expr(),
            _ => self.for_expr(),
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
        if self.one[ty as usize] {
            let r = self.to_reg(e);
            return plain(Val::Reg(r), ty);
        }
        self.frame = before.frame;
        self.data = before.data;
        let mut value = plain(self.new_place(ty), ty);
        if e.owner != Owner::Fresh || !same_place(e.val, value.val) {
            if self.has_ref[ty as usize] {
                self.fail(Why::NotYet);
            }
            self.used_up(e);
            self.move_words(value.val, e.val, self.size[ty as usize]);
        }
        value.owner = Owner::Fresh;
        value.can_set = true;
        value
    }

    // After all the sides: the value that each of them left.
    fn joined(&mut self, ty: u32, before: &Mark) -> Expr {
        let ty = self.real(ty);
        self.top = before.top;
        if self.size[ty as usize] == 0 && !self.is_array(ty) {
            return plain(Val::Unit, ty);
        }
        if self.one[ty as usize] {
            return plain(Val::Reg(self.new_reg()), ty);
        }
        self.frame = before.frame;
        self.data = before.data;
        let mut value = plain(self.new_place(ty), ty);
        value.owner = Owner::Fresh;
        value.can_set = true;
        value
    }

    // ---- blocks and statements ----

    // What is wanted of the expression that starts here, if anything is.
    fn wanted(&self) -> u32 {
        if self.at == self.want_at { self.want } else { NONE }
    }

    pub fn block(&mut self) -> Expr {
        let want = self.wanted();
        self.expect(Tok::LBrace);
        let before = self.mark();
        let no_struct = self.no_struct;
        self.no_struct = false;
        let locals = self.locals;
        let vars = self.vars;
        let mut ended = false;
        let mut value = plain(Val::Unit, UNIT);
        while !self.take(Tok::RBrace) {
            if self.take(Tok::Let) {
                if self.let_statement() {
                    ended = true;
                }
            } else if !self.take(Tok::Semi) {
                self.wants(want);
                let e = self.statement();
                if e.ty == NEVER {
                    ended = true;
                }
                if self.tok == Tok::RBrace {
                    value = if let Val::Const(_) = e.val { plain(e.val, e.ty) } else { self.settle_value(e, &before) };
                    self.advance();
                    break;
                }
                self.drop_value(e);
            }
            self.top = before.top;
        }
        self.leave(locals, vars);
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
    fn leave(&mut self, locals: u32, vars: u32) {
        while self.locals > locals {
            self.locals -= 1;
            let own = !self.local_own[self.locals as usize];
            self.owned &= own;
            self.moved &= own;
            self.left &= own;
        }
        self.vars = vars;
    }

    // The loop goes round again. What was given away in it is not there the next time.
    pub fn again(&mut self) {
        let new = self.moved & !self.loop_from;
        for i in 0..self.loop_locals as usize {
            if self.local_own[i] & new != 0 {
                self.fail(Why::Moved);
            }
        }
    }

    // Returns true if what comes after it is not reached.
    fn let_statement(&mut self) -> bool {
        let can_set = self.take(Tok::Mut);
        let name = if can_set { self.expect_name() } else { self.new_name() };
        let mut ty = NEVER;
        let typed = self.take(Tok::Colon);
        if typed {
            ty = self.read_type();
        }
        if self.tok == Tok::Semi {
            self.fail(Why::NotYet);
        }
        let start = self.at;
        self.expect(Tok::Assign);
        let frame = self.frame;
        let data = self.data;
        if typed {
            self.wants(ty);
        }
        let e = self.expr();
        self.expect(Tok::Semi);
        if typed {
            self.check_value(e, ty);
        } else {
            let end = self.at;
            self.at = start;
            ty = self.open_value(e);
            ty = self.real(ty);
            self.at = end;
        }
        if e.ty == NEVER || ty == UNIT {
            self.drop_value(e);
            self.declare(name, ty, Val::Unit, can_set);
            return e.ty == NEVER;
        }
        if !self.one[ty as usize] {
            let mut place = e.val;
            if e.owner != Owner::Fresh {
                place = self.new_place(ty);
                self.set(place, e);
            }
            self.declare(name, ty, place, can_set);
            return false;
        }
        if !can_set {
            // a number, or a variable that doesn't change either: it is one more name for it
            let same = if let Val::Const(_) = e.val { true } else { e.owner == Owner::Steady && e.in_var() };
            if same {
                self.declare(name, ty, e.val, false);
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
        self.declare(name, ty, home, can_set);
        false
    }

    // Up to and with its ; if it has one.
    fn statement(&mut self) -> Expr {
        let frame = self.frame;
        let data = self.data;
        let e = match self.tok {
            Tok::If | Tok::Match | Tok::While | Tok::Loop | Tok::For | Tok::LBrace => {
                let e = if self.tok == Tok::LBrace { self.block() } else { self.flow() };
                if self.tok == Tok::RBrace {
                    return e;
                }
                if self.tok != Tok::Semi {
                    self.check_value(e, UNIT);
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
        self.frame = frame;
        self.data = data;
        plain(Val::Unit, if e.ty == NEVER { NEVER } else { UNIT })
    }

    fn assign_or_expr(&mut self) -> Expr {
        let start = self.mark();
        let writes = self.writes + self.var_writes;
        self.revive = 0;
        let mut place = self.expr();
        let op = set_operator(self.tok);
        if op == Tok::End {
            return place;
        }
        let revive = self.revive;
        if !place.can_set || place.owner == Owner::Fresh {
            self.fail(Why::NotMut);
        }
        self.advance();
        let right = self.mark();
        let mut top = self.top;
        if op == Tok::Assign {
            self.wants(place.ty);
        }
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
            if self.top > top {
                top = self.top;
            }
            self.reread(&end);
        }
        if e.ty == NEVER {
            return e;
        }
        if op == Tok::Assign {
            self.check_value(e, place.ty);
            self.set(place.val, e);
            self.moved &= !revive;
        } else {
            self.change(op, place, e, top);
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
            self.take(Tok::Or);
            let mark = self.mark();
            self.skip_pattern();
            let s = self.subject();
            self.unmatched = self.moved;
            let end = self.mark();
            self.reread(&mark);
            let mut seen = no_seen();
            let no = self.pattern(&s, &mut seen);
            self.expect(Tok::Assign);
            self.reread(&end);
            return no;
        }
        let e = self.before_brace();
        self.unmatched = self.moved;
        self.unless(e)
    }

    // In `if let` the pattern comes before the value it is about.
    fn skip_pattern(&mut self) {
        while self.tok != Tok::Assign {
            if self.tok == Tok::End || self.tok == Tok::LBrace {
                self.fail(Why::Expected);
            }
            self.advance();
        }
        self.advance();
    }

    fn if_expr(&mut self, want: u32) -> Expr {
        let before = self.mark();
        let locals = self.locals;
        let vars = self.vars;
        let no = self.condition();
        let unmatched = self.unmatched;
        self.top = before.top;
        self.wants(want);
        let e = self.block();
        self.leave(locals, vars);
        let yes = self.settle_value(e, &before);
        self.frame = before.frame;
        self.data = before.data;
        // what is moved after it is what either side moved, if it gets to its end
        let mut moved = self.moved;
        if yes.ty == NEVER {
            moved = 0;
        }
        self.moved = unmatched;
        if !self.take(Tok::Else) {
            self.moved |= moved;
            self.check(yes.ty, UNIT);
            self.land(no);
            self.top = before.top;
            return plain(Val::Unit, UNIT);
        }
        let mut end = 0;
        if yes.ty != NEVER {
            end = self.jump_on(0);
        }
        self.land(no);
        self.top = before.top;
        self.wants(want);
        let e = if self.take(Tok::If) { self.if_expr(want) } else { self.block() };
        let other = self.settle_value(e, &before);
        if other.ty != NEVER {
            moved |= self.moved;
        }
        self.moved = moved;
        self.land(end);
        let ty = self.both(yes.ty, other.ty);
        self.joined(ty, &before)
    }

    // ---- match ----

    // Read what a match is about.
    fn subject(&mut self) -> Subject {
        let e = self.before_brace();
        let mut e = e;
        e.ty = self.real(e.ty);
        let by_ref = self.is_ref(e.ty);
        while self.is_ref(e.ty) {
            e = self.follow(e);
        }
        e.ty = self.open_value(e);
        let ty = self.real(e.ty);
        self.used(ty);
        if self.one[ty as usize] && !by_ref {
            let r = self.any_reg(e);
            if let Val::Var(_) = e.val {
            } else {
                e = plain(Val::Reg(r), ty);
            }
            return Subject { e, r, by_ref, own: 0 };
        }
        if ty == UNIT || ty == NEVER {
            self.fail(Why::NotYet);
        }
        let own = if e.owner == Owner::Fresh { FREE } else { self.owner_of(e.val) };
        self.first_word(e, by_ref, own)
    }

    // Keep the address if it is in a register, and get the first word into the next one.
    fn first_word(&mut self, e: Expr, by_ref: bool, own: u32) -> Subject {
        let r = self.new_reg();
        self.fetch(r, e.val);
        Subject { e, r, by_ref, own }
    }

    fn match_expr(&mut self, want: u32) -> Expr {
        let before = self.mark();
        let s = self.subject();
        let top = self.top;
        let start = self.mark();
        self.expect(Tok::LBrace);
        let locals = self.locals;
        let vars = self.vars;
        let mut seen = no_seen();
        let mut ty = NEVER;
        let mut end = 0;
        let unmatched = self.moved;
        let mut moved = 0;
        let mut part_key = NONE;
        let mut part_seen = no_seen();
        while !self.take(Tok::RBrace) {
            self.take(Tok::Or);
            self.moved = unmatched;
            let before_seen = seen;
            self.part_key = part_key;
            self.part_seen = part_seen;
            let mut no = self.pattern(&s, &mut seen);
            if self.take(Tok::If) {
                let top = self.top;
                let e = self.before_brace();
                let more = self.unless(e);
                self.top = top;
                no = self.join(more, no);
                seen = before_seen;
                self.part_key = NONE;
            }
            part_key = self.part_key;
            part_seen = self.part_seen;
            self.expect(Tok::FatArrow);
            self.top = before.top;
            let no_struct = self.no_struct;
            self.no_struct = false;
            let braces = self.tok == Tok::LBrace;
            self.wants(want);
            let e = if braces { self.block() } else { self.assign_or_expr() };
            self.no_struct = no_struct;
            let e = self.settle_value(e, &start);
            ty = self.both(ty, e.ty);
            self.leave(locals, vars);
            if e.ty != NEVER {
                moved |= self.moved;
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
            self.land(no);
            self.top = top;
        }
        self.land(end);
        self.moved = moved;
        if !self.is_all(s.e.ty, &seen) {
            self.fail(Why::Missing);
        }
        let mut place = start;
        place.top = before.top;
        self.joined(ty, &place)
    }

    // Is the token `_`?
    fn is_any(&self) -> bool {
        self.is(N_ANY)
    }

    // Do the patterns that were seen take every value of this type?
    fn is_all(&self, ty: u32, seen: &Seen) -> bool {
        let count = if ty == BOOL { 2 } else { self.count[ty as usize] };
        seen.all || count != 0 && seen.count == count
    }

    // One pattern, with what it names. Gives the jumps for when it doesn't match.
    fn pattern(&mut self, s: &Subject, seen: &mut Seen) -> u32 {
        if self.is_any() {
            self.advance();
            seen.all = true;
            return 0;
        }
        let ty = self.real(s.e.ty);
        let is_enum = self.shape[ty as usize] == Shape::Enum;
        if self.tok == Tok::Mut || self.tok == Tok::Name && self.num > N_SELF_TYPE {
            let kind = self.what_is(self.num);
            if self.tok == Tok::Mut || kind != IS_CONST && kind != IS_TYPE && kind != IS_VARIANT {
                seen.all = true;
                let can_set = self.take(Tok::Mut);
                let name = self.expect_name();
                self.bind(name, s, can_set);
                return 0;
            }
        }
        let mut yes = 0;
        loop {
            let mut low = 0;
            let mut high = 0;
            if is_enum {
                let mut name = self.num;
                if self.tok == Tok::Name && self.global_ty[name as usize] & KIND == IS_VARIANT {
                    // Some, and not Option::Some
                    if self.global_val[name as usize] != self.inner[ty as usize] {
                        self.fail(Why::Mismatch);
                    }
                    self.advance();
                } else {
                    self.hint = ty;
                    let of = self.read_type();
                    if self.real(of) != ty {
                        self.fail(Why::Mismatch);
                    }
                    self.expect(Tok::PathSep);
                    name = self.expect_name();
                }
                let m = self.find_member(ty, name, Member::Variant) as usize;
                if m == 0 {
                    self.fail(Why::Unknown);
                }
                low = self.member_at[m];
                high = low;
                let count = self.payloads_of(m);
                if count != 0 {
                    self.expect(Tok::LParen);
                    let part = self.skip_any(count);
                    if part != count {
                        if yes != 0 {
                            self.fail(Why::NotYet);
                        }
                        return self.parts(s, m, part, seen);
                    }
                }
                seen.add(low);
            } else {
                low = self.constant(ty);
                high = low;
                if self.take(Tok::DotDotSame) {
                    high = self.constant(ty);
                    if self.kind(ty) & 1 == 0 && (high as i32) < low as i32 || self.kind(ty) & 1 == 1 && high < low {
                        self.fail(Why::Number);
                    }
                }
                if ty == BOOL {
                    seen.add(low);
                }
            }
            let more = self.take(Tok::Or);
            if low == high {
                if more {
                    yes = self.jump_if(s.r, low, true, yes);
                } else {
                    let no = self.jump_if(s.r, low, false, 0);
                    self.land(yes);
                    return no;
                }
            } else {
                let mut no = 0;
                let sign = if self.kind(ty) & 1 == 0 { 6 << KIND_AT } else { 0 };
                if low != 0 || sign != 0 {
                    self.number(1, low);
                    no = self.jump(sign | BL | s.r << 4 | 1, 0);
                }
                self.number(1, high);
                if !more {
                    no = self.jump(sign | BL | 1 << 4 | s.r, no);
                    self.land(yes);
                    return no;
                }
                yes = self.jump(sign | BA | 1 << 4 | s.r, yes);
                self.land(no);
            }
        }
    }

    // A number in a pattern.
    fn constant(&mut self, ty: u32) -> u32 {
        let less = self.take(Tok::Minus);
        if less {
            self.minus_at = self.at;
        }
        let mut e = self.primary();
        if less {
            e = self.minus(e);
        }
        self.check_value(e, ty);
        self.const_value(e)
    }

    // Skip `_` for parts of a variant. Gives the number of the first part that is something
    // else, or if there is none, how many there are, with the ) read too.
    fn skip_any(&mut self, count: u32) -> u32 {
        for i in 0..count {
            if !self.is_any() {
                return i;
            }
            self.advance();
            if i + 1 != count {
                self.expect(Tok::Comma);
            }
        }
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        count
    }

    // The parts of a variant in a pattern, from this one on.
    fn parts(&mut self, s: &Subject, m: usize, from: u32, seen: &mut Seen) -> u32 {
        let mut no = self.jump_if(s.r, self.member_at[m], false, 0);
        let first = self.locals;
        let mut at = 1;
        let mut sure = true;
        let count = self.payloads_of(m);
        for i in 0..count {
            let part = self.payload_ty[(self.member_ty[m] + i) as usize];
            if i >= from {
                let mut e = s.e;
                e.val = offset(s.e.val, at);
                e.ty = part;
                e.owner = Owner::Shared;
                if self.is_any() {
                    self.advance();
                } else if self.tok == Tok::Name && self.num >= N_MACHINE && self.what_is(self.num) == NOTHING || self.tok == Tok::Mut {
                    let can_set = self.take(Tok::Mut);
                    let name = self.expect_name();
                    self.bind(name, &Subject { e, r: 0, by_ref: s.by_ref, own: s.own }, can_set);
                    self.check_names(first);
                } else {
                    if self.is_ref(part) {
                        self.fail(Why::NotYet);
                    }
                    let top = self.top;
                    let inner = self.first_word(e, s.by_ref, s.own);
                    // The arms of a match can take a variant between them, like Err(A) and
                    // Err(B), when it is in one part that they differ.
                    let key = (m as u32) << 4 | i;
                    let mut inner_seen = no_seen();
                    if key == self.part_key {
                        inner_seen = self.part_seen;
                    }
                    let more = self.pattern(&inner, &mut inner_seen);
                    self.check_names(first);
                    if !self.is_all(self.real(part), &inner_seen) {
                        self.part_key = if sure { key } else { NONE };
                        self.part_seen = inner_seen;
                        sure = false;
                    }
                    no = self.join(more, no);
                    self.top = top;
                }
                if i + 1 != count {
                    self.expect(Tok::Comma);
                }
            }
            at += self.size[part as usize];
        }
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        if self.tok == Tok::Or {
            self.fail(Why::NotYet);
        }
        if sure {
            seen.add(self.member_at[m]);
        }
        no
    }

    // The variables from this one on are from one pattern, so they need different names.
    pub fn check_names(&mut self, first: u32) {
        let mut i = first;
        while i + 1 < self.locals {
            if self.local_name[i as usize] == self.local_name[self.locals as usize - 1] && self.local_name[i as usize] != N_ANY {
                self.fail(Why::Twice);
            }
            i += 1;
        }
    }

    // A name in a pattern: a new variable with the value, or a reference if what is matched was
    // reached through one.
    fn bind(&mut self, name: u32, s: &Subject, can_set: bool) {
        if name < N_MACHINE {
            self.fail(Why::Expected);
        }
        let top = self.top;
        let mut e = s.e;
        if s.by_ref {
            // the register with the address is still wanted, so this takes another
            let ty = self.make_type(if e.can_set { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
            let home = self.new_home(name, ty);
            let r = if let Val::Var(v) = home { v } else { self.new_reg() };
            self.address_in(r, e.val);
            self.put(r, home);
            self.top = top;
            self.declare(name, ty, home, can_set);
            return;
        }
        let ty = self.real(e.ty);
        let home = self.new_home(name, ty);
        e.owner = Owner::Shared;
        if !self.one[ty as usize] && !self.can_copy[ty as usize] {
            // it is taken out of what is matched
            if s.own == 0 {
                self.fail(Why::NotCopy);
            }
            if s.own != FREE {
                self.give_away(s.own);
            }
            e.owner = Owner::Fresh;
        }
        if let Val::Var(v) = home {
            // the register is still wanted if this doesn't match after all
            if let Val::Reg(r) = e.val {
                self.emit_bc(MV, v, r);
                self.var_writes += 1;
                e.val = home;
            }
        }
        if let Val::Var(_) = e.val {
            if let Val::Var(_) = s.e.val {
                self.set(home, e);
            }
        } else {
            self.set(home, e);
        }
        self.top = top;
        self.declare(name, ty, home, can_set);
    }

    // ---- loops ----

    fn while_expr(&mut self) -> Expr {
        let locals = self.locals;
        let vars = self.vars;
        let before = self.mark();
        let start = self.here();
        let no = self.condition();
        self.top = before.top;
        self.body(start, no, Val::Unit, plain(Val::Unit, UNIT), before.moved, locals, self.unmatched);
        self.leave(locals, vars);
        self.frame = before.frame;
        self.data = before.data;
        plain(Val::Unit, UNIT)
    }

    fn loop_expr(&mut self) -> Expr {
        let start = self.here();
        if self.body(start, 0, Val::Unit, plain(Val::Unit, UNIT), self.moved, self.locals, 0) {
            return plain(Val::Unit, UNIT);
        }
        plain(Val::Unit, NEVER)
    }

    // `for i in a..b`, or `for x in v`: each of what is in an array or a Vec, or a reference to
    // each if v is one. That is a count too, which is not seen.
    fn for_expr(&mut self) -> Expr {
        let before = self.mark();
        let locals = self.locals;
        let vars = self.vars;
        let no_struct = self.no_struct;
        let can_set = self.take(Tok::Mut);
        let name = if can_set { self.expect_name() } else { self.new_name() };
        self.expect(Tok::In);
        let start = self.at;
        let mut from = self.before_brace();
        let mut to = from;
        let each = self.tok != Tok::DotDot;
        let mut first = Val::Unit;
        let mut inner = USIZE;
        let mut shape = Shape::Named;
        if each {
            if self.is_ref(from.ty) {
                shape = self.shape[self.real(from.ty) as usize];
                from = self.follow(from);
            } else {
                self.used_up(from);
            }
            let all = from.ty as usize;
            to.val = Val::Const(self.count[all]);
            // where the first one is. A Vec has its length there, and they come after it.
            first = self.new_home(0, USIZE);
            if self.is_from(from.ty, N_VEC) {
                inner = self.bind[self.bound[all] as usize];
                from.ty = USIZE;
                let r = self.any_reg(from);
                to.val = self.new_home(0, USIZE);
                self.emit_abc(LD, 2, r, 0);
                self.put(2, to.val);
                self.emit_a(AI, r, 1);
                self.put(r, first);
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
        let from = self.moved;
        let outside = self.locals;
        let all = self.compare_less(count, to);
        let no = self.unless(all);
        self.top = before.top;
        let start = self.here();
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
            }
            item.owner = Owner::Fresh;
            ty = item.ty;
            own = self.new_home(name, ty);
            self.set(own, item);
            self.top = before.top;
        } else if can_set {
            own = self.new_home(name, ty);
            self.set(own, plain(count, ty));
        }
        self.declare(name, ty, own, can_set);
        if !can_set && !each {
            // in the body it is below the limit
            if let Val::Const(n) = to.val {
                self.note_below(steady_key(Expr { val: own, ty, can_set: false, owner: Owner::Steady, yes: 0, no: 0 }), n);
            }
        }
        self.body(start, no, count, to, from, outside, from);
        self.forget(before.pc);
        self.leave(locals, vars);
        self.frame = before.frame;
        self.data = before.data;
        plain(Val::Unit, UNIT)
    }

    // The body of a loop, and the way back to its start. `no` are the jumps out. A for loop has
    // a count that goes up to a limit. Says if there was a break.
    // `from` is what was moved where it began, `outside` the variables that were there then, and
    // `out` what is moved when it ends without a break.
    fn body(&mut self, start: u32, no: u32, count: Val, limit: Expr, from: u32, outside: u32, out: u32) -> bool {
        let in_loop = self.in_loop;
        let breaks = self.breaks;
        let continues = self.continues;
        let broke = self.broke;
        let left = self.left;
        let loop_from = self.loop_from;
        let loop_locals = self.loop_locals;
        self.in_loop = true;
        self.breaks = 0;
        self.continues = 0;
        self.broke = false;
        self.left = 0;
        self.loop_from = from;
        self.loop_locals = outside;
        let top = self.top;
        let e = self.block();
        self.check_value(e, UNIT);
        if e.ty != NEVER {
            self.again();
        }
        self.top = top;
        if let Val::Unit = count {
            self.point(self.continues, start);
            self.jump_back(start);
        } else {
            self.land(self.continues);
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
            self.point(more, start);
            self.top = top;
        }
        self.land(no);
        self.land(self.breaks);
        self.moved = out | self.left;
        self.left = left;
        self.loop_from = loop_from;
        self.loop_locals = loop_locals;
        let left = self.broke;
        self.in_loop = in_loop;
        self.breaks = breaks;
        self.continues = continues;
        self.broke = broke;
        left
    }
}
