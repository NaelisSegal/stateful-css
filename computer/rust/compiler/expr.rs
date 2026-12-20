// Operators, calls, and everything else that gives a value.
//
// While an expression is read, the registers up to `top` hold values that are still wanted.
// What it gives is in the next one, or is a place whose address is in the next one, or takes no
// register at all.
use super::*;
use code::*;

// No more to come from the expression before this token.
fn ends(tok: Tok) -> bool {
    match tok {
        Tok::Semi | Tok::RBrace | Tok::RParen | Tok::RBracket | Tok::Comma => true,
        _ => false,
    }
}

impl Compiler {
    pub fn expr(&mut self) -> Expr {
        self.binary(1)
    }

    // An expression inside brackets, where a struct can be written again.
    fn inside(&mut self) -> Expr {
        let before = self.no_struct;
        self.no_struct = false;
        let e = self.expr();
        self.no_struct = before;
        e
    }

    // The condition of an if, or whatever else comes before a {.
    pub fn before_brace(&mut self) -> Expr {
        let before = self.no_struct;
        self.no_struct = true;
        let e = self.expr();
        self.no_struct = before;
        e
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
        let base = self.top;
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
                self.top = base;
                let right = self.binary(strength + 1);
                let right = self.test(right);
                left = self.logic(right, 0, no);
                self.top = base;
            } else if op == Tok::OrOr {
                let yes = self.when(left);
                self.top = base;
                let right = self.binary(strength + 1);
                let right = self.test(right);
                left = self.logic(right, yes, 0);
                self.top = base;
            } else {
                let by_ref = self.is_ref(left.ty);
                left = self.through(left);
                left = self.park(left);
                let mark = self.mark();
                let writes = self.var_writes;
                let mut right = self.binary(strength + 1);
                if self.var_writes != writes && left.can_set {
                    // the right side may have changed the variable on the left
                    self.go_back(&mark);
                    left = plain(Val::Reg(self.to_reg(left)), left.ty);
                    right = self.binary(strength + 1);
                }
                // a sum can have a reference on one side, but a comparison can't
                if strength == 3 && by_ref != self.is_ref(right.ty) {
                    self.fail(Why::Mismatch);
                }
                right = self.through(right);
                // its jumps have to meet before anything else is written
                if let Val::Test(_) = right.val {
                    right = self.hold(right);
                }
                if strength == 3 {
                    left = self.compare(op, left, right, base);
                    if self.strength() == 3 {
                        self.fail(Why::Expression);
                    }
                } else {
                    left = self.arithmetic(op, left, right, base);
                }
            }
        }
    }

    // Operators work on a & of a number as they do on the number.
    fn through(&mut self, e: Expr) -> Expr {
        if self.shape[e.ty as usize] == Shape::Ref && self.one[self.inner[e.ty as usize] as usize] {
            return self.follow(e);
        }
        e
    }

    // The right side of && or ||, with the jumps that skip it.
    fn logic(&mut self, right: Expr, yes: u16, no: u16) -> Expr {
        let mut e = plain(right.val, BOOL);
        e.yes = right.yes;
        e.no = right.no;
        if yes == 0 && no == 0 {
            return e;
        }
        // with jumps to join there has to be a test at the end
        match e.val {
            Val::Test(_) => {}
            Val::Const(0) => e.val = Val::Test(BN), // R0 with R0
            _ => e.val = Val::Test(BE),
        }
        e.yes = self.join(e.yes, yes);
        e.no = self.join(e.no, no);
        e
    }

    // Get a value out of memory, so that nothing can change it while something else is worked
    // out. A variable in a register is left there, and `can_set` says if it could change.
    fn park(&mut self, e: Expr) -> Expr {
        match e.val {
            Val::Const(_) | Val::Var(_) | Val::Unit => return e,
            _ => {}
        }
        if !self.one[e.ty as usize] {
            self.fail(Why::Mismatch);
        }
        let r = self.to_reg(e);
        if r < LAST - 1 {
            return plain(Val::Reg(r), e.ty);
        }
        // registers are running out
        let place = self.new_local(1);
        self.put(r, place);
        self.top = r - 1;
        plain(place, e.ty)
    }

    // A value that stays as it is.
    pub fn hold(&mut self, e: Expr) -> Expr {
        match e.val {
            Val::Const(_) | Val::Unit => e,
            Val::Var(_) => if e.can_set { plain(Val::Reg(self.to_reg(e)), e.ty) } else { e },
            _ => {
                if !self.one[e.ty as usize] {
                    self.fail(Why::Mismatch);
                }
                plain(Val::Reg(self.to_reg(e)), e.ty)
            }
        }
    }

    fn number_type(&self, ty: u16) {
        if !self.is_number(ty) && ty != NEVER {
            self.fail(Why::Mismatch);
        }
    }

    // The left side of an operator, in a register. R2 is free for it.
    fn left_reg(&mut self, left: Expr) -> u16 {
        match left.val {
            Val::Reg(r) => r,
            Val::Var(r) => r,
            Val::Const(0) => 0,
            Val::Const(n) => {
                self.number(2, n);
                2
            }
            _ => {
                self.fetch(2, left.val);
                2
            }
        }
    }

    // The right side, which can use R1.
    fn right_reg(&mut self, right: Expr) -> u16 {
        if let Val::Const(n) = right.val {
            if n == 0 {
                return 0;
            }
            self.number(1, n);
            return 1;
        }
        self.any_reg(right)
    }

    fn compare(&mut self, op: Tok, left: Expr, right: Expr, base: u16) -> Expr {
        let ty = self.both(left.ty, right.ty);
        self.check_value(left, ty);
        self.check_value(right, ty);
        if !self.can_compare[ty as usize] {
            self.fail(Why::Mismatch);
        }
        let equal = op == Tok::Same || op == Tok::NotSame;
        if self.shape[ty as usize] == Shape::Enum && !equal {
            self.fail(Why::Mismatch);
        }
        self.used(ty);
        if let Val::Const(a) = left.val {
            if let Val::Const(b) = right.val {
                if ty == NUM {
                    self.fail(Why::NoType);
                }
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
        if equal {
            let not = if op == Tok::Same { 0 } else { NOT };
            if let Val::Const(n) = right.val {
                if n < 128 {
                    let r = self.left_reg(left);
                    self.top = base;
                    return plain(Val::Test(IE | r << 8 | not | n), BOOL);
                }
            }
            if let Val::Const(n) = left.val {
                if n < 128 {
                    let r = self.any_reg(right);
                    self.top = base;
                    return plain(Val::Test(IE | r << 8 | not | n), BOOL);
                }
            }
        }
        let a = self.left_reg(left);
        let b = self.right_reg(right);
        self.top = base;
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

    // For loops: is the count still below the limit?
    pub fn compare_less(&mut self, count: Val, limit: Expr) -> Expr {
        let base = self.top;
        let open = self.count[limit.ty as usize];
        let e = self.compare(Tok::Less, plain(count, limit.ty), limit, base);
        // that alone doesn't make it matter what type they are
        self.count[limit.ty as usize] = open;
        e
    }

    pub fn arithmetic(&mut self, op: Tok, left: Expr, right: Expr, base: u16) -> Expr {
        let shift = op == Tok::Shl || op == Tok::Shr;
        let bits = op == Tok::And || op == Tok::Or || op == Tok::Xor;
        let mut ty = self.real(left.ty);
        if shift {
            self.number_type(right.ty);
            self.used(right.ty);
        } else {
            ty = self.both(left.ty, right.ty);
            self.check_value(left, ty);
            self.check_value(right, ty);
        }
        if !bits || ty != BOOL {
            self.number_type(ty);
        }
        self.used(ty);
        if let Val::Const(b) = right.val {
            if b == 0 && (op == Tok::Slash || op == Tok::Percent) {
                self.fail(Why::Zero);
            }
            if shift && (b > 15 || b > 7 && ty == U8) {
                self.fail(Why::Number);
            }
            if let Val::Const(a) = left.val {
                let n = self.fold(op, a, b);
                if ty == U8 && n > 255 {
                    self.fail(Why::Number);
                }
                return plain(Val::Const(n), ty);
            }
            if op == Tok::Plus || op == Tok::Minus {
                let r = self.left_reg(left);
                self.top = base;
                let to = self.new_reg();
                let n = if op == Tok::Plus || b == 0 { b } else { 65535 - b + 1 };
                if r == to {
                    self.add_number(to, n);
                } else {
                    self.sum(to, r, 0, n);
                }
                return self.narrow(to, ty);
            }
        }
        if let Val::Const(a) = left.val {
            if op == Tok::Plus {
                let r = self.to_reg(right);
                self.add_number(r, a);
                return self.narrow(r, ty);
            }
        }
        let a = self.left_reg(left);
        let mut b = self.right_reg(right);
        if op == Tok::Slash || op == Tok::Percent {
            if let Val::Const(_) = right.val {
            } else {
                self.emit_a(IE, b, 0);
                self.emit(ORIGIN + self.panic_at());
            }
        }
        if shift && ty == U8 && b != 1 {
            // rustc keeps only as many bits of the count as there can be
            self.emit_bc(MV, 3, b);
            self.number(1, 7);
            self.emit_bc(AN, 3, 1);
            b = 3;
        }
        self.top = base;
        let to = self.new_reg();
        match op {
            Tok::Plus => self.emit_abc(AD, to, a, b),
            Tok::Minus => self.emit_abc(SU, to, a, b),
            Tok::Star => self.emit_abc(MU, to, a, b),
            Tok::Slash => self.emit_abc(DV, to, a, b),
            Tok::Percent => self.emit_abc(MD, to, a, b),
            Tok::And => self.two(AN, to, a, b),
            Tok::Or => self.two(OR, to, a, b),
            Tok::Xor => self.two(XR, to, a, b),
            Tok::Shl => self.shift(SH, to, a, b),
            _ => self.shift(SR, to, a, b),
        }
        self.narrow(to, ty)
    }

    // Keep a u8 to its 8 bits.
    fn narrow(&mut self, r: u16, ty: u16) -> Expr {
        if ty == U8 {
            self.number(1, 255);
            self.emit_bc(AN, r, 1);
        }
        plain(Val::Reg(r), ty)
    }

    // These instructions change their first register.
    fn two(&mut self, op: u16, to: u16, a: u16, b: u16) {
        if to == b {
            self.emit_bc(op, to, a);
        } else {
            self.send(to, a);
            self.emit_bc(op, to, b);
        }
    }

    fn shift(&mut self, op: u16, to: u16, a: u16, b: u16) {
        if to == b && to != a {
            self.emit_bc(MV, 3, b);
            self.emit_bc(MV, to, a);
            self.emit_bc(op, to, 3);
        } else {
            self.send(to, a);
            self.emit_bc(op, to, b);
        }
    }

    // A sum of two numbers in the source. Overflow is an error in Rust, so it is here.
    fn fold(&self, op: Tok, a: u16, b: u16) -> u16 {
        let wrong = match op {
            Tok::Plus => a > 65535 - b,
            Tok::Minus => a < b,
            Tok::Star => b != 0 && a > 65535 / b,
            _ => false,
        };
        if wrong {
            self.fail(Why::Number);
        }
        match op {
            Tok::Plus => a + b,
            Tok::Minus => a - b,
            Tok::Star => a * b,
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
        while self.tok == Tok::As {
            self.advance();
            let from = self.real(e.ty);
            let to = self.read_type();
            let small = self.one[from as usize] && !self.is_ref(from) && from != STR && from != BYTES;
            if !small || !self.is_number(to) && !(to == CHAR && from == U8) && to != from {
                self.fail(Why::Mismatch);
            }
            self.used(from);
            if let Val::Test(_) = e.val {
                e = self.hold(e);
            }
            if to == U8 && from != U8 && from != BOOL {
                if let Val::Const(n) = e.val {
                    e = plain(Val::Const(n & 255), U8);
                } else {
                    let r = self.to_reg(e);
                    e = self.narrow(r, U8);
                }
            }
            e.ty = to;
            e.can_set = e.can_set && e.in_var();
        }
        e
    }

    fn unary(&mut self) -> Expr {
        match self.tok {
            Tok::Not => {
                self.advance();
                let e = self.unary();
                self.not(e)
            }
            Tok::Star => {
                self.advance();
                let e = self.unary();
                self.follow(e)
            }
            Tok::And => {
                self.advance();
                let change = self.take(Tok::Mut);
                let e = self.unary();
                if change && !e.can_set {
                    self.fail(Why::NotMut);
                }
                self.reference(e, change)
            }
            Tok::AndAnd => self.fail(Why::NotYet),
            _ => self.postfix(),
        }
    }

    pub fn reference(&mut self, e: Expr, change: bool) -> Expr {
        let ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
        let r = match e.val {
            Val::Local(_) | Val::Fixed(_) | Val::At(_, _) => self.address(e.val),
            _ => {
                // not in memory yet
                if change || !self.one[e.ty as usize] {
                    self.fail(Why::NotYet);
                }
                let top = self.top;
                let r = self.any_reg(e);
                let place = self.new_local(1);
                self.put(r, place);
                self.top = match e.val {
                    Val::Reg(r) => r - 1,
                    _ => top,
                };
                self.address(place)
            }
        };
        plain(Val::Reg(r), ty)
    }

    fn not(&mut self, e: Expr) -> Expr {
        let ty = self.real(e.ty);
        if self.is_number(ty) {
            // what it is depends on how many bits there are
            if ty == NUM {
                self.fail(Why::NoType);
            }
            self.used(ty);
            if let Val::Const(n) = e.val {
                return plain(Val::Const(if ty == U8 { 255 - n } else { !n }), ty);
            }
            let from = self.any_reg(e);
            let mut r = from;
            if let Val::Var(_) = e.val {
                r = self.new_reg();
            }
            self.emit_bc(NT, r, from);
            return self.narrow(r, ty);
        }
        let mut e = self.test(e);
        match e.val {
            Val::Test(w) => {
                e.val = Val::Test(not_jump(w));
            }
            Val::Const(n) => e.val = Val::Const(1 - n),
            _ => {}
        }
        let yes = e.yes;
        e.yes = e.no;
        e.no = yes;
        e
    }

    // what a reference points to
    pub fn follow(&mut self, e: Expr) -> Expr {
        let ty = self.real(e.ty);
        if !self.is_ref(ty) {
            self.fail(Why::Mismatch);
        }
        let r = self.any_reg(e);
        let mut to = plain(Val::At(r, 0), self.inner[ty as usize]);
        to.can_set = self.shape[ty as usize] == Shape::RefMut;
        to
    }

    fn follow_all(&mut self, e: Expr) -> Expr {
        let mut e = e;
        while self.is_ref(e.ty) {
            e = self.follow(e);
        }
        e
    }

    fn postfix(&mut self) -> Expr {
        let base = self.top;
        let mut e = self.primary();
        loop {
            if self.tok == Tok::LBracket {
                self.advance();
                e = self.element(e, base);
            } else if self.tok == Tok::Dot {
                self.advance();
                let name = self.expect_name();
                if self.tok == Tok::LParen || self.tok == Tok::PathSep {
                    e = self.method(e, name, base);
                } else {
                    e = self.follow_all(e);
                    let m = self.find_member(e.ty, name, Member::Field);
                    self.check_member(m);
                    e.val = offset(e.val, self.member_at[m as usize]);
                    e.ty = self.member_ty[m as usize];
                }
            } else {
                return e;
            }
        }
    }

    // `e[`, with the index still to come.
    fn element(&mut self, e: Expr, base: u16) -> Expr {
        let may_change = e.can_set && e.in_var();
        let e = self.follow_all(e);
        let bytes = e.ty == BYTES;
        if !bytes && !self.is_array(e.ty) {
            self.fail(Why::Mismatch);
        }
        let mut from = e.val;
        // the address may have to wait on the stack
        let mut parked = Val::Unit;
        if bytes {
            from = Val::At(self.any_reg(e), 0);
        }
        if let Val::At(r, at) = from {
            if self.is_temp(r) && r >= LAST - 1 {
                let r = self.address(Val::At(r, at));
                parked = self.new_local(1);
                self.put(r, parked);
                self.top = r - 1;
                from = Val::At(2, 0);
            }
        }
        let writes = self.var_writes;
        let i = self.inside();
        if self.var_writes != writes && may_change {
            self.fail(Why::NotYet);
        }
        self.check(i.ty, USIZE);
        self.expect(Tok::RBracket);
        let inner = if bytes { U8 } else { self.inner[e.ty as usize] };
        self.used(inner);
        let count = self.count[e.ty as usize];
        // an index that was checked against this length before needs no second look
        let key = if bytes { 0 } else { steady_key(i) };
        let known = key != 0 && self.is_below(key, count);
        let size = self.size[inner as usize];
        let mut to = plain(from, inner);
        to.can_set = e.can_set && !bytes;
        to.owner = e.owner;
        if let Val::Const(n) = i.val {
            if !bytes {
                if n >= count {
                    self.fail(Why::Index);
                }
                if let Val::Unit = parked {
                    to.val = offset(from, n * size);
                    return to;
                }
            }
        }
        let mut r = self.any_reg(i);
        if let Val::Local(_) = parked {
            self.fetch(2, parked);
        }
        if bytes {
            if let Val::At(p, _) = from {
                self.fetch(1, Val::At(p, 0));
            }
        } else if !known {
            self.number(1, count);
        }
        if bytes || r != 0 && !known {
            self.emit_bc(BA, r, 1);
            self.emit(ORIGIN + self.panic_at());
            self.note_below(key, count);
        }
        self.top = base;
        let dst = self.new_reg();
        if size != 1 {
            let mut to = dst;
            if let Val::At(p, _) = from {
                if p == dst {
                    to = 3;
                }
            }
            self.number(1, size);
            self.emit_abc(MU, to, r, 1);
            r = to;
        }
        match from {
            Val::Local(at) => to.val = self.indexed(dst, SP, r, at),
            Val::At(p, at) => to.val = self.indexed(dst, p, r, at),
            Val::Fixed(at) => {
                self.emit(AW | dst << 8 | r << 4);
                self.fixed(at);
                to.val = Val::At(dst, 0);
            }
            _ => self.fail(Why::NotPlace),
        }
        if bytes {
            to.val = offset(to.val, 1);
        }
        to
    }

    // The place n words after the sum of two registers, with the address in `to`.
    fn indexed(&mut self, to: u16, base: u16, i: u16, n: u16) -> Val {
        if n < 16 {
            self.emit_abc(AD, to, base, i);
            return Val::At(to, n);
        }
        self.sum(to, base, i, n);
        Val::At(to, 0)
    }

    pub fn primary(&mut self) -> Expr {
        let n = self.num;
        let tok = self.tok;
        let at = self.at;
        match tok {
            Tok::LBrace => return self.block(),
            Tok::If | Tok::Match | Tok::While | Tok::Loop | Tok::For => return self.flow(),
            _ => self.advance(),
        }
        match tok {
            Tok::Name => self.name(n, at),
            Tok::Num => {
                // a type can come straight after the number
                let mut ty = NUM;
                if self.tok == Tok::Name && text(self.at - 1) >= 48 {
                    ty = match self.num {
                        N_U16 => U16,
                        N_USIZE => USIZE,
                        N_U8 => U8,
                        _ => NUM,
                    };
                    if ty == NUM || ty == U8 && n > 255 {
                        self.fail(Why::Number);
                    }
                    self.advance();
                }
                plain(Val::Const(n), ty)
            }
            Tok::Char => plain(Val::Const(n), CHAR),
            Tok::Byte => plain(Val::Const(n), U8),
            Tok::Str => self.string(n, self.file),
            Tok::True => plain(Val::Const(1), BOOL),
            Tok::False => plain(Val::Const(0), BOOL),
            Tok::LParen => {
                if self.take(Tok::RParen) {
                    return plain(Val::Unit, UNIT);
                }
                let e = self.inside();
                self.expect(Tok::RParen);
                e
            }
            Tok::LBracket => self.array(Val::Unit),
            Tok::Return => self.return_expr(),
            Tok::Break => {
                if !self.in_loop {
                    self.fail(Why::Break);
                }
                if !ends(self.tok) {
                    self.fail(Why::NotYet);
                }
                self.broke = true;
                self.breaks = self.jump_on(self.breaks);
                plain(Val::Unit, NEVER)
            }
            Tok::Continue => {
                if !self.in_loop {
                    self.fail(Why::Break);
                }
                self.continues = self.jump_on(self.continues);
                plain(Val::Unit, NEVER)
            }
            _ => self.fail_at(Why::Expression, at),
        }
    }

    // The characters go after the fn, and this is their address.
    fn string(&mut self, at: u16, file: u16) -> Expr {
        let i = self.strings as usize;
        if i >= STRINGS {
            self.fail(Why::TooMany);
        }
        let r = self.new_reg();
        self.emit(LW | r);
        self.string_at[i] = at;
        self.string_file[i] = file;
        self.string_use[i] = self.pc;
        self.strings += 1;
        self.emit(0);
        plain(Val::Reg(r), STR)
    }

    pub fn find_local(&self, name: u16) -> u16 {
        let mut i = self.locals;
        while i > 0 {
            i -= 1;
            if self.local_name[i as usize] == name {
                return i;
            }
        }
        LOCALS as u16
    }

    // The expression that comes next is wanted as this type. That says what a type parameter
    // stands for, where nothing else does.
    pub fn wants(&mut self, ty: u16) {
        self.want = ty;
        self.want_at = self.at;
    }

    fn name(&mut self, name: u16, at: u16) -> Expr {
        if name == N_ANY {
            self.fail(Why::Expression);
        }
        let i = self.find_local(name) as usize;
        if i < LOCALS {
            let ty = self.real(self.local_ty[i]);
            let mut e = plain(self.local_val[i], ty);
            e.can_set = self.local_mut[i];
            if !e.can_set {
                e.owner = Owner::Steady;
            }
            return e;
        }
        if at != self.want_at {
            self.want = NONE;
        }
        if name == N_SELF_TYPE {
            if self.this == UNIT {
                self.fail(Why::Unknown);
            }
            return self.in_type(self.this);
        }
        let kind = self.what_is(name);
        let val = self.global_val[name as usize];
        if kind != NOTHING {
            self.check_seen(self.global_ty[name as usize]);
        }
        match kind {
            IS_CONST => {
                let ty = self.global_ty[name as usize] & 0xFF;
                if ty == STR {
                    return self.string(self.string_at[val as usize], self.string_file[val as usize]);
                }
                plain(Val::Const(val), ty)
            }
            IS_FN => self.call(val, plain(Val::Unit, UNIT), self.top),
            IS_TYPE => self.in_type(val),
            _ => self.machine_call(name),
        }
    }

    // After the name of a type: a struct's value, a variant, or a function that belongs to it.
    fn in_type(&mut self, ty: u16) -> Expr {
        let mut ty = ty;
        if self.shape[ty as usize] == Shape::Template {
            // Which of the types made from it: the one that is wanted here, if `::<` doesn't
            // say. For a fn it can stay open, as the arguments may say.
            let want = self.want;
            if want != NONE && self.inner[want as usize] == ty && self.is_made(want) {
                ty = want;
            }
        }
        if self.tok == Tok::LBrace && self.shape[ty as usize] == Shape::Struct && !self.no_struct {
            return self.struct_value(ty);
        }
        if !self.take(Tok::PathSep) {
            self.fail(Why::Expression);
        }
        if self.take(Tok::Less) {
            if self.shape[ty as usize] != Shape::Template {
                ty = self.inner[ty as usize];
                if ty < FIRST_TYPE {
                    self.fail(Why::Expected);
                }
            }
            let n = self.type_list(NONE);
            ty = self.made_from(ty, n);
            self.expect(Tok::PathSep);
        }
        let name = self.expect_name();
        let m = self.find_member(ty, name, Member::Variant);
        if m != 0 {
            return self.variant(ty, m as usize);
        }
        let f = self.find_method(ty, name);
        self.of_type = ty;
        self.call(f, plain(Val::Unit, UNIT), self.top)
    }

    fn temporary(&self, place: Val, ty: u16) -> Expr {
        Expr { val: place, ty, can_set: true, owner: Owner::Fresh, yes: 0, no: 0 }
    }

    // Read an expression and put its value in a place.
    fn value_to(&mut self, place: Val, ty: u16) {
        let top = self.top;
        if self.tok == Tok::LBracket {
            // an array can be made where it has to go
            self.advance();
            let e = self.array(place);
            self.check_value(e, ty);
            if self.tok != Tok::Comma && self.tok != Tok::RBrace && self.tok != Tok::RParen {
                self.fail(Why::NotYet);
            }
        } else {
            self.wants(ty);
            let e = self.inside();
            self.check_value(e, ty);
            self.set(place, e);
        }
        self.top = top;
    }

    fn struct_value(&mut self, ty: u16) -> Expr {
        self.advance();
        let place = self.new_place(ty);
        let mut seen = no_seen();
        while !self.take(Tok::RBrace) {
            let mark = self.mark();
            let name = self.expect_name();
            let m = self.find_member(ty, name, Member::Field) as usize;
            self.check_member(m as u16);
            if !seen.add(self.member_info[m] & 0xFF) {
                self.fail(Why::Twice);
            }
            // `a` is short for `a: a`
            if !self.take(Tok::Colon) {
                self.reread(&mark);
            }
            self.value_to(offset(place, self.member_at[m]), self.member_ty[m]);
            if !self.take(Tok::Comma) {
                self.expect(Tok::RBrace);
                break;
            }
        }
        if seen.count != self.count[ty as usize] {
            self.fail(Why::Missing);
        }
        self.temporary(place, ty)
    }

    fn variant(&mut self, ty: u16, m: usize) -> Expr {
        let n = self.member_at[m];
        if self.one[ty as usize] {
            return plain(Val::Const(n), ty);
        }
        let place = self.new_place(ty);
        let count = self.member_info[m];
        if count != 0 {
            self.expect(Tok::LParen);
            let mut at = 1;
            for i in 0..count {
                let part = self.payload_ty[(self.member_ty[m] + i) as usize];
                self.value_to(offset(place, at), part);
                at += self.size[part as usize];
                if i + 1 != count {
                    self.expect(Tok::Comma);
                }
            }
            self.take(Tok::Comma);
            self.expect(Tok::RParen);
        }
        self.number(2, n);
        self.put(2, place);
        self.temporary(place, ty)
    }

    // ---- calls ----

    // `e.name(`, with the arguments still to come.
    fn method(&mut self, e: Expr, name: u16, base: u16) -> Expr {
        let mut ty = self.real(e.ty);
        while self.is_ref(ty) {
            ty = self.real(self.inner[ty as usize]);
        }
        if name == N_LEN && (ty == STR || ty == BYTES || self.is_array(ty)) {
            self.no_arguments();
            if self.is_array(ty) {
                self.top = base;
                return plain(Val::Const(self.count[ty as usize]), USIZE);
            }
            let e = self.follow_all(e);
            let r = self.any_reg(e);
            return plain(Val::Reg(self.load_from(r, 0, base)), USIZE);
        }
        if name == N_AS_BYTES && ty == STR {
            self.no_arguments();
            let mut e = self.follow_all(e);
            e.ty = BYTES;
            e.can_set = e.can_set && e.in_var();
            return e;
        }
        let f = self.find_method(ty, name);
        if !self.fn_self[f as usize] {
            self.fail(Why::Unknown);
        }
        self.of_type = ty;
        self.want = NONE;
        self.call(f, e, base)
    }

    fn no_arguments(&mut self) {
        self.expect(Tok::LParen);
        self.expect(Tok::RParen);
    }

    fn load_from(&mut self, r: u16, n: u16, base: u16) -> u16 {
        self.top = base;
        let to = self.new_reg();
        self.fetch(to, Val::At(r, n));
        to
    }

    // The value before the dot, as the method wants it. If it wants a reference to a place whose
    // address can be worked out later, it gets the place, and `this_place` says so.
    fn receiver(&mut self, e: Expr, want: u16) -> Expr {
        let ty = self.real(e.ty);
        self.this_place = false;
        if !self.is_ref(want) {
            let e = self.follow_all(e);
            return e;
        }
        let mut e = e;
        e.ty = ty;
        while self.is_ref(e.ty) && self.is_ref(self.inner[e.ty as usize]) {
            e = self.follow(e);
        }
        if self.is_ref(e.ty) {
            return e;
        }
        let change = self.shape[want as usize] == Shape::RefMut;
        if change && !e.can_set {
            self.fail(Why::NotMut);
        }
        if self.waits(e.val) {
            self.this_place = true;
            e.ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
            return e;
        }
        self.reference(e, change)
    }

    // Is this a place that stays where it is while other things are worked out? One that is
    // reached through a variable does, if nothing can change the variable.
    fn waits(&self, val: Val) -> bool {
        match val {
            Val::Local(_) | Val::Fixed(_) => true,
            Val::At(r, _) => {
                if self.is_temp(r) {
                    return false;
                }
                let mut i = self.locals as usize;
                while i > 0 {
                    i -= 1;
                    if let Val::Var(v) = self.local_val[i] {
                        if v == r {
                            return !self.local_mut[i];
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    // What goes in THIS for a call: `e` as it is, or kept in the frame until the arguments are
    // in their registers. Nothing if it is this fn's own self.
    fn this_value(&mut self, e: Expr) -> Expr {
        let mut e = e;
        if !self.one[self.real(e.ty) as usize] {
            // passed by its address
            e.val = self.owned(e);
            self.this_place = true;
        }
        if self.fn_self[self.f as usize] {
            let own = match e.val {
                Val::Var(THIS) => !self.this_place,
                Val::At(THIS, 0) => self.this_place,
                _ => false,
            };
            if own {
                return plain(Val::Unit, UNIT);
            }
        }
        if self.this_place {
            if !self.waits(e.val) {
                let r = self.address(e.val);
                e.val = self.new_local(1);
                self.put(r, e.val);
                self.this_place = false;
            }
            return e;
        }
        match e.val {
            Val::Const(_) => {}
            Val::Var(_) => if e.can_set {
                e = self.hold(e);
            },
            _ => {}
        }
        match e.val {
            Val::Const(_) | Val::Var(_) => {}
            _ => {
                let r = self.to_reg(e);
                e.val = self.new_local(1);
                self.put(r, e.val);
            }
        }
        e
    }

    // Fill THIS before a call. With `pushed`, the stack is one deeper than the frame says.
    fn this_in(&mut self, e: Expr, place: bool, pushed: bool) {
        let mut val = e.val;
        if pushed {
            if let Val::Local(n) = val {
                val = Val::Local(n + 1);
            }
        }
        if place {
            self.address_in(THIS, val);
            return;
        }
        match val {
            Val::Const(n) => self.number(THIS, n),
            _ => self.fetch(THIS, val),
        }
    }

    // Registers in use are kept in the frame while the fn runs, as its arguments take their
    // place. `first` is the value before a dot, if there is one.
    //
    // A fn with type parameters is made for the types it is called with. What they are shows as
    // the arguments are read, so until then it isn't known what it gives.
    pub fn call(&mut self, f: u16, first: Expr, base: u16) -> Expr {
        let mut i = f as usize;
        if f == self.main {
            self.fail(Why::NotYet);
        }
        let made = self.fn_at[i] == TEMPLATE;
        let own = self.tps;
        let result = self.want;
        let mut this_ty = self.of_type;
        self.of_type = NONE;
        if made {
            this_ty = self.template(i, this_ty);
        }
        let frame = self.frame;
        for r in FIRST..base + 1 {
            let place = self.new_local(1);
            self.put(r, place);
        }
        let params = self.fn_params[i];
        let mut ty = self.fn_result[i];
        let mut wide = Val::Unit;
        let mut all = 0;
        if !made {
            all = self.arguments(i);
            wide = self.result_place(ty);
        }
        // more than the registers for them hold: they wait in the frame
        let many = all > ARGS;
        let mut slots = Val::Unit;
        if many {
            slots = self.new_local(all);
        }
        let mut n = 0;
        let mut k = 0; // the arguments that are in registers
        let mut this = plain(Val::Unit, UNIT);
        let mut place = false;
        let mut open = first.ty != UNIT;
        if !open {
            self.expect(Tok::LParen);
        }
        self.top = FIRST - 1;
        while self.tok != Tok::RParen || open {
            let mut want = 0;
            if made {
                want = self.param_type(i, n, own, this_ty, NONE);
                if want == NONE {
                    self.fail(Why::Arguments);
                }
            } else {
                if n >= params && !open {
                    self.fail(Why::Arguments);
                }
                want = self.param_ty[(self.fn_first[i] + n) as usize];
            }
            if n == 0 && self.fn_self[i] {
                // self, which the value before the dot is for
                self.this_place = false;
                let e = if open { self.receiver(first, want) } else { self.inside() };
                self.check_value(e, want);
                this = self.this_value(e);
                place = self.this_place;
                self.top = FIRST - 1;
                n = 1;
                if open {
                    self.expect(Tok::LParen);
                    open = false;
                    continue;
                }
            } else {
                if open {
                    self.fail(Why::Unknown);
                }
                if want != NEVER {
                    self.wants(want);
                }
                let e = self.inside();
                if want == NEVER {
                    // the argument says what a type parameter stands for
                    want = self.param_type(i, n, own, this_ty, e.ty);
                    if want == NEVER {
                        // or, for a number without a type, what the call should give
                        self.result_type(i, own, this_ty, result);
                        want = self.param_type(i, n, own, this_ty, NONE);
                        if want == NEVER {
                            self.fail(Why::NoType);
                        }
                    }
                }
                self.check_value(e, want);
                let r = self.argument(e);
                if many {
                    self.put(r, offset(slots, k));
                    self.top = FIRST - 1;
                }
                n += 1;
                k += 1;
            }
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.expect(Tok::RParen);
        if made {
            if self.param_type(i, n, own, this_ty, NONE) != NONE {
                self.fail(Why::Arguments);
            }
            i = self.made_fn(i, own, this_ty, result) as usize;
            self.tps = own;
            ty = self.fn_result[i];
            all = self.arguments(i);
            if all > ARGS {
                self.fail(Why::TooMany);
            }
            wide = self.result_place(ty);
        } else if n != params {
            self.fail(Why::Arguments);
        }
        if k != all {
            let r = self.new_reg();
            self.address_in(r, wide);
            if many {
                self.put(r, offset(slots, k));
            }
        }
        let kept = self.frame;
        if many {
            // the last ones go where variables are
            for r in LAST + 1..FIRST + all {
                if r >= self.vars {
                    let place = self.new_local(1);
                    self.put(r, place);
                }
            }
            for j in 0..all {
                self.fetch(FIRST + j, offset(slots, j));
            }
        }
        // what never comes back doesn't need the way back kept
        if ty != NEVER {
            self.calls = true;
        }
        self.writes += 1;
        let mut pushed = false;
        if this.ty != UNIT {
            // this fn's own self is there, or a variable
            pushed = self.fn_self[self.f as usize] || self.vars == LAST && self.last == LAST;
            if pushed {
                self.emit(PU | THIS);
            } else {
                self.this_used = true;
            }
            self.this_in(this, place, pushed);
        }
        let place = self.fn_at[i];
        if place >= PLACED {
            let distance = self.pc + 1 - (place - PLACED);
            if distance <= 2048 {
                self.emit(CL | 4096 - distance);
            } else {
                self.emit(CX);
                self.emit(ORIGIN + place - PLACED);
            }
        } else {
            self.fn_at[i] = self.jump(CX, place);
        }
        if pushed {
            self.emit(PO | THIS);
        }
        if many {
            let mut at = kept;
            for r in LAST + 1..FIRST + all {
                if r >= self.vars {
                    self.fetch(r, Val::Local(at));
                    at += 1;
                }
            }
        }
        self.top = base;
        let mut e = plain(Val::Unit, ty);
        if k != all {
            e = self.temporary(wide, ty);
        } else if ty != UNIT && ty != NEVER {
            let r = self.new_reg();
            if r != FIRST {
                self.emit_bc(MV, r, FIRST);
            }
            e.val = Val::Reg(r);
        }
        if ty != NEVER {
            for r in FIRST..base + 1 {
                self.fetch(r, Val::Local(frame + r - FIRST));
            }
        }
        // what it gives may be in the frame, or point to something there
        if !self.has_ref[ty as usize] {
            match wide {
                Val::Local(at) => self.frame = at + self.size[ty as usize],
                _ => self.frame = frame,
            }
        }
        e
    }

    // Where a fn puts what it gives, if that doesn't fit a register.
    fn result_place(&mut self, ty: u16) -> Val {
        if !self.one[ty as usize] && ty != UNIT && ty != NEVER {
            return self.new_place(ty);
        }
        Val::Unit
    }

    // ---- functions with type parameters ----

    // Go and read where a fn with type parameters is, from `at` on. There its type parameters
    // have a meaning: they are the ones from `base` on.
    fn enter(&mut self, f: usize, at: u16, base: u16, this: u16) {
        self.back = self.mark();
        self.back_file = self.file;
        self.back_this = self.this;
        self.back_base = self.tp_base;
        self.back_end = self.tp_end;
        self.this = this;
        self.tp_base = base;
        self.tp_end = self.tps;
        self.binding = true;
        self.go_to(self.fn_name[f] >> 12, at);
    }

    fn exit(&mut self) {
        let mark = self.back;
        self.this = self.back_this;
        self.tp_base = self.back_base;
        self.tp_end = self.back_end;
        self.binding = false;
        self.come_back(&mark, self.back_file);
    }

    // Start on a call of one. Its type parameters stand for nothing yet, but for the ones that
    // `::<` gives, and the ones of its impl that show from `of`, the type it is called on. Gives
    // the type of the impl, or NEVER if that is not known yet.
    fn template(&mut self, f: usize, of: u16) -> u16 {
        let first = self.binds;
        let base = self.tps;
        let mut n = 0;
        if self.take(Tok::PathSep) {
            self.expect(Tok::Less);
            n = self.type_list(NONE);
            for k in 0..n {
                self.add_bind(self.given_ty[(self.given - n + k) as usize]);
            }
            self.given -= n;
        }
        let mut this = if of == NONE { UNIT } else { of };
        if self.fn_first[f] != 0 {
            self.enter(f, self.fn_first[f], base, UNIT);
            self.type_params(0, 0);
            this = self.impl_self(of);
            self.exit();
        }
        self.enter(f, self.fn_result[f], base, UNIT);
        self.advance();
        if self.tok == Tok::Less {
            self.type_params(first, n);
        } else if n != 0 {
            self.fail(Why::Arguments);
        }
        self.exit();
        self.binds = first;
        this
    }

    // After the type parameters of an impl: the type it is for, as far as `hint` shows what
    // they stand for.
    fn impl_self(&mut self, hint: u16) -> u16 {
        if self.tok == Tok::Name && self.global_ty[self.num as usize] & KIND == IS_TRAIT {
            self.advance();
            self.expect(Tok::For);
        }
        self.hint = hint;
        self.read_type()
    }

    // The type of parameter `n` of a fn with type parameters, read where the fn is. A type
    // parameter that stands for nothing yet takes its meaning from `hint`, the type of the value
    // that is given. NEVER if it is still not known, and NONE if there is no such parameter.
    fn param_type(&mut self, f: usize, n: u16, base: u16, this: u16, hint: u16) -> u16 {
        self.enter(f, self.fn_result[f], base, this);
        self.advance();
        self.skip_angles();
        self.advance();
        let mut ty = NONE;
        let mut k = 0;
        while self.tok != Tok::RParen && k <= n {
            let by_ref = self.take(Tok::And);
            let change = self.take(Tok::Mut);
            if self.take_name(N_SELF) {
                ty = this;
                if by_ref && ty != NEVER {
                    ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, ty, 0);
                }
            } else {
                self.advance();
                self.expect(Tok::Colon);
                if k == n {
                    self.hint = hint;
                }
                ty = self.read_type();
            }
            self.take(Tok::Comma);
            k += 1;
        }
        self.exit();
        if k <= n { NONE } else { ty }
    }

    // Read what a fn with type parameters gives. A type parameter that stands for nothing yet
    // takes its meaning from `want`, the type that the call should give.
    fn result_type(&mut self, f: usize, base: u16, this: u16, want: u16) {
        self.enter(f, self.fn_result[f], base, this);
        self.until_brace_or(Tok::Arrow);
        if self.take(Tok::Arrow) {
            self.hint = want;
            self.read_type();
        }
        self.exit();
    }

    // The arguments were read. Find the fn that was made for these types, or make it: note it
    // again, where it is, with its type parameters standing for them.
    fn made_fn(&mut self, f: usize, base: u16, this: u16, want: u16) -> u16 {
        let mut this = this;
        if this == NEVER {
            self.enter(f, self.fn_first[f], base, UNIT);
            self.skip_angles();
            this = self.impl_self(NONE);
            self.exit();
        }
        let count = self.tps - base;
        self.result_type(f, base, this, want);
        let mut known = this != NEVER;
        for k in 0..count {
            if self.tp_ty[(base + k) as usize] == NONE {
                known = false;
            }
        }
        let mut g = 0;
        while g < self.fns && known {
            let j = g as usize;
            if self.fn_taken[j] == MADE | f as u16 {
                let more = (self.fn_first[j] + self.fn_params[j]) as usize;
                let mut same = self.param_ty[more] == this;
                for k in 0..count {
                    if self.bind[(self.param_ty[more + 1] + k) as usize] != self.tp_ty[(base + k) as usize] {
                        same = false;
                    }
                }
                if same {
                    break;
                }
            }
            g += 1;
        }
        if !known {
            self.fail(Why::NoType);
        }
        if g == self.fns {
            self.enter(f, self.fn_result[f], base, this);
            self.binding = false;
            self.making = true;
            self.note_fn(this);
            self.making = false;
            self.fn_taken[g as usize] = MADE | f as u16;
            self.add_param(this);
            self.add_param(self.binds);
            for k in 0..count {
                self.add_bind(self.tp_ty[(base + k) as usize]);
            }
            self.keep = self.types;
            self.exit();
        }
        g
    }

    // A value that is passed by its address. It has to stay the same while the fn runs, as the fn
    // uses it where it is.
    fn owned(&mut self, e: Expr) -> Val {
        if e.owner == Owner::Fresh {
            return e.val;
        }
        if !self.can_copy[e.ty as usize] {
            self.fail(Why::NotCopy);
        }
        if e.owner == Owner::Steady {
            return e.val;
        }
        let place = self.new_place(e.ty);
        self.copy_words(place, e.val, self.size[e.ty as usize]);
        // the register with its old address is free again
        if let Val::At(r, _) = e.val {
            if self.is_temp(r) {
                self.top = r - 1;
            }
        }
        place
    }

    fn argument(&mut self, e: Expr) -> u16 {
        let ty = self.real(e.ty);
        if ty == UNIT {
            self.fail(Why::NotYet);
        }
        if ty == NEVER || self.one[ty as usize] {
            if ty == NEVER {
                self.drop_value(e);
                return self.new_reg();
            }
            return self.to_reg(e);
        }
        let place = self.owned(e);
        self.address(place)
    }

    fn return_expr(&mut self) -> Expr {
        let top = self.top;
        if ends(self.tok) {
            self.check(UNIT, self.result);
        } else {
            self.wants(self.result);
            let e = self.expr();
            self.give(e);
        }
        self.returns = self.jump_on(self.returns);
        self.top = top;
        plain(Val::Unit, NEVER)
    }

    // Put a fn's result where its caller looks for it.
    pub fn give(&mut self, e: Expr) {
        self.check_value(e, self.result);
        let ty = self.real(e.ty);
        if ty == UNIT || ty == NEVER {
            self.drop_value(e);
            return;
        }
        if self.one[ty as usize] {
            let r = self.any_reg(e);
            self.send(FIRST, r);
            return;
        }
        let place = self.result_at;
        let mut to = 0;
        if let Val::Var(r) = place {
            to = r;
        } else {
            to = self.new_reg();
            self.fetch(to, place);
        }
        if e.owner != Owner::Fresh && !self.can_copy[ty as usize] {
            self.fail(Why::NotCopy);
        }
        self.copy_words(Val::At(to, 0), e.val, self.size[ty as usize]);
    }

    // What machine.rs has. On the computer each of these is an instruction or so.
    fn machine_call(&mut self, name: u16) -> Expr {
        if self.tok != Tok::LParen || name < N_TEXT || name > N_KEY || self.sees & MACHINE == 0 {
            self.fail(Why::Unknown);
        }
        self.advance();
        let base = self.top;
        match name {
            N_TEXT => {
                let e = self.word_argument();
                let from = self.any_reg(e);
                self.top = base;
                let r = self.new_reg();
                self.emit_bc(TX, r, from);
                self.end_call(Val::Reg(r), U16)
            }
            N_LOAD => {
                let e = self.word_argument();
                let from = self.any_reg(e);
                let r = self.load_from(from, 0, base);
                self.end_call(Val::Reg(r), U16)
            }
            N_STORE => {
                let at = self.word_argument();
                let at = self.hold(at);
                self.expect(Tok::Comma);
                let word = self.word_argument();
                let r = self.any_reg(word);
                match at.val {
                    Val::Const(n) => {
                        self.number(1, n);
                        self.put(r, Val::At(1, 0));
                    }
                    Val::Reg(a) => self.put(r, Val::At(a, 0)),
                    Val::Var(a) => self.put(r, Val::At(a, 0)),
                    _ => self.fail(Why::Mismatch),
                }
                self.top = base;
                self.end_call(Val::Unit, UNIT)
            }
            N_TEXT_LEN => {
                let r = self.new_reg();
                self.emit(LN | r);
                self.end_call(Val::Reg(r), U16)
            }
            N_TEXT_FILE => {
                let e = self.word_argument();
                let r = self.any_reg(e);
                self.emit(TF | r);
                self.writes += 1;
                self.top = base;
                self.end_call(Val::Unit, UNIT)
            }
            N_COPY => {
                // three numbers, into R1 to R3
                let from = self.word_argument();
                let from = self.hold(from);
                self.expect(Tok::Comma);
                let to = self.word_argument();
                let to = self.hold(to);
                self.expect(Tok::Comma);
                let count = self.word_argument();
                let r = self.any_reg(count);
                self.emit_bc(MV, 3, r);
                self.simple_to(1, from);
                self.simple_to(2, to);
                self.emit(CP);
                self.writes += 1;
                self.top = base;
                self.end_call(Val::Unit, UNIT)
            }
            N_HALT => {
                self.emit(JX);
                self.emit(ORIGIN + self.halt_at());
                self.end_call(Val::Unit, NEVER)
            }
            N_CALL => {
                let e = self.word_argument();
                let from = self.any_reg(e);
                if base >= FIRST {
                    self.fail(Why::NotYet);
                }
                self.emit(CR | from);
                self.calls = true;
                self.writes += 1;
                self.top = base;
                let r = self.new_reg();
                self.end_call(Val::Reg(r), U16)
            }
            _ => {
                let r = self.new_reg();
                self.emit(KY | r);
                self.writes += 1;
                self.end_call(Val::Reg(r), U16)
            }
        }
    }

    // A value from `hold`, in this register, without using another.
    fn simple_to(&mut self, reg: u16, e: Expr) {
        if let Val::Const(n) = e.val {
            self.number(reg, n);
        } else {
            self.fetch(reg, e.val);
        }
    }

    fn word_argument(&mut self) -> Expr {
        let e = self.inside();
        self.check_value(e, U16);
        e
    }

    fn end_call(&mut self, val: Val, ty: u16) -> Expr {
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        plain(val, ty)
    }

    // ---- arrays ----

    // After the [. It goes in a new place, or in the one given.
    fn array(&mut self, place: Val) -> Expr {
        if self.tok == Tok::RBracket {
            self.fail(Why::NotYet);
        }
        let top = self.top;
        let mut place = place;
        let mut given = true;
        if let Val::Unit = place {
            given = false;
        }
        let items = self.count_items();
        let first = self.inside();
        let mut ty = self.real(first.ty);
        if self.take(Tok::Semi) {
            let count = self.const_word();
            self.expect(Tok::RBracket);
            let all = self.make_type(Shape::Array, ty, count);
            if !self.can_copy[ty as usize] {
                self.fail(Why::NotCopy);
            }
            if !given {
                place = self.new_place(all);
            }
            if count != 0 {
                self.fill(place, first, count);
            }
            self.top = top;
            return self.temporary(place, all);
        }
        let size = self.size[ty as usize];
        let all = self.make_type(Shape::Array, ty, items);
        if !given {
            place = self.new_place(all);
        }
        let mut e = first;
        let mut n = 0;
        loop {
            self.set(offset(place, n * size), e);
            self.top = top;
            n += 1;
            if !self.take(Tok::Comma) || self.tok == Tok::RBracket {
                break;
            }
            e = self.inside();
            let before = ty;
            ty = self.both(ty, e.ty);
            if before == NUM && ty == U8 {
                self.fail(Why::NoType);
            }
            self.check_value(e, ty);
        }
        self.expect(Tok::RBracket);
        let all = self.make_type(Shape::Array, ty, items);
        self.temporary(place, all)
    }

    // Look ahead to count the values up to the ], as their place is needed before the first is put.
    fn count_items(&mut self) -> u16 {
        let mark = self.mark();
        let mut n = 1;
        let mut depth = 0u16;
        loop {
            match self.tok {
                Tok::End => self.fail(Why::Expected),
                Tok::LBracket | Tok::LParen | Tok::LBrace => depth += 1,
                Tok::RBracket | Tok::RParen | Tok::RBrace => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                Tok::Semi => {
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            let comma = self.tok == Tok::Comma && depth == 0;
            self.advance();
            if comma && self.tok != Tok::RBracket {
                n += 1;
            }
        }
        self.reread(&mark);
        n
    }

    // Put `count` copies of a value in a place.
    fn fill(&mut self, place: Val, e: Expr, count: u16) {
        let size = self.size[e.ty as usize];
        if !self.one[e.ty as usize] {
            self.set(place, e);
            self.address_in(1, place);
            self.spread(size, size * count);
            return;
        }
        let mut place = place;
        let mut words = count;
        let from = self.pc;
        let fixes = self.fixes;
        if let Val::Const(n) = e.val {
            // arrays next to each other with the same number are filled together
            if self.filled_to == self.pc && self.landed != self.pc && self.filled_with == n
                && same_place(offset(self.filled_at, self.filled_words), place) {
                self.pc = self.filled_from;
                self.fixes = self.filled_fixes;
                place = self.filled_at;
                words += self.filled_words;
            } else {
                self.filled_from = from;
                self.filled_fixes = fixes;
                self.filled_at = place;
                self.filled_with = n;
            }
            self.filled_words = words;
        }
        let r = self.any_reg(e);
        self.address_in(1, place);
        for n in 0..if words < 16 { words } else { 16 } {
            self.put(r, Val::At(1, n));
        }
        if words > 16 {
            self.spread(16, words);
        }
        self.filled_to = if let Val::Const(_) = e.val { self.pc } else { 0 };
    }

    // The first words from R1 on are there. Copy all there is until there are enough: each copy
    // doubles it.
    fn spread(&mut self, first: u16, words: u16) {
        self.number(3, first);
        let left = self.new_reg();
        let start = self.here();
        self.emit_abc(AD, 2, 1, 3);
        self.number(left, words);
        self.emit_abc(SU, left, left, 3);
        let last = self.jump(BA | 3 << 4 | left, 0);
        self.emit(CP);
        self.emit_abc(AD, 3, 3, 3);
        self.jump_back(start);
        self.land(last);
        self.emit_bc(MV, 3, left);
        self.emit(CP);
        self.writes += 1;
    }
}

impl Expr {
    // Is it in the register of a variable, which something else may change?
    pub fn in_var(&self) -> bool {
        if let Val::Var(_) = self.val {
            return true;
        }
        false
    }
}
