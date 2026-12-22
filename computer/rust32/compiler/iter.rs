// Iterators: a type that has `type Item` has a `next` and everything that the prelude can do with
// that. And ranges, and a `for` over an iterator.
use super::*;
use code::*;
use expr::*;
use items::*;
use borrow::*;
use flow::*;

pub struct Reading {
    outer: u32,
    inner: u32,
    named: u32,
    list: u32,
    elided: u32,
    hint: u32,
    by_ref: bool,
    is_static: bool,
}

impl Compiler {
    // Is it one, or a &mut to one?
    pub fn iterates(&self, ty: u32) -> bool {
        let t = self.iterator_in(ty);
        self.find_member(t, N_ITEM, Member::Type) != 0 || self.is_made(t) && self.find_member(self.inner[t as usize], N_ITEM, Member::Type) != 0
    }

    // Is it an Option, or a reference to one?
    pub fn holds_option(&self, ty: u32) -> bool {
        let ty = self.real(ty);
        self.is_from(if self.is_ref(ty) { self.real(self.inner[ty as usize]) } else { ty }, N_OPTION)
    }

    pub fn is_made_string(&self, ty: u32) -> bool {
        self.prelude && ty == self.global_val[N_STRING as usize] && self.global_ty[N_STRING as usize] >> HOME & 15 == PRELUDE
    }

    fn iterator_in(&self, ty: u32) -> u32 {
        let mut t = self.real(ty);
        while self.shape[t as usize] == Shape::RefMut {
            t = self.real(self.inner[t as usize]);
        }
        t
    }

    // What was found so far about a type that is being read, to go on with after reading another.
    pub fn reading(&self) -> Reading {
        Reading {
            outer: self.life_outer, inner: self.life_inner, named: self.life_named, list: self.life_list,
            elided: self.elided, hint: self.hint, by_ref: self.by_ref, is_static: self.is_static,
        }
    }

    pub fn read_on(&mut self, from: &Reading) {
        self.life_outer = from.outer;
        self.life_inner = from.inner;
        self.life_named = from.named;
        self.life_list = from.list;
        self.elided = from.elided;
        self.hint = from.hint;
        self.by_ref = from.by_ref;
        self.is_static = from.is_static;
    }

    // The Item of an iterator, or NONE if it isn't one. This can be needed in the middle of reading
    // something else that has type parameters.
    pub fn item_of(&mut self, ty: u32) -> u32 {
        let t = self.iterator_in(ty);
        self.type_in(t, N_ITEM, N_NEXT)
    }

    // The type that an impl for this one gives a name, or NONE. It is noted as `name`, and `with` is a
    // fn of the same impl.
    pub fn type_in(&mut self, t: u32, name: u32, with: u32) -> u32 {
        let m = self.find_member(t, name, Member::Type) as usize;
        if m != 0 {
            return self.real(self.member_at[m]);
        }
        if !self.is_made(t) {
            return NONE;
        }
        let of = self.inner[t as usize];
        let m = self.find_member(of, name, Member::Type) as usize;
        if m == 0 {
            return NONE;
        }
        let next = self.find_member(of, with, Member::Method) as usize;
        let f = self.member_at[next] as usize;
        let back = self.back;
        let base = self.tps;
        let read = self.reading();
        self.enter(f, self.fn_first[f], base, UNIT);
        self.type_params(0, 0);
        self.impl_self(t);
        self.find_where(base);
        self.exit();
        self.solve_bounds(base, t);
        self.enter_file(self.fn_name[f] >> 12, self.member_at[m], base, t);
        let item = self.read_type();
        self.exit();
        self.tps = base;
        self.back = back;
        self.read_on(&read);
        item
    }

    // After a type: `::Item`, or that type itself.
    pub fn belongs_to(&mut self, ty: u32) -> u32 {
        if self.tok != Tok::PathSep {
            return ty;
        }
        let of_param = self.of_param;
        self.of_param = false;
        let mark = self.mark();
        self.advance();
        if self.file == PRELUDE && self.take_name(N_TARGET) {
            if ty == NEVER {
                return NEVER;
            }
            if !self.is_ref(ty) {
                self.fail(Why::Type);
            }
            return self.real(self.inner[ty as usize]);
        }
        if self.take_name(N_OUTPUT) {
            return self.output_of(ty, of_param);
        }
        let all = self.take_name(N_INTO_ITER_TYPE);
        if !all && !self.take_name(N_ITEM) {
            self.reread(&mark);
            return ty;
        }
        // it lasts as long as what it is from
        self.life_outer = self.life_inner;
        if ty == NEVER {
            return NEVER;
        }
        if self.has_open(ty) && self.shape[self.real(ty) as usize] == Shape::Open {
            // it isn't known yet what that is
            self.fail(Why::NotYet);
        }
        let mut item = self.into_iter_of(ty);
        if !all && item != NONE {
            item = self.item_of(item);
        }
        if item == NONE {
            self.fail(Why::Type);
        }
        self.belongs_to(item)
    }

    // What a `for` over this would go along: an iterator, or NONE.
    pub fn into_iter_of(&mut self, ty: u32) -> u32 {
        let ty = self.real(ty);
        if self.iterates(ty) {
            return ty;
        }
        let m = self.find_member(ty, N_INTO_ITER_TYPE, Member::Type) as usize;
        if m != 0 {
            return self.member_at[m];
        }
        let shape = self.shape[ty as usize];
        let of = if self.is_ref(ty) { self.real(self.inner[ty as usize]) } else { ty };
        let name = if shape == Shape::Ref { N_ITER_REF } else if shape == Shape::RefMut { N_ITER_REF_MUT } else { N_ITER_OF };
        let mut item = NONE;
        let mut name = name;
        if self.is_from(of, N_VEC) {
            item = self.arg_of(of, 0);
        } else if self.is_from(of, N_OPTION) {
            item = self.arg_of(of, 0);
            if self.is_ref(ty) {
                item = self.make_type(shape, item, 0);
            }
            name = N_OPTION_ITER;
        } else if self.is_ref(ty) && (self.is_array(of) || self.shape[of as usize] == Shape::Slice) {
            item = self.inner[of as usize];
        } else {
            return NONE;
        }
        if !self.prelude {
            self.load_prelude();
        }
        let read = self.reading();
        self.give_type(item);
        let all = self.made_from(self.global_val[name as usize], 1);
        self.read_on(&read);
        all
    }

    // After the name of one of these traits: does this type have it? What is in the < > after
    // that can say more about the type, or about what it has in it.
    pub fn iterator_bound(&mut self, name: u32, of: u32) -> bool {
        if name == N_FROM_ITERATOR {
            self.expect(Tok::Less);
            let item = self.read_type();
            if item == NEVER {
                return true;
            }
            let of = self.real(of);
            if self.shape[of as usize] == Shape::Open && self.count[of as usize] & ANY_TYPE != 0 {
                return true;
            }
            if self.is_from(of, N_VEC) {
                self.close_angle();
                let of = self.real(self.arg_of(of, 0));
                if self.tok == Tok::Plus && self.is_ref(item) && self.shape[of as usize] == Shape::Open {
                    // for partition(): it could be a Vec of these, or of what they are to
                    return true;
                }
                return self.fits_in(item, of);
            }
            if self.is_number(of) {
                // a sum
                let item = self.real(item);
                return self.fits_in(if self.is_ref(item) { self.inner[item as usize] } else { item }, of);
            }
            return self.is_made_string(of) && item == CHAR;
        }
        let of = if name == N_ITERATOR { of } else { self.into_iter_of(of) };
        if of == NONE {
            return false;
        }
        let item = self.item_of(of);
        if item == NONE {
            return false;
        }
        if !self.take(Tok::Less) {
            return true;
        }
        if !self.take_name(N_ITEM) {
            self.fail(Why::Expected);
        }
        self.expect(Tok::Assign);
        self.hint = item;
        let want = self.read_type();
        if want == NEVER || self.real(want) == item || self.fits_in(item, want) {
            return true;
        }
        if name == N_INTO_ITERATOR && self.is_ref(item) {
            // a Vec of numbers can be given more with references to them
            self.fail(Why::NotYet);
        }
        false
    }

    // Is it a method that gets the value itself?
    pub fn takes_self(&mut self, f: u32) -> bool {
        let i = f as usize;
        if self.fn_at[i] != TEMPLATE {
            return !self.is_ref(self.param_ty[self.fn_first[i] as usize]);
        }
        let mark = self.mark();
        let file = self.file;
        self.go_to(self.fn_name[i] >> 12, self.fn_result[i]);
        self.advance();
        self.skip_angles();
        self.advance();
        let by_ref = self.tok == Tok::And;
        self.come_back(&mark, file);
        !by_ref
    }

    // `low..high` and `low..=high`, from the .. on.
    pub fn range_value(&mut self, low: Expr, base: u32) -> Expr {
        if !self.prelude {
            self.load_prelude();
        }
        let start = self.at;
        let same = self.tok == Tok::DotDotSame;
        self.number_type(low.ty);
        // where it goes: the last word says that the end was reached
        let place = self.new_local(if same { 3 } else { 2 });
        let low = self.hold(low);
        self.used_up(low);
        let r = self.any_reg(low);
        self.put(r, place);
        self.top = base;
        self.advance();
        let from = !same && (ends(self.tok) || self.tok == Tok::LBrace);
        self.wants(low.ty);
        let high = if from { plain(Val::Const(0), low.ty) } else { self.binary(1) };
        let high = self.hold(high);
        let ty = self.both(low.ty, high.ty);
        self.number_type(ty);
        let mut ty = self.real(ty);
        if ty == NUM || ty == NEG {
            let end = self.at;
            self.at = start;
            ty = self.open(ty);
            self.at = end;
        }
        self.check_value(low, ty);
        self.check_value(high, ty);
        self.used_up(high);
        let r = self.any_reg(high);
        self.put(r, offset(place, 1));
        if same {
            self.put(0, offset(place, 2));
        }
        self.top = base;
        if self.has_open(ty) {
            self.start_draft();
        }
        self.give_type(ty);
        let t = self.made_from(self.global_val[if same { N_RANGE_SAME } else if from { N_RANGE_FROM } else { N_RANGE } as usize], 1);
        self.temporary(place, t)
    }

    // An array that isn't used any more, as a Vec.
    pub fn own_array(&mut self, e: Expr, base: u32) -> Expr {
        let mut all = e;
        all.from = self.as_value(e);
        self.bare = true;
        self.want = NONE;
        self.method(all, N_OWN, base)
    }

    // `vec![...]`, from the [ on.
    pub fn vec_macro(&mut self, want: u32, base: u32) -> Expr {
        if !self.prelude {
            self.load_prelude();
        }
        let vec = self.global_val[N_VEC as usize];
        let mark = self.mark();
        self.expect(Tok::LBracket);
        let none = self.tok == Tok::RBracket;
        let mut depth = 0u32;
        while depth != 0 || self.tok != Tok::RBracket && self.tok != Tok::Semi && self.tok != Tok::Comma {
            match self.tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
        let times = self.tok == Tok::Semi;
        self.reread(&mark);
        if none || times {
            let m = self.find_member(vec, if none { N_EMPTY } else { N_TIMES }, Member::Method);
            self.want = want;
            if none {
                self.advance();
                self.advance();
                self.bare = true;
            } else {
                self.squares = true;
            }
            return self.call(self.member_at[m as usize], plain(Val::Unit, UNIT), base);
        }
        if want != NONE && self.is_from(self.real(want), N_VEC) {
            let item = self.arg_of(self.real(want), 0);
            let array = self.make_type(Shape::Array, item, 0);
            self.wants(array);
        }
        let all = self.primary();
        self.own_array(all, base)
    }

    // `for x in it`, after the `it`.
    pub fn for_iterator(&mut self, it: Expr, l: &Loop) {
        let top = l.before.top;
        let ty = self.real(it.ty);
        let note = self.as_value(it);
        let mut it = it;
        it.from = note;
        let home = self.new_home(0, ty);
        self.set(home, it);
        self.top = top;
        self.declare(0, ty, home, true, 0);
        self.first_value(it);
        let i = self.locals as usize - 1;
        let began = self.mark();
        let start = self.here();
        let head = self.note_head();
        self.deep += 1;
        let mut e = self.local_place(i);
        e.from = self.mention(i, self.at);
        self.bare = true;
        self.want = NONE;
        let e = self.method(e, N_NEXT, top);
        let some = self.real(e.ty);
        // a None is 0 there
        let r = self.new_reg();
        self.fetch(r, e.val);
        let no = self.jump_if(r, 0, true, 0);
        self.top = top;
        let mut item = e;
        item.val = offset(e.val, 1);
        item.ty = self.real(self.arg_of(some, 0));
        item.from = self.same_note(e.from);
        self.go_in(item, PART, 1, 0, item.ty);
        item.can_set = false;
        item.owner = Owner::Fresh;
        self.each_one(item, l);
        self.enter_loop(l.label, WHILE, NONE, &began);
        self.body(start, no, Val::Unit, plain(Val::Unit, UNIT), head);
    }
}
