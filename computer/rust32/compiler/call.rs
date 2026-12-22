// Calls, and what is made from a function with type parameters.
use super::*;
use code::*;
use expr::*;
use borrow::*;
use check::*;
use items::*;

impl Compiler {
    // `e.name(`, with the arguments still to come.
    // A method that is called here without being written there.
    pub fn by_name(&mut self, e: Expr, name: u32, base: u32) -> Expr {
        self.bare = true;
        self.want = NONE;
        self.method(e, name, base)
    }

    pub fn method(&mut self, e: Expr, name: u32, base: u32) -> Expr {
        let mut e = e;
        let want = self.want;
        self.want = NONE;
        let mut ty = self.real(e.ty);
        if name == N_CLONE_FN && self.is_ref(ty) {
            // of a reference to a reference it is the inner one that is cloned
            let inner = self.real(self.inner[ty as usize]);
            if self.is_ref(inner) {
                let to = self.follow(e);
                if self.shape[ty as usize] == Shape::RefMut {
                    return self.method(to, name, base);
                }
                if self.shape[inner as usize] == Shape::RefMut {
                    self.fail(Why::NotYet);
                }
                return self.same_words(to, base);
            }
        }
        while self.is_ref(ty) {
            ty = self.real(self.inner[ty as usize]);
        }
        if self.is_from(ty, N_BOX) && self.has_method(ty, name) == 0 {
            // it is a method of what is in the Box
            let e = self.follow_all(e);
            self.want = want;
            return self.method(e, name, base);
        }
        let slice = self.shape[ty as usize] == Shape::Slice;
        let mut name = name;
        if name == N_INTO_ITER && self.is_ref(self.real(e.ty)) && (slice || self.is_array(ty) || self.is_from(ty, N_VEC) || self.is_from(ty, N_OPTION)) {
            name = if self.shape[self.real(e.ty) as usize] == Shape::Ref { N_ITER } else { N_ITER_MUT };
        }
        if name == N_INTO_ITER && self.is_array(ty) && !self.is_ref(self.real(e.ty)) {
            let all = self.own_array(e, base);
            self.want = want;
            return self.method(all, name, base);
        }
        if ty == UNIT && name == N_SHOW_DEBUG {
            self.expect(Tok::LParen);
            let f = self.inside();
            self.expect(Tok::RParen);
            return self.by_name(f, N_UNIT_TEXT, base);
        }
        if name == N_LEN && (ty == STR || slice || self.is_array(ty)) {
            self.no_arguments();
            if self.is_array(ty) {
                self.top = base;
                return plain(Val::Const(self.count[ty as usize]), USIZE);
            }
            let e = self.follow_all(e);
            if slice {
                self.top = base;
                let r = self.new_reg();
                self.fetch(r, offset(e.val, 1));
                return plain(Val::Reg(r), USIZE);
            }
            let r = self.any_reg(e);
            return plain(Val::Reg(self.load_from(r, 0, base)), USIZE);
        }
        if name == N_AS_BYTES && ty == STR {
            self.no_arguments();
            let e = self.follow_all(e);
            let r = self.any_reg(e);
            let of = self.make_type(Shape::Slice, U8, 0);
            let has = self.lives_of(e);
            let mut bytes = self.after_length(r, of, false, base);
            bytes.from = self.carry(has);
            return bytes;
        }
        if name == N_CLONE_FN && self.has_method(ty, name) == 0 && (self.can_copy[ty as usize] || self.can_clone[ty as usize]) {
            let e = self.follow_all(e);
            return self.same_words(e, base);
        }
        if self.is_number(ty) && !self.is_ref(ty) {
            // rustc wants to know which type it is here, if the method isn't one of a trait
            if ty == NUM || ty == NEG || self.shape[ty as usize] == Shape::Open {
                if self.file == PRELUDE && self.shape[ty as usize] == Shape::Open {
                    // the fn that uses this has been read, and nothing said what it is
                    if !self.fits(I32, ty) {
                        self.fail(Why::NoType);
                    }
                    ty = I32;
                } else if name != N_CMP && name != N_PARTIAL_CMP && name != N_EQ_FN && name != N_TO_STRING {
                    self.fail(Why::NoType);
                }
                if ty == NUM || ty == NEG {
                    e = self.follow_all(e);
                    ty = self.open_value(e);
                    e.ty = ty;
                }
            }
            if name >= N_WRAPPING_ADD && name <= N_WRAPPING_SHR {
                let e = self.follow_all(e);
                return self.wrapping(e, name, base);
            }
            if !self.prelude {
                self.load_prelude();
            }
        }
        // an array and a Vec can do what a slice can
        if (self.is_array(ty) || self.is_from(ty, N_VEC)) && self.has_method(ty, name) == 0 {
            let inner = if self.is_array(ty) { self.inner[ty as usize] } else { self.arg_of(ty, 0) };
            ty = self.make_type(Shape::Slice, inner, 0);
        }
        if self.is_made_string(ty) && self.has_method(ty, name) == 0 {
            self.bare = true;
            self.want = NONE;
            let e = self.method(e, N_AS_STR, base);
            self.want = want;
            return self.method(e, name, base);
        }
        if (self.shape[ty as usize] == Shape::Slice || ty == STR || ty == CHAR || ty == BOOL) && !self.prelude {
            self.load_prelude();
        }
        let f = self.find_method(ty, name);
        if !self.has_self(f as usize) {
            self.fail(Why::Unknown);
        }
        if self.shape[self.real(e.ty) as usize] == Shape::RefMut && self.iterates(ty) && self.takes_self(f) {
            // a &mut to an iterator is one too
            if name != N_INTO_ITER {
                self.bare = true;
                let it = self.method(e, N_BY_REF, base);
                self.want = want;
                return self.method(it, name, base);
            }
            ty = self.real(e.ty);
        }
        self.of_type = ty;
        self.want = want;
        self.call(f, e, base)
    }

    // One more of the same words: what clone() is for a type that has nothing on the heap.
    fn same_words(&mut self, e: Expr, base: u32) -> Expr {
        self.no_arguments();
        let ty = self.real(e.ty);
        let mut to = plain(Val::Unit, ty);
        if self.one[ty as usize] {
            to.val = Val::Reg(self.to_reg(e));
        } else {
            to.val = self.new_place(ty);
            to = self.temporary(to.val, ty);
            self.copy_words(to.val, e.val, self.size[ty as usize]);
            self.top = base;
        }
        let has = self.lives_of(e);
        to.from = self.carry(has);
        to
    }

    // ---- values that turn into what is wanted ----

    // A value where one of type `want` has to be. A reference can turn into another there.
    pub fn suit(&mut self, e: Expr, want: u32) -> Expr {
        let want = self.real(want);
        let ty = self.real(e.ty);
        let mut e = e;
        if ty != want && self.is_ref(ty) && (want == STR || self.is_ref(want)) {
            e = self.other_ref(e, ty, want);
        }
        self.check_value(e, want);
        e
    }

    // The last value of a block, or the like. If it is known what is wanted, it can turn into that
    // there, and a &mut is lent again.
    pub fn at_end(&mut self, e: Expr, want: u32) -> Expr {
        if want == NONE {
            return e;
        }
        let to = self.real(want);
        let ty = self.real(e.ty);
        let mut e = e;
        if ty != to && self.is_ref(ty) && (to == STR || self.is_ref(to)) {
            e = self.other_ref(e, ty, to);
        }
        self.lend_again(e, want, false)
    }

    // A &Vec<T> or a & of an array can be a &[T], a &String a &str, and a &&T or &Box<T> a &T.
    fn other_ref(&mut self, e: Expr, ty: u32, want: u32) -> Expr {
        let mut of = self.real(self.inner[ty as usize]);
        if want == STR {
            if of == STR {
                return self.follow(e);
            }
            if !self.prelude || of != self.global_val[N_STRING as usize] {
                return e;
            }
            let mut text = self.follow(e);
            let from = self.lend(text, false);
            text.ty = STR;
            text = plain(Val::Reg(self.to_reg(text)), STR);
            text.from = from;
            return text;
        }
        let target = self.real(self.inner[want as usize]);
        let change = self.shape[want as usize] == Shape::RefMut;
        let slice = self.shape[target as usize] == Shape::Slice;
        if change && self.shape[ty as usize] != Shape::RefMut || self.shape[of as usize] == Shape::Slice {
            return e;
        }
        let mut far = 0;
        while self.is_ref(of) && !self.is_ref(target) || self.is_from(of, N_BOX) && !self.is_from(target, N_BOX) {
            of = self.real(if self.is_ref(of) { self.inner[of as usize] } else { self.arg_of(of, 0) });
            far += 1;
        }
        if slice && !self.is_array(of) && !self.is_from(of, N_VEC) && self.shape[of as usize] != Shape::Slice || !slice && far == 0 {
            return e;
        }
        let mut to = self.follow(e);
        for _ in 0..far {
            to.ty = self.real(to.ty);
            to = self.follow(to);
        }
        if change && !to.can_set {
            return e;
        }
        if slice { self.slice_of(to, change) } else { self.reference(to, change) }
    }

    // A reference to all of an array, a Vec or a slice, as a slice.
    pub fn slice_of(&mut self, e: Expr, change: bool) -> Expr {
        let e = self.follow_all(e);
        let ty = self.real(e.ty);
        if change && !e.can_set {
            self.fail(Why::NotMut);
        }
        if self.shape[ty as usize] == Shape::Slice {
            return self.reference(e, change);
        }
        let mut base = self.top;
        if let Val::At(r, _) = e.val {
            if self.is_temp(r) {
                base = r - 1;
            }
        }
        let from = self.lend(e, change);
        if self.is_array(ty) {
            let of = self.make_type(Shape::Slice, self.inner[ty as usize], 0);
            let place = self.new_local(2);
            let r = self.address(e.val);
            self.put(r, place);
            self.number(2, self.count[ty as usize]);
            self.put(2, offset(place, 1));
            self.top = base;
            let ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, of, 0);
            let mut all = self.temporary(place, ty);
            all.from = from;
            return all;
        }
        if !self.is_from(ty, N_VEC) {
            self.fail(Why::Mismatch);
        }
        let of = self.make_type(Shape::Slice, self.arg_of(ty, 0), 0);
        let mut first = e;
        first.ty = USIZE;
        let r = self.any_reg(first);
        let mut all = self.after_length(r, of, change, base);
        all.from = from;
        all
    }

    // A slice of what comes after its length. The address of that is in a register.
    fn after_length(&mut self, r: u32, of: u32, change: bool, base: u32) -> Expr {
        let place = self.new_local(2);
        self.fetch(2, Val::At(r, 0));
        self.put(2, offset(place, 1));
        self.emit_bc(MV, 2, r);
        self.emit_a(AI, 2, 1);
        self.put(2, place);
        self.top = base;
        let ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, of, 0);
        self.temporary(place, ty)
    }

    pub fn no_arguments(&mut self) {
        self.expect(Tok::LParen);
        self.expect(Tok::RParen);
    }

    pub fn load_from(&mut self, r: u32, n: u32, base: u32) -> u32 {
        self.top = base;
        let to = self.new_reg();
        self.fetch(to, Val::At(r, n));
        to
    }

    // The value before the dot, as the method wants it. If it wants a reference to a place whose
    // address can be worked out later, it gets the place, and `this_place` says so.
    pub fn receiver(&mut self, e: Expr, want: u32) -> Expr {
        let ty = self.real(e.ty);
        self.this_place = false;
        if !self.is_ref(want) {
            let e = self.follow_all(e);
            self.used_up(e);
            return e;
        }
        let mut e = e;
        e.ty = ty;
        if self.shape[self.inner[want as usize] as usize] == Shape::Slice {
            self.soon = true;
            e = self.slice_of(e, self.shape[want as usize] == Shape::RefMut);
            self.soon = false;
            return e;
        }
        while self.is_ref(e.ty) && self.is_ref(self.inner[e.ty as usize]) {
            e = self.follow(e);
        }
        if self.is_ref(e.ty) {
            return self.lend_again(e, want, true);
        }
        let change = self.shape[want as usize] == Shape::RefMut;
        if change && !e.can_set {
            self.fail(Why::NotMut);
        }
        if self.waits(e.val) {
            self.this_place = true;
            e.from = self.lend_soon(e, change);
            e.ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
            return e;
        }
        self.soon = true;
        self.reference(e, change)
    }

    // Is this a place that stays where it is while other things are worked out? One that is
    // reached through a variable does, if nothing can change the variable.
    pub fn waits(&self, val: Val) -> bool {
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
    pub fn this_value(&mut self, e: Expr) -> Expr {
        let mut e = e;
        if !self.one[self.real(e.ty) as usize] {
            // passed by its address
            e.val = self.owned(e);
            self.this_place = true;
        }
        if self.has_self(self.f as usize) {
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
    pub fn this_in(&mut self, e: Expr, place: bool, pushed: bool) {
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
    // A call that doesn't come back, with what it is given, was written from `start` on. If the
    // same words are not far back, going there does the same.
    fn same_end(&mut self, start: u32) {
        let n = self.pc - start;
        let slot = (load(OUT + start) & 31) as usize;
        let at = self.ends[slot];
        if n > 4 || self.landed > start {
            return;
        }
        self.ends[slot] = start;
        if at == 0 || at + n > start || start - at > 2040 {
            return;
        }
        for k in 0..n {
            if load(OUT + at + k) != load(OUT + start + k) {
                return;
            }
        }
        self.ends[slot] = at;
        self.pc = start;
        self.jump_back(at);
    }

    pub fn call(&mut self, f: u32, first: Expr, base: u32) -> Expr {
        let mut i = f as usize;
        if f == self.main {
            self.fail(Why::NotYet);
        }
        let start = self.pc;
        let made = self.fn_at[i] == TEMPLATE;
        let own = self.tps;
        let result = self.want;
        let mut this_ty = self.of_type;
        self.of_type = NONE;
        let by_bound = self.by_bound;
        self.by_bound = 0;
        let at_once = self.at_once;
        self.at_once = false;
        let bare = self.bare;
        self.bare = false;
        let operand = self.operand;
        self.operand = 0;
        let compares = self.compares;
        self.compares = 0;
        let rank = self.rank;
        self.rank = 0;
        let compare_ty = self.compare_ty;
        if made {
            this_ty = self.template(i, this_ty);
        }
        let frame = self.frame;
        for r in FIRST..base + 1 {
            let place = self.new_local(1);
            self.put(r, place);
        }
        let mut result = result;
        if made && result != NONE && (operand != 0 || !self.is_last_call()) {
            // what is wanted is said of more than this call
            result = NONE;
        }
        let params = self.takes(i);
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
        let mut given = [0u32; 12]; // the notes of what it is given
        let squares = self.squares;
        self.squares = false;
        let end = if squares { Tok::RBracket } else { Tok::RParen };
        if !open && !bare {
            self.expect(if squares { Tok::LBracket } else { Tok::LParen });
        }
        self.top = FIRST - 1;
        let moves = self.gives_up;
        self.gives_up = false;
        while open || operand == READY || self.tok != end && !bare {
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
            if n == 0 && self.has_self(i) {
                // self, which the value before the dot is for
                self.this_place = false;
                self.at_once = at_once;
                let mut e = if open { self.receiver(first, want) } else { self.inside() };
                self.at_once = false;
                e = self.suit(e, want);
                if !open {
                    e = self.lend_again(e, want, true);
                }
                given[0] = e.from;
                self.gives_up = self.is_guess(e.from);
                this = self.this_value(e);
                place = self.this_place;
                self.top = FIRST - 1;
                n = 1;
                if open {
                    open = false;
                    if bare {
                        break;
                    }
                    if operand == 0 {
                        self.expect(Tok::LParen);
                    }
                    continue;
                }
            } else {
                if open {
                    self.fail(Why::Unknown);
                }
                if compares != 0 {
                    self.wants(compare_ty);
                } else if want != NEVER {
                    self.wants(want);
                } else {
                    self.wants_closure(i, n, own, this_ty);
                }
                let mut e = if operand == READY {
                    if self.piece_at != 0 {
                        self.piece()
                    } else {
                        self.ready
                    }
                } else if operand > 1 || compares != 0 {
                    self.binary(operand)
                } else {
                    self.inside()
                };
                if compares != 0 {
                    e = self.right_side(e, compares - 1, first.ty, rank != 0);
                }
                let mut said = want != NEVER;
                if want == NEVER {
                    // the argument says what a type parameter stands for
                    if self.shape[self.real(e.ty) as usize] == Shape::RefMut {
                        said = self.said_by(i, n, own, this_ty, result);
                    }
                    want = self.param_type(i, n, own, this_ty, e.ty);
                    said |= self.by_ref;
                    if want == NEVER {
                        // or, for a number without a type, what the call should give
                        self.result_type(i, own, this_ty, result);
                        want = self.param_type(i, n, own, this_ty, NONE);
                        if want == NEVER {
                            let ty = self.open(e.ty);
                            want = self.param_type(i, n, own, this_ty, ty);
                        }
                        if want == NEVER {
                            self.fail(Why::NoType);
                        }
                    }
                    self.solve_bounds(own, this_ty);
                }
                let mut e = self.suit(e, want);
                if said {
                    e = self.lend_again(e, want, true);
                }
                if n < 12 {
                    given[n as usize] = e.from;
                }
                self.gives_up |= self.is_guess(e.from);
                let r = self.argument(e);
                if many {
                    self.put(r, offset(slots, k));
                    self.top = FIRST - 1;
                }
                n += 1;
                k += 1;
                if rank != 0 {
                    let r = self.new_reg();
                    self.number(r, rank);
                    n += 1;
                    k += 1;
                }
                if operand != 0 {
                    break;
                }
            }
            if !self.take(if squares { Tok::Semi } else { Tok::Comma }) {
                break;
            }
        }
        if !bare && operand == 0 {
            self.expect(end);
        }
        self.gives_up = moves;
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
            pushed = self.has_self(self.f as usize) || self.vars == LAST && self.last == LAST;
            if pushed {
                self.emit(PU | THIS);
            } else {
                self.this_used = true;
            }
            self.this_in(this, place, pushed);
        }
        let place = self.fn_at[i];
        if place >= PLACED {
            let distance = ORIGIN + self.pc + 1 - (place - PLACED);
            if distance <= 2048 {
                self.emit(CL | 4096 - distance);
            } else {
                self.emit(CX);
                self.emit(place - PLACED);
                if ty == NEVER {
                    self.same_end(start);
                }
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
        let from = if by_bound != 0 { self.called_by_bound(by_bound - 1, &given, params, ty) } else { self.called(i, &given, ty) };
        if ty == NEVER {
            self.note(STOP, 0, 0, 0);
        }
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
        e.from = from;
        // what it gives may be in the frame, or point to something there
        if !self.has_ref[ty as usize] {
            match wide {
                Val::Local(at) => self.frame = at + self.size[ty as usize],
                _ => self.frame = frame,
            }
        }
        e
    }

    // Before the ( of a call: is that all of the expression?
    pub fn is_last_call(&mut self) -> bool {
        let mark = self.mark();
        if self.tok == Tok::LParen || self.squares {
            self.skip_round();
        }
        let last = ends(self.tok) || self.tok == Tok::LBrace || self.tok == Tok::Else || self.tok == Tok::End;
        self.reread(&mark);
        last
    }

    // Where a fn puts what it gives, if that doesn't fit a register.
    pub fn result_place(&mut self, ty: u32) -> Val {
        if !self.one[ty as usize] && ty != UNIT && ty != NEVER {
            return self.new_place(ty);
        }
        Val::Unit
    }

    // ---- functions with type parameters ----

    // Go and read where a fn with type parameters is, from `at` on. There its type parameters
    // have a meaning: they are the ones from `base` on.
    pub fn enter(&mut self, f: usize, at: u32, base: u32, this: u32) {
        self.enter_file(self.fn_name[f] >> 12, at, base, this);
        self.op = op_with(self.fn_name[f] & 0xFFF);
    }

    pub fn enter_file(&mut self, file: u32, at: u32, base: u32, this: u32) {
        self.back = Back {
            mark: self.mark(), file: self.file, this: self.this, base: self.tp_base, end: self.tp_end,
            lives: (self.life_base, self.life_end, self.impl_lives), binding: self.binding, op: self.op,
        };
        self.life_base = self.life_end;
        self.impl_lives = self.life_end;
        self.this = this;
        self.tp_base = base;
        self.tp_end = self.tps;
        self.binding = true;
        self.go_to(file, at);
    }

    pub fn exit(&mut self) {
        let back = self.back;
        self.this = back.this;
        self.tp_base = back.base;
        self.tp_end = back.end;
        self.life_base = back.lives.0;
        self.life_end = back.lives.1;
        self.impl_lives = back.lives.2;
        self.binding = back.binding;
        self.op = back.op;
        self.come_back(&back.mark, back.file);
    }

    // Start on a call of one. Its type parameters stand for nothing yet, but for the ones that
    // `::<` gives, and the ones of its impl that show from `of`, the type it is called on. Gives
    // the type of the impl, or NEVER if that is not known yet.
    pub fn template(&mut self, f: usize, of: u32) -> u32 {
        let mut first = self.binds;
        let base = self.tps;
        let mut n = 0;
        if self.take(Tok::PathSep) {
            self.expect(Tok::Less);
            n = self.type_list(NONE);
            first = self.binds;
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
            self.find_where(base);
            self.exit();
        }
        self.enter(f, self.fn_result[f], base, UNIT);
        self.advance();
        if self.tok != Tok::Less && n != 0 {
            self.fail(Why::Arguments);
        }
        let own = self.tps;
        self.fn_type_params(first, n, NOT_KNOWN);
        self.find_where(own);
        self.exit();
        // a type that was made just now has its own after these
        if self.binds == first + n {
            self.binds = first;
        }
        this
    }

    // After the type parameters of an impl: the type it is for, as far as `hint` shows what
    // they stand for.
    pub fn impl_self(&mut self, hint: u32) -> u32 {
        self.impl_trait();
        self.hint = hint;
        self.read_type()
    }

    // The type of parameter `n` of a fn with type parameters, read where the fn is. A type
    // parameter that stands for nothing yet takes its meaning from `hint`, the type of the value
    // that is given. NEVER if it is still not known, and NONE if there is no such parameter.
    pub fn param_type(&mut self, f: usize, n: u32, base: u32, this: u32, hint: u32) -> u32 {
        self.enter(f, self.fn_result[f], base, this);
        self.advance();
        self.skip_angles();
        self.advance();
        let mut ty = NONE;
        let mut k = 0;
        while self.tok != Tok::RParen && k <= n {
            let by_ref = self.take(Tok::And);
            if by_ref && (self.tok == Tok::Life || self.tok == Tok::Static) {
                self.advance();
            }
            let change = self.take(Tok::Mut);
            if self.take_name(N_SELF) {
                ty = this;
                if by_ref && ty != NEVER {
                    ty = self.ref_to(ty, change);
                }
            } else {
                self.advance();
                self.expect(Tok::Colon);
                if k == n {
                    self.hint = hint;
                }
                self.by_ref = self.tok == Tok::And;
                ty = self.read_type();
            }
            self.take(Tok::Comma);
            k += 1;
        }
        self.exit();
        if k <= n { NONE } else { ty }
    }

    // Would the type of parameter `n` be known from what the call should give?
    fn said_by(&mut self, f: usize, n: u32, base: u32, this: u32, want: u32) -> bool {
        if want == NONE {
            return false;
        }
        let mut old = [0u32; TPS];
        for k in base..self.tps {
            old[k as usize] = self.tp_ty[k as usize];
        }
        self.result_type(f, base, this, want);
        let ty = self.param_type(f, n, base, this, NONE);
        for k in base..self.tps {
            self.tp_ty[k as usize] = old[k as usize];
        }
        ty != NEVER
    }

    // Read what a fn with type parameters gives. A type parameter that stands for nothing yet
    // takes its meaning from `want`, the type that the call should give.
    pub fn result_type(&mut self, f: usize, base: u32, this: u32, want: u32) {
        self.enter(f, self.fn_result[f], base, this);
        // its type parameters can have a -> too
        self.advance();
        self.skip_angles();
        self.skip_round();
        if self.take(Tok::Arrow) {
            self.hint = want;
            self.read_type();
        }
        self.exit();
    }

    // The arguments were read. Find the fn that was made for these types, or make it: note it
    // again, where it is, with its type parameters standing for them.
    pub fn made_fn(&mut self, f: usize, base: u32, this: u32, want: u32) -> u32 {
        let mut this = this;
        if this == NEVER {
            self.enter(f, self.fn_first[f], base, UNIT);
            self.skip_angles();
            this = self.impl_self(NONE);
            self.exit();
        }
        let count = self.tps - base;
        self.solve_bounds(base, this);
        self.result_type(f, base, this, want);
        self.solve_bounds(base, this);
        let mut late = false;
        for k in 0..count {
            if self.tp_ty[(base + k) as usize] == NONE {
                self.tp_ty[(base + k) as usize] = self.unknown(k);
                late = true;
            }
        }
        if late {
            self.solve_bounds(base, this);
        }
        if this == NEVER {
            self.enter(f, self.fn_first[f], base, UNIT);
            self.skip_angles();
            this = self.impl_self(NONE);
            self.exit();
        }
        let mut g = 0;
        while g < self.fns {
            let j = g as usize;
            if self.fn_taken[j] == MADE | f as u32 {
                let more = (self.fn_first[j] + self.takes(j)) as usize;
                let mut same = self.param_ty[more] == this;
                for k in 0..count {
                    if self.real(self.bind[(self.param_ty[more + 1] + k) as usize]) != self.real(self.tp_ty[(base + k) as usize]) {
                        same = false;
                    }
                }
                if same {
                    break;
                }
            }
            g += 1;
        }
        if g == self.fns {
            if !self.holds(f, base) {
                self.fail(Why::Mismatch);
            }
            let mut rhs = this;
            if self.op_of(f, this) != 0 {
                rhs = self.other_side(f, base, this);
            }
            g = self.fns;
            if self.fn_first[f] != 0 {
                self.enter(f, self.fn_first[f], base, this);
                self.life_params();
                self.impl_lives = self.life_end;
                self.go_to(self.fn_name[f] >> 12, self.fn_result[f]);
            } else {
                self.enter(f, self.fn_result[f], base, this);
            }
            self.binding = false;
            self.making = true;
            self.note_fn(this);
            self.making = false;
            self.fn_taken[g as usize] = MADE | f as u32;
            self.add_param(this);
            self.add_param(self.binds);
            for k in 0..count {
                self.add_bind(self.tp_ty[(base + k) as usize]);
            }
            self.keep = self.types;
            self.exit();
            if self.fn_name[f] & 0xFFF == N_NEXT && self.iterates(this) && !self.is_next(g, this) {
                self.fail(Why::Mismatch);
            }
            let op = self.op_of(f, this);
            if op != 0 && !self.is_like_std(g, this, op, rhs) {
                self.fail(Why::Mismatch);
            }
        }
        g
    }

    // A value that is passed by its address. It has to stay the same while the fn runs, as the fn
    // uses it where it is.
    pub fn owned(&mut self, e: Expr) -> Val {
        self.used_up(e);
        if e.owner == Owner::Fresh {
            return e.val;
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

    pub fn argument(&mut self, e: Expr) -> u32 {
        let ty = self.real(e.ty);
        if ty == UNIT {
            self.fail(Why::NotYet);
        }
        if ty == NEVER || self.one[ty as usize] {
            if ty == NEVER {
                self.drop_value(e);
                return self.new_reg();
            }
            self.used_up(e);
            return self.to_reg(e);
        }
        let place = self.owned(e);
        self.address(place)
    }

    pub fn return_expr(&mut self) -> Expr {
        let top = self.top;
        if ends(self.tok) {
            if self.result == NONE {
                self.result = UNIT;
            }
            self.check(UNIT, self.result);
        } else {
            self.wants(self.result);
            let e = self.expr();
            self.give(e);
        }
        self.returns = self.jump_on(self.returns);
        self.leaves();
        self.top = top;
        plain(Val::Unit, NEVER)
    }

    // Put a fn's result where its caller looks for it.
    pub fn give(&mut self, e: Expr) {
        if self.result == NONE {
            self.first_result(e);
            if self.result == NONE {
                self.drop_value(e);
                return;
            }
        }
        let e = self.suit(e, self.result);
        let ty = self.real(e.ty);
        if ty == UNIT || ty == NEVER {
            self.drop_value(e);
            return;
        }
        let e = self.lend_again(e, self.result, false);
        self.used_up(e);
        self.gave(e);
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
        self.copy_words(Val::At(to, 0), e.val, self.size[ty as usize]);
    }

    // What machine.rs has. On the computer each of these is an instruction or so.
    pub fn machine_call(&mut self, name: u32) -> Expr {
        let base = self.top;
        if name >= N_HEAP && name <= N_TAKE {
            // What only the prelude can ask: heap() is where the free memory starts,
            // size_of::<T>() is in words, cast::<T>(x) is the word x as a T, and take::<T>(at) is
            // the T that is at an address.
            let mut ty = UNIT;
            if name != N_HEAP {
                self.expect(Tok::PathSep);
                self.expect(Tok::Less);
                ty = self.read_type();
                self.close_angle();
            }
            self.expect(Tok::LParen);
            let mut e = plain(Val::Const(self.size[ty as usize]), U32);
            if name == N_HEAP {
                let r = self.new_reg();
                self.heaps = self.jump(LW | r, self.heaps);
                e.val = Val::Reg(r);
            } else if name != N_SIZE_OF {
                e = self.inside();
                let r = self.to_reg(e);
                e = plain(Val::Reg(r), ty);
                if name == N_TAKE {
                    if self.one[ty as usize] {
                        e.val = Val::Reg(self.load_from(r, 0, base));
                    } else {
                        let place = self.new_place(ty);
                        self.copy_words(place, Val::At(r, 0), self.size[ty as usize]);
                        self.top = base;
                        e = self.temporary(place, ty);
                    }
                }
            }
            self.expect(Tok::RParen);
            return e;
        }
        if self.tok != Tok::LParen || name < N_TEXT || name > N_KEY || self.sees & MACHINE == 0 && self.file != PRELUDE {
            self.fail(Why::Unknown);
        }
        self.advance();
        match name {
            N_TEXT => {
                let e = self.word_argument();
                let from = self.any_reg(e);
                self.top = base;
                let r = self.new_reg();
                self.emit_bc(TX, r, from);
                self.end_call(Val::Reg(r), U32)
            }
            N_LOAD => {
                let e = self.word_argument();
                let from = self.any_reg(e);
                let r = self.load_from(from, 0, base);
                self.end_call(Val::Reg(r), U32)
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
                self.end_call(Val::Reg(r), U32)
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
                self.note(STOP, 0, 0, 0);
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
                self.end_call(Val::Reg(r), U32)
            }
            _ => {
                let r = self.new_reg();
                self.emit(KY | r);
                self.writes += 1;
                self.end_call(Val::Reg(r), U32)
            }
        }
    }

    // A value from `hold`, in this register, without using another.
    pub fn simple_to(&mut self, reg: u32, e: Expr) {
        if let Val::Const(n) = e.val {
            self.number(reg, n);
        } else {
            self.fetch(reg, e.val);
        }
    }

    pub fn word_argument(&mut self) -> Expr {
        let e = self.inside();
        self.check_value(e, U32);
        e
    }

    pub fn end_call(&mut self, val: Val, ty: u32) -> Expr {
        self.take(Tok::Comma);
        self.expect(Tok::RParen);
        plain(val, ty)
    }
}
