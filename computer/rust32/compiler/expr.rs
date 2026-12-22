// Operators, calls, and everything else that gives a value.
//
// While an expression is read, the registers up to `top` hold values that are still wanted.
// What it gives is in the next one, or is a place whose address is in the next one, or takes no
// register at all.
use super::*;
use code::*;
use types::*;
use borrow::*;

// No more to come from the expression before this token.
pub fn ends(tok: Tok) -> bool {
    match tok {
        Tok::Semi | Tok::RBrace | Tok::RParen | Tok::RBracket | Tok::Comma => true,
        _ => false,
    }
}

impl Compiler {
    pub fn expr(&mut self) -> Expr {
        let base = self.top;
        let no_range = self.no_range;
        self.no_range = false;
        let e = self.binary(1);
        if !no_range && (self.tok == Tok::DotDot || self.tok == Tok::DotDotSame) {
            return self.range_value(e, base);
        }
        e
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

    pub fn binary(&mut self, least: u32) -> Expr {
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
                left = self.operate(op, strength, left, base, strength + 1);
                if strength == 3 && self.strength() == 3 {
                    self.fail(Why::Expression);
                }
            }
        }
    }

    // After an operator: what is right of it, up to one that binds less than `least`, and both
    // together.
    fn operate(&mut self, op: Tok, strength: u32, left: Expr, base: u32, least: u32) -> Expr {
        let mut left = left;
        let own = if strength == 3 { 0 } else { self.own_op(left, op, false) };
        if own != 0 {
            return self.by_method(left, own, base, least);
        }
        let of = left.ty;
        let mut deep = 0;
        while strength == 3 && self.is_ref(left.ty) {
            left = self.follow(left);
            deep += 1;
        }
        if strength == 3 {
            let ty = self.real(left.ty);
            let equal = op == Tok::Same || op == Tok::NotSame;
            if equal && (ty == STR || self.is_made_string(ty)) {
                return self.compare_text(op, left, deep, base, least);
            }
            if self.has_method_for(ty, equal) {
                self.compare_ty = if deep == 0 { ty } else { of };
                return self.compare_parts(op, left, deep, base, least);
            }
        }
        left = self.through(left);
        left = self.park(left);
        let mark = self.mark();
        let writes = self.var_writes;
        // what is on the right of an == is of the same type, if it doesn't say
        self.wants(if deep == 0 { left.ty } else { of });
        let mut right = self.binary(least);
        if self.var_writes != writes && left.can_set {
            // the right side may have changed the variable on the left
            if !self.one[left.ty as usize] {
                self.fail(Why::NotYet);
            }
            self.go_back(&mark);
            left = plain(Val::Reg(self.to_reg(left)), left.ty);
            self.wants(if deep == 0 { left.ty } else { of });
            right = self.binary(least);
        }
        // a sum can have a reference on one side, but a comparison can't
        while strength == 3 && self.is_ref(right.ty) && deep != 0 {
            right = self.follow(right);
            deep -= 1;
        }
        if strength == 3 && (deep != 0 || self.is_ref(right.ty)) {
            self.fail(Why::Mismatch);
        }
        right = self.through(right);
        // its jumps have to meet before anything else is written
        if let Val::Test(_) = right.val {
            right = self.hold(right);
        }
        if strength == 3 { self.compare(op, left, right, base) } else { self.arithmetic(op, left, right, base, true) }
    }

    // Operators work on a & of a number as they do on the number.
    pub fn through(&mut self, e: Expr) -> Expr {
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
    pub fn park(&mut self, e: Expr) -> Expr {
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
            Val::Var(_) if !e.can_set => e,
            _ => {
                if !self.one[e.ty as usize] {
                    self.fail(Why::Mismatch);
                }
                let mut to = plain(Val::Reg(self.to_reg(e)), e.ty);
                to.from = e.from;
                to
            }
        }
    }

    pub fn number_type(&self, ty: u32) {
        self.known_by_now(ty);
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

    // Is the text whose address is in this register the same as this one?
    pub fn same_text(&mut self, r: u32, text: Expr) -> Expr {
        if text.ty != STR {
            self.fail(Why::Mismatch);
        }
        let base = match text.val {
            Val::Reg(r) => r - 1,
            _ => self.top,
        };
        self.compare(Tok::Same, plain(Val::Var(r), STR), text, base)
    }

    pub fn compare(&mut self, op: Tok, left: Expr, right: Expr, base: u32) -> Expr {
        let ty = self.both(left.ty, right.ty);
        self.check_value(left, ty);
        self.check_value(right, ty);
        if ty == UNIT {
            // () and () are the same
            self.top = base;
            return plain(Val::Const(if op == Tok::Same || op == Tok::LessSame || op == Tok::MoreSame { 1 } else { 0 }), BOOL);
        }
        let shape = self.shape[ty as usize];
        if shape == Shape::Open && self.count[ty as usize] & ANY_TYPE != 0 {
            // what they are comes later, and then this is written again
            self.used_up(left);
            self.used_up(right);
            self.top = base;
            return plain(Val::Reg(self.new_reg()), BOOL);
        }
        if shape == Shape::Tuple && (!self.can_compare[ty as usize] || op != Tok::Same && op != Tok::NotSame) || self.is_ref(ty) {
            self.fail(Why::NotYet);
        }
        if !self.can_compare[ty as usize] && ty != STR {
            self.fail(Why::Mismatch);
        }
        let equal = op == Tok::Same || op == Tok::NotSame;
        let wide = !self.one[ty as usize] || ty == STR;
        if (wide || self.shape[ty as usize] == Shape::Enum) && !equal {
            if !self.is_ordered(ty) {
                self.fail(Why::Mismatch);
            }
            // only to check it
            self.address_in(1, left.val);
            self.address_in(2, right.val);
            self.top = base;
            return plain(Val::Reg(self.new_reg()), BOOL);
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
                    // these are i32s
                    self.check_value(left, I32);
                    self.check_value(right, I32);
                }
                let mut less = a < b;
                if self.kind(ty) & 1 == 0 {
                    less = (a as i32) < b as i32;
                }
                let yes = match op {
                    Tok::Same => a == b,
                    Tok::NotSame => a != b,
                    Tok::Less => less,
                    Tok::LessSame => less || a == b,
                    Tok::More => !less && a != b,
                    _ => !less,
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
        let sign = if !equal && self.kind(ty) & 1 == 0 { 6 << KIND_AT } else { 0 };
        plain(Val::Test(w | sign), BOOL)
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

    // `check` is what + does: it is a panic if the result doesn't fit. wrapping_add doesn't.
    pub fn arithmetic(&mut self, op: Tok, left: Expr, right: Expr, base: u32, check: bool) -> Expr {
        let shift = op == Tok::Shl || op == Tok::Shr;
        let bits = op == Tok::And || op == Tok::Or || op == Tok::Xor;
        let divides = op == Tok::Slash || op == Tok::Percent;
        let mut left = left;
        let mut right = right;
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
            if b == 0 && divides {
                self.fail(Why::Zero);
            }
            if shift && check && b >= 8 << (self.kind(ty) - 1 >> 1) {
                self.fail(Why::Number);
            }
            if let Val::Const(a) = left.val {
                if ty == NUM && op == Tok::Minus && a < b {
                    if b - a > 0x80000000 {
                        self.fail(Why::Number);
                    }
                    return plain(Val::Const(a.wrapping_sub(b)), NEG);
                }
                return plain(Val::Const(self.fold(op, a, b, self.kind(ty), check)), ty);
            }
        }
        if ty == NUM || ty == NEG {
            // a number in the source is shifted by something
            let number = plain(left.val, ty);
            ty = self.open_value(number);
            self.used(ty);
        }
        let kind = self.kind(ty);
        if op == Tok::Plus {
            if let Val::Const(_) = left.val {
                let number = left;
                left = right;
                right = number;
            }
        }
        let mut known = false;
        let mut minus_one = false;
        if let Val::Const(n) = right.val {
            known = true;
            minus_one = n == 0xFFFFFFFF;
            if (op == Tok::Plus || op == Tok::Minus) && is_small(n, kind) {
                let from = left.val;
                if let Val::Var(_) = from {
                    // the usual way, as its result can go to another variable
                } else {
                    self.top = base;
                    let to = self.new_reg();
                    match from {
                        Val::Reg(r) => self.send(to, r),
                        _ => self.fetch(to, from),
                    }
                    self.step(to, op, n, kind, check);
                    return plain(Val::Reg(to), ty);
                }
            }
        }
        let a = self.left_reg(left);
        let b = self.right_reg(right);
        if divides && !check && !known {
            self.emit_a(IE, b, 0);
            self.emit(ORIGIN + self.panic_at());
        }
        self.top = base;
        let to = self.new_reg();
        // can it go wrong?
        let can = check && if divides { !known || minus_one && kind & 1 == 0 } else { !shift || !known };
        let w = match op {
            Tok::Plus => AD,
            Tok::Minus => SU,
            Tok::Star => MU,
            Tok::Slash => DV,
            Tok::Percent => MD,
            Tok::And => {
                self.two(AN, to, a, b);
                return plain(Val::Reg(to), ty);
            }
            Tok::Or => {
                self.two(OR, to, a, b);
                return plain(Val::Reg(to), ty);
            }
            Tok::Xor => {
                self.two(XR, to, a, b);
                return plain(Val::Reg(to), ty);
            }
            _ => {
                let mut by = b;
                if to == b && to != a {
                    self.emit_bc(MV, 3, b);
                    by = 3;
                }
                self.send(to, a);
                self.emit_typed(if op == Tok::Shl { SH } else { SR } | to << 4 | by, kind, can);
                return plain(Val::Reg(to), ty);
            }
        };
        self.made_at = self.pc;
        self.emit_typed(w | to << 8 | a << 4 | b, kind, can);
        self.renamed = self.pc;
        plain(Val::Reg(to), ty)
    }

    // Add a small number to a register, or take it away.
    pub fn step(&mut self, r: u32, op: Tok, n: u32, kind: u32, check: bool) {
        if n != 0 {
            let n = if op == Tok::Plus { n } else { 0u32.wrapping_sub(n) };
            self.emit_typed(AI | r << 8 | n & 0xFF, kind, check);
        }
    }

    // Cut what is in a register to a type.
    fn narrow(&mut self, r: u32, ty: u32) -> Expr {
        let kind = self.kind(ty);
        if kind < 5 {
            self.emit_typed(MV | r << 4 | r, kind, false);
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

    // Two numbers that are known now. Overflow is an error in Rust then, so it is here.
    fn fold(&self, op: Tok, a: u32, b: u32, kind: u32, check: bool) -> u32 {
        let mut n = 0;
        let mut wrong = false;
        let by = b & (8 << (kind - 1 >> 1)) - 1;
        if kind & 1 == 0 {
            let x = a as i32;
            let y = b as i32;
            let mut r = 0i32;
            match op {
                Tok::Plus => {
                    r = x.wrapping_add(y);
                    wrong = (y < 0) != (r < x);
                }
                Tok::Minus => {
                    r = x.wrapping_sub(y);
                    wrong = (y < 0) != (r > x) && y != 0;
                }
                Tok::Star => {
                    r = x.wrapping_mul(y);
                    wrong = x != 0 && (x == -1 && y == i32::MIN || r.wrapping_div(x) != y);
                }
                Tok::Slash => {
                    r = x.wrapping_div(y);
                    wrong = x == i32::MIN && y == -1;
                }
                Tok::Percent => {
                    r = x.wrapping_rem(y);
                    wrong = x == i32::MIN && y == -1;
                }
                Tok::Shr => r = x >> by,
                _ => r = self.fold(op, a, b, 5, check) as i32,
            }
            n = r as u32;
        } else {
            match op {
                Tok::Plus => {
                    n = a.wrapping_add(b);
                    wrong = n < a;
                }
                Tok::Minus => {
                    n = a.wrapping_sub(b);
                    wrong = a < b;
                }
                Tok::Star => {
                    n = a.wrapping_mul(b);
                    wrong = b != 0 && n / b != a;
                }
                Tok::Slash => n = a / b,
                Tok::Percent => n = a % b,
                Tok::And => n = a & b,
                Tok::Or => n = a | b,
                Tok::Xor => n = a ^ b,
                Tok::Shl => n = a << by,
                _ => n = a >> by,
            }
        }
        let fits = cut(kind, n);
        if check && op != Tok::Shl && (wrong || fits != n) {
            self.fail(Why::Number);
        }
        fits
    }

    // `-e`
    pub fn minus(&mut self, e: Expr) -> Expr {
        if self.halved {
            self.halved = false;
            return e;
        }
        let e = self.through(e);
        let ty = self.real(e.ty);
        self.number_type(ty);
        self.note_open(ty, SIGNED | MATTERS);
        if let Val::Const(n) = e.val {
            let less = 0u32.wrapping_sub(n);
            if ty == NUM && n <= 0x80000000 {
                return plain(Val::Const(less), NEG);
            }
            if self.kind(ty) & 1 == 1 {
                self.fail(if ty == NUM { Why::Number } else { Why::Mismatch });
            }
            if less == n && n != 0 || !in_range(self.kind(ty), less, true) {
                self.fail(Why::Number);
            }
            return plain(Val::Const(less), ty);
        }
        if self.kind(ty) & 1 == 1 && ty != NEVER {
            self.fail(Why::Mismatch);
        }
        let from = self.any_reg(e);
        let to = if self.is_temp(from) { from } else { self.new_reg() };
        self.made_at = self.pc;
        self.emit_typed(SU | to << 8 | from, self.kind(ty), true);
        self.renamed = self.pc;
        plain(Val::Reg(to), ty)
    }

    // x.wrapping_add(y) and the like.
    pub fn wrapping(&mut self, e: Expr, name: u32, base: u32) -> Expr {
        let ty = self.real(e.ty);
        let left = self.hold(e);
        let left = self.park(left);
        self.expect(Tok::LParen);
        if name == N_WRAPPING_NEG {
            self.expect(Tok::RParen);
            return self.arithmetic(Tok::Minus, plain(Val::Const(0), ty), left, base, false);
        }
        let op = match name {
            N_WRAPPING_ADD => Tok::Plus,
            N_WRAPPING_SUB => Tok::Minus,
            N_WRAPPING_MUL => Tok::Star,
            N_WRAPPING_DIV => Tok::Slash,
            N_WRAPPING_REM => Tok::Percent,
            N_WRAPPING_SHL => Tok::Shl,
            _ => Tok::Shr,
        };
        let want = if op == Tok::Shl || op == Tok::Shr { U32 } else { ty };
        self.wants(want);
        let right = self.inside();
        self.check_value(right, want);
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        self.arithmetic(op, left, right, base, false)
    }

    fn cast(&mut self) -> Expr {
        let mut e = self.unary();
        while self.tok == Tok::As {
            self.advance();
            let from = self.real(e.ty);
            let to = self.read_type();
            if self.shape[from as usize] == Shape::Open && self.count[from as usize] & ANY_TYPE != 0 {
                // what that is comes later, and then this is written again
                self.used_up(e);
                e = plain(Val::Reg(self.new_reg()), to);
                continue;
            }
            let number = from == NUM || from == NEG;
            let small = self.one[from as usize] && !self.is_ref(from) && from != STR && !self.is_made(from);
            if !small || !self.is_number(to) && !(to == CHAR && (from == U8 || number)) && to != from {
                self.fail(Why::Mismatch);
            }
            if number {
                // it is taken as one of that type from the start
                let of = if to == CHAR { U8 } else { to };
                self.check_value(e, of);
            }
            if let Val::Test(_) = e.val {
                e = self.hold(e);
            }
            if self.shape[from as usize] == Shape::Enum && self.bound[from as usize] != 0 {
                e = self.number_of(e, from);
            }
            let kind = self.kind(to);
            if kind < 5 && from != to && from != BOOL && !(from == U8 && kind > 2) {
                if let Val::Const(n) = e.val {
                    e = plain(Val::Const(cut(kind, n)), to);
                } else {
                    let r = self.to_reg(e);
                    e = self.narrow(r, to);
                }
            }
            self.used_up(e);
            e.from = 0;
            e.ty = to;
            e.can_set = e.can_set && e.in_var();
        }
        e
    }

    // The numbers that `A = 5` gave the variants of an enum, instead of the ones they have here.
    pub fn number_of(&mut self, e: Expr, ty: u32) -> Expr {
        let mut r = 0;
        let mut done = 0;
        let mut known = NONE;
        if let Val::Const(n) = e.val {
            known = n;
        } else {
            r = self.to_reg(e);
        }
        for m in 1..self.members as usize + 1 {
            let n = self.member_at[m];
            if self.member_of[m] != ty | (Member::Variant as u32) << 12 {
                continue;
            }
            if n == known {
                return plain(Val::Const(self.member_ty[m]), ty);
            }
            if known == NONE && self.member_ty[m] != n {
                let no = self.jump_if(r, n, false, 0);
                self.number(r, self.member_ty[m]);
                done = self.jump_on(done);
                self.land(no);
            }
        }
        self.land(done);
        let mut to = plain(Val::Reg(r), ty);
        to.from = e.from;
        to
    }

    fn unary(&mut self) -> Expr {
        match self.tok {
            Tok::Not => {
                let hint = if self.at == self.want_at { self.want } else { NONE };
                self.advance();
                let base = self.top;
                let e = self.unary();
                if self.has_op(e.ty, N_NOT) {
                    self.bare = true;
                    return self.by_method(e, N_NOT + 1, base, 0);
                }
                self.not(e, hint)
            }
            Tok::Minus => {
                self.advance();
                self.minus_at = self.at;
                let base = self.top;
                let e = self.unary();
                if self.has_op(e.ty, N_NEG) {
                    self.bare = true;
                    return self.by_method(e, N_NEG + 1, base, 0);
                }
                self.minus(e)
            }
            Tok::Star => {
                // `&*&f()`
                let longer = self.at == self.extend_at && self.extend_ref;
                self.advance();
                if longer {
                    self.extend_at = self.at;
                }
                let e = self.unary();
                self.follow(e)
            }
            Tok::And => {
                let longer = self.at == self.extend_at;
                let mut of = NONE;
                if self.at == self.want_at && self.want != NONE && self.is_ref(self.real(self.want)) {
                    let want = self.real(self.want);
                    of = self.real(self.inner[want as usize]);
                    if self.shape[of as usize] == Shape::Slice {
                        of = NONE;
                    }
                }
                self.advance();
                let change = self.take(Tok::Mut);
                if change {
                    self.change_at = self.at;
                }
                if !change && self.tok == Tok::LBracket {
                    let e = self.static_array();
                    if e.ty != UNIT {
                        return e;
                    }
                }
                self.wants(of);
                self.extend(longer);
                self.extend_ref = longer;
                self.refer_at = self.at;
                let e = self.unary();
                self.extends = longer;
                if self.cut_at == self.at {
                    // `&s[a..b]` of text
                    if change {
                        self.fail(Why::NotYet);
                    }
                    return e;
                }
                self.reference(e, change)
            }
            Tok::AndAnd => {
                // two of them
                let longer = self.at == self.extend_at;
                self.advance();
                let change = self.take(Tok::Mut);
                self.extend(longer);
                self.extend_ref = longer;
                let e = self.unary();
                self.extends = longer;
                let e = self.reference(e, change);
                self.extends = longer;
                self.reference(e, false)
            }
            _ => self.postfix(),
        }
    }

    // What is next is part of what a let gives its variable, if `longer`.
    fn extend(&mut self, longer: bool) {
        if longer {
            self.extend_at = self.at;
            self.extend_ref = false;
        }
    }

    pub fn reference(&mut self, e: Expr, change: bool) -> Expr {
        let mut e = e;
        let soon = self.soon;
        self.soon = false;
        // a value that isn't anywhere yet gets a place of its own
        let new = match e.val {
            Val::Const(_) | Val::Reg(_) | Val::Test(_) => true,
            _ => false,
        };
        let new = new && e.owner != Owner::Steady;
        if change && !e.can_set && !new {
            self.fail(Why::NotMut);
        }
        if let Val::Const(_) = e.val {
            if !change && e.from == 0 {
                e.from = 1;
            }
        }
        let from = if soon { self.lend_soon(e, change) } else { self.lend(e, change) };
        if self.shape[self.real(e.ty) as usize] == Shape::Slice {
            // where it is said where it is, is what a reference to it is
            let mut place = e.val;
            if e.owner != Owner::Fresh {
                place = self.new_local(2);
                self.fetch(2, e.val);
                self.put(2, place);
                self.fetch(2, offset(e.val, 1));
                self.put(2, offset(place, 1));
            }
            let ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
            let mut all = self.temporary(place, ty);
            all.from = from;
            return all;
        }
        e.ty = self.open_value(e);
        e.ty = self.real(e.ty);
        if let Val::Const(n) = e.val {
            if !change {
                // a number that is there as long as the program runs
                let r = self.after_fn(n, WORD);
                let mut to = plain(Val::Reg(r), self.make_type(Shape::Ref, e.ty, 0));
                to.from = from;
                return to;
            }
        }
        let ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
        let r = match e.val {
            Val::Local(_) | Val::Fixed(_) | Val::At(_, _) => self.address(e.val),
            _ => {
                // not in memory yet
                if change && !new || !self.one[e.ty as usize] {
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
        let mut to = plain(Val::Reg(r), ty);
        to.from = from;
        to
    }

    // `[1, 2, 3]` after an &, when all of it is known now: it is written after the fn and stays
    // there. Gives a value of type UNIT if it isn't like that.
    fn static_array(&mut self) -> Expr {
        let mark = self.mark();
        let at = self.at;
        let types = self.types;
        let ty = self.items(NONE, false);
        if ty == UNIT || !ends(self.tok) {
            self.reread(&mark);
            self.types = types;
            return plain(Val::Unit, UNIT);
        }
        let r = self.after_fn(at, self.file | ITEMS);
        let mut to = plain(Val::Reg(r), self.make_type(Shape::Ref, ty, 0));
        to.from = 1;
        to
    }

    // An array of numbers that are known now, after the [ or with it. Gives its type, or UNIT if
    // there is something else in it. `of` is the type of what is in it, or NONE. With `write`, its words are
    // written.
    pub fn items(&mut self, of: u32, write: bool) -> u32 {
        self.advance();
        let first = self.at;
        let mut ty = NONE;
        let mut n = 0;
        loop {
            let at = self.at;
            let from = self.pc;
            let mut is = UNIT;
            let mut word = 0;
            if self.tok == Tok::LBracket {
                let inner = if of != NONE && self.is_array(of) { self.inner[of as usize] } else { NONE };
                is = self.items(inner, write);
            } else {
                let less = self.tok == Tok::Minus;
                let name = self.num;
                let mark = self.mark();
                if less {
                    self.advance();
                }
                let known = match self.tok {
                    Tok::Num | Tok::Char | Tok::Byte | Tok::True | Tok::False => true,
                    Tok::Name => !less && self.find_local(name) as usize == LOCALS && self.what_is(name) == IS_CONST && self.one[(self.global_ty[name as usize] & 0xFFF) as usize]
                        && self.global_ty[name as usize] & 0xFFF != STR,
                    _ => false,
                };
                if known {
                    self.reread(&mark);
                    let e = self.unary();
                    if let Val::Const(n) = e.val {
                        word = n;
                        is = e.ty;
                    }
                }
                if of != NONE && is != UNIT {
                    self.check_value(plain(Val::Const(word), is), of);
                    is = of;
                } else if is == NUM || is == NEG {
                    let end = self.at;
                    self.at = if ty == NONE { first } else { at };
                    let open = if ty == NONE { self.open(is) } else { ty };
                    self.at = end;
                    self.check_value(plain(Val::Const(word), is), open);
                    is = open;
                }
                if write {
                    self.emit(word);
                }
            }
            if is == UNIT || self.tok != Tok::Comma && self.tok != Tok::RBracket && self.tok != Tok::Semi {
                return UNIT;
            }
            ty = if ty == NONE { is } else { self.both(ty, is) };
            n += 1;
            if n == 1 && self.take(Tok::Semi) {
                // as many as this of the one before
                if self.tok != Tok::Num && self.tok != Tok::Name || self.tok == Tok::Name && self.what_is(self.num) != IS_CONST {
                    return UNIT;
                }
                let count = self.const_word();
                if count == 0 || count > 0xFFFF || !self.take(Tok::RBracket) {
                    return UNIT;
                }
                if write {
                    for at in self.pc..from + count * self.size[ty as usize] {
                        self.emit(load(OUT + at - self.size[ty as usize]));
                    }
                }
                return self.make_type(Shape::Array, ty, count);
            }
            let more = self.take(Tok::Comma);
            if self.take(Tok::RBracket) {
                return self.make_type(Shape::Array, ty, n);
            }
            if !more {
                return UNIT;
            }
        }
    }

    pub fn not(&mut self, e: Expr, hint: u32) -> Expr {
        self.known_by_now(e.ty);
        let mut ty = self.real(e.ty);
        if self.is_number(ty) {
            // what it is depends on how many bits there are
            if ty == NUM || ty == NEG {
                let want = if hint != NONE && self.is_number(hint) { hint } else { I32 };
                self.check_value(e, want);
                ty = if want == I32 { NEG } else { self.real(want) };
            }
            self.used(ty);
            if let Val::Const(n) = e.val {
                return plain(Val::Const(cut(self.kind(ty), !n)), ty);
            }
            let from = self.any_reg(e);
            let mut r = from;
            if let Val::Var(_) = e.val {
                r = self.new_reg();
            }
            self.emit_bc(NT, r, from);
            if self.kind(ty) & 1 == 0 {
                return plain(Val::Reg(r), ty);
            }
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
            let mut to = plain(Val::At(r, 0), self.arg_of(ty, 0));
            to.can_set = e.can_set;
            self.go_in(e, BOXED, 0, 0, to.ty);
            to.from = e.from;
            return to;
        }
        if !self.is_ref(ty) {
            self.fail(Why::Mismatch);
        }
        if !self.one[ty as usize] {
            // a slice: it goes on being where it is said where it is
            let mut to = e;
            to.ty = self.inner[ty as usize];
            to.can_set = self.shape[ty as usize] == Shape::RefMut;
            to.owner = Owner::Shared;
            to.from = self.go_through(e);
            return to;
        }
        let r = self.any_reg(e);
        let mut to = plain(Val::At(r, 0), self.inner[ty as usize]);
        to.from = self.go_through(e);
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
        let homes = self.homes;
        let want = if self.at == self.want_at { self.want } else { NONE };
        let changes = self.at == self.change_at;
        let referred = self.at == self.refer_at;
        let mut e = self.primary();
        loop {
            if self.tok == Tok::LBracket || self.tok == Tok::Dot || self.tok == Tok::Question || self.tok == Tok::LParen {
                self.shorten(homes);
            }
            if self.tok == Tok::LBracket {
                self.advance();
                e = self.element(e, base, changes);
                if self.cut_at == self.at && !referred && self.tok != Tok::Dot && self.tok != Tok::LBracket {
                    // rustc doesn't know how big a str is
                    self.fail(Why::Mismatch);
                }
            } else if self.tok == Tok::Question {
                self.advance();
                e = self.try_value(e);
            } else if self.tok == Tok::LParen {
                e = self.call_value(e, base);
            } else if self.tok == Tok::Dot {
                self.advance();
                let mut name = self.num;
                if self.take(Tok::Num) {
                    // `.0`, of a tuple or of a struct without names
                    e = self.follow_all(e);
                    let ty = self.real(e.ty);
                    if self.shape[ty as usize] == Shape::Tuple {
                        if name >= self.count[ty as usize] {
                            self.fail(Why::Unknown);
                        }
                        let mut at = 0;
                        for k in 0..name {
                            at += self.size[self.tuple_part(ty, k) as usize];
                        }
                        e.val = offset(e.val, at);
                        e.ty = self.tuple_part(ty, name);
                        self.go_part(e, at, self.size[e.ty as usize], e.ty, false);
                        continue;
                    }
                    if name > N_WORDS - N_0 {
                        self.fail(Why::Unknown);
                    }
                    name += N_0;
                } else {
                    self.expect_name();
                }
                if name == N_PART && self.file == PRELUDE {
                    e = self.follow_all(e);
                    e.val = offset(e.val, self.part_at);
                    e.ty = self.part_ty;
                    self.go_part(e, self.part_at, self.size[e.ty as usize], e.ty, false);
                    continue;
                }
                if (name < N_0 || name > N_WORDS) && (self.tok == Tok::LParen || self.tok == Tok::PathSep) {
                    self.want = want;
                    e = self.method(e, name, base);
                } else {
                    e = self.follow_all(e);
                    let m = self.find_member(e.ty, name, Member::Field);
                    self.check_member(m);
                    if let Val::Unit = e.val {
                        self.fail(Why::NotYet);
                    }
                    e.val = offset(e.val, self.member_at[m as usize]);
                    e.ty = self.member_ty[m as usize] & 0xFFF;
                    self.go_part(e, self.member_at[m as usize], self.size[e.ty as usize], e.ty, self.member_stays[m as usize]);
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
        let of = self.inner[ty as usize];
        if self.result == NONE {
            // a closure that doesn't say what it gives
            if !self.is_made(ty) || of != self.global_val[N_OPTION as usize] {
                self.fail(Why::NoType);
            }
            let some = self.unknown(0);
            self.give_type(some);
            self.result = self.made_from(of, 1);
        }
        let out = self.real(self.result);
        let is_result = of == self.global_val[N_RESULT as usize];
        if !self.is_made(ty) || !self.is_made(out) || self.inner[out as usize] != of || !is_result && of != self.global_val[N_OPTION as usize] {
            self.fail(Why::Mismatch);
        }
        let from = self.as_value(e);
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
            let err = self.arg_of(ty, 1);
            let other = self.arg_of(out, 1);
            if !self.fits(err, other) {
                self.fail(Why::Mismatch);
            }
            size = self.size[err as usize];
            self.copy_words(offset(place, 1), offset(e.val, 1), size);
        }
        self.zeros(place, out, size + 1);
        let mut gives = self.temporary(place, out);
        gives.from = if is_result { from } else { 1 };
        self.give(gives);
        self.returns = self.jump_on(self.returns);
        self.leaves();
        self.land(ok);
        let mut value = e;
        value.val = offset(e.val, 1);
        value.ty = self.arg_of(ty, 0);
        value.from = self.same_note(from);
        self.go_in(value, PART, 1, 0, value.ty);
        value.can_set = false;
        value
    }

    // Is it a Box, or a Vec? The first word of a Vec is the address of its length, and what is
    // in it comes after that, as with the bytes of a str.
    pub fn is_from(&self, ty: u32, name: u32) -> bool {
        self.is_made(ty) && self.inner[ty as usize] == self.global_val[name as usize]
    }

    fn element(&mut self, e: Expr, base: u32, changes: bool) -> Expr {
        let may_change = e.can_set && e.in_var();
        let mut e = self.follow_all(e);
        if self.has_op(e.ty, N_INDEX) {
            let change = self.changed_after(changes) && self.has_op(e.ty, N_INDEX_MUT);
            let to = self.by_method(e, if change { N_INDEX_MUT + 1 } else { N_INDEX + 1 }, base, 1);
            self.expect(Tok::RBracket);
            return self.follow(to);
        }
        if e.ty == STR || self.is_made_string(e.ty) {
            return self.cut(e, base);
        }
        let vec = self.is_from(e.ty, N_VEC);
        let slice = self.shape[e.ty as usize] == Shape::Slice;
        // the length of these is not known here. For a Vec it comes before what is in it
        let bytes = slice || vec;
        if !bytes && !self.is_array(e.ty) {
            self.fail(Why::Mismatch);
        }
        let mut from = e.val;
        // the address may have to wait on the stack
        let mut parked = Val::Unit;
        if vec {
            let mut first = e;
            first.ty = USIZE;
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
        let mut inner = self.inner[e.ty as usize];
        if vec {
            inner = self.arg_of(e.ty, 0);
        }
        let mut i = plain(Val::Const(0), USIZE);
        if self.tok != Tok::DotDot && self.tok != Tok::DotDotSame {
            self.no_range = true;
            i = self.inside();
        }
        if self.var_writes != writes && may_change {
            self.fail(Why::NotYet);
        }
        self.check_value(i, USIZE);
        if self.tok != Tok::DotDot && self.tok != Tok::DotDotSame {
            e.from = self.go_element(e, vec, inner);
        }
        if self.tok == Tok::DotDot || self.tok == Tok::DotDotSame {
            let mut all = e;
            all.val = from;
            return self.range(all, parked, i, inner, base);
        }
        self.expect(Tok::RBracket);
        self.used(inner);
        let count = self.count[e.ty as usize];
        // an index that was checked against this length before needs no second look
        let key = if bytes { 0 } else { steady_key(i) };
        let known = key != 0 && self.is_below(key, count);
        let size = self.size[inner as usize];
        let mut to = plain(from, inner);
        to.from = e.from;
        to.can_set = e.can_set;
        to.owner = if bytes { Owner::Shared } else { e.owner };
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
        if vec {
            self.fetch(1, from);
        } else if slice {
            self.fetch(1, offset(from, 1));
        } else if !known {
            self.number(1, count);
        }
        if bytes || r != 0 && !known {
            self.emit_bc(BA, r, 1);
            self.emit(ORIGIN + self.panic_at());
            self.note_below(key, count);
        }
        if slice {
            self.fetch(2, from);
            from = Val::At(2, 0);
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
        if vec {
            to.val = offset(to.val, 1);
        }
        to
    }

    // `e[low..high]`, from the .. on: where it is and how many there are go in two new words.
    fn range(&mut self, e: Expr, parked: Val, low: Expr, inner: u32, base: u32) -> Expr {
        let low = self.hold(low);
        let low = self.park(low);
        let same = self.tok == Tok::DotDotSame;
        self.advance();
        let mut high = plain(Val::Unit, UNIT);
        if self.tok != Tok::RBracket {
            self.no_range = true;
            high = self.inside();
            self.check_value(high, USIZE);
            high = self.hold(high);
        } else if same {
            self.fail(Why::Expected);
        }
        self.expect(Tok::RBracket);
        let vec = self.is_from(e.ty, N_VEC);
        // this is an index() for every type
        let note = self.go_element(e, true, inner);
        let place = self.new_local(2);
        let mut from = e.val;
        if let Val::Local(_) = parked {
            self.fetch(2, parked);
            from = Val::At(2, 0);
        }
        // all there is: the address in R2, the length in R1
        if vec {
            self.fetch(1, from);
            self.address_in(2, offset(from, 1));
        } else if self.is_array(e.ty) {
            self.address_in(2, from);
            self.number(1, self.count[e.ty as usize]);
        } else {
            self.fetch(3, from);
            self.fetch(1, offset(from, 1));
            self.emit_bc(MV, 2, 3);
        }
        let panic = ORIGIN + self.panic_at();
        if high.ty != UNIT {
            self.simple_to(3, high);
            if same {
                self.step(3, Tok::Plus, 1, 5, true);
            }
            self.emit_bc(BL, 1, 3);
            self.emit(panic);
            self.emit_bc(MV, 1, 3);
        }
        let mut l = 0;
        if let Val::Const(0) = low.val {
        } else {
            let waits = match low.val {
                Val::Const(_) | Val::Var(_) | Val::Reg(_) => false,
                _ => true,
            };
            if waits {
                // getting it from the stack can take R1
                self.emit_bc(MV, 3, 1);
                self.put(3, offset(place, 1));
            }
            l = self.any_reg(low);
            if waits {
                self.fetch(1, offset(place, 1));
            }
            self.emit_bc(BL, 1, l);
            self.emit(panic);
        }
        self.emit_abc(SU, 3, 1, l);
        self.put(3, offset(place, 1));
        if l != 0 {
            let size = self.size[inner as usize];
            if size != 1 {
                self.number(1, size);
                self.emit_abc(MU, 3, l, 1);
                l = 3;
            }
            self.emit_abc(AD, 2, 2, l);
        }
        self.put(2, place);
        self.top = base;
        let of = self.make_type(Shape::Slice, inner, 0);
        let mut part = self.temporary(place, of);
        part.from = note;
        part.can_set = e.can_set;
        part
    }

    // The place n words after the sum of two registers, with the address in `to`.
    // `[a..b]` after text.
    fn cut(&mut self, e: Expr, base: u32) -> Expr {
        let mut e = e;
        if e.ty != STR {
            e = self.by_name(e, N_AS_STR, base);
        }
        if !self.prelude {
            self.load_prelude();
        }
        let mut name = N_CUT;
        if self.tok == Tok::DotDotSame {
            self.advance();
            name = N_CUT + 2;
        } else if self.take(Tok::DotDot) {
            if self.take(Tok::RBracket) {
                self.cut_at = self.at;
                return e;
            }
            name = N_CUT + 1;
        }
        let part = self.by_method(e, name, base, 1);
        self.expect(Tok::RBracket);
        self.cut_at = self.at;
        part
    }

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
            Tok::Or | Tok::OrOr => return self.closure(false, at),
            Tok::If | Tok::Match | Tok::While | Tok::Loop | Tok::For | Tok::Life => return self.flow(),
            _ => self.advance(),
        }
        match tok {
            Tok::Name => self.name(n, at),
            Tok::Num => {
                // a type can come straight after the number
                if self.tok != Tok::Name || text(self.at - 1) < 48 {
                    return plain(Val::Const(n), NUM);
                }
                let ty = number_name(self.num);
                if ty == UNIT {
                    self.fail(Why::Number);
                }
                self.advance();
                let kind = self.kind(ty);
                if !in_range(kind, n, false) {
                    // -128i8 is right
                    let less = 0u32.wrapping_sub(n);
                    if at != self.minus_at || less < 0x80000000 || cut(kind, n) != less || !in_range(kind, less, true) {
                        self.fail_at(Why::Number, at);
                    }
                    self.halved = true;
                    return plain(Val::Const(less), ty);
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
                let want = if at == self.want_at && self.want != NONE { self.real(self.want) } else { UNIT };
                self.tuple_value(want, at == self.extend_at)
            }
            Tok::LBracket => self.array(Val::Unit, if at == self.want_at { self.want } else { NONE }, at == self.extend_at),
            Tok::Return => self.return_expr(),
            Tok::Break => self.break_expr(),
            Tok::Continue => self.continue_expr(),
            _ => self.fail_at(Why::Expression, at),
        }
    }

    // After a (: a value in brackets, or a tuple. `want` is the type that is wanted.
    fn tuple_value(&mut self, want: u32, longer: bool) -> Expr {
        let top = self.top;
        let whole = self.new_whole();
        let count = if self.shape[want as usize] == Shape::Tuple { self.count[want as usize] } else { 0 };
        if count != 0 && self.count_items() == count {
            let place = self.new_place(want);
            let mut at = 0;
            for k in 0..count {
                let part = self.tuple_part(want, k);
                self.extend(longer);
                self.value_to(offset(place, at), part, whole, false);
                at += self.size[part as usize];
                if k + 1 != count || count == 1 {
                    self.expect(Tok::Comma);
                }
            }
            self.take(Tok::Comma);
            self.expect(Tok::RParen);
            return self.made(place, want, whole);
        }
        self.extend(longer);
        let mut e = self.inside();
        if self.tok != Tok::Comma {
            self.expect(Tok::RParen);
            return e;
        }
        // Where it goes depends on how big each part is, so they wait until all are there.
        let mut parts = [Val::Unit; 12];
        let mut n = 0;
        loop {
            let ty = self.open_value(e);
            let ty = self.real(ty);
            e.ty = ty;
            if n == 12 || ty == NEVER {
                self.fail(Why::NotYet);
            }
            self.used_up(e);
            self.into_whole(whole, e, false);
            if ty == UNIT {
                self.drop_value(e);
            } else if self.one[ty as usize] {
                let e = self.hold(e);
                parts[n] = self.park(e).val;
            } else if e.owner == Owner::Fresh {
                parts[n] = e.val;
            } else {
                parts[n] = self.new_place(ty);
                self.set(parts[n], e);
            }
            self.give_type(ty);
            n += 1;
            if !self.take(Tok::Comma) || self.tok == Tok::RParen {
                break;
            }
            self.extend(longer);
            e = self.inside();
        }
        self.expect(Tok::RParen);
        let all = self.tuple_type(n as u32);
        let place = self.new_place(all);
        let mut at = 0;
        for k in 0..n {
            let ty = self.tuple_part(all, k as u32);
            self.set(offset(place, at), self.temporary(parts[k], ty));
            at += self.size[ty as usize];
        }
        self.top = top;
        self.made(place, all, whole)
    }

    // The characters go after the fn, and this is their address.
    fn string(&mut self, at: u32, file: u32) -> Expr {
        let mut text = plain(Val::Reg(self.after_fn(at, file)), STR);
        text.from = 1;
        text
    }

    // Something that is written after the fn. Gives a register with its address.
    pub fn after_fn(&mut self, at: u32, file: u32) -> u32 {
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
        r
    }

    // The address of a const that isn't a number: a string or an array.
    fn const_place(&mut self, i: usize) -> u32 {
        if self.string_use[i] == 0 {
            // not written yet, so it will be after this fn
            return self.after_fn(i as u32, CONST);
        }
        let r = self.new_reg();
        self.number(r, self.string_use[i]);
        r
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

    // Where a variable is.
    pub fn local_place(&mut self, i: usize) -> Expr {
        let mut e = plain(self.local_val[i], self.real(self.local_ty[i]));
        e.can_set = self.local_mut[i];
        if self.local_far[i] {
            let r = self.new_reg();
            self.fetch(r, e.val);
            e.val = Val::At(r, 0);
        }
        e
    }

    // The expression that comes next is wanted as this type. That says what a type parameter
    // stands for, where nothing else does.
    pub fn wants(&mut self, ty: u32) {
        self.want = ty;
        self.want_at = self.at;
    }

    pub fn name(&mut self, name: u32, at: u32) -> Expr {
        if name == N_ANY {
            self.fail(Why::Expression);
        }
        self.longer = at == self.extend_at;
        let i = self.find_local(name) as usize;
        if i < LOCALS {
            let mut e = self.local_place(i);
            e.from = self.mention(i, at);
            if !e.can_set {
                e.owner = Owner::Steady;
                // `let a;` can get its value further on
                e.can_set = self.tok == Tok::Assign && self.home_is[self.local_home[i] as usize] == LATE;
            }
            return e;
        }
        if self.tok == Tok::Not {
            if name == N_VEC_MACRO {
                self.advance();
                let mut want = if at == self.want_at { self.want } else { NONE };
                if want != NONE {
                    // unless something is done with it before it goes there
                    self.squares = true;
                    if !self.is_last_call() {
                        want = NONE;
                    }
                    self.squares = false;
                }
                return self.vec_macro(want, self.top);
            }
            return self.macro_call(name);
        }
        if name == N_MOVE {
            return self.closure(true, at);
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
        if self.tok == Tok::PathSep {
            // a type parameter
            for k in self.tp_base..self.tp_end {
                if self.tp_name[k as usize] == name {
                    return self.in_type(self.real(self.tp_ty[k as usize]), 0);
                }
            }
        }
        let name = self.of_std(name);
        let mut kind = self.what_is(name);
        if self.file == PRELUDE && name >= N_HEAP && name <= N_TAKE {
            return self.machine_call(name);
        }
        if kind == NOTHING && !self.prelude && name >= N_OPTION {
            self.load_prelude();
            kind = self.what_is(name);
        }
        if name == N_DEFAULT && self.take(Tok::PathSep) {
            // `Default::default()`, where it is known what it has to be
            if self.want == NONE || self.num != N_DEFAULT_FN {
                self.fail(Why::NoType);
            }
            self.advance();
            let ty = self.real(self.want);
            let f = self.find_method(ty, N_DEFAULT_FN);
            self.of_type = ty;
            return self.call(f, plain(Val::Unit, UNIT), self.top);
        }
        if (name == N_DISPLAY || name == N_DEBUG) && self.take(Tok::PathSep) {
            // `fmt::Display::fmt(&a, f)`
            if self.num != N_FMT {
                self.fail(Why::NotYet);
            }
            self.advance();
            self.expect(Tok::LParen);
            let base = self.top;
            let e = self.inside();
            if !self.is_ref(self.real(e.ty)) && e.ty != STR {
                self.fail(Why::Mismatch);
            }
            self.expect(Tok::Comma);
            let e = self.by_method(e, if name == N_DISPLAY { N_SHOW } else { N_SHOW_DEBUG }, base, 1);
            self.take(Tok::Comma);
            self.expect(Tok::RParen);
            return e;
        }
        if self.file == PRELUDE && name >= N_EACH && name <= N_FIELD {
            return self.derive_word(name);
        }
        let val = self.global_val[name as usize];
        if kind != NOTHING {
            self.check_seen(self.global_ty[name as usize]);
            if self.global_ty[name as usize] & ALIAS != 0 && self.tok != Tok::PathSep && self.tok != Tok::LBrace {
                self.fail(Why::Expression);
            }
        }
        match kind {
            IS_CONST => {
                let ty = self.global_ty[name as usize] & 0xFFF;
                if ty == STR {
                    let mut text = plain(Val::Reg(self.const_place(val as usize)), STR);
                    text.from = 1;
                    return text;
                }
                if self.is_array(ty) {
                    let r = self.const_place(val as usize);
                    let mut all = plain(Val::At(r, 0), ty);
                    all.from = self.note(READ, 1, 1, 1);
                    return all;
                }
                plain(Val::Const(val), ty)
            }
            IS_FN => if self.tok == Tok::LParen || self.tok == Tok::PathSep { self.call(val, plain(Val::Unit, UNIT), self.top) } else { self.fn_value(val) },
            IS_TYPE => self.in_type(val, 0),
            IS_VARIANT => {
                let mut ty = val;
                if self.take(Tok::PathSep) {
                    // `None::<u32>`
                    if self.shape[ty as usize] != Shape::Template {
                        self.fail(Why::Expected);
                    }
                    self.expect(Tok::Less);
                    let n = self.type_list(NONE);
                    ty = self.made_from(ty, n);
                }
                self.in_type(ty, name)
            }
            _ => {
                let ty = if name == N_CHAR { CHAR } else { number_name(name) };
                if ty != UNIT {
                    return self.in_type(ty, 0);
                }
                self.machine_call(name)
            }
        }
    }

    // panic!(...) and assert!(...). What they are given to say is not looked at.
    fn macro_call(&mut self, name: u32) -> Expr {
        self.advance();
        self.expect(Tok::LParen);
        let mut yes = 0;
        let no_struct = self.no_struct;
        self.no_struct = false;
        match name {
            N_ASSERT => {
                let e = self.expr();
                yes = self.when(e);
            }
            N_ASSERT_EQ | N_ASSERT_NE => {
                let base = self.top;
                let left = self.expr();
                let ty = self.behind(left.ty);
                self.expect(Tok::Comma);
                let e = self.operate(if name == N_ASSERT_EQ { Tok::Same } else { Tok::NotSame }, 3, left, base, 1);
                // it would be shown if they aren't
                if !self.has_trait(ty, N_DEBUG) {
                    self.fail(Why::Mismatch);
                }
                yes = self.when(e);
            }
            N_FORMAT | N_WRITE_TO | N_WRITELN => {
                let e = self.format(name);
                self.no_struct = no_struct;
                return e;
            }
            N_MATCHES => {
                let e = self.matches();
                self.no_struct = no_struct;
                return e;
            }
            N_PANIC | N_UNREACHABLE | N_TODO | N_UNIMPLEMENTED => {}
            _ => self.fail(Why::Unknown),
        }
        self.no_struct = no_struct;
        if yes != 0 && self.tok != Tok::Comma && self.tok != Tok::RParen {
            self.fail(Why::Expected);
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
        self.note(STOP, 0, 0, 0);
        self.land(yes);
        plain(Val::Unit, if name == N_ASSERT || name == N_ASSERT_EQ || name == N_ASSERT_NE { UNIT } else { NEVER })
    }

    // `matches!(e, pattern if guard)`, from the e on.
    fn matches(&mut self) -> Expr {
        let top = self.top;
        let locals = self.locals;
        let vars = self.vars;
        let homes = self.homes;
        self.deep += 1;
        let e = self.expr();
        let mut s = self.matched(e);
        self.expect(Tok::Comma);
        if self.tok != Tok::And && self.tok != Tok::AndAnd {
            self.look_through(&mut s);
        }
        let pats = self.pats_now();
        let mut no = self.pattern(&s);
        self.pats_back(pats);
        if self.take(Tok::If) {
            let first = self.notes;
            let e = self.expr();
            self.check_guard(s.whole, first);
            let more = self.unless(e);
            no = self.join(more, no);
        }
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        // which it is goes in a register, so that its variables can go
        self.top = top;
        let r = self.new_reg();
        self.number(r, 1);
        let on = self.jump_on(0);
        self.land(no);
        self.number(r, 0);
        self.land(on);
        self.leave(locals, vars, homes);
        plain(Val::Reg(r), BOOL)
    }

    // After the name of a type: a struct's value, a variant, or a function that belongs to it.
    // Or after a variant that goes by its name alone, which is `bare`.
    pub fn in_type(&mut self, ty: u32, bare: u32) -> Expr {
        let longer = self.longer;
        self.longer = false;
        let mut ty = ty;
        let gives_up = self.gives_up;
        if self.shape[ty as usize] != Shape::Template {
            self.gives_up = false;
        } else {
            // Which of the types made from it: the one that is wanted here, if `::<` doesn't
            // say. For a fn it can stay open, as the arguments may say.
            let mut want = self.want;
            if want != NONE {
                want = self.real(want);
                if bare != 0 && !self.is_last_call() {
                    // `Some(1).map(..)`: that is wanted of more than this
                    want = NONE;
                }
            }
            if want != NONE && self.inner[want as usize] == ty && self.is_made(want) {
                ty = want;
            } else {
                ty = self.guess(ty, bare);
                self.gives_up = true;
            }
        }
        let mut name = bare;
        if bare == 0 {
            if self.shape[ty as usize] == Shape::Struct {
                if self.tok == Tok::LBrace && !self.no_struct {
                    let e = self.struct_value(ty, longer);
                    self.gives_up = gives_up;
                    return e;
                }
                if self.tok == Tok::LParen && self.find_member(ty, N_0, Member::Field) != 0 {
                    let e = self.unnamed_value(ty, longer);
                    self.gives_up = gives_up;
                    return e;
                }
                if self.tok != Tok::PathSep && self.count[ty as usize] == 0 {
                    let place = self.new_place(ty);
                    self.put(0, place);
                    return self.temporary(place, ty);
                }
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
            if self.is_number(ty) {
                if name >= N_MIN && name <= N_BITS {
                    let kind = self.kind(ty);
                    let bits = 8 << (kind - 1 >> 1);
                    let sign = 1 << bits - 1; // the bit with the sign
                    let n = match name {
                        N_MIN => if kind & 1 == 1 { 0 } else { cut(kind, sign) },
                        N_MAX => if kind & 1 == 1 { sign | sign - 1 } else { sign - 1 },
                        _ => bits,
                    };
                    return plain(Val::Const(n), if name == N_BITS { U32 } else { ty });
                }
            }
            if !self.prelude && (self.is_number(ty) || ty == CHAR || ty == BOOL) {
                self.load_prelude();
            }
        }
        let m = self.find_member(ty, name, Member::Const);
        if m != 0 {
            self.check_member(m);
            self.gives_up = gives_up;
            let of = self.member_ty[m as usize];
            // the one of a type parameter isn't known while its fn is only checked
            return plain(if self.member_stays[m as usize] { Val::Reg(self.new_reg()) } else { Val::Const(self.member_at[m as usize]) }, of);
        }
        let m = self.find_member(ty, name, Member::Variant);
        if m != 0 {
            let e = self.variant(ty, m as usize, longer);
            self.gives_up = gives_up;
            return e;
        }
        self.gives_up = gives_up;
        let f = self.find_method(ty, name);
        self.of_type = ty;
        self.call(f, plain(Val::Unit, UNIT), self.top)
    }

    // A value of a type with type parameters is made, and nothing says what they stand for.
    // What is in it may, or what is done with it. A function of the type is left as it is.
    fn guess(&mut self, tmpl: u32, bare: u32) -> u32 {
        if bare == 0 && self.tok == Tok::PathSep {
            let mark = self.mark();
            self.advance();
            let known = self.tok != Tok::Name || self.find_member(tmpl, self.num, Member::Method) != 0;
            self.reread(&mark);
            if known {
                return tmpl;
            }
        }
        let base = self.tps;
        self.enter_file(self.inner[tmpl as usize], self.count[tmpl as usize], base, UNIT);
        let n = self.type_params(0, 0);
        self.exit();
        self.tps = base;
        for k in 0..n {
            let ty = self.unknown(k);
            self.give_type(ty);
        }
        self.made_from(tmpl, n)
    }

    pub fn temporary(&self, place: Val, ty: u32) -> Expr {
        Expr { val: place, ty, can_set: true, owner: Owner::Fresh, yes: 0, no: 0, from: 0 }
    }

    // The same for what was put together.
    pub fn made(&mut self, place: Val, ty: u32, whole: u32) -> Expr {
        let mut e = self.temporary(place, ty);
        e.from = self.whole(whole);
        e
    }

    // Read an expression and put its value in a place. It is part of `whole`, and its field may
    // say 'static.
    pub fn value_to(&mut self, place: Val, ty: u32, whole: u32, stays: bool) {
        let top = self.top;
        if self.tok == Tok::LBracket {
            // an array can be made where it has to go
            let longer = self.at == self.extend_at;
            self.advance();
            let e = self.array(place, ty, longer);
            self.check_value(e, ty);
            self.into_whole(whole, e, stays);
            if self.tok != Tok::Comma && self.tok != Tok::RBrace && self.tok != Tok::RParen {
                self.fail(Why::NotYet);
            }
        } else {
            self.wants(ty);
            let e = self.inside();
            let e = self.suit(e, ty);
            let e = self.lend_again(e, ty, false);
            self.set(place, e);
            self.into_whole(whole, e, stays);
        }
        self.top = top;
    }

    // `A(1, 2)`, for `struct A(u32, u32);`
    fn unnamed_value(&mut self, ty: u32, longer: bool) -> Expr {
        self.advance();
        let whole = self.new_whole();
        let place = self.new_place(ty);
        let count = self.count[ty as usize];
        for k in 0..count {
            let m = self.field_at(ty, k);
            self.check_member(m as u32);
            self.extend(longer);
            self.value_to(offset(place, self.member_at[m]), self.member_ty[m] & 0xFFF, whole, self.member_stays[m]);
            if k + 1 != count {
                self.expect(Tok::Comma);
            }
        }
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        self.made(place, ty, whole)
    }

    fn struct_value(&mut self, ty: u32, longer: bool) -> Expr {
        self.advance();
        let whole = self.new_whole();
        let place = self.new_place(ty);
        let mut seen = no_seen();
        while !self.take(Tok::RBrace) {
            if self.take(Tok::DotDot) {
                // the rest as in this one
                self.wants(ty);
                let e = self.inside();
                self.check_value(e, ty);
                self.unread(e);
                for k in 0..self.count[ty as usize] {
                    if seen.add(k) {
                        let m = self.field_at(ty, k);
                        self.check_member(m as u32);
                        let mut part = e;
                        part.val = offset(e.val, self.member_at[m]);
                        part.ty = self.member_ty[m] & 0xFFF;
                        part.from = self.read_again(e.from);
                        self.go_part(part, self.member_at[m], self.size[part.ty as usize], part.ty, self.member_stays[m]);
                        let top = self.top;
                        self.into_whole(whole, part, self.member_stays[m]);
                        self.set(offset(place, self.member_at[m]), part);
                        self.top = top;
                    }
                }
                self.expect(Tok::RBrace);
                break;
            }
            let mark = self.mark();
            let name = self.expect_name();
            let m = self.find_member(ty, name, Member::Field) as usize;
            self.check_member(m as u32);
            if !seen.add(self.member_ty[m] >> 12) {
                self.fail(Why::Twice);
            }
            // `a` is short for `a: a`
            if !self.take(Tok::Colon) {
                self.reread(&mark);
            }
            self.extend(longer);
            self.value_to(offset(place, self.member_at[m]), self.member_ty[m] & 0xFFF, whole, self.member_stays[m]);
            if !self.take(Tok::Comma) {
                self.expect(Tok::RBrace);
                break;
            }
        }
        if seen.count != self.count[ty as usize] {
            self.fail(Why::Missing);
        }
        if seen.count == 0 {
            self.put(0, place);
        }
        self.made(place, ty, whole)
    }

    fn variant(&mut self, ty: u32, m: usize, longer: bool) -> Expr {
        let n = self.member_at[m];
        if self.one[ty as usize] {
            return plain(Val::Const(n), ty);
        }
        let whole = self.new_whole();
        let place = self.new_place(ty);
        let count = self.payloads_of(m);
        if count != 0 && self.payload_name[self.member_ty[m] as usize] != 0 {
            // `E::A { a: 1, b: 2 }`
            let mut seen = no_seen();
            self.expect(Tok::LBrace);
            let mut size = 1;
            for i in 0..count {
                size += self.size[self.payload_ty[(self.member_ty[m] + i) as usize] as usize];
            }
            while !self.take(Tok::RBrace) {
                let mark = self.mark();
                let name = self.expect_name();
                let part = self.named_part(ty, m, name);
                if !seen.add(part.0) {
                    self.fail(Why::Twice);
                }
                if !self.take(Tok::Colon) {
                    self.reread(&mark);
                }
                self.extend(longer);
                self.value_to(offset(place, part.1), part.2, whole, self.payload_stays[(self.member_ty[m] + part.0) as usize]);
                if !self.take(Tok::Comma) {
                    self.expect(Tok::RBrace);
                    break;
                }
            }
            if seen.count != count {
                self.fail(Why::Missing);
            }
            self.zeros(place, ty, size);
        } else if count != 0 {
            self.expect(Tok::LParen);
            let mut at = 1;
            for i in 0..count {
                let part = self.payload_ty[(self.member_ty[m] + i) as usize];
                self.extend(longer);
                self.value_to(offset(place, at), part, whole, self.payload_stays[(self.member_ty[m] + i) as usize]);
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
        self.made(place, ty, whole)
    }

    // The words of an enum's value that its variant has no use for are 0, from this one on, if
    // the type can be compared.
    pub fn zeros(&mut self, place: Val, ty: u32, from: u32) {
        if self.can_compare[ty as usize] {
            for at in from..self.size[ty as usize] {
                self.put(0, offset(place, at));
            }
        }
    }

    // ---- arrays ----

    // After the [. It goes in a new place, or in the one given.
    fn array(&mut self, place: Val, want: u32, longer: bool) -> Expr {
        let whole = self.new_whole();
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
        self.extend(longer);
        let mut first = self.inside();
        if of != NONE {
            first = self.suit(first, of);
            first = self.lend_again(first, of, false);
        }
        let mut ty = self.real(first.ty);
        if ty == NUM || ty == NEG {
            ty = if of != NONE { self.real(of) } else { self.open(ty) };
            self.check_value(first, ty);
            first.ty = ty;
        }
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
            self.into_whole(whole, first, false);
            if count != 0 {
                self.fill(place, first, count);
            }
            self.top = top;
            return self.made(place, all, whole);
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
            self.into_whole(whole, e, false);
            self.top = top;
            n += 1;
            if !self.take(Tok::Comma) || self.tok == Tok::RBracket {
                break;
            }
            self.wants(if of != NONE { of } else { ty });
            self.extend(longer);
            e = self.inside();
            if of != NONE {
                e = self.suit(e, of);
            }
            ty = self.both(ty, e.ty);
            self.check_value(e, ty);
            e = self.lend_again(e, ty, false);
        }
        self.expect(Tok::RBracket);
        let all = self.make_type(Shape::Array, ty, items);
        self.made(place, all, whole)
    }

    // Look ahead to count the values up to the ], as their place is needed before the first is put.
    pub fn count_items(&mut self) -> u32 {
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
            if comma && self.tok != Tok::RBracket && self.tok != Tok::RParen {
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

// Can this number be added or taken away with AI? In a type with a sign it can be below 0.
pub fn is_small(n: u32, kind: u32) -> bool {
    n < 128 || kind & 1 == 0 && n > 0xFFFFFF80
}
