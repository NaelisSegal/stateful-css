// Types, and the fields, variants and methods that belong to them.
use super::*;
use check::*;

// What of a number fits a type of this kind, as a word: what `as` does.
pub fn cut(kind: u32, n: u32) -> u32 {
    match kind {
        1 => n & 0xFF,
        2 => if n & 0x80 != 0 { n | 0xFFFFFF00 } else { n & 0xFF },
        3 => n & 0xFFFF,
        4 => if n & 0x8000 != 0 { n | 0xFFFF0000 } else { n & 0xFFFF },
        _ => n,
    }
}

// Is this number one of a kind? `signed` says if the word is one with a sign.
pub fn in_range(kind: u32, n: u32, signed: bool) -> bool {
    if signed {
        return kind & 1 == 0 && cut(kind, n) == n;
    }
    cut(kind, n) == n && (kind & 1 == 1 || n < 0x80000000)
}

// The number type with this name, or UNIT.
pub fn number_name(name: u32) -> u32 {
    match name {
        N_U32 => U32,
        N_I32 => I32,
        N_USIZE => USIZE,
        N_U8 => U8,
        N_U16 => U16,
        N_I8 => I8,
        N_I16 => I16,
        N_ISIZE => ISIZE,
        _ => UNIT,
    }
}

impl Compiler {
    pub fn add_type(&mut self, shape: Shape, inner: u32, count: u32, size: u32) -> u32 {
        let t = self.types as usize;
        if t >= TYPES {
            self.fail(Why::TooMany);
        }
        self.types += 1;
        self.shape[t] = shape;
        self.inner[t] = inner;
        self.count[t] = count;
        self.size[t] = size;
        self.one[t] = size == 1;
        self.can_copy[t] = true;
        self.can_compare[t] = size == 1;
        self.has_ref[t] = false;
        self.has_life[t] = false;
        self.has_mut[t] = false;
        self.life_count[t] = 0;
        self.bound[t] = 0;
        t as u32
    }

    pub fn add_types(&mut self) {
        for i in 0..FIRST_TYPE {
            let size = if i == UNIT || i == NEVER || i == SELF { 0 } else { 1 };
            self.add_type(Shape::Word, 0, 0, size);
        }
        self.has_ref[STR as usize] = true;
        self.has_life[STR as usize] = true;
        self.can_compare[STR as usize] = false;
    }

    // An array or a reference. The same one is the same number.
    // What `&self` is in an impl of this type.
    pub fn ref_to(&mut self, ty: u32, change: bool) -> u32 {
        if ty == STR {
            return STR;
        }
        self.make_type(if change { Shape::RefMut } else { Shape::Ref }, ty, 0)
    }

    pub fn make_type(&mut self, shape: Shape, inner: u32, count: u32) -> u32 {
        let mut t = FIRST_TYPE;
        while t < self.types {
            let i = t as usize;
            if self.inner[i] == inner && self.shape[i] == shape && self.count[i] == count && self.size[i] != STALE {
                return t;
            }
            t += 1;
        }
        if shape == Shape::Array {
            let size = self.size[inner as usize];
            if self.shape[inner as usize] == Shape::Named {
                self.fail(Why::Order);
            }
            if size == 0 || count > 0x1FFFF / size {
                self.fail(Why::TooMuchData);
            }
            self.add_type(shape, inner, count, size * count);
            let i = t as usize;
            self.one[i] = false;
            self.can_compare[i] = self.can_compare[inner as usize] && size != 0;
            self.can_copy[i] = self.can_copy[inner as usize];
            self.has_ref[i] = self.has_ref[inner as usize];
        } else if shape == Shape::Slice {
            // how big it is isn't known, so there is only a reference to it
            self.add_type(shape, inner, 0, 0);
            self.can_copy[t as usize] = false;
            self.has_ref[t as usize] = self.has_ref[inner as usize];
        } else {
            self.add_type(shape, inner, 0, if self.shape[inner as usize] == Shape::Slice { 2 } else { 1 });
            self.has_ref[t as usize] = true;
            self.can_compare[t as usize] = false;
            self.can_copy[t as usize] = shape == Shape::Ref;
        }
        self.has_life[t as usize] = self.has_life[inner as usize] || shape == Shape::Ref || shape == Shape::RefMut;
        self.has_mut[t as usize] = self.has_mut[inner as usize] || shape == Shape::RefMut;
        t
    }

    // `(A, B)`: the last `n` types in `given_ty` are what is in it.
    pub fn tuple_type(&mut self, n: u32) -> u32 {
        self.given -= n;
        let from = self.given;
        let mut t = FIRST_TYPE;
        while t < self.types {
            let i = t as usize;
            if self.shape[i] == Shape::Tuple && self.count[i] == n && self.size[i] != STALE && self.same_types(self.bound[i], from, n) {
                return t;
            }
            t += 1;
        }
        self.add_type(Shape::Tuple, 0, n, 0);
        self.bound[t as usize] = self.binds;
        self.one[t as usize] = false;
        self.can_compare[t as usize] = true;
        self.can_clone[t as usize] = false;
        let mut size = 0;
        for k in 0..n {
            let part = self.given_ty[(from + k) as usize];
            self.add_bind(part);
            self.add_part(t, part);
            if self.has_life[part as usize] {
                self.has_life[t as usize] = true;
            }
            size += self.size[part as usize];
        }
        if size == 0 || size > 0x1FFFF {
            self.fail(Why::NotYet);
        }
        self.size[t as usize] = size;
        t
    }

    // Are the types from `a` on in `bind` the ones from `b` on in `given_ty`?
    fn same_types(&self, a: u32, b: u32, n: u32) -> bool {
        for k in 0..n {
            if self.bind[(a + k) as usize] != self.given_ty[(b + k) as usize] {
                return false;
            }
        }
        true
    }

    pub fn give_type(&mut self, ty: u32) {
        if self.given as usize >= GIVEN {
            self.fail(Why::TooMany);
        }
        self.given_ty[self.given as usize] = self.real(ty);
        self.given += 1;
    }

    // What is in a tuple at this place.
    pub fn tuple_part(&self, ty: u32, n: u32) -> u32 {
        self.real(self.bind[(self.bound[ty as usize] + n) as usize])
    }

    // What a made type has for its type parameter `k`.
    pub fn arg_of(&self, ty: u32, k: u32) -> u32 {
        self.real(self.bind[(self.bound[ty as usize] + k) as usize])
    }

    // How many type parameters a made type has.
    pub fn args(&self, ty: u32) -> u32 {
        self.bind[self.bound[ty as usize] as usize - 1]
    }

    // Is there a type in this that isn't known yet, or one that only stands for another?
    pub fn has_open(&self, ty: u32) -> bool {
        let i = ty as usize;
        let mut n = 0;
        match self.shape[i] {
            Shape::Open | Shape::Same => return true,
            Shape::Closure => return ty == self.renewed,
            Shape::Array | Shape::Ref | Shape::RefMut | Shape::Slice => return self.has_open(self.inner[i]),
            Shape::Tuple => n = self.count[i],
            _ => if self.is_made(ty) { n = self.args(ty) },
        }
        for k in 0..n {
            if self.has_open(self.bind[(self.bound[i] + k) as usize]) {
                return true;
            }
        }
        false
    }

    // Is this type in that one?
    pub fn is_in(&self, open: u32, ty: u32) -> bool {
        let ty = self.real(ty);
        let i = ty as usize;
        let mut n = 0;
        match self.shape[i] {
            Shape::Open | Shape::Closure => return ty == open,
            Shape::Array | Shape::Ref | Shape::RefMut | Shape::Slice => return self.is_in(open, self.inner[i]),
            Shape::Tuple => n = self.count[i],
            _ => if self.is_made(ty) { n = self.args(ty) },
        }
        for k in 0..n {
            if self.is_in(open, self.arg_of(ty, k)) {
                return true;
            }
        }
        false
    }

    // The same type without open types in it, at the end of a fn. A number that nothing settled
    // is an i32.
    pub fn close(&mut self, ty: u32) -> u32 {
        let ty = self.real(ty);
        let i = ty as usize;
        if !self.has_open(ty) {
            return ty;
        }
        let shape = self.shape[i];
        match shape {
            Shape::Closure => ty,
            Shape::Open => {
                if self.count[i] & ANY_TYPE != 0 {
                    self.fail_at(Why::NoType, self.bound[i] & 0xFFFFFF);
                }
                if self.count[i] & BIG != 0 {
                    self.fail_at(Why::Number, self.bound[i] & 0xFFFFFF);
                }
                I32
            }
            Shape::Array | Shape::Ref | Shape::RefMut | Shape::Slice => {
                let inner = self.close(self.inner[i]);
                self.make_type(shape, inner, self.count[i])
            }
            _ => {
                let n = if shape == Shape::Tuple { self.count[i] } else { self.args(ty) };
                for k in 0..n {
                    let part = self.close(self.arg_of(ty, k));
                    self.give_type(part);
                }
                if shape == Shape::Tuple { self.tuple_type(n) } else { self.made_from(self.inner[i], n) }
            }
        }
    }

    // ---- types that aren't known yet ----

    // Nothing has said what type this is, but something further on may. Until then it is a type
    // of its own. The code for it can't be right, so this fn is read to its end for its types
    // only, and then written knowing them. `n` is for when there are more at one place.
    pub fn unknown(&mut self, n: u32) -> u32 {
        let key = self.at | n + 1 << 24;
        self.guess = true;
        let old = self.known_type(key);
        if old != NONE {
            return old;
        }
        self.start_draft();
        let t = self.add_type(Shape::Open, key, ANY_TYPE, 1);
        self.bound[t as usize] = key;
        self.one[t as usize] = false;
        self.can_compare[t as usize] = true;
        t
    }

    // The type that was found for this place, or the one that stands for it.
    fn known_type(&self, key: u32) -> u32 {
        for k in 0..self.knowns as usize {
            if self.known_at[k] == key {
                return self.known_ty[k];
            }
        }
        for t in self.pass_types..self.types {
            let shape = self.shape[t as usize];
            if (shape == Shape::Open || shape == Shape::Same) && self.bound[t as usize] == key {
                return self.real(t);
            }
        }
        NONE
    }

    pub fn start_draft(&mut self) {
        if !self.draft {
            self.draft = true;
            self.draft_fns = self.fns;
            self.draft_params = self.params;
            self.draft_prelude = self.prelude;
        }
    }

    // At the end of a fn: keep what was found, and forget the functions that were made for types
    // that weren't known.
    pub fn end_draft(&mut self) {
        self.draft = false;
        let last = self.types;
        for t in self.pass_types..last {
            let i = t as usize;
            if self.shape[i] == Shape::Open || self.shape[i] == Shape::Same {
                let ty = self.close(t);
                self.shape[i] = Shape::Same;
                self.inner[i] = ty;
                self.note_known(self.bound[i], ty);
            }
        }
        self.keep = self.types;
        self.forget_fns(self.draft_fns, self.draft_params, self.draft_prelude);
    }

    // Forget the functions from this one on. Those of the prelude stay if that was new.
    pub fn forget_fns(&mut self, fns: u32, params: u32, prelude: bool) {
        if prelude == self.prelude {
            for f in fns..self.fns {
                self.fn_at[f as usize] = 0;
            }
            self.fns = fns;
            self.params = params;
        } else {
            for f in fns..self.fns {
                if self.fn_taken[f as usize] >= MADE {
                    self.fn_taken[f as usize] = 0;
                }
            }
        }
    }

    fn note_known(&mut self, key: u32, ty: u32) {
        let k = self.knowns as usize;
        if k >= KNOWN {
            self.fail(Why::TooMany);
        }
        self.known_at[k] = key;
        self.known_ty[k] = ty;
        self.knowns += 1;
    }

    // The type with this name, which may not have been seen yet.
    pub fn named_type(&mut self, name: u32) -> u32 {
        let i = name as usize;
        match self.global_ty[i] & KIND {
            IS_TYPE => {
                if self.shape[self.global_val[i] as usize] != Shape::Named {
                    self.check_seen(self.global_ty[i]);
                }
                self.global_val[i]
            }
            NOTHING => {
                if (self.noted || (name == N_STRING || name == N_ORDER || name >= N_FORMATTER && name <= N_FMT_RESULT) && !self.prelude) && self.file != PRELUDE {
                    if self.prelude {
                        self.fail(Why::Type);
                    }
                    self.load_prelude();
                    return self.named_type(name);
                }
                let t = self.add_type(Shape::Named, self.file, 0, 0);
                self.count[t as usize] = self.at;
                self.global_ty[i] = IS_TYPE;
                self.global_val[i] = t;
                t
            }
            _ => self.fail(Why::Type),
        }
    }

    // Start on a struct or enum.
    pub fn new_type(&mut self, shape: Shape) -> u32 {
        let name = self.num;
        if self.tok != Tok::Name || name <= N_LAST && self.file != PRELUDE {
            self.fail(Why::Expected);
        }
        for k in 1..self.files {
            if self.modules[k as usize] == name {
                self.fail(Why::Twice);
            }
        }
        let t = self.named_type(name);
        let i = t as usize;
        if self.shape[i] != Shape::Named {
            self.fail(Why::Twice);
        }
        self.global_ty[name as usize] = IS_TYPE | self.home();
        let has = self.derives;
        if has & 5 == 1 || has & 256 != 0 && shape == Shape::Enum {
            self.fail(Why::NotYet);
        }
        // whether its parts have them is looked at when all is known
        for k in 0..7 {
            if has & 1 << derive_bit(k) != 0 {
                let m = self.add_member(t, derive_name(k), Member::Trait, BY_DERIVE) as usize;
                self.member_link[m] |= self.home();
            }
        }
        self.advance();
        self.inner[i] = 0;
        self.count[i] = 0;
        let only = self.only_lives();
        if self.tok == Tok::Less {
            // how many lifetimes it has
            let mark = self.mark();
            self.advance();
            self.take_lives();
            if !only {
                self.reread(&mark);
            }
        }
        let lives = self.life_end - self.life_base;
        if lives != 0 {
            self.has_lives(t, lives);
            self.has_life[i] = true;
        } else if self.life_count[i] != 0 {
            self.fail(Why::Arguments);
        }
        if only {
            self.close_angle();
        } else if self.tok == Tok::Less {
            // It has type parameters. Keep where it is and what it derives, for when it is used
            // with types for them.
            self.shape[i] = Shape::Template;
            self.inner[i] = self.file;
            self.count[i] = self.at;
            self.size[i] = self.derives | if shape == Shape::Enum { IS_ENUM } else { 0 };
            self.derives = 0;
            if shape == Shape::Enum && self.file == PRELUDE {
                self.bare_variants(t);
            }
            self.skip_type();
            return NONE;
        }
        self.shape[i] = shape;
        self.derived(t, self.derives);
        self.derives = 0;
        t
    }

    // The variants of an enum in the prelude are known by their names alone, like Some and None.
    fn bare_variants(&mut self, t: u32) {
        let mark = self.mark();
        self.until_brace();
        self.advance();
        let mut depth = 0u32;
        while depth != 0 || self.tok != Tok::RBrace {
            match self.tok {
                Tok::LParen | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBrace => depth -= 1,
                Tok::Name => {
                    let n = self.num as usize;
                    if depth == 0 && self.global_ty[n] & KIND == NOTHING {
                        self.global_ty[n] = IS_VARIANT | self.home();
                        self.global_val[n] = t;
                    }
                }
                _ => {}
            }
            self.advance();
        }
        self.reread(&mark);
    }

    fn derived(&mut self, t: u32, derives: u32) {
        self.can_copy[t as usize] = derives & 1 != 0;
        self.can_compare[t as usize] = derives & 2 != 0;
        self.can_clone[t as usize] = derives & 5 == 4;
    }

    // Is it a struct or enum that was made from one with type parameters?
    pub fn is_made(&self, ty: u32) -> bool {
        let shape = self.shape[ty as usize];
        (shape == Shape::Struct || shape == Shape::Enum) && self.inner[ty as usize] != 0
    }

    // `Name<A, B>`: the type made from a struct or enum with type parameters. The same types
    // give the same type. Without the <, it is the one that is expected here.
    pub fn made_type(&mut self, tmpl: u32, hint: u32) -> u32 {
        let old = hint != NONE && self.is_made(hint) && self.inner[hint as usize] == tmpl;
        if !self.take(Tok::Less) {
            if old {
                return hint;
            }
            if self.binding {
                return NEVER;
            }
            self.fail(Why::NoType);
        }
        let mut lives = self.type_lives(tmpl);
        if lives == 0 && self.life_count[tmpl as usize] != 0 {
            lives = self.no_life();
        }
        let n = self.type_list(if old { self.bound[hint as usize] } else { NONE });
        lives |= self.life_list;
        let t = self.made_from(tmpl, n);
        self.life_outer = 0;
        self.life_inner = lives;
        t
    }

    // Types up to a >. They wait in `given_ty`, and this says how many there are. What each is
    // expected to be can be in `bind`, from `hints` on.
    pub fn type_list(&mut self, hints: u32) -> u32 {
        let mut n = 0;
        let mut lives = 0;
        loop {
            if hints != NONE {
                self.hint = self.bind[(hints + n) as usize];
            }
            let ty = self.read_type();
            lives |= self.life_outer | self.life_inner;
            self.give_type(self.real(ty));
            n += 1;
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.close_angle();
        self.life_list = lives;
        n
    }

    pub fn add_bind(&mut self, ty: u32) {
        if self.binds as usize >= BINDS {
            self.fail(Why::TooMany);
        }
        self.bind[self.binds as usize] = ty;
        self.binds += 1;
    }

    // The type made from this one with the last `n` types in `given_ty`. NEVER if one of them
    // is not known.
    pub fn made_from(&mut self, tmpl: u32, n: u32) -> u32 {
        self.given -= n;
        let from = self.given;
        for k in 0..n {
            if self.given_ty[(from + k) as usize] == NEVER {
                return NEVER;
            }
        }
        let mut t = FIRST_TYPE;
        while t < self.types {
            let i = t as usize;
            if self.inner[i] == tmpl && self.is_made(t) && self.size[i] != STALE && self.same_types(self.bound[i], from, n) {
                return t;
            }
            t += 1;
        }
        // Read it where it is in the source, with its parameters standing for these types.
        let derives = self.size[tmpl as usize];
        let is_enum = derives & IS_ENUM != 0;
        let t = self.add_type(if is_enum { Shape::Enum } else { Shape::Struct }, tmpl, 0, 0);
        self.add_bind(n);
        let first = self.binds;
        self.bound[t as usize] = first;
        self.has_life[t as usize] = self.life_count[tmpl as usize] != 0;
        for k in 0..n {
            let part = self.given_ty[(from + k) as usize];
            self.add_bind(part);
            // it may not say that it has one of these in it, like a Vec
            if self.has_life[part as usize] {
                self.has_life[t as usize] = true;
            }
            if self.has_ref[part as usize] {
                self.has_ref[t as usize] = true;
            }
            if self.has_mut[part as usize] {
                self.has_mut[t as usize] = true;
            }
        }
        let lives = (self.life_base, self.life_end, self.life_named);
        self.life_base = self.life_end;
        self.life_named = 0;
        let mark = self.mark();
        let file = self.file;
        let base = self.tp_base;
        let end = self.tp_end;
        let tps = self.tps;
        let pub_now = self.is_pub;
        let in_body = self.in_body;
        self.in_body = false;
        self.tp_base = tps;
        self.go_to(self.inner[tmpl as usize], self.count[tmpl as usize]);
        if self.type_params(first, n) != n {
            self.come_back(&mark, file);
            self.fail(Why::Arguments);
        }
        // what isn't known yet is looked at when it is
        if self.inner[tmpl as usize] != PRELUDE && !self.has_open(t) {
            let body = self.mark();
            self.go_to(self.inner[tmpl as usize], self.count[tmpl as usize]);
            let holds = self.type_holds(tps);
            let back = self.back;
            self.solve_bounds(tps, UNIT);
            self.back = back;
            if !holds {
                self.come_back(&mark, file);
                self.fail(Why::Mismatch);
            }
            self.reread(&body);
        }
        self.derived(t, derives);
        if is_enum {
            self.enum_body(t);
        } else {
            self.struct_body(t);
        }
        self.all_named();
        self.life_base = lives.0;
        self.life_end = lives.1;
        self.life_named = lives.2;
        self.is_pub = pub_now;
        self.in_body = in_body;
        self.tps = tps;
        self.tp_base = base;
        self.tp_end = end;
        self.come_back(&mark, file);
        self.keep = self.types;
        t
    }

    // `<A, B>` after a name. The first `n` stand for the types from `first` on in `bind`, and
    // what the others stand for is still to be found. Says how many there are.
    pub fn type_params(&mut self, first: u32, n: u32) -> u32 {
        self.expect(Tok::Less);
        let mut k = 0;
        if !self.take_lives() {
            self.close_angle();
            self.tp_end = self.tps;
            return 0;
        }
        loop {
            let name = self.expect_name();
            self.name_tp(name);
            let i = self.tps as usize;
            if i >= TPS {
                self.fail(Why::TooMany);
            }
            self.tp_name[i] = name;
            self.tp_ty[i] = if k < n { self.bind[(first + k) as usize] } else { NONE };
            self.tp_bound[i] = 0;
            self.tps += 1;
            k += 1;
            if self.take(Tok::Colon) {
                self.tp_bound[i] = self.at;
                self.tp_file[i] = self.file;
                self.same_lives(name);
                self.main_bound = 0;
                self.skip_bound(true);
                if self.main_bound != 0 {
                    self.tp_bound[i] = self.main_bound;
                }
            }
            if !self.take(Tok::Comma) {
                break;
            }
        }
        self.close_angle();
        self.tp_end = self.tps;
        k
    }

    // Skip what a type parameter has to be able to do, up to the , or > after it. It is looked at
    // in check.rs.
    pub fn skip_bound(&mut self, bound: bool) {
        let mut depth = 0u32;
        let mut bound = bound;
        loop {
            let next = self.tok == Tok::Colon || self.tok == Tok::Plus;
            if bound && depth == 0 && self.main_bound == 0 && self.tok == Tok::Name && (self.is_fn_trait() || self.num >= N_ITERATOR && self.num <= N_FROM_ITERATOR) {
                self.main_bound = self.at;
            }
            match self.tok {
                Tok::Life | Tok::Static => if bound && depth == 0 {
                    // how long a type has to last
                    self.fail(Why::NotYet);
                },
                Tok::Less | Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Comma => if depth == 0 {
                    return;
                },
                Tok::More => {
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
                Tok::LBrace | Tok::Semi | Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            bound = next;
            self.advance();
        }
    }

    // Skip <...>, if that is what comes next.
    pub fn skip_angles(&mut self) {
        if self.take(Tok::Less) {
            loop {
                self.skip_bound(false);
                if !self.take(Tok::Comma) {
                    break;
                }
            }
            self.close_angle();
        }
    }

    // The > that ends a list of types. In Vec<Vec<u32>> the last two are one token.
    pub fn close_angle(&mut self) {
        if self.tok == Tok::Shr {
            self.tok = Tok::More;
        } else {
            self.expect(Tok::More);
        }
    }

    // Every type that was used has to be somewhere.
    pub fn check_types(&mut self) {
        for t in FIRST_TYPE..self.types {
            if self.shape[t as usize] == Shape::Named {
                // it may be in the prelude
                if !self.prelude {
                    self.load_prelude();
                    self.check_types();
                    return;
                }
                self.file = self.inner[t as usize];
                self.fail_at(Why::Type, self.count[t as usize]);
            }
        }
    }

    // `hint` is what the type is expected to be, if anything is. A type parameter that stands
    // for nothing yet takes its meaning from it.
    pub fn read_type(&mut self) -> u32 {
        let after_ref = self.after_ref;
        self.after_ref = false;
        self.life_outer = 0;
        self.life_inner = 0;
        let mut hint = self.hint;
        self.hint = NONE;
        if hint != NONE {
            hint = self.real(hint);
        }
        let name = self.num;
        if self.take(Tok::Name) {
            return match name {
                N_ANY => {
                    if !self.in_body || self.binding {
                        self.fail(Why::Type);
                    }
                    if hint != NONE { hint } else { self.unknown(0) }
                }
                N_BOOL => BOOL,
                N_CHAR => CHAR,
                N_SELF_TYPE => {
                    if self.this == UNIT {
                        self.fail(Why::Type);
                    }
                    self.life_inner = self.self_lives();
                    if self.outer_life(self.this) {
                        self.life_outer = self.life_inner;
                    }
                    self.belongs_to(self.this)
                }
                _ => {
                    let ty = number_name(name);
                    if ty != UNIT {
                        return ty;
                    }
                    if name <= N_LAST && self.file != PRELUDE {
                        self.fail(Why::Type);
                    }
                    self.other_type(name, hint)
                }
            };
        }
        let two = self.tok == Tok::AndAnd;
        if two || self.take(Tok::And) {
            if two {
                // the second one is still to come
                self.tok = Tok::And;
                self.at += 1;
            }
            let life = self.read_life();
            if self.take_name(N_STR) {
                self.life_outer = life;
                return STR;
            }
            let shape = if self.take(Tok::Mut) { Shape::RefMut } else { Shape::Ref };
            if hint != NONE && self.is_ref(hint) {
                self.hint = self.inner[hint as usize];
            }
            self.after_ref = true;
            let inner = self.read_type();
            self.after_ref = false;
            self.life_inner |= self.life_outer;
            self.life_outer = life;
            if inner == NEVER && self.binding {
                return NEVER;
            }
            return self.make_type(shape, inner, 0);
        }
        if self.take(Tok::LBracket) {
            if hint != NONE && (self.is_array(hint) || self.shape[hint as usize] == Shape::Slice) {
                self.hint = self.inner[hint as usize];
            } else if hint != NONE && self.is_from(hint, N_VEC) {
                self.hint = self.arg_of(hint, 0);
            }
            let inner = self.read_type();
            let lives = self.life_outer | self.life_inner;
            self.life_outer = 0;
            self.life_inner = lives;
            if self.take(Tok::RBracket) {
                if inner == NEVER && self.binding {
                    return NEVER;
                }
                if !after_ref && self.file != PRELUDE {
                    self.fail(Why::NotYet);
                }
                return self.make_type(Shape::Slice, inner, 0);
            }
            self.expect(Tok::Semi);
            let count = self.const_word();
            self.life_outer = 0;
            self.life_inner = lives;
            self.expect(Tok::RBracket);
            if inner == NEVER && self.binding {
                return NEVER;
            }
            return self.make_type(Shape::Array, inner, count);
        }
        if self.take(Tok::LParen) {
            let tuple = hint != NONE && self.shape[hint as usize] == Shape::Tuple;
            let mut n = 0;
            let mut lives = 0;
            let mut known = true;
            while !self.take(Tok::RParen) {
                if tuple && n < self.count[hint as usize] {
                    self.hint = self.tuple_part(hint, n);
                }
                let ty = self.read_type();
                if n == 0 && self.take(Tok::RParen) {
                    return ty;
                }
                if ty == NEVER {
                    known = false;
                }
                lives |= self.life_outer | self.life_inner;
                self.give_type(ty);
                n += 1;
                if !self.take(Tok::Comma) {
                    self.expect(Tok::RParen);
                    break;
                }
            }
            self.life_outer = 0;
            self.life_inner = lives;
            if n == 0 {
                return UNIT;
            }
            if !known {
                if !self.binding {
                    self.fail(Why::NotYet);
                }
                self.given -= n;
                return NEVER;
            }
            return self.tuple_type(n);
        }
        if self.take(Tok::Not) {
            return NEVER;
        }
        if self.tok == Tok::Impl {
            // a type parameter without a name
            let name = IMPLIED | self.at;
            self.advance();
            self.skip_implied();
            return self.other_type(name, hint);
        }
        self.fail(Why::Type)
    }

    // A name that is a type parameter, or a struct or enum.
    fn other_type(&mut self, name: u32, hint: u32) -> u32 {
        let mut k = self.tp_end as usize;
        while k > self.tp_base as usize {
            k -= 1;
            if self.tp_name[k] == name {
                // it can be a reference, or have one in it
                self.life_inner = self.tp_bit(name);
                self.life_outer = self.life_inner;
                if self.tok == Tok::PathSep {
                    self.of_param = true;
                    return self.belongs_to(if self.tp_ty[k] == NONE { NEVER } else { self.real(self.tp_ty[k]) });
                }
                if self.tp_ty[k] == NONE {
                    // A number without a type says too little about what it stands for.
                    if hint == NONE || hint == NUM || hint == NEG || hint == NEVER {
                        if self.binding {
                            return NEVER;
                        }
                        self.fail(Why::NoType);
                    }
                    if self.shape[hint as usize] == Shape::Slice {
                        self.fail(Why::NotYet);
                    }
                    let hint = self.real(hint);
                    if self.has_open(hint) {
                        self.start_draft();
                    }
                    self.tp_ty[k] = hint;
                }
                return self.real(self.tp_ty[k]);
            }
        }
        if name >= IMPLIED {
            if self.implied == 0 {
                self.fail(Why::NotYet);
            }
            self.implied = 2;
            return NEVER;
        }
        let name = self.of_std(name);
        let t = self.named_type(name);
        if self.only_lives() && name == N_FORMATTER {
            // `Formatter<'_>`: it has no lifetime here
            self.skip_angles();
            return t;
        }
        if self.only_lives() {
            self.advance();
            self.life_inner = self.type_lives(t);
            self.close_angle();
            return t;
        }
        // one with type parameters that isn't known may be in the prelude
        if self.shape[t as usize] == Shape::Named && self.tok == Tok::Less && !self.prelude {
            self.load_prelude();
        }
        if self.shape[t as usize] == Shape::Template {
            return self.made_type(t, hint);
        }
        t
    }

    pub fn is_array(&self, ty: u32) -> bool {
        self.shape[ty as usize] == Shape::Array
    }

    pub fn is_ref(&self, ty: u32) -> bool {
        self.shape[ty as usize] == Shape::Ref || self.shape[ty as usize] == Shape::RefMut
    }

    // ---- numbers whose type isn't written ----

    // What a type was settled as, if it was open.
    pub fn real(&self, ty: u32) -> u32 {
        let mut t = ty;
        while self.shape[t as usize] == Shape::Same {
            t = self.inner[t as usize];
        }
        t
    }

    // The type of a new variable. `let a = 1` leaves open what it is, until it is used with
    // something that says so. If nothing does, it is an i32.
    pub fn open(&mut self, ty: u32) -> u32 {
        if ty != NUM && ty != NEG {
            return ty;
        }
        let old = self.known_type(self.at);
        if old != NONE {
            return old;
        }
        let t = self.add_type(Shape::Open, self.at, if ty == NEG { SIGNED } else { 0 }, 1);
        self.bound[t as usize] = self.at;
        t
    }

    // The same for a value, which may be a number that is too big for what it is.
    pub fn open_value(&mut self, e: Expr) -> u32 {
        let ty = self.open(e.ty);
        if self.shape[ty as usize] == Shape::Slice {
            // it isn't known how big it is
            self.fail(Why::NotYet);
        }
        self.check_value(e, ty);
        ty
    }

    // The ones that stayed open are i32s.
    pub fn check_open(&mut self, first: u32) {
        for t in first..self.types {
            if self.shape[t as usize] == Shape::Open && self.count[t as usize] & BIG != 0 {
                self.fail_at(Why::Number, self.inner[t as usize]);
            }
        }
    }

    // It matters what this type is, if it is open.
    pub fn used(&mut self, ty: u32) {
        self.note_open(ty, MATTERS);
    }

    pub fn note_open(&mut self, ty: u32, what: u32) {
        let ty = self.real(ty);
        if self.shape[ty as usize] == Shape::Open {
            self.count[ty as usize] |= what;
        }
    }

    fn settle(&mut self, open: u32, ty: u32) -> bool {
        if ty == open {
            return true;
        }
        let known = self.count[open as usize];
        if self.shape[ty as usize] == Shape::Open {
            if known & ANY_TYPE == 0 && self.count[ty as usize] & ANY_TYPE != 0 {
                return self.settle(ty, open);
            }
            self.count[ty as usize] |= known & !ANY_TYPE;
        } else if known & ANY_TYPE != 0 {
            if self.size[ty as usize] == 0 {
                self.fail(Why::NotYet);
            }
            if self.is_in(open, ty) {
                return false;
            }
        } else {
            if !self.is_number(ty) || known & SIGNED != 0 && self.kind(ty) & 1 == 1 {
                return false;
            }
            let kind = self.kind(ty);
            if known & BIG != 0 && kind != 5 {
                self.fail(Why::Number);
            }
            // Was code written for another type than this? Or numbers not looked at, that may be
            // too big? Then this fn is written again, knowing it.
            if kind < 5 || kind == 5 && known & MATTERS != 0 {
                self.note_known(self.bound[open as usize], ty);
                self.redo = true;
            }
        }
        self.shape[open as usize] = Shape::Same;
        self.inner[open as usize] = ty;
        true
    }

    // What an instruction needs to know of a number type: 1 u8, 2 i8, 3 u16, 4 i16, 5 all that
    // are like u32, and 6 like i32. The even ones have a sign.
    pub fn kind(&self, ty: u32) -> u32 {
        let ty = self.real(ty);
        match ty {
            U8 => 1,
            I8 => 2,
            U16 => 3,
            I16 => 4,
            I32 | ISIZE | NEG => 6,
            _ => if self.shape[ty as usize] == Shape::Open { 6 } else { 5 },
        }
    }

    // Here it isn't enough that something further on says what this type is.
    pub fn known_by_now(&self, ty: u32) {
        let ty = self.real(ty) as usize;
        if self.shape[ty] == Shape::Open && self.count[ty] & ANY_TYPE != 0 {
            self.fail(Why::NoType);
        }
    }

    pub fn is_number(&self, ty: u32) -> bool {
        let ty = self.real(ty);
        match ty {
            U32 | USIZE | NUM | U8 | U16 | I32 | ISIZE | I16 | I8 | NEG => true,
            _ => self.shape[ty as usize] == Shape::Open && self.count[ty as usize] & ANY_TYPE == 0,
        }
    }

    // Can a value of type `is` go where `want` is wanted?
    pub fn fits(&mut self, is: u32, want: u32) -> bool {
        let is = self.real(is);
        let want = self.real(want);
        if is == want || is == NEVER {
            return true;
        }
        if is == NUM || is == NEG {
            if self.shape[want as usize] == Shape::Open && self.count[want as usize] & ANY_TYPE != 0 {
                // all that is known now is that it is a number
                self.count[want as usize] = MATTERS;
                self.one[want as usize] = true;
            }
            if is == NEG {
                self.note_open(want, SIGNED);
            }
            return self.is_number(want) && (is == NUM || self.kind(want) & 1 == 0);
        }
        let a = self.shape[is as usize];
        let b = self.shape[want as usize];
        if a == Shape::Open {
            return self.settle(is, want);
        }
        if b == Shape::Open {
            return self.settle(want, is);
        }
        // a &mut can be used as a &
        match a {
            Shape::Array => if b != a || self.count[is as usize] != self.count[want as usize] { return false; },
            Shape::Tuple => {
                let n = self.count[is as usize];
                if b != a || n != self.count[want as usize] {
                    return false;
                }
                for k in 0..n {
                    if !self.fits_in(self.tuple_part(is, k), self.tuple_part(want, k)) {
                        return false;
                    }
                }
                return true;
            }
            Shape::Ref | Shape::Slice => if b != a { return false; },
            Shape::RefMut => if b != a && b != Shape::Ref { return false; },
            Shape::Struct | Shape::Enum => {
                // made from the same, for types that may turn out to be the same
                if !self.draft || self.inner[is as usize] != self.inner[want as usize] || !self.is_made(is) || !self.is_made(want) {
                    return false;
                }
                for k in 0..self.args(is) {
                    if !self.fits_in(self.arg_of(is, k), self.arg_of(want, k)) {
                        return false;
                    }
                }
                return true;
            }
            _ => return false,
        }
        self.fits_in(self.inner[is as usize], self.inner[want as usize])
    }

    // Further in, they have to be the same.
    pub fn fits_in(&mut self, is: u32, want: u32) -> bool {
        let want = self.real(want);
        if self.is_ref(is) && self.shape[is as usize] != self.shape[want as usize] && self.shape[want as usize] != Shape::Open {
            return false;
        }
        is != NEVER && self.fits(is, want)
    }

    pub fn check(&mut self, is: u32, want: u32) {
        if !self.fits(is, want) {
            self.fail(Why::Mismatch);
        }
    }

    // The same for a value, where a number in the source may not be one of the type.
    pub fn check_value(&mut self, e: Expr, want: u32) {
        let is = self.real(e.ty);
        if is == NEG && self.is_number(want) && self.kind(want) & 1 == 1 {
            self.fail(Why::Number);
        }
        self.check(is, want);
        if is != NUM && is != NEG {
            return;
        }
        if let Val::Const(n) = e.val {
            let want = self.real(want);
            if want != NUM && !in_range(self.kind(want), n, is == NEG) {
                if self.shape[want as usize] != Shape::Open || is == NEG {
                    self.fail(Why::Number);
                }
                self.note_open(want, BIG);
            }
        }
    }

    // the type of two values that have to be the same
    pub fn both(&mut self, a: u32, b: u32) -> u32 {
        let a = self.real(a);
        let b = self.real(b);
        if b == NUM && self.is_number(a) {
            return a;
        }
        if a == NEVER || (a == NUM || a == NEG) && b != NEVER || self.shape[a as usize] == Shape::RefMut && self.shape[b as usize] == Shape::Ref {
            self.check(a, b);
            return self.real(b);
        }
        self.check(b, a);
        self.real(a)
    }

    // ---- what belongs to a type ----

    pub fn find_member(&self, ty: u32, name: u32, kind: Member) -> u32 {
        let mut m = self.name_member[name as usize] & 0xFFF;
        let of = ty | (kind as u32) << 12;
        while m != 0 {
            if self.member_of[m as usize] == of {
                return m;
            }
            m = self.member_link[m as usize] & 0xFFF;
        }
        0
    }

    // A fn of a type, or of the one with type parameters that it was made from.
    pub fn find_method(&mut self, ty: u32, name: u32) -> u32 {
        let m = self.has_method(ty, name);
        if m == 0 && self.has_open(ty) {
            // an impl for one of the types that it may be could have it
            self.fail(Why::NoType);
        }
        self.check_member(m);
        self.member_at[m as usize]
    }

    pub fn has_method(&mut self, ty: u32, name: u32) -> u32 {
        let m = self.own_method(ty, name);
        if m == 0 { self.derived_method(ty, name) } else { m }
    }

    // The method that a trait of std gives a type, if it doesn't have one itself. It is the one of
    // __Derived in the prelude, which is made for each type.
    fn derived_method(&mut self, ty: u32, name: u32) -> u32 {
        let of = match name {
            N_EQ_FN => N_PARTIAL_EQ,
            N_PARTIAL_CMP | N_RANK => N_PARTIAL_ORD,
            N_CMP | N_MAX_FN | N_MIN_FN | N_CLAMP => N_ORD,
            N_CLONE_FN => N_CLONE,
            N_DEFAULT_FN => N_DEFAULT,
            N_SHOW_DEBUG => N_DEBUG,
            N_TO_STRING => N_DISPLAY,
            N_SHOW if self.is_opaque(ty) => N_DISPLAY,
            _ => return 0,
        };
        let i = ty as usize;
        let shape = self.shape[i];
        if self.is_array(ty) || shape == Shape::Slice || shape == Shape::Template || self.is_ref(ty) || ty == STR || ty == UNIT || self.is_from(ty, N_VEC)
            || of == N_CLONE && (self.can_copy[i] || self.can_clone[i]) || of == N_ORD && name != N_CMP && self.iterates(ty) {
            return 0;
        }
        if !self.prelude {
            self.load_prelude();
        }
        if !self.has_trait(ty, of) {
            return 0;
        }
        self.find_member(self.global_val[N_DERIVED as usize], name, Member::Method)
    }

    pub fn own_method(&self, ty: u32, name: u32) -> u32 {
        let mut m = self.find_member(ty, name, Member::Method);
        if m == 0 && self.is_made(ty) {
            m = self.find_member(self.inner[ty as usize], name, Member::Method);
        }
        if self.shape[ty as usize] == Shape::Slice && self.global_ty[N_SLICE as usize] & KIND == IS_TYPE {
            return self.find_member(self.global_val[N_SLICE as usize], name, Member::Method);
        }
        if self.is_number(ty) && self.global_ty[N_INT as usize] & KIND == IS_TYPE {
            let mut own = self.find_member(self.global_val[N_INT as usize], name, Member::Method);
            if own == 0 {
                let some = if self.kind(ty) & 1 == 0 { N_SIGNED_INT } else { N_UNSIGNED_INT };
                own = self.find_member(self.global_val[some as usize], name, Member::Method);
            }
            if own != 0 {
                // a trait of the program has it too. Which one it is depends on whether this is
                // in a fn with type parameters
                if m != 0 {
                    self.fail(Why::NotYet);
                }
                return own;
            }
        }
        let theirs = m != 0 && self.payloads_of(m as usize) & 15 != PRELUDE;
        if (m == 0 || theirs) && self.iterates(ty) {
            let own = self.find_member(self.global_val[N_ITERATORS as usize], name, Member::Method);
            if theirs && own != 0 {
                // which of them it is depends on how they take self
                self.fail(Why::NotYet);
            }
            if theirs && self.file == PRELUDE && name != N_NEXT && name != N_CLONE_FN {
                return 0;
            }
            return if theirs { m } else { own };
        }
        m
    }

    // How many payloads a variant has. Of a field or method: where it can be seen.
    pub fn payloads_of(&self, m: usize) -> u32 {
        self.member_link[m] >> 12
    }

    pub fn add_member(&mut self, ty: u32, name: u32, kind: Member, at: u32) -> u32 {
        if self.find_member(ty, name, kind) != 0 {
            self.fail(Why::Twice);
        }
        self.members += 1;
        let m = self.members as usize;
        if m >= MEMBERS {
            self.fail(Why::TooMany);
        }
        self.member_of[m] = ty | (kind as u32) << 12;
        let last = self.name_member[name as usize];
        self.member_link[m] = last & 0xFFF;
        self.member_at[m] = at;
        self.name_member[name as usize] = last & 0xF000 | m as u32;
        m as u32
    }

    // Note what a part of a struct or enum means for the whole.
    fn add_part(&mut self, t: u32, part: u32) {
        let p = part as usize;
        if self.shape[p] == Shape::Named {
            self.fail(Why::Order);
        }
        if self.size[p] == 0 && self.shape[p] != Shape::Array && part != UNIT {
            self.fail(Why::NotYet);
        }
        if self.has_ref[p] {
            self.has_ref[t as usize] = true;
        }
        if self.has_mut[p] {
            self.has_mut[t as usize] = true;
        }
        // a made type is Copy, or can be compared, if what it was made with can
        let made = self.is_made(t) || self.shape[t as usize] == Shape::Tuple;
        if self.can_copy[t as usize] && (!self.can_copy[p] || self.shape[p] == Shape::RefMut) {
            if !made {
                self.fail(Why::NotCopy);
            }
            self.can_copy[t as usize] = false;
            self.can_clone[t as usize] = true;
        }
        // A clone is a copy of the words, and two are equal if their words are. Else, for a part that has
        // its own way to do it, there is a method.
        if !self.can_copy[p] && !self.can_clone[p] || self.shape[p] == Shape::RefMut {
            self.can_clone[t as usize] = false;
        }
        if !self.can_compare[p] {
            self.can_compare[t as usize] = false;
        }
    }

    // The type of a field. A reference in it has to say its lifetime.
    fn part_type(&mut self) -> u32 {
        self.is_static = true;
        let ty = self.read_type();
        if !self.is_static || self.inner_life(ty) && self.life_inner == 0 {
            self.fail(Why::Expected);
        }
        ty
    }

    pub fn struct_item(&mut self) {
        self.life_named = 0;
        let t = self.new_type(Shape::Struct);
        if t != NONE {
            let braces = self.tok == Tok::LBrace;
            self.struct_body(t);
            if !braces {
                self.expect(Tok::Semi);
            }
            self.all_named();
        }
        self.life_end = self.life_base;
    }

    // `{ a: A }`, `(A, B);` or nothing but a ;. In the second, the names are numbers.
    fn struct_body(&mut self, t: u32) {
        self.one[t as usize] = false;
        let close = if self.take(Tok::LParen) { Tok::RParen } else { Tok::RBrace };
        let mut at = 0;
        let mut order = 0;
        if close == Tok::RBrace && !self.take(Tok::LBrace) {
            if self.tok != Tok::Semi {
                self.fail(Why::Expected);
            }
        } else {
            while !self.take(close) {
                self.is_pub = self.take(Tok::Pub);
                let mut name = N_0 + order;
                if close == Tok::RBrace {
                    name = self.expect_name();
                } else if name > N_WORDS {
                    self.fail(Why::TooMany);
                }
                let m = self.add_member(t, name, Member::Field, at);
                if close == Tok::RBrace {
                    self.expect(Tok::Colon);
                }
                // the &mut in a __ByRef: nothing can be put in what it is to
                let sealed = self.file == PRELUDE && self.tok == Tok::And;
                let had = self.has_mut[t as usize];
                let ty = self.part_type();
                self.member_stays[m as usize] = self.stays();
                self.add_part(t, ty);
                if sealed && self.shape[self.inner[ty as usize] as usize] != Shape::Slice {
                    self.has_mut[t as usize] = had || self.has_mut[self.inner[ty as usize] as usize];
                }
                self.member_ty[m as usize] = ty | order << 12;
                self.member_link[m as usize] |= self.home();
                order += 1;
                let size = self.size[ty as usize];
                if size > 0x1FFFF - at {
                    self.fail(Why::TooMuchData);
                }
                at += size;
                if !self.take(Tok::Comma) {
                    self.expect(close);
                    break;
                }
            }
        }
        if close == Tok::RParen && self.tok != Tok::Semi || order > 320 || order != 0 && at == 0 {
            self.fail(if order > 320 || at == 0 { Why::NotYet } else { Why::Expected });
        }
        self.count[t as usize] = order;
        // one without fields still takes a word, so that it is somewhere
        self.size[t as usize] = if order == 0 { 1 } else { at };
    }

    // The field of a struct with this number.
    pub fn field_at(&self, ty: u32, order: u32) -> usize {
        for m in 1..self.members as usize + 1 {
            if self.member_of[m] == ty | (Member::Field as u32) << 12 && self.member_ty[m] >> 12 == order {
                return m;
            }
        }
        0
    }

    // The first word says which variant it is. If no variant holds anything, that is all.
    pub fn enum_item(&mut self) {
        self.life_named = 0;
        let t = self.new_type(Shape::Enum);
        if t != NONE {
            self.enum_body(t);
            self.all_named();
        }
        self.life_end = self.life_base;
    }

    fn enum_body(&mut self, t: u32) {
        self.expect(Tok::LBrace);
        let mut n = 0;
        let mut most = 0;
        let mut number = 0u32; // what `as` gives for the variant that is next
        while !self.take(Tok::RBrace) {
            let name = self.expect_name();
            let m = self.add_member(t, name, Member::Variant, n) as usize;
            let mut size = 0;
            let mut count = 0;
            // a type in it may be made here, with payloads of its own, so these wait
            let mut parts = [0u32; 6];
            let mut names = [0u32; 6];
            let mut stay = [false; 6];
            let named = self.take(Tok::LBrace);
            if named || self.take(Tok::LParen) {
                let close = if named { Tok::RBrace } else { Tok::RParen };
                while !self.take(close) {
                    let mut name = 0;
                    if named {
                        name = self.expect_name();
                        for i in 0..count {
                            if names[i] == name {
                                self.fail(Why::Twice);
                            }
                        }
                        self.expect(Tok::Colon);
                    }
                    let ty = self.part_type();
                    let stays = self.stays();
                    self.add_part(t, ty);
                    size += self.size[ty as usize];
                    if count == 6 || size > 100 {
                        self.fail(Why::TooMany);
                    }
                    parts[count] = ty;
                    names[count] = name;
                    stay[count] = stays;
                    count += 1;
                    if !self.take(Tok::Comma) {
                        self.expect(close);
                        break;
                    }
                }
                if count == 0 {
                    self.fail(Why::NotYet);
                }
            }
            self.member_ty[m] = self.payloads;
            for i in 0..count {
                if self.payloads as usize >= PAYLOADS {
                    self.fail(Why::TooMany);
                }
                self.payload_ty[self.payloads as usize] = parts[i];
                self.payload_name[self.payloads as usize] = names[i];
                self.payload_stays[self.payloads as usize] = stay[i];
                self.payloads += 1;
            }
            self.member_link[m] |= (count as u32) << 12;
            if size > most {
                most = size;
            }
            if self.tok == Tok::Assign {
                if count != 0 || self.is_made(t) {
                    self.fail(Why::NotYet);
                }
                self.advance();
                if self.file == PRELUDE {
                    // this can be read in the middle of a fn, whose notes have to stay
                    let less = self.take(Tok::Minus);
                    number = if less { 0u32.wrapping_sub(self.num) } else { self.num };
                    self.expect(Tok::Num);
                } else {
                    self.clear_notes();
                    let e = self.expr();
                    self.check_value(e, ISIZE);
                    number = self.const_value(e);
                }
            }
            if number != n {
                // the number of the variant is another one
                self.bound[t as usize] = 1;
            }
            if count == 0 {
                self.member_ty[m] = number;
                for other in 1..m {
                    if self.member_of[other] == self.member_of[m] && self.payloads_of(other) == 0 && self.member_ty[other] == number {
                        self.fail(Why::Twice);
                    }
                }
            }
            number = number.wrapping_add(1);
            n += 1;
            if !self.take(Tok::Comma) {
                self.expect(Tok::RBrace);
                break;
            }
        }
        if n == 0 || n > 320 {
            self.fail(Why::NotYet);
        }
        let i = t as usize;
        if most != 0 && !self.is_made(t) && self.bound[i] != 0 {
            self.fail(Why::NotYet);
        }
        self.count[i] = n;
        self.size[i] = most + 1;
        self.one[i] = most == 0;
    }
}
