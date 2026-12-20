// Operators, calls, and everything else that gives a value.
//
// While an expression is read, the registers up to `top` hold values that are still wanted.
// What it gives is in the next one, or is a place whose address is in the next one, or takes no
// register at all.
use super::*;
use code::*;

// No more to come from the expression before this token.
pub fn ends(tok: Tok) -> bool {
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
    pub fn inside(&mut self) -> Expr {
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
    fn strength(&self) -> u32 {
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

    fn binary(&mut self, least: u32) -> Expr {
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
                // what is on the right of an == is of the same type, if it doesn't say
                self.wants(left.ty);
                let mut right = self.binary(strength + 1);
                if self.var_writes != writes && left.can_set {
                    // the right side may have changed the variable on the left
                    if !self.one[left.ty as usize] {
                        self.fail(Why::NotYet);
                    }
                    self.go_back(&mark);
                    left = plain(Val::Reg(self.to_reg(left)), left.ty);
                    self.wants(left.ty);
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
    fn logic(&mut self, right: Expr, yes: u32, no: u32) -> Expr {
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
            // only == has a use for it, and takes it where it is
            return e;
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

    fn number_type(&self, ty: u32) {
        if !self.is_number(ty) && ty != NEVER {
            self.fail(Why::Mismatch);
        }
    }

    // The left side of an operator, in a register. R2 is free for it.
    fn left_reg(&mut self, left: Expr) -> u32 {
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
    fn right_reg(&mut self, right: Expr) -> u32 {
        if let Val::Const(n) = right.val {
            if n == 0 {
                return 0;
            }
            self.number(1, n);
            return 1;
        }
        self.any_reg(right)
    }

    fn compare(&mut self, op: Tok, left: Expr, right: Expr, base: u32) -> Expr {
        let ty = self.both(left.ty, right.ty);
        self.check_value(left, ty);
        self.check_value(right, ty);
        if !self.can_compare[ty as usize] && ty != STR {
            self.fail(Why::Mismatch);
        }
        let equal = op == Tok::Same || op == Tok::NotSame;
        let wide = !self.one[ty as usize] || ty == STR;
        if (wide || self.shape[ty as usize] == Shape::Enum) && !equal {
            self.fail(Why::Mismatch);
        }
        self.used(ty);
        if wide {
            // Word after word. The words that a variant doesn't use are 0 in a type that can be
            // compared, so two that are equal have the same words.
            if ty == STR {
                // its length, and as many characters as that says
                let a = self.left_reg(left);
                let b = self.any_reg(right);
                self.emit_bc(MV, 1, a);
                self.emit_bc(MV, 2, b);
                self.emit_abc(LD, 3, 1, 0);
                self.emit_a(AI, 3, 1);
            } else {
                self.address_in(1, left.val);
                self.address_in(2, right.val);
                self.number(3, self.size[ty as usize]);
            }
            self.copies[0] = self.jump(CX, self.copies[0]);
            self.calls = true;
            self.top = base;
            let r = self.new_reg();
            self.emit_bc(MV, r, 3);
            return plain(Val::Test(IE | r << 8 | if op == Tok::Same { 0 } else { NOT }), BOOL);
        }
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
                return plain(Val::Const(yes as u32), BOOL);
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

    pub fn arithmetic(&mut self, op: Tok, left: Expr, right: Expr, base: u32) -> Expr {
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
            if shift && (b > 31 || b > 15 && ty == U16 || b > 7 && ty == U8) {
                self.fail(Why::Number);
            }
            if let Val::Const(a) = left.val {
                let n = self.fold(op, a, b);
                if ty == U8 && n > 255 || ty == U16 && n > 65535 {
                    self.fail(Why::Number);
                }
                return plain(Val::Const(n), ty);
            }
            if op == Tok::Plus || op == Tok::Minus {
                let r = self.left_reg(left);
                self.top = base;
                let to = self.new_reg();
                let n = if op == Tok::Plus || b == 0 { b } else { 4294967295 - b + 1 };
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
        if shift && (ty == U8 || ty == U16) && b != 1 {
            // rustc keeps only as many bits of the count as there can be
            self.emit_bc(MV, 3, b);
            self.number(1, if ty == U8 { 7 } else { 15 });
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

    // Keep a narrow result within its declared width.
    fn narrow(&mut self, r: u32, ty: u32) -> Expr {
        if ty == U8 || ty == U16 {
            self.number(1, if ty == U8 { 255 } else { 65535 });
            self.emit_bc(AN, r, 1);
        }
        plain(Val::Reg(r), ty)
    }

    // These instructions change their first register.
    fn two(&mut self, op: u32, to: u32, a: u32, b: u32) {
        if to == b {
            self.emit_bc(op, to, a);
        } else {
            self.send(to, a);
            self.emit_bc(op, to, b);
        }
    }

    fn shift(&mut self, op: u32, to: u32, a: u32, b: u32) {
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
    fn fold(&self, op: Tok, a: u32, b: u32) -> u32 {
        let wrong = match op {
            Tok::Plus => a > 4294967295 - b,
            Tok::Minus => a < b,
            Tok::Star => b != 0 && a > 4294967295 / b,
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
            if (to == U8 || to == U16) && from != to && from != BOOL {
                if let Val::Const(n) = e.val {
                    e = plain(Val::Const(n & if to == U8 { 255 } else { 65535 }), to);
                } else {
                    let r = self.to_reg(e);
                    e = self.narrow(r, to);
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
                return plain(Val::Const(if ty == U8 { 255 - n } else if ty == U16 { 65535 - n } else { !n }), ty);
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
        if self.is_from(ty, N_BOX) {
            // a Box is the address of what is in it
            let mut first = e;
            first.ty = USIZE;
            let r = self.any_reg(first);
            let mut to = plain(Val::At(r, 0), self.bind[self.bound[ty as usize] as usize]);
            to.can_set = e.can_set;
            return to;
        }
        if !self.is_ref(ty) {
            self.fail(Why::Mismatch);
        }
        let r = self.any_reg(e);
        let mut to = plain(Val::At(r, 0), self.inner[ty as usize]);
        to.can_set = self.shape[ty as usize] == Shape::RefMut;
        to
    }

    pub fn follow_all(&mut self, e: Expr) -> Expr {
        let mut e = e;
        while self.is_ref(e.ty) || self.is_from(e.ty, N_BOX) {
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
            } else if self.tok == Tok::Question {
                self.advance();
                e = self.try_value(e);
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
                    e.ty = self.member_ty[m as usize] & 0xFF;
                }
            } else {
                return e;
            }
        }
    }

    // `e[`, with the index still to come.
    // `e?`: what is in a Some or an Ok. For a None or an Err the fn ends here and gives that.
    fn try_value(&mut self, e: Expr) -> Expr {
        let ty = self.real(e.ty);
        let out = self.real(self.result);
        let from = self.inner[ty as usize];
        let is_result = from == self.global_val[N_RESULT as usize];
        if !self.is_made(ty) || !self.is_made(out) || self.inner[out as usize] != from || !is_result && from != self.global_val[N_OPTION as usize] {
            self.fail(Why::Mismatch);
        }
        // Ok is the first of its enum, and Some the second
        let good = if is_result { 0 } else { 1 };
        let top = self.top;
        let r = self.new_reg();
        self.fetch(r, e.val);
        let ok = self.jump_if(r, good, true, 0);
        self.top = top;
        let place = self.new_place(out);
        self.number(2, 1 - good);
        self.put(2, place);
        let mut size = 0;
        if is_result {
            let err = self.bind[self.bound[ty as usize] as usize + 1];
            if err != self.bind[self.bound[out as usize] as usize + 1] {
                self.fail(Why::Mismatch);
            }
            size = self.size[err as usize];
            self.copy_words(offset(place, 1), offset(e.val, 1), size);
        }
        self.zeros(place, out, size + 1);
        let gives = self.temporary(place, out);
        self.give(gives);
        self.returns = self.jump_on(self.returns);
        self.land(ok);
        let mut value = e;
        value.val = offset(e.val, 1);
        value.ty = self.bind[self.bound[ty as usize] as usize];
        value.can_set = false;
        value
    }

    // Is it a Box, or a Vec? The first word of a Vec is the address of its length, and what is
    // in it comes after that, as with the bytes of a str.
    pub fn is_from(&self, ty: u32, name: u32) -> bool {
        self.is_made(ty) && self.inner[ty as usize] == self.global_val[name as usize]
    }

    fn element(&mut self, e: Expr, base: u32) -> Expr {
        let may_change = e.can_set && e.in_var();
        let e = self.follow_all(e);
        let vec = self.is_from(e.ty, N_VEC);
        // its length is not known here, and comes before it in memory
        let bytes = e.ty == BYTES || vec;
        if !bytes && !self.is_array(e.ty) {
            self.fail(Why::Mismatch);
        }
        let mut from = e.val;
        // the address may have to wait on the stack
        let mut parked = Val::Unit;
        if bytes {
            let mut first = e;
            if vec {
                first.ty = USIZE;
            }
            from = Val::At(self.any_reg(first), 0);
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
        let mut inner = if bytes { U8 } else { self.inner[e.ty as usize] };
        if vec {
            inner = self.bind[self.bound[e.ty as usize] as usize];
        }
        self.used(inner);
        let count = self.count[e.ty as usize];
        // an index that was checked against this length before needs no second look
        let key = if bytes { 0 } else { steady_key(i) };
        let known = key != 0 && self.is_below(key, count);
        let size = self.size[inner as usize];
        let mut to = plain(from, inner);
        to.can_set = e.can_set && (vec || !bytes);
        to.owner = if vec { Owner::Shared } else { e.owner };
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
    fn indexed(&mut self, to: u32, base: u32, i: u32, n: u32) -> Val {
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
                        N_U32 => U32,
                        N_U16 => U16,
                        N_USIZE => USIZE,
                        N_U8 => U8,
                        _ => NUM,
                    };
                    if ty == NUM || ty == U8 && n > 255 || ty == U16 && n > 65535 {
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
            Tok::LBracket => self.array(Val::Unit, if at == self.want_at { self.want } else { NONE }),
            Tok::Return => self.return_expr(),
            Tok::Break => {
                if !self.in_loop {
                    self.fail(Why::Break);
                }
                if !ends(self.tok) {
                    self.fail(Why::NotYet);
                }
                self.broke = true;
                self.left |= self.moved;
                self.breaks = self.jump_on(self.breaks);
                plain(Val::Unit, NEVER)
            }
            Tok::Continue => {
                if !self.in_loop {
                    self.fail(Why::Break);
                }
                self.again();
                self.continues = self.jump_on(self.continues);
                plain(Val::Unit, NEVER)
            }
            _ => self.fail_at(Why::Expression, at),
        }
    }

    // The characters go after the fn, and this is their address.
    fn string(&mut self, at: u32, file: u32) -> Expr {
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

    pub fn find_local(&self, name: u32) -> u32 {
        let mut i = self.locals;
        while i > 0 {
            i -= 1;
            if self.local_name[i as usize] == name {
                return i;
            }
        }
        LOCALS as u32
    }

    // The expression that comes next is wanted as this type. That says what a type parameter
    // stands for, where nothing else does.
    pub fn wants(&mut self, ty: u32) {
        self.want = ty;
        self.want_at = self.at;
    }

    fn name(&mut self, name: u32, at: u32) -> Expr {
        if name == N_ANY {
            self.fail(Why::Expression);
        }
        let i = self.find_local(name) as usize;
        if i < LOCALS {
            let ty = self.real(self.local_ty[i]);
            let mut e = plain(self.local_val[i], ty);
            // one that was given away can only get a new value
            if self.tok == Tok::Assign {
                self.revive = self.local_own[i];
            } else if self.local_own[i] & self.moved != 0 {
                self.fail(Why::Moved);
            }
            e.can_set = self.local_mut[i];
            if !e.can_set {
                e.owner = Owner::Steady;
            }
            return e;
        }
        if self.tok == Tok::Not {
            return self.macro_call(name);
        }
        if at != self.want_at {
            self.want = NONE;
        }
        if name == N_SELF_TYPE {
            if self.this == UNIT {
                self.fail(Why::Unknown);
            }
            return self.in_type(self.this, 0);
        }
        let mut kind = self.what_is(name);
        if self.file == PRELUDE && name >= N_HEAP && name <= N_TAKE {
            return self.machine_call(name);
        }
        if kind == NOTHING && !self.prelude && name >= N_OPTION {
            self.load_prelude();
            kind = self.what_is(name);
        }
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
            IS_TYPE => self.in_type(val, 0),
            IS_VARIANT => self.in_type(val, name),
            _ => self.machine_call(name),
        }
    }

    // panic!(...) and assert!(...). What they are given to say is not looked at.
    fn macro_call(&mut self, name: u32) -> Expr {
        self.advance();
        self.expect(Tok::LParen);
        let mut yes = 0;
        if name == N_ASSERT {
            let e = self.inside();
            yes = self.when(e);
        } else if name != N_PANIC {
            self.fail(Why::Unknown);
        }
        let mut depth = 0u32;
        while depth != 0 || self.tok != Tok::RParen {
            match self.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
        self.advance();
        self.emit(JX);
        self.emit(ORIGIN + self.panic_at());
        self.land(yes);
        plain(Val::Unit, if name == N_PANIC { NEVER } else { UNIT })
    }

    // After the name of a type: a struct's value, a variant, or a function that belongs to it.
    // Or after a variant that goes by its name alone, which is `bare`.
    fn in_type(&mut self, ty: u32, bare: u32) -> Expr {
        let mut ty = ty;
        if self.shape[ty as usize] == Shape::Template {
            // Which of the types made from it: the one that is wanted here, if `::<` doesn't
            // say. For a fn it can stay open, as the arguments may say.
            let want = self.want;
            if want != NONE && self.inner[want as usize] == ty && self.is_made(want) {
                ty = want;
            } else {
                ty = self.guess(ty, bare);
            }
        }
        let mut name = bare;
        if bare == 0 {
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
            name = self.expect_name();
        } else if self.shape[ty as usize] == Shape::Template {
            self.fail(Why::NoType);
        }
        let m = self.find_member(ty, name, Member::Variant);
        if m != 0 {
            return self.variant(ty, m as usize);
        }
        let f = self.find_method(ty, name);
        self.of_type = ty;
        self.call(f, plain(Val::Unit, UNIT), self.top)
    }

    // A value of a type with type parameters is made, and nothing says what they stand for.
    // The values in it may: read them once for their types, take that code back, and go on with
    // the type that was made from them. A function of the type is left as it is.
    fn guess(&mut self, tmpl: u32, bare: u32) -> u32 {
        let mark = self.mark();
        let mut variant = bare;
        if bare != 0 {
            if self.tok != Tok::LParen {
                return tmpl;
            }
        } else if self.take(Tok::PathSep) {
            if self.tok == Tok::Name {
                variant = self.num;
                self.advance();
            }
            if variant == 0 || self.tok != Tok::LParen || self.find_member(tmpl, variant, Member::Method) != 0 {
                self.reread(&mark);
                return tmpl;
            }
        } else if self.tok != Tok::LBrace || self.no_struct {
            return tmpl;
        }
        self.advance();
        let base = self.tps;
        let file = self.inner[tmpl as usize];
        let at = self.count[tmpl as usize];
        self.enter_file(file, at, base, UNIT);
        let n = self.type_params(0, 0);
        self.exit();
        let mut key = 0;
        while self.tok != Tok::RParen && self.tok != Tok::RBrace {
            if variant == 0 {
                let before = self.mark();
                key = self.expect_name();
                if !self.take(Tok::Colon) {
                    self.reread(&before);
                }
            }
            let top = self.top;
            let e = self.inside();
            self.top = top;
            // the type of this part where the type is written, which says what the value's type means
            self.enter_file(file, at, base, UNIT);
            self.skip_angles();
            self.expect(Tok::LBrace);
            if variant == 0 {
                self.take(Tok::Pub);
                while self.expect_name() != key {
                    self.expect(Tok::Colon);
                    self.read_type();
                    self.expect(Tok::Comma);
                    self.take(Tok::Pub);
                }
                self.expect(Tok::Colon);
            } else {
                // the variants before it, and then the parts before this one
                let mut depth = 0u32;
                while depth != 0 || self.tok != Tok::Name || self.num != variant {
                    match self.tok {
                        Tok::LParen => depth += 1,
                        Tok::RParen => depth -= 1,
                        Tok::End => self.fail(Why::Unknown),
                        _ => {}
                    }
                    self.advance();
                }
                self.advance();
                self.expect(Tok::LParen);
                for _ in 0..key {
                    self.read_type();
                    self.expect(Tok::Comma);
                }
                key += 1;
            }
            self.hint = e.ty;
            self.read_type();
            self.exit();
            if !self.take(Tok::Comma) {
                break;
            }
        }
        for k in 0..n {
            let ty = self.tp_ty[(base + k) as usize];
            if ty == NONE || self.given as usize >= GIVEN {
                self.fail(Why::NoType);
            }
            self.given_ty[self.given as usize] = ty;
            self.given += 1;
        }
        self.tps = base;
        let ty = self.made_from(tmpl, n);
        self.go_back(&mark);
        ty
    }

    pub fn temporary(&self, place: Val, ty: u32) -> Expr {
        Expr { val: place, ty, can_set: true, owner: Owner::Fresh, yes: 0, no: 0 }
    }

    // Read an expression and put its value in a place.
    fn value_to(&mut self, place: Val, ty: u32) {
        let top = self.top;
        if self.tok == Tok::LBracket {
            // an array can be made where it has to go
            self.advance();
            let e = self.array(place, ty);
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

    fn struct_value(&mut self, ty: u32) -> Expr {
        self.advance();
        let place = self.new_place(ty);
        let mut seen = no_seen();
        while !self.take(Tok::RBrace) {
            let mark = self.mark();
            let name = self.expect_name();
            let m = self.find_member(ty, name, Member::Field) as usize;
            self.check_member(m as u32);
            if !seen.add(self.member_ty[m] >> 8) {
                self.fail(Why::Twice);
            }
            // `a` is short for `a: a`
            if !self.take(Tok::Colon) {
                self.reread(&mark);
            }
            self.value_to(offset(place, self.member_at[m]), self.member_ty[m] & 0xFF);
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

    fn variant(&mut self, ty: u32, m: usize) -> Expr {
        let n = self.member_at[m];
        if self.one[ty as usize] {
            return plain(Val::Const(n), ty);
        }
        let place = self.new_place(ty);
        let count = self.payloads_of(m);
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
            self.zeros(place, ty, at);
        } else {
            self.zeros(place, ty, 1);
        }
        self.number(2, n);
        self.put(2, place);
        self.temporary(place, ty)
    }

    // The words of an enum's value that its variant has no use for are 0, from this one on, if
    // the type can be compared.
    fn zeros(&mut self, place: Val, ty: u32, from: u32) {
        if self.can_compare[ty as usize] {
            for at in from..self.size[ty as usize] {
                self.put(0, offset(place, at));
            }
        }
    }

    // ---- arrays ----

    // After the [. It goes in a new place, or in the one given.
    fn array(&mut self, place: Val, want: u32) -> Expr {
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
        // what is in it can need to know its type, like a None
        let mut of = NONE;
        if want != NONE && self.is_array(want) {
            of = self.inner[want as usize];
        }
        self.wants(of);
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
            self.wants(of);
            e = self.inside();
            let before = ty;
            ty = self.both(ty, e.ty);
            if before == NUM && (ty == U8 || ty == U16) {
                self.fail(Why::NoType);
            }
            self.check_value(e, ty);
        }
        self.expect(Tok::RBracket);
        let all = self.make_type(Shape::Array, ty, items);
        self.temporary(place, all)
    }

    // Look ahead to count the values up to the ], as their place is needed before the first is put.
    fn count_items(&mut self) -> u32 {
        let mark = self.mark();
        let mut n = 1;
        let mut depth = 0u32;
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
    fn fill(&mut self, place: Val, e: Expr, count: u32) {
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
    fn spread(&mut self, first: u32, words: u32) {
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
