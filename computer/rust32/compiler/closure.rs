// Closures: `|a, b| a + b`.
//
// A closure is a value with a type of its own, which has what it captures in it. Its body is a fn
// that gets this value as its self. That is written after the fn the closure is in.
//
// What it captures shows only from its body. So the body is read where the closure is, as part of
// the fn around it, and that code is thrown away. What it did with the variables outside says what
// has to be in the closure, and the notes for borrow.rs are changed to those of making one.
use super::*;
use borrow::*;
use code::*;

// What is done with a place that a closure captures.
const LOOKS: u32 = 1; // it is read
const POINTS: u32 = 2; // a reference to it is made
const CHANGES: u32 = 4;
const TAKES: u32 = 8; // it is moved out of

// How a variable is kept in a closure, in `cap_is`.
pub const FAR: u32 = 1; // its address is
const CAN_SET: u32 = 2;
const CHANGED: u32 = 4; // with FAR: it can be changed there

// After the parameters of its fn, in `param_ty`: these, and then two lives for each parameter.
const ITS_TYPE: u32 = 0;
const ITS_CAPS: u32 = 1; // where what it captures starts in `cap_name`
const ITS_COUNT: u32 = 2;
const ITS_PLACE: u32 = 3; // in the source
const ITS_RESULT: u32 = 4; // the lives of what it gives
const ITS_LIVES: u32 = 6;

// The bits for lives in its signature: what it captured, and what a parameter has that isn't the
// same for each call.
const OF_IT: u32 = 4;
const OF_CALL: u32 = 8; // of a parameter, where what it gives has the same

pub fn no_signature() -> Signature {
    Signature { at: NONE, count: NONE, kind: 0, ty: [0; 6], life: [0; 6], result: NEVER, result_life: 0 }
}

// What was found of a closure by reading it.
struct Found {
    at: u32,
    moves: bool,
    kind: u32,
    takes: usize,
    ty: [u32; 6],           // of its parameters
    life: [u32; 6],         // and the lives that can be others in each call
    tied: u32,              // the ones of what it gives that are the same as those
    given: [(u32, u32); 6], // where the others go
    gives: u32,
    result: (u32, u32),
    first: u32, // its notes
    last: u32,
    // the places that it captures: the variable, where in it, and what is done with that
    count: usize,
    local: [u32; 24],
    path: [u32; 24],
    uses: [u32; 24],
    borrowed: [u32; 24], // the life of the reference to it
}

impl Compiler {
    // Is this the type of a closure, or of a fn that is used as a value?
    pub fn is_closure(&self, ty: u32) -> bool {
        self.shape[ty as usize] == Shape::Closure
    }

    // What is behind the references.
    fn called_type(&self, ty: u32) -> u32 {
        let mut ty = self.real(ty);
        while self.is_ref(ty) || self.is_from(ty, N_BOX) {
            ty = self.real(if self.is_ref(ty) { self.inner[ty as usize] } else { self.arg_of(ty, 0) });
        }
        ty
    }

    // Something that is kept with the fn of a closure.
    fn its(&self, f: usize, what: u32) -> u32 {
        self.param_ty[(self.fn_first[f] + self.takes(f) + what) as usize]
    }

    // N_FN, N_FN_MUT or N_FN_ONCE: the first of these traits that it has.
    fn kind_of_fn(&self, f: usize) -> u32 {
        if !self.has_self(f) {
            return N_FN;
        }
        match self.shape[self.param_ty[self.fn_first[f] as usize] as usize] {
            Shape::Ref => N_FN,
            Shape::RefMut => N_FN_MUT,
            _ => N_FN_ONCE,
        }
    }

    // ---- making one ----

    // At the | of a closure. `at` is where it starts, which is at a `move` if it has one.
    pub fn closure(&mut self, moves: bool, at: u32) -> Expr {
        let before = self.mark();
        let signature = if self.signature.at == at { self.signature } else { no_signature() };
        self.signature.at = NONE;
        let locals = self.locals;
        let vars = self.vars;
        let pats = self.pats_now();
        let state = (self.result, self.result_at, self.returns, self.in_main, self.loop_base, self.result_from);
        let uses = (self.calls, self.this_used, self.moves, self.gives_up, self.guess);
        let most = (self.top_most, self.vars_most, self.frame_most, self.data_most);
        let lives = (self.out_outer, self.out_inner, self.extend_at, self.let_deep, self.deep);
        let made = (self.fns, self.params, self.prelude, self.closures, self.caps);

        self.in_main = false;
        self.loop_base = self.loops;
        self.result_from = at;
        self.returns = 0;
        self.gives_up = false;
        self.extend_at = NONE;
        // the types of its parameters
        let mut ty = [UNIT; 6];
        let mut life = [0u32; 6];
        let mut marks = [before; 6];
        let mut n = 0;
        let none = self.take(Tok::OrOr);
        if !none {
            self.expect(Tok::Or);
        }
        while !none && !self.take(Tok::Or) {
            if n == 6 {
                self.fail(Why::TooMany);
            }
            marks[n] = self.mark();
            self.skip_parameter();
            let wanted = if (n as u32) < signature.count && signature.count != NONE { signature.ty[n] } else { NEVER };
            if self.take(Tok::Colon) {
                self.hint = if wanted == NEVER { NONE } else { wanted };
                ty[n] = self.read_type();
                // each call can have another lifetime there
                life[n] = (self.life_outer & ELIDED) << HALF | self.life_inner & ELIDED;
            } else if wanted != NEVER {
                ty[n] = wanted;
                life[n] = signature.life[n] & (ELIDED << HALF | ELIDED);
            } else {
                ty[n] = self.unknown(0);
            }
            if ty[n] == UNIT || ty[n] == NEVER {
                self.fail(Why::NotYet);
            }
            n += 1;
            if !self.take(Tok::Comma) {
                self.expect(Tok::Or);
                break;
            }
        }
        if signature.count != NONE && signature.count != n as u32 {
            self.fail_at(Why::Arguments, at);
        }
        self.result = signature.result;
        if self.take(Tok::Arrow) {
            self.hint = if self.result == NEVER { NONE } else { self.result };
            self.result = self.read_type();
            if self.tok != Tok::LBrace {
                self.fail(Why::Expected);
            }
        } else if self.result == NEVER {
            // its value will say
            self.result = NONE;
        }
        let result = (self.new_region(0), self.new_region(0));
        self.out_outer = result.0;
        self.out_inner = result.1;
        let mut given = [(0u32, 0u32); 6];
        for k in 0..n {
            given[k] = (self.new_region(0), self.new_region(0));
        }

        // read the body
        let body = self.mark();
        self.deep += 1;
        self.let_deep = self.deep;
        let first = self.locals;
        for k in 0..n {
            let real = self.real(ty[k]);
            ty[k] = real;
            self.reread(&marks[k]);
            let can_set = self.take(Tok::Mut);
            let name = if self.is_simple(Tok::Or) { self.num } else { 0 };
            let place = self.new_place(real);
            self.declare(name, real, place, can_set, 0);
            if name != 0 {
                self.check_names(first);
            }
            let h = self.homes as usize - 1;
            self.flow_both(given[k], self.home_outer[h], self.home_inner[h], real);
        }
        for k in 0..n {
            if self.local_name[first as usize + k] == 0 {
                self.take_apart(&marks[k], first as usize + k, first);
            }
        }
        self.reread(&body);
        self.result_at = self.new_local(1);
        self.wants(self.result);
        let e = self.assign_or_expr();
        self.give(e);
        if self.result == NONE {
            self.result = UNIT;
        }
        let end = self.mark();
        let gives = self.real(self.result);

        // go back, but keep the notes
        let mut back = before;
        back.notes = self.notes;
        back.paths = self.paths;
        back.homes = self.homes;
        back.regions = self.regions;
        back.flows = self.flows;
        self.go_back(&back);
        self.reread(&end);
        self.locals = locals;
        self.vars = vars;
        self.pats_back(pats);
        self.result = state.0;
        self.result_at = state.1;
        self.returns = state.2;
        self.in_main = state.3;
        self.loop_base = state.4;
        self.result_from = state.5;
        self.calls = uses.0;
        self.this_used = uses.1;
        self.moves = uses.2;
        self.gives_up = uses.3;
        self.guess = uses.4;
        self.top_most = most.0;
        self.vars_most = most.1;
        self.frame_most = most.2;
        self.data_most = most.3;
        self.out_outer = lives.0;
        self.out_inner = lives.1;
        self.extend_at = lives.2;
        self.let_deep = lives.3;
        self.deep = lives.4;
        // what was made for it is made again with its fn
        self.forget_fns(made.0, made.1, made.2);
        self.closures = made.3;
        self.caps = made.4;
        if self.draft && self.draft_fns > self.fns {
            self.draft_fns = self.fns;
            self.draft_params = self.params;
            self.draft_prelude = self.prelude;
        }
        self.check_fns(gives);

        let mut found = Found {
            at, moves, kind: N_FN, takes: n, ty, life, tied: signature.result_life & (ELIDED << HALF | ELIDED), given, gives, result, first: body.notes, last: back.notes,
            count: 0, local: [0; 24], path: [0; 24], uses: [0; 24], borrowed: [0; 24],
        };
        self.what_it_uses(&mut found);
        // its own variables aren't there any more
        for h in before.homes as usize..self.homes as usize {
            self.region_is[self.home_outer[h] as usize] = 0;
            self.region_is[self.home_inner[h] as usize] = 0;
            self.home_outer[h] = 0;
            self.home_inner[h] = 0;
        }
        self.put_together(&mut found)
    }

    // A value that the closure gives, where nothing said what that is. It says it for the others. If
    // that is a number without a type, it belongs to where the closure starts.
    pub fn first_result(&mut self, e: Expr) {
        if self.real(e.ty) != NEVER {
            let end = self.at;
            self.at = self.result_from;
            self.result = self.open_value(e);
            self.at = end;
        }
    }

    // Skip a parameter of a closure up to its type, or what comes after it.
    pub fn skip_parameter(&mut self) {
        let mut depth = 0u32;
        while depth != 0 || self.tok != Tok::Colon && self.tok != Tok::Comma && self.tok != Tok::Or {
            match self.tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    if depth == 0 {
                        self.fail(Why::Expected);
                    }
                    depth -= 1;
                }
                Tok::End | Tok::Semi | Tok::OrOr => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
    }

    // ---- what it captures ----

    // Look through the notes of its body.
    fn what_it_uses(&mut self, found: &mut Found) {
        for n in found.first..found.last {
            let path = self.note_path[n as usize];
            let uses = use_of(self.kind_of(n));
            if uses == 0 || path == 0 {
                continue;
            }
            // which variable is it? One of the body itself isn't there any more
            let mut i = self.locals as usize;
            let mut is = false;
            while i != 0 && !is {
                i -= 1;
                is = self.local_home[i] != 0 && self.is_under(path, self.home_path[self.local_home[i] as usize]);
            }
            if !is {
                continue;
            }
            let home = self.local_home[i] as usize;
            if uses == TAKES {
                found.kind = N_FN_ONCE;
            } else if uses == CHANGES {
                if found.kind == N_FN {
                    found.kind = N_FN_MUT;
                }
                if self.home_is[home] == LATE && path == self.home_path[home] {
                    self.fail_at(Why::NotMut, self.note_is[n as usize] & 0xFFFFFF);
                }
            }
            let path = self.part_captured(path, self.home_path[home], found.moves);
            self.add_captured(found, i as u32, path, uses);
        }
    }

    // Is a place in the one with this path?
    fn is_under(&self, path: u32, of: u32) -> bool {
        let mut p = path;
        while p != 0 {
            if p == of {
                return true;
            }
            p = self.path_up[p as usize] & 0xFFFF;
        }
        false
    }

    // It captures a place up to the first reference that is followed. If that is the variable
    // itself, it can have that reference, and what is behind it is borrowed.
    fn part_captured(&self, path: u32, home: u32, moves: bool) -> u32 {
        let mut part = path;
        let mut p = path;
        while p != home {
            let up = self.path_up[p as usize] & 0xFFFF;
            let step = self.path_up[p as usize] >> 16;
            if step == ELEMENT || step == BOXED && moves || step >= THROUGH && (up != home || moves) {
                part = up;
            }
            p = up;
        }
        part
    }

    // Places that are in each other are one.
    fn add_captured(&self, found: &mut Found, local: u32, path: u32, uses: u32) {
        let mut path = path;
        let mut uses = uses;
        let mut to = 0;
        for k in 0..found.count {
            let old = found.path[k];
            let mut keep = true;
            if found.local[k] == local {
                if self.is_part(path, old) {
                    path = old;
                    keep = false;
                } else if self.is_part(old, path) {
                    keep = false;
                }
            }
            if keep {
                found.local[to] = found.local[k];
                found.path[to] = old;
                found.uses[to] = found.uses[k];
                to += 1;
            } else {
                uses |= found.uses[k];
            }
        }
        if to == 24 {
            self.fail(Why::TooMany);
        }
        found.local[to] = local;
        found.path[to] = path;
        found.uses[to] = uses;
        found.count = to + 1;
    }

    // Is the first place the second one, or a part of it?
    fn is_part(&self, path: u32, of: u32) -> bool {
        let mut p = path;
        while p != 0 {
            if self.same_path(p, of) {
                return true;
            }
            p = self.path_up[p as usize] & 0xFFFF;
        }
        false
    }

    // Two paths to the same place can have other numbers.
    fn same_path(&self, a: u32, b: u32) -> bool {
        let mut p = a;
        let mut q = b;
        while p != q {
            let i = p as usize;
            let j = q as usize;
            if p == 0 || q == 0 || self.path_up[i] >> 16 != self.path_up[j] >> 16 || self.path_home[i] != self.path_home[j] || self.path_up[i] >> 16 == PART && self.path_at[i] != self.path_at[j] {
                return false;
            }
            p = self.path_up[i] & 0xFFFF;
            q = self.path_up[j] & 0xFFFF;
        }
        true
    }

    // Now it is known what is in it: make its type and its fn, and write the code that fills it.
    fn put_together(&mut self, found: &mut Found) -> Expr {
        let top = self.top;
        let n = found.takes;
        let whole = self.new_whole();
        self.note_outer[whole as usize] = 0;
        let caps = self.caps;
        let mut size = 0;
        let mut can_copy = true;
        let mut open = self.has_open(found.gives);
        for k in 0..n {
            open |= self.has_open(found.ty[k]);
        }
        let mut locals = [0usize; 16];
        for i in 0..self.locals as usize {
            let home = self.home_path[self.local_home[i] as usize];
            // all that is done with this variable
            let mut uses = 0;
            let mut parts = 0;
            let mut taken = 0;
            let mut direct = false; // not only with what it refers to
            for k in 0..found.count {
                if found.local[k] == i as u32 {
                    uses |= found.uses[k];
                    parts += 1;
                    if found.uses[k] & TAKES != 0 {
                        taken += 1;
                    }
                    direct |= !self.is_through(found.path[k], home);
                }
            }
            if parts == 0 {
                continue;
            }
            if taken != 0 && taken != parts && !found.moves {
                // one part of it goes in the closure, and the closure borrows another
                self.fail(Why::NotYet);
            }
            let value = found.moves || taken != 0;
            let ty = self.real(self.local_ty[i]);
            let far = !value && direct && (!self.one[ty as usize] || uses & (POINTS | CHANGES) != 0);
            for k in 0..found.count {
                if found.local[k] != i as u32 {
                    continue;
                }
                let mut e = self.place_of(found.path[k], i, found.at);
                if value {
                    can_copy &= self.can_copy[e.ty as usize];
                    e.from = self.as_value(e);
                } else {
                    let change = found.uses[k] & CHANGES != 0;
                    e.from = self.lend(e, change);
                    e.ty = self.make_type(if change { Shape::RefMut } else { Shape::Ref }, e.ty, 0);
                    can_copy &= !change;
                    found.borrowed[k] = self.note_outer[e.from as usize];
                }
                // only the body can change what is behind it, and that has been read
                let has = self.lives_of(e);
                if has.0 | has.1 != 0 {
                    let to = self.begins_with(whole, has);
                    self.flow_on(has.0, to);
                    self.flow_on(has.1, to);
                }
            }
            if self.caps as usize >= CAPS || self.caps - caps == 16 {
                self.fail(Why::TooMany);
            }
            let c = self.caps as usize;
            self.cap_name[c] = self.local_name[i];
            self.cap_ty[c] = ty;
            self.cap_is[c] = if far { FAR } else { 0 } | if self.local_mut[i] { CAN_SET } else { 0 } | if uses & CHANGES != 0 { CHANGED } else { 0 };
            locals[c - caps as usize] = i;
            self.caps += 1;
            open |= self.has_open(ty);
            size += if far { 1 } else { self.size[ty as usize] };
        }
        // What is borrowed in the body was borrowed by the closure before that. Then its notes are
        // no longer needed.
        for k in found.first..found.last {
            let path = self.note_path[k as usize];
            let is = self.kind_of(k);
            if path != 0 && (is == LEND || is == LEND_MUT || is == RESERVE) {
                for j in 0..found.count {
                    if found.borrowed[j] != 0 && self.is_part(path, found.path[j]) {
                        self.flow_on(found.borrowed[j], self.note_outer[k as usize]);
                    }
                }
            }
            self.set_kind(k, NOTHING_YET);
        }
        // a parameter without a type has the same lifetimes in all calls
        let mut signed = [0u32; 6];
        for k in 0..n {
            let outer = if self.outer_life(found.ty[k]) && found.life[k] >> HALF & ELIDED == 0 { OF_IT } else { 0 };
            let inner = if self.inner_life(found.ty[k]) && found.life[k] & ELIDED == 0 { OF_IT } else { 0 };
            signed[k] = outer << HALF | inner | if found.tied != 0 { found.life[k] / ELIDED * OF_CALL } else { 0 };
            if outer | inner != 0 {
                if self.note_inner[whole as usize] == 0 {
                    self.note_inner[whole as usize] = self.new_region(0);
                    self.note(GIVES, 0, 0, self.note_inner[whole as usize]);
                }
                let to = self.note_inner[whole as usize];
                if outer != 0 {
                    self.flow_on(found.given[k].0, to);
                }
                if inner != 0 {
                    self.flow_on(found.given[k].1, to);
                }
            }
        }

        if open {
            self.start_draft();
        }
        let t = self.closure_type(found.at, self.f);
        let i = t as usize;
        let g = self.count[i] as usize;
        let size = if size == 0 { 1 } else { size };
        let has_life = self.note_inner[whole as usize] != 0;
        if self.size[i] != 0 && (self.size[i] != size || self.can_copy[i] != can_copy || self.has_life[i] != has_life) {
            // What was made from this type has to be made again. The fn is written again then.
            if self.stale_count == 8 {
                self.fail(Why::TooMany);
            }
            self.stale[self.stale_count as usize] = t;
            self.stale_count += 1;
            self.redo = true;
        }
        self.size[i] = size;
        self.can_copy[i] = can_copy;
        self.has_life[i] = has_life;
        self.has_ref[i] = has_life;
        self.fn_first[g] = self.params;
        self.fn_params[g] = WITH_SELF | n as u32 + 1;
        self.fn_result[g] = found.gives;
        let tied = found.tied / ELIDED;
        self.fn_life[g] = (OF_IT << HALF | OF_IT) - tied * OF_IT | tied * OF_CALL | DONE;
        let this = match found.kind {
            N_FN => self.make_type(Shape::Ref, t, 0),
            N_FN_MUT => self.make_type(Shape::RefMut, t, 0),
            _ => t,
        };
        self.add_param(this);
        self.param_life[self.params as usize - 1] = OF_IT;
        for k in 0..n {
            self.add_param(found.ty[k]);
            self.param_life[self.params as usize - 1] = signed[k];
        }
        self.add_param(t);
        self.add_param(caps);
        self.add_param(self.caps - caps);
        self.add_param(found.at);
        self.add_param(found.result.0);
        self.add_param(found.result.1);
        for k in 0..n {
            self.add_param(found.given[k].0);
            self.add_param(found.given[k].1);
        }
        if self.arguments(g) > ARGS {
            self.fail(Why::TooMany);
        }
        self.keep = self.types;

        // fill it
        let place = self.new_place(t);
        if self.caps == caps {
            self.put(0, place);
        }
        let mut to = 0;
        for c in caps as usize..self.caps as usize {
            let i = locals[c - caps as usize];
            let e = self.local_place(i);
            if self.cap_is[c] & FAR != 0 {
                let r = self.address_of(e, self.local_name[i]);
                self.put(r, offset(place, to));
                to += 1;
            } else {
                let size = self.size[e.ty as usize];
                if self.one[e.ty as usize] {
                    let r = self.any_reg(e);
                    self.put(r, offset(place, to));
                } else {
                    self.copy_words(offset(place, to), e.val, size);
                }
                to += size;
            }
            self.top = top;
        }
        let mut e = self.temporary(place, t);
        e.from = self.whole(whole);
        if !self.has_life[i] {
            e.from = 0;
        }
        e
    }

    // Is the first step from a variable to a place in it through a reference?
    fn is_through(&self, path: u32, home: u32) -> bool {
        let mut p = path;
        let mut step = 0;
        while p != home {
            step = self.path_up[p as usize] >> 16;
            p = self.path_up[p as usize] & 0xFFFF;
        }
        step >= THROUGH
    }

    // A note of a place in a variable, and what is there.
    fn place_of(&mut self, path: u32, i: usize, at: u32) -> Expr {
        let ty = self.real(self.path_ty[path as usize]);
        let h = self.local_home[i] as usize;
        let outer = if path == self.home_path[h] { self.home_outer[h] } else { self.home_inner[h] };
        let n = self.note(READ, path, if self.outer_life(ty) { outer } else { 0 }, if self.inner_life(ty) { self.home_inner[h] } else { 0 });
        self.note_is[n as usize] = READ << 24 | at;
        let mut e = plain(Val::Unit, ty);
        e.from = n;
        e
    }

    // The address of a variable, which has to be in memory for that. If it isn't, the fn is
    // written again.
    fn address_of(&mut self, e: Expr, name: u32) -> u32 {
        match e.val {
            Val::Local(_) | Val::Fixed(_) | Val::At(_, _) => return self.address(e.val),
            _ => {}
        }
        if self.is_caught(name) {
            if self.redo {
                return self.new_reg();
            }
            self.fail(Why::NotYet);
        }
        if self.caught_count == 16 {
            self.fail(Why::TooMany);
        }
        self.caught[self.caught_count as usize] = name;
        self.caught_count += 1;
        self.redo = true;
        self.new_reg()
    }

    // Is this a variable that a closure needs the address of?
    pub fn is_caught(&self, name: u32) -> bool {
        for k in 0..self.caught_count as usize {
            if self.caught[k] == name {
                return true;
            }
        }
        false
    }

    // The type of the closure that is here in this fn. When a fn is written again, it is the same
    // one. Its size is 0 if it is new.
    fn closure_type(&mut self, at: u32, f: u32) -> u32 {
        let mut t = FIRST_TYPE;
        while t < self.types && !(self.shape[t as usize] == Shape::Closure && self.inner[t as usize] == at && self.bound[t as usize] == f) {
            t += 1;
        }
        if t != self.types && self.has_fn(t) {
            return t;
        }
        let g = self.fns;
        if g as usize + 1 >= FNS {
            self.fail(Why::TooMany);
        }
        self.fns += 1;
        self.closures += 1;
        self.fn_taken[g as usize] = CLOSURE | f;
        self.fn_at[g as usize] = 0;
        self.fn_name[g as usize] = self.file << 12;
        if t == self.types {
            self.add_type(Shape::Closure, at, g, 0);
            self.bound[t as usize] = f;
            self.one[t as usize] = false;
            self.can_compare[t as usize] = false;
        }
        self.count[t as usize] = g;
        t
    }

    // A type that gets out of a closure can't have one of its own closures in it.
    fn check_fns(&self, ty: u32) {
        for t in FIRST_TYPE..self.types {
            if self.shape[t as usize] == Shape::Closure && !self.has_fn(t) && self.is_in(t, ty) {
                self.fail(Why::NotYet);
            }
        }
    }

    // Was the closure with this type read since the fn it is in was started again?
    fn has_fn(&self, t: u32) -> bool {
        let g = self.count[t as usize];
        self.inner[t as usize] == NONE || g < self.fns && self.fn_taken[g as usize] == CLOSURE | self.bound[t as usize] && self.its(g as usize, ITS_TYPE) == t
    }

    // Before a fn is written again: forget the types that were made from a closure's when that
    // was another size, and make the ones that are known again.
    pub fn renew_types(&mut self) {
        for k in 0..self.stale_count as usize {
            let of = self.stale[k];
            for t in FIRST_TYPE..self.types {
                if t != of && !self.is_ref(t) && self.is_in(of, t) {
                    self.size[t as usize] = STALE;
                }
            }
            self.renewed = of;
            for k in 0..self.knowns as usize {
                self.known_ty[k] = self.close(self.known_ty[k]);
            }
            self.renewed = NONE;
        }
        self.stale_count = 0;
        self.keep = self.types;
    }

    // ---- its fn ----

    // After a fn was written: the ones of the closures in it.
    pub fn write_closures(&mut self, f: u32) {
        let mark = self.mark();
        let mut g = 0;
        while g < self.fns {
            if self.fn_taken[g as usize] == CLOSURE | f {
                self.next = self.its(g as usize, ITS_PLACE);
                self.advance();
                self.take_name(N_MOVE);
                self.write_fn(g);
            }
            g += 1;
        }
        self.reread(&mark);
    }

    // What it captured, and its parameters. What it captured is in its self, which is in THIS or
    // where THIS says.
    pub fn closure_params(&mut self, i: usize) {
        let this = self.param_ty[self.fn_first[i] as usize];
        let by_ref = self.is_ref(this);
        self.declare(0, this, if by_ref { Val::Var(THIS) } else { Val::At(THIS, 0) }, false, 0);
        self.param_lives(i, 0);
        let h = self.homes as usize - 1;
        let life = self.home_inner[h];
        let mut path = self.home_path[h];
        if by_ref {
            let step = if self.shape[this as usize] == Shape::RefMut { THROUGH_MUT } else { THROUGH };
            path = self.new_path(path, step, 0, self.home_outer[h]);
        }
        let first = self.its(i, ITS_CAPS);
        let mut at = 0;
        for c in first..first + self.its(i, ITS_COUNT) {
            let c = c as usize;
            let ty = self.cap_ty[c];
            let is = self.cap_is[c];
            let size = if is & FAR != 0 { 1 } else { self.size[ty as usize] };
            self.declare(self.cap_name[c], ty, Val::At(THIS, at), is & CAN_SET != 0, 0);
            self.local_far[self.locals as usize - 1] = is & FAR != 0;
            let mut own = self.new_path(path, PART, at, size);
            if is & FAR != 0 {
                own = self.new_path(own, if is & CHANGED != 0 { THROUGH_MUT } else { THROUGH }, 0, life);
            }
            self.path_ty[own as usize] = ty;
            let h = self.homes as usize - 1;
            self.home_path[h] = own;
            self.home_outer[h] = if self.outer_life(ty) { life } else { 0 };
            self.home_inner[h] = if self.inner_life(ty) { life } else { 0 };
            at += size;
        }
        if !self.take(Tok::OrOr) {
            self.expect(Tok::Or);
            self.params_in(i, 1, Tok::Or);
        } else {
            self.params_in(i, 1, Tok::End);
        }
    }

    // ---- calling one ----

    // `e(`, with the arguments still to come.
    pub fn call_value(&mut self, e: Expr, base: u32) -> Expr {
        let ty = self.called_type(e.ty);
        if self.shape[ty as usize] == Shape::Open {
            self.fail(Why::NoType);
        }
        if !self.is_closure(ty) {
            self.fail(Why::Mismatch);
        }
        let f = self.count[ty as usize];
        if !self.has_fn(ty) {
            self.fail(Why::NotYet);
        }
        let mut e = e;
        // In a fn with type parameters only what those say counts, and not what it happens to be.
        let mut bound = 0;
        for k in 0..self.tps {
            let of = self.tp_ty[k as usize];
            if self.tp_bound[k as usize] != 0 && of != NONE && self.called_type(of) == ty && self.fn_taken[f as usize] != CLOSURE | self.f {
                let kind = self.bound_kind(k);
                if kind == 0 {
                    continue;
                }
                let of = self.real(of);
                while self.real(e.ty) != of && self.is_ref(e.ty) {
                    e = self.follow(e);
                }
                if self.real(e.ty) == of {
                    if kind == N_FN_MUT && !e.can_set {
                        self.fail(Why::NotMut);
                    }
                    if kind == N_FN_ONCE {
                        e.from = self.as_value(e);
                        e.can_set = true;
                    }
                }
                bound = k + 1;
                break;
            }
        }
        if !self.has_self(f as usize) {
            // a fn: what the value is doesn't matter
            self.used_up(e);
            self.top = base;
            self.by_bound = bound;
            return self.call(f, plain(Val::Unit, UNIT), base);
        }
        let e = self.follow_all(e);
        self.at_once = true;
        self.by_bound = bound;
        self.call(f, e, base)
    }

    // Which of Fn, FnMut and FnOnce a type parameter has to be, or 0.
    pub fn bound_kind(&mut self, k: u32) -> u32 {
        let mark = self.mark();
        let file = self.file;
        self.go_to(self.tp_file[k as usize], self.tp_bound[k as usize]);
        let kind = if self.tp_bound[k as usize] != 0 && self.is_fn_trait() { self.num } else { 0 };
        self.come_back(&mark, file);
        kind
    }

    pub fn is_fn_trait(&self) -> bool {
        self.tok == Tok::Name && self.num >= N_FN && self.num <= N_FN_ONCE
    }

    // What goes with the result of a call that only a type parameter's `Fn(A) -> B` is known of.
    pub fn called_by_bound(&mut self, k: u32, given: &[u32; 12], takes: u32, ty: u32) -> u32 {
        for j in 0..takes as usize {
            if given[j] != 0 {
                self.own_lives(given[j], false);
            }
        }
        let mark = self.mark();
        let file = self.file;
        self.go_to(self.tp_file[k as usize], self.tp_bound[k as usize]);
        self.advance();
        self.skip_round();
        let mut bits = 0;
        if self.take(Tok::Arrow) {
            self.read_type();
            bits = self.life_outer << HALF | self.life_inner;
        }
        self.come_back(&mark, file);
        let real = self.real(ty);
        let outer = if self.outer_life(real) { self.new_region(0) } else { 0 };
        let inner = if self.inner_life(real) { self.new_region(0) } else { 0 };
        let mut n = 0;
        if outer | inner != 0 {
            n = self.note(GIVES, 0, outer, inner);
            let all = bits >> HALF | bits;
            for bit in 0..14 {
                if all >> bit & 1 != 0 && 1 << bit != ELIDED {
                    let from = self.outside(bit);
                    self.flow_on(from, outer);
                    self.flow_on(from, inner);
                }
            }
            if all == 0 || all & ELIDED != 0 {
                // it has those of what it was given
                for j in 0..takes as usize {
                    if given[j] != 0 {
                        let i = given[j] as usize;
                        self.flow_on(self.note_outer[i], outer);
                        self.flow_on(self.note_outer[i], inner);
                        self.flow_on(self.note_inner[i], inner);
                    }
                }
            }
        }
        for j in 0..takes as usize {
            let i = given[j] as usize;
            if self.note_outer[i] | self.note_inner[i] > 1 {
                self.note(USES, 0, self.note_outer[i], self.note_inner[i]);
            }
        }
        n
    }

    // A closure of this fn was called. What it was given goes to its parameters.
    pub fn called_closure(&mut self, g: usize, given: &[u32; 12], gives: (u32, u32)) {
        for j in 1..self.takes(g) {
            let i = given[j as usize] as usize;
            let life = self.param_life[(self.fn_first[g] + j) as usize];
            if life >> HALF != 0 || self.tied(g) {
                self.flow_on(self.note_outer[i], self.its(g, ITS_LIVES + 2 * j - 2));
            }
            if life & 0xFFFF != 0 || self.tied(g) {
                self.flow_on(self.note_inner[i], self.its(g, ITS_LIVES + 2 * j - 1));
            }
        }
        self.flow_on(self.its(g, ITS_RESULT), gives.0);
        self.flow_on(self.its(g, ITS_RESULT + 1), gives.1);
        for k in 0..self.takes(g) as usize {
            let i = given[k] as usize;
            if self.note_outer[i] | self.note_inner[i] > 1 {
                self.note(USES, 0, self.note_outer[i], self.note_inner[i]);
            }
        }
    }

    // Does what it gives have the lifetime of a parameter?
    fn tied(&self, g: usize) -> bool {
        let life = self.fn_life[g];
        (life >> HALF | life) & OF_CALL != 0
    }

    // A fn got a closure with its other arguments, or something with one in it. What the others
    // have can get to the parameters of the closure, and what that gives to the result of the fn.
    pub fn called_with(&mut self, f: usize, given: &[u32; 12], gives: (u32, u32)) {
        let first = self.fn_first[f] as usize;
        let takes = self.takes(f) as usize;
        let mut all = 0;
        for k in 0..takes {
            if self.closure_in(self.param_ty[first + k], FIRST_TYPE) != NONE {
                all = 1;
            }
        }
        if all == 0 || self.fn_taken[f] >= CLOSURE {
            return;
        }
        all = self.new_region(0);
        for k in 0..takes {
            let of = self.param_ty[first + k];
            let i = given[k] as usize;
            let mut ty = self.closure_in(of, FIRST_TYPE);
            if ty == NONE {
                // what isn't named can't be said to go to the closure
                let life = self.param_life[first + k];
                if life >> HALF & !ELIDED != 0 {
                    self.flow_on(self.note_outer[i], all);
                }
                if life & 0xFFFF & !ELIDED != 0 {
                    self.flow_on(self.note_inner[i], all);
                }
            }
            while ty != NONE {
                let g = self.count[ty as usize] as usize;
                if self.fn_taken[g] == CLOSURE | self.f {
                    self.flow_on(self.its(g, ITS_RESULT), all);
                    self.flow_on(self.its(g, ITS_RESULT + 1), all);
                    self.to_params(all, g);
                } else {
                    self.flow_on(self.note_inner[i], all);
                    self.flow_on(all, self.note_inner[i]);
                }
                ty = self.closure_in(of, ty + 1);
            }
        }
        self.flow_on(all, gives.0);
        self.flow_on(all, gives.1);
    }

    // What has this life can be given to the closure.
    fn to_params(&mut self, life: u32, g: usize) {
        for j in 0..(self.takes(g) - 1) * 2 {
            self.flow_on(life, self.its(g, ITS_LIVES + j));
        }
    }

    // A value goes in a struct or the like. A fn of that can give a closure in it what is in the
    // other fields.
    pub fn closure_into(&mut self, ty: u32, whole: u32) {
        let mut t = self.closure_in(ty, FIRST_TYPE);
        while t != NONE {
            let g = self.count[t as usize] as usize;
            if self.fn_taken[g] == CLOSURE | self.f {
                for j in 1..self.takes(g) {
                    if self.param_life[(self.fn_first[g] + j) as usize] != 0 {
                        self.to_params(whole, g);
                    }
                }
            }
            t = self.closure_in(ty, t + 1);
        }
    }

    // The first closure from this type on that is in a type, or NONE. One that is a fn has nothing
    // in it.
    fn closure_in(&self, ty: u32, from: u32) -> u32 {
        if !self.has_life[self.real(ty) as usize] {
            return NONE;
        }
        for t in from..self.types {
            if self.shape[t as usize] == Shape::Closure && self.inner[t as usize] != NONE && self.has_fn(t) && self.is_in(t, ty) {
                return t;
            }
        }
        NONE
    }

    // A fn is used as a value.
    pub fn fn_value(&mut self, f: u32) -> Expr {
        if self.fn_at[f as usize] == TEMPLATE || f == self.main {
            self.fail(Why::NotYet);
        }
        let t = self.fn_type(f);
        let place = self.new_place(t);
        self.put(0, place);
        self.temporary(place, t)
    }

    fn fn_type(&mut self, f: u32) -> u32 {
        for t in FIRST_TYPE..self.types {
            if self.shape[t as usize] == Shape::Closure && self.inner[t as usize] == NONE && self.count[t as usize] == f {
                return t;
            }
        }
        let t = self.add_type(Shape::Closure, NONE, f, 1);
        self.one[t as usize] = false;
        self.can_compare[t as usize] = false;
        self.keep = self.types;
        t
    }

    // ---- what type parameters say ----

    // Skip (...).
    pub fn skip_round(&mut self) {
        let mut depth = 0u32;
        loop {
            match self.tok {
                Tok::LParen | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => depth -= 1,
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
            if depth == 0 {
                return;
            }
        }
    }

    // Parameter `n` of a fn with type parameters is next, and it is a closure. If its type is a
    // type parameter that has to be a Fn(A) -> B, that says what the closure gets and gives.
    pub fn wants_closure(&mut self, f: usize, n: u32, base: u32, this: u32) {
        let mark = self.mark();
        let by_ref = self.take(Tok::And);
        if by_ref {
            self.take(Tok::Mut);
        }
        let is = self.tok == Tok::Or || self.tok == Tok::OrOr || self.is(N_MOVE);
        let at = self.at;
        self.reread(&mark);
        if !is {
            return;
        }
        self.enter(f, self.fn_result[f], base, this);
        self.advance();
        self.skip_angles();
        self.advance();
        let mut k = 0;
        while k < n && self.tok != Tok::RParen {
            self.skip_to_comma();
            k += 1;
        }
        while self.tok != Tok::Colon {
            self.advance();
        }
        self.advance();
        if by_ref && self.take(Tok::And) {
            if self.tok == Tok::Life {
                self.advance();
            }
            self.take(Tok::Mut);
        }
        let mut of = NONE;
        for t in base..self.tps {
            if self.tok == Tok::Name && self.tp_name[t as usize] == self.num || self.tok == Tok::Impl && self.tp_name[t as usize] == IMPLIED | self.at {
                of = t;
            }
        }
        self.exit();
        if of == NONE || self.tp_bound[of as usize] == 0 {
            return;
        }
        self.enter_file(self.tp_file[of as usize], self.tp_bound[of as usize], base, this);
        let mut wanted = no_signature();
        if self.is_fn_trait() {
            wanted.at = at;
            wanted.kind = self.num;
            wanted.count = 0;
            self.advance();
            self.expect(Tok::LParen);
            while !self.take(Tok::RParen) {
                let n = wanted.count as usize;
                if n == 6 {
                    self.fail(Why::TooMany);
                }
                wanted.ty[n] = self.read_type();
                wanted.life[n] = self.life_outer << HALF | self.life_inner;
                wanted.count += 1;
                self.take(Tok::Comma);
            }
            wanted.result = UNIT;
            if self.take(Tok::Arrow) {
                wanted.result = self.read_type();
                wanted.result_life = self.life_outer << HALF | self.life_inner;
            }
        }
        self.exit();
        self.signature = wanted;
    }

    // Skip a parameter in the list of a fn, and the comma after it.
    pub fn skip_to_comma(&mut self) {
        self.skip_implied();
        self.take(Tok::Comma);
    }

    // Skip up to the comma, or to the end of the list.
    pub fn skip_implied(&mut self) {
        let mut depth = 0u32;
        loop {
            match self.tok {
                Tok::LParen | Tok::LBracket | Tok::Less => depth += 1,
                Tok::RBracket | Tok::More | Tok::RParen => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                Tok::Shr => {
                    if depth < 2 {
                        // an `impl A` in the < > of something
                        self.fail(Why::NotYet);
                    }
                    depth -= 2;
                }
                Tok::Comma | Tok::LBrace => if depth == 0 {
                    return;
                },
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
    }

    // What is known of a type parameter can say what others are: in `F: Fn(A) -> B`, the type that
    // F stands for says what B is.
    pub fn solve_bounds(&mut self, base: u32, this: u32) {
        for k in base..self.tps {
            let of = self.tp_ty[k as usize];
            if self.tp_bound[k as usize] == 0 || of == NONE {
                continue;
            }
            self.enter_file(self.tp_file[k as usize], self.tp_bound[k as usize], base, this);
            let name = self.num;
            if self.take_name(N_ITERATOR) || self.take_name(N_INTO_ITERATOR) || self.take_name(N_FROM_ITERATOR) {
                if !self.iterator_bound(name, of) {
                    self.exit();
                    self.fail(Why::Mismatch);
                }
            } else if self.is_fn_trait() {
                let ty = self.called_type(of);
                if !self.is_closure(ty) {
                    self.exit();
                    self.fail(Why::Mismatch);
                }
                let f = self.count[ty as usize] as usize;
                if self.num < self.kind_of_fn(f) {
                    self.exit();
                    self.fail(Why::Mismatch);
                }
                self.advance();
                self.expect(Tok::LParen);
                let mut at = self.fn_first[f] + if self.has_self(f) { 1 } else { 0 };
                let end = self.fn_first[f] + self.takes(f);
                let mut good = true;
                while !self.take(Tok::RParen) {
                    if at < end {
                        let is = self.real(self.param_ty[at as usize]);
                        self.hint = is;
                        let want = self.read_type();
                        good &= want == NEVER || self.fits_in(want, is);
                    } else {
                        good = false;
                        self.read_type();
                    }
                    at += 1;
                    self.take(Tok::Comma);
                }
                good &= at == end;
                let is = self.real(self.fn_result[f]);
                let mut want = UNIT;
                if self.take(Tok::Arrow) {
                    self.hint = is;
                    want = self.read_type();
                }
                good &= want == NEVER || is == want || self.fits_in(is, want);
                if !good {
                    self.exit();
                    self.fail(Why::Mismatch);
                }
            }
            self.exit();
        }
    }
}

// What a note says is done with a place.
fn use_of(kind: u32) -> u32 {
    match kind {
        READ | COPIED | SEEN => LOOKS,
        LEND => POINTS,
        MOVE => TAKES,
        WRITE | LEND_MUT | RESERVE | ACTIVATE => CHANGES,
        _ => 0,
    }
}
