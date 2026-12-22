// A fn with type parameters is checked by itself, as rustc does, before it is made for the types
// it is used with. Each type parameter stands for a type of its own then, that can do what its
// bounds say and nothing else. What is written for that isn't kept: if there was anything to
// check, the compiler starts again, and compiles.
use super::*;
use code::*;
use items::*;
use borrow::*;

// What is noted of such a type, in `bound`
const OPAQUE: u32 = 1;
const ORDERED: u32 = 2; // <
const TOTAL: u32 = 4; // Ord
const ALL_EQ: u32 = 8;

// The bounds are read once for each of these
const ABLE: u32 = 0; // what the types can do
const ITEMS_OF: u32 = 1; // which items the iterators have
const ITEMS_ABLE: u32 = 2; // and what those can do, in `where I::Item: Copy`
const METHODS: u32 = 3;
const HOLDS: u32 = 4; // does a type that is given have what it says?

// The methods of __Any in the prelude, from `next` on
const NEXT_BACK: u32 = 1;
const LEN: u32 = 2;
const INTO_ITER: u32 = 3;
const MOST_OF: u32 = 4; // max, and min after it

impl Compiler {
    // Gives false if there is nothing to check.
    pub fn check_templates(&mut self) -> bool {
        let mut any = false;
        let last = self.fns;
        let types = self.types;
        for f in 0..last as usize {
            if self.fn_at[f] == TEMPLATE && self.fn_name[f] >> 12 != PRELUDE {
                self.check_template(f);
                any = true;
            }
        }
        for t in FIRST_TYPE..types {
            if self.shape[t as usize] == Shape::Template && self.inner[t as usize] != PRELUDE {
                self.check_type(t);
                any = true;
            }
        }
        any
    }

    // A struct or enum with type parameters: its parts have to be all right for any type that has
    // what its bounds say.
    fn check_type(&mut self, t: u32) {
        let file = self.inner[t as usize];
        let at = self.count[t as usize];
        self.clear_params();
        self.go_to(file, at);
        let n = self.type_params(0, 0);
        self.stand_ins();
        for step in 0..METHODS + 1 {
            self.enter_file(file, at, 0, UNIT);
            self.bounds_of(0, step);
            self.exit();
        }
        for k in 0..n {
            self.give_type(self.tp_ty[k as usize]);
        }
        self.made_from(t, n);
        self.tps = 0;
    }

    fn clear_params(&mut self) {
        self.this = UNIT;
        self.tps = 0;
        self.tp_base = 0;
        self.tp_end = 0;
        self.life_base = 0;
        self.life_end = 0;
        self.impl_lives = 0;
    }

    fn stand_ins(&mut self) {
        for k in 0..self.tps {
            let t = if self.bound_kind(k) != 0 { self.opaque(Shape::Closure, NONE) } else { self.opaque(Shape::Struct, 0) };
            self.tp_ty[k as usize] = t;
        }
    }

    // At the type parameters of a struct or enum, which are known from `base` on.
    pub fn type_holds(&mut self, base: u32) -> bool {
        let before = self.lacks;
        self.lacks = false;
        self.bounds_of(base, HOLDS);
        let holds = !self.lacks;
        self.lacks = before;
        holds
    }

    // Make the fn for types that only its bounds say something about.
    fn check_template(&mut self, f: usize) {
        self.clear_params();
        self.go_to(self.fn_name[f] >> 12, self.fn_result[f]);
        let mut this = self.template(f, NONE);
        self.stand_ins();
        for step in 0..METHODS + 1 {
            self.each_bound(f, 0, step);
        }
        let name = self.trait_with(f as u32);
        if name != 0 {
            // Self is any type that has the trait
            this = self.opaque(Shape::Struct, 0);
            for step in 0..METHODS + 1 {
                self.has_step(this, name, step);
            }
            if !self.can_copy[this as usize] && !self.can_clone[this as usize] {
                // it may not even have a size, so there can't be a value of it
                self.size[this as usize] = 0;
                let first = self.fn_first[f - 1];
                let mut good = self.fn_result[f - 1] != SELF;
                for k in 0..self.takes(f - 1) {
                    good &= self.param_ty[(first + k) as usize] != SELF;
                }
                if !good {
                    self.fail(Why::NotYet);
                }
            }
        }
        self.made_fn(f, 0, this, NONE);
        self.tps = 0;
    }

    // The trait that has this fn, or 0.
    fn trait_with(&self, f: u32) -> u32 {
        for name in 1..self.names + 1 {
            if self.is_trait(name) && f > self.global_val[name as usize] && f < self.global_ty[name as usize] - IS_TRAIT {
                return name;
            }
        }
        0
    }

    // One step of what a type with this trait can do, for a trait of the program.
    fn has_step(&mut self, t: u32, name: u32, step: u32) {
        if step == ABLE {
            self.able(t, name);
        } else if step == METHODS {
            let m = self.find_member(t, name, Member::Trait) as usize;
            if self.member_at[m] != 0 {
                // it was said twice
                return;
            }
            self.member_at[m] = 1;
            for f in self.global_val[name as usize]..self.global_ty[name as usize] - IS_TRAIT {
                self.trait_fn(f as usize, t);
            }
        }
        self.others(t, name, step);
    }

    // Go along what a trait of the program says that a type has to have too.
    fn others(&mut self, t: u32, name: u32, step: u32) {
        let back = self.back;
        self.enter_file(0, self.fn_first[self.global_val[name as usize] as usize], self.tps, t);
        if self.take(Tok::Colon) {
            self.bounds(t, step, false);
        }
        self.exit();
        self.back = back;
    }

    // There is an impl of a trait for this type. Does it have what the trait wants of it?
    pub fn has_others(&mut self, ty: u32, name: u32) {
        self.lacks = false;
        self.others(ty, name, HOLDS);
        if self.lacks {
            self.fail(Why::Mismatch);
        }
    }

    fn opaque(&mut self, shape: Shape, inner: u32) -> u32 {
        let t = self.add_type(shape, inner, 0, 1);
        let i = t as usize;
        self.one[i] = false;
        self.can_copy[i] = false;
        self.can_clone[i] = false;
        self.can_compare[i] = false;
        self.bound[i] = OPAQUE;
        self.keep = self.types;
        t
    }

    // Is `<` all right between two of these? In the prelude it is for something that needs Ord.
    pub fn is_ordered(&self, ty: u32) -> bool {
        self.is_opaque(ty) && self.bound[ty as usize] & if self.file == PRELUDE { TOTAL } else { ORDERED } != 0
    }

    fn is_opaque(&self, ty: u32) -> bool {
        self.shape[ty as usize] == Shape::Struct && !self.is_made(ty) && self.bound[ty as usize] & OPAQUE != 0
    }

    // Do the types that the type parameters from `base` on stand for have what the bounds say?
    pub fn holds(&mut self, f: usize, base: u32) -> bool {
        self.lacks = false;
        self.each_bound(f, base, HOLDS);
        !self.lacks
    }

    // Go along the bounds of a fn and of its impl.
    fn each_bound(&mut self, f: usize, base: u32, step: u32) {
        if self.fn_first[f] != 0 {
            self.enter(f, self.fn_first[f], base, UNIT);
            self.bounds_of(base, step);
            self.exit();
        }
        self.enter(f, self.fn_result[f], base, UNIT);
        self.advance();
        self.bounds_of(base, step);
        self.exit();
        for k in base..self.tps {
            if self.tp_name[k as usize] >= IMPLIED {
                self.enter_file(self.tp_file[k as usize], self.tp_bound[k as usize], base, UNIT);
                self.bounds(self.tp_ty[k as usize], step, false);
                self.exit();
            }
        }
    }

    // Those in <...>, and after the next `where`.
    fn bounds_of(&mut self, base: u32, step: u32) {
        if self.take(Tok::Less) {
            while self.tok == Tok::Life {
                self.advance();
                self.take(Tok::Comma);
            }
            while self.tok != Tok::More && self.tok != Tok::Shr {
                let t = self.param_named(base);
                if self.take(Tok::Colon) {
                    self.bounds(t, step, false);
                }
                self.take(Tok::Comma);
            }
            self.close_angle();
        }
        while self.tok != Tok::LBrace && self.tok != Tok::Semi && !self.is(N_WHERE) {
            self.advance();
        }
        if !self.take_name(N_WHERE) {
            return;
        }
        while self.tok != Tok::LBrace && self.tok != Tok::Semi {
            let mut t = self.param_named(base);
            let item = self.take(Tok::PathSep);
            if item {
                if !self.take_name(N_ITEM) {
                    self.fail(Why::NotYet);
                }
                if step >= ITEMS_ABLE {
                    let of = self.into_iter_of(t);
                    if of == NONE {
                        self.fail(Why::Type);
                    }
                    t = self.item_of(of);
                }
            }
            if !self.take(Tok::Colon) {
                self.fail(Why::NotYet);
            }
            self.bounds(t, step, item);
            self.take(Tok::Comma);
        }
    }

    // The type that the type parameter with this name stands for.
    fn param_named(&mut self, base: u32) -> u32 {
        for k in base..self.tps {
            if self.tok == Tok::Name && self.tp_name[k as usize] == self.num {
                self.advance();
                return self.tp_ty[k as usize];
            }
        }
        self.fail(Why::NotYet)
    }

    // `A + B + C`
    fn bounds(&mut self, t: u32, step: u32, item: bool) {
        loop {
            if self.tok != Tok::Name {
                self.fail(Why::NotYet);
            }
            let name = self.num;
            self.advance();
            if self.is_trait(name) && step != HOLDS && (!item || step >= ITEMS_ABLE && self.is_opaque(t)) {
                self.has_step(t, name, if item && step == ITEMS_ABLE { ABLE } else { step });
            } else if step == HOLDS {
                if !self.has_trait(t, name) {
                    self.lacks = true;
                }
                self.skip_bound_rest();
            } else if item && step == ITEMS_ABLE {
                if self.is_opaque(t) {
                    self.able(t, name);
                }
                self.skip_bound_rest();
            } else if !item && step == ABLE {
                self.able(t, name);
                self.skip_bound_rest();
            } else if !item && step == ITEMS_OF {
                self.items_of(t, name);
            } else if step == METHODS && (!item || self.is_opaque(t)) {
                self.methods_of(t, name);
            } else {
                self.skip_bound_rest();
            }
            if !self.take(Tok::Plus) {
                return;
            }
        }
    }

    // After the name of a trait: `<Item = A>` or `(A) -> B`
    fn skip_bound_rest(&mut self) {
        self.skip_angles();
        if self.tok == Tok::LParen {
            self.skip_round();
            if self.take(Tok::Arrow) {
                let mut depth = 0u32;
                loop {
                    match self.tok {
                        Tok::LParen | Tok::LBracket | Tok::Less => depth += 1,
                        Tok::RParen | Tok::RBracket | Tok::More => {
                            if depth == 0 {
                                return;
                            }
                            depth -= 1;
                        }
                        Tok::Shr => {
                            if depth == 0 {
                                return;
                            }
                            if depth == 1 {
                                self.tok = Tok::More;
                                return;
                            }
                            depth -= 2;
                        }
                        Tok::Comma | Tok::Plus | Tok::LBrace | Tok::Semi | Tok::End => if depth == 0 {
                            return;
                        },
                        _ => {}
                    }
                    self.advance();
                }
            }
        }
    }

    pub fn is_trait(&self, name: u32) -> bool {
        self.global_ty[name as usize] & KIND == IS_TRAIT
    }

    fn able(&mut self, t: u32, name: u32) {
        let i = t as usize;
        if self.is_trait(name) {
            if self.find_member(t, name, Member::Trait) == 0 {
                self.add_member(t, name, Member::Trait, 0);
            }
            return;
        }
        match name {
            N_COPY_TRAIT => {
                self.can_copy[i] = true;
                self.can_clone[i] = false;
            }
            N_CLONE => self.can_clone[i] = !self.can_copy[i],
            N_PARTIAL_EQ | N_EQ | N_PARTIAL_ORD | N_ORD => {
                self.can_compare[i] = true;
                if self.shape[i] == Shape::Struct {
                    self.bound[i] |= match name {
                        N_PARTIAL_EQ => 0,
                        N_EQ => ALL_EQ,
                        N_PARTIAL_ORD => ORDERED,
                        _ => ALL_EQ | ORDERED | TOTAL,
                    };
                }
            }
            N_DEBUG => if self.says(t, name) == false {
                self.add_member(t, name, Member::Trait, 0);
            },
            N_ITERATOR | N_INTO_ITERATOR | N_DOUBLE_ENDED | N_EXACT_SIZE | N_FN | N_FN_MUT | N_FN_ONCE | N_DEFAULT | N_SEND | N_SYNC | N_SIZED => {}
            _ => self.fail(Why::NotYet),
        }
    }

    fn items_of(&mut self, t: u32, name: u32) {
        let into = name == N_INTO_ITERATOR;
        if self.is_trait(name) || !into && name != N_ITERATOR && name != N_DOUBLE_ENDED && name != N_EXACT_SIZE {
            self.skip_bound_rest();
            return;
        }
        let mut item = NONE;
        if self.take(Tok::Less) {
            if !self.take_name(N_ITEM) {
                self.fail(Why::Expected);
            }
            self.expect(Tok::Assign);
            item = self.read_type();
            self.close_angle();
        }
        let mut of = t;
        if into {
            of = self.opaque(Shape::Struct, 0);
            self.add_member(t, N_INTO_ITER_TYPE, Member::Type, of);
        }
        let m = self.find_member(of, N_ITEM, Member::Type) as usize;
        if m != 0 {
            // said twice, as in `Iterator<Item = u32> + DoubleEndedIterator`
            if item != NONE {
                self.member_at[m] = item;
            }
            return;
        }
        if item == NONE {
            item = self.opaque(Shape::Struct, 0);
        }
        self.add_member(of, N_ITEM, Member::Type, item);
        self.has_ref[t as usize] = self.has_ref[item as usize];
        self.has_life[t as usize] = self.has_life[item as usize];
        self.has_ref[of as usize] = self.has_ref[item as usize];
        self.has_life[of as usize] = self.has_life[item as usize];
    }

    fn methods_of(&mut self, t: u32, name: u32) {
        if name == N_ITERATOR || name == N_DOUBLE_ENDED || name == N_EXACT_SIZE {
            self.any_fn(0, t);
            if name == N_DOUBLE_ENDED {
                self.any_fn(NEXT_BACK, t);
            } else if name == N_EXACT_SIZE {
                self.any_fn(LEN, t);
            }
        } else if name == N_INTO_ITERATOR {
            self.any_fn(INTO_ITER, t);
            let of = self.into_iter_of(t);
            self.any_fn(0, of);
        } else if name == N_ORD {
            self.any_fn(MOST_OF, t);
            self.any_fn(MOST_OF + 1, t);
        } else if name >= N_FN && name <= N_FN_ONCE {
            self.called_fn(t, name);
            return;
        }
        self.skip_bound_rest();
    }

    // One of the methods of __Any, for this type.
    fn any_fn(&mut self, n: u32, t: u32) {
        if !self.prelude {
            self.load_prelude();
        }
        let next = self.find_member(self.global_val[N_ANY_TYPE as usize], N_NEXT, Member::Method);
        let f = (self.member_at[next as usize] + n) as usize;
        if self.find_member(t, self.fn_name[f] & 0xFFF, Member::Method) != 0 {
            // a bound that is there twice, or says this too
            return;
        }
        let back = self.back;
        self.enter(f, self.fn_result[f], self.tps, t);
        // all that it has in it has one life
        self.name_tp(N_ITERATORS);
        self.impl_lives = self.life_end;
        self.binding = false;
        self.making = true;
        let g = self.note_fn(t);
        self.making = false;
        self.is_pub = true;
        let m = self.add_member(t, self.fn_name[g as usize], Member::Method, g) as usize;
        self.member_link[m] |= self.home();
        self.exit();
        self.back = back;
    }

    // One of the fns of a trait, where Self is this type.
    fn trait_fn(&mut self, f: usize, t: u32) {
        let name = self.fn_name[f];
        if self.fn_at[f] == TEMPLATE || name == 0 {
            // the body of the one before it, or the start of the trait
            return;
        }
        self.is_pub = true;
        if self.fn_at[f] == ITS_CONST {
            self.add_const(t, name, self.fn_result[f], 0);
            self.member_stays[self.members as usize] = true;
            return;
        }
        let first = self.params;
        for k in 0..self.takes(f) {
            let i = (self.fn_first[f] + k) as usize;
            let ty = self.for_self(self.param_ty[i], t);
            self.add_param(ty);
            self.param_life[self.params as usize - 1] = self.param_life[i];
        }
        let result = self.for_self(self.fn_result[f], t);
        let g = self.bare_fn(self.fn_name[f], first, result);
        self.fn_params[g] = self.fn_params[f];
        self.fn_life[g] = self.fn_life[f];
        self.is_pub = true;
        if self.find_member(t, self.fn_name[f], Member::Method) != 0 {
            // two traits have it: which one it is has to be said
            self.fail(Why::NotYet);
        }
        let m = self.add_member(t, self.fn_name[f], Member::Method, g as u32) as usize;
        self.member_link[m] |= self.home();
    }

    // This type, with `t` where it says Self.
    fn for_self(&mut self, ty: u32, t: u32) -> u32 {
        if ty == SELF {
            return t;
        }
        let i = ty as usize;
        let shape = self.shape[i];
        match shape {
            Shape::Array | Shape::Ref | Shape::RefMut | Shape::Slice => {
                let inner = self.for_self(self.inner[i], t);
                self.make_type(shape, inner, self.count[i])
            }
            Shape::Tuple => {
                let n = self.count[i];
                for k in 0..n {
                    let part = self.for_self(self.tuple_part(ty, k), t);
                    self.give_type(part);
                }
                self.tuple_type(n)
            }
            _ => ty,
        }
    }

    // A fn that has no body, as nothing of this is kept.
    pub fn bare_fn(&mut self, name: u32, first: u32, result: u32) -> usize {
        let g = self.fns as usize;
        if g + 1 >= FNS {
            self.fail(Why::TooMany);
        }
        self.fns += 1;
        self.fn_name[g] = name;
        self.fn_first[g] = first;
        self.fn_result[g] = result;
        self.fn_taken[g] = self.taken;
        self.fn_params[g] = 0;
        self.fn_at[g] = 0;
        g
    }

    // What `Fn(A) -> B` says can be done with a type.
    fn called_fn(&mut self, t: u32, name: u32) {
        let mut types = [0u32; 6];
        let mut lives = [0u32; 6];
        let mut n = 0;
        self.expect(Tok::LParen);
        while !self.take(Tok::RParen) {
            if n == 6 {
                self.fail(Why::TooMany);
            }
            types[n] = self.read_type();
            lives[n] = self.life_outer << HALF | self.life_inner;
            n += 1;
            self.take(Tok::Comma);
        }
        let mut result = UNIT;
        if self.take(Tok::Arrow) {
            result = self.read_type();
        }
        let this = if name == N_FN_ONCE { t } else { self.ref_to(t, name == N_FN_MUT) };
        let first = self.params;
        self.add_param(this);
        for k in 0..n {
            self.add_param(types[k]);
            self.param_life[self.params as usize - 1] = lives[k];
        }
        let g = self.bare_fn(N_ANY, first, result);
        self.fn_params[g] = WITH_SELF | n as u32 + 1;
        self.fn_life[g] = DONE;
        self.count[t as usize] = g as u32;
        self.keep = self.types;
    }

    // Does a type have this trait?
    pub fn has_trait(&mut self, ty: u32, name: u32) -> bool {
        let ty = self.real(ty);
        let i = ty as usize;
        let shape = self.shape[i];
        if self.is_trait(name) {
            return self.says(ty, name);
        }
        match name {
            N_COPY_TRAIT => return shape == Shape::Open || self.can_copy[i],
            N_CLONE => {
                if shape == Shape::Open || self.can_copy[i] || self.can_clone[i] {
                    return true;
                }
                if shape == Shape::Closure {
                    self.fail(Why::NotYet);
                }
                return match shape {
                    Shape::Array | Shape::Tuple => self.parts_have(ty, name),
                    _ => self.has_method(ty, N_CLONE_FN) != 0 && self.parts_have(ty, name),
                };
            }
            N_PARTIAL_EQ | N_EQ | N_PARTIAL_ORD | N_ORD => {}
            N_DEBUG => if self.is_opaque(ty) {
                return self.says(ty, name);
            },
            N_DOUBLE_ENDED | N_EXACT_SIZE => {
                if !self.iterates(ty) {
                    return false;
                }
                let next = self.find_member(self.global_val[N_ANY_TYPE as usize], N_NEXT, Member::Method) as usize;
                let f = self.member_at[next] + if name == N_EXACT_SIZE { LEN } else { NEXT_BACK };
                return self.has_method(ty, self.fn_name[f as usize] & 0xFFF) != 0;
            }
            // these are looked at where they say what another type parameter is
            N_ITERATOR | N_INTO_ITERATOR | N_FROM_ITERATOR | N_FN | N_FN_MUT | N_FN_ONCE | N_DEFAULT | N_SEND | N_SYNC | N_SIZED => return true,
            _ => self.fail(Why::NotYet),
        }
        if self.is_opaque(ty) {
            let needs = match name {
                N_PARTIAL_EQ => return self.can_compare[i],
                N_EQ => ALL_EQ,
                N_PARTIAL_ORD => ORDERED,
                _ => TOTAL,
            };
            return self.bound[i] & needs != 0;
        }
        match shape {
            Shape::Word | Shape::Open => true,
            Shape::Closure => false,
            Shape::Struct | Shape::Enum => {
                if self.is_made_string(ty) {
                    return true;
                }
                let known = self.is_from(ty, N_VEC) || self.is_from(ty, N_OPTION) || self.is_from(ty, N_BOX) || self.is_from(ty, N_RESULT);
                (known || self.says(ty, name)) && self.parts_have(ty, name)
            }
            _ => self.parts_have(ty, name),
        }
    }

    // Was it derived, or is there an impl?
    fn says(&self, ty: u32, name: u32) -> bool {
        self.find_member(ty, name, Member::Trait) != 0 || self.is_made(ty) && self.find_member(self.inner[ty as usize], name, Member::Trait) != 0
    }

    // Do the types that this one is made of have a trait?
    fn parts_have(&mut self, ty: u32, name: u32) -> bool {
        let mut n = 0;
        match self.shape[ty as usize] {
            Shape::Array | Shape::Ref | Shape::RefMut | Shape::Slice => return self.has_trait(self.inner[ty as usize], name),
            Shape::Tuple => n = self.count[ty as usize],
            _ => if self.is_made(ty) { n = self.args(ty) },
        }
        for k in 0..n {
            if !self.has_trait(self.arg_of(ty, k), name) {
                return false;
            }
        }
        true
    }
}
