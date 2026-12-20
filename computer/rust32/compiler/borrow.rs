// Who may use what, and when: values that were moved, variables without a value yet, and
// references.
//
// While the code of a fn is written, what it does with its variables is noted in the same order:
// what it reads, writes, moves and borrows, and where it jumps. At the end of the fn the notes are
// gone over, from each borrow and each move on, along every way that the code can take.
//
// A variable's reference has a life, which is a number here. What is borrowed flows from the life
// of the borrow to that of the variable it is put in, and on from there. The borrow lasts for as
// long as something that has one of those lives is still going to be used. A type has at most two
// of them: the one of the reference itself, and one for all that is further in.
use super::*;

// Notes.
pub const NOTHING_YET: u32 = 0; // only there for the lives that go with a value
pub const READ: u32 = 1;
pub const COPIED: u32 = 2; // a read that has lives of its own
pub const SEEN: u32 = 3; // a reference was made from another one that was read
pub const MOVE: u32 = 4;
pub const WRITE: u32 = 5;
pub const LEND: u32 = 6;
pub const LEND_MUT: u32 = 7;
pub const RESERVE: u32 = 8; // a &mut that only counts as one from its ACTIVATE on, as in v.push(v.len())
pub const ACTIVATE: u32 = 9;
pub const GIVES: u32 = 10; // a new value with these lives
pub const USES: u32 = 11; // a value with these lives is used
pub const BEGINS: u32 = 12; // a variable without a value
pub const ENDS: u32 = 13; // the variables from this one on are gone, if they are this deep
const TEMPS_END: u32 = 14; // and here only values without a name
const GO: u32 = 15; // a jump: where it is in the code, the note it goes to, and the next jump to there
const MAYBE: u32 = 16;
const LAND: u32 = 17; // with the first of the jumps to it
pub const STOP: u32 = 18;
pub const LEAVE: u32 = 19; // the end of the fn

// The steps from a variable to a place in it.
const WHOLE: u32 = 0;
pub const PART: u32 = 1;
pub const BOXED: u32 = 2; // what is in a Box
pub const ELEMENT: u32 = 3; // any one of an array, slice or Vec
pub const THROUGH: u32 = 4; // a reference. `path_size` is its life
pub const THROUGH_MUT: u32 = 5;

// What `region_is` has for a life. The lives in the signature of a fn last longer than the fn.
const OUTSIDE: u32 = 1;
const MUST_LAST: u32 = 3; // what gets here has to last as long as the life above this
const MUST_LAST_AS: u32 = 4; // the same, with bits
const OF_HOME: u32 = 2; // and above that, the variable

// What `home_is` has for a variable.
pub const TEMP: u32 = 1; // a value without a name, that is gone at the end of its statement
const LONGER: u32 = 2; // or at the end of the block, as in `let a = &f();`
pub const LATE: u32 = 4; // `let a;`

// The lives that a type in a signature names are bits: one for each lifetime and each type
// parameter. Those of the reference itself are HALF higher than those further in.
pub const HALF: u32 = 16;
const STATIC_BIT: u32 = 1;
pub const ELIDED: u32 = 2; // it isn't named
const FIRST_LIFE: u32 = 2; // lifetimes from this bit on, up to six, and type parameters after them
const FIRST_TP: u32 = 8;
const LAST_TP: u32 = 13; // the rest of those share this one
const MANY: u32 = 0x4000; // more than one isn't named further in
pub const DONE: u32 = 0x8000; // in fn_life: ELIDED is settled
const TP_NAME: u32 = 0x1000; // in life_name: it is a type parameter

impl Compiler {
    // ---- types ----

    // Has a value of this type a life of its own, as a reference has?
    pub fn outer_life(&self, ty: u32) -> bool {
        ty == STR || self.is_ref(ty)
    }

    // And are there others further in?
    pub fn inner_life(&self, ty: u32) -> bool {
        if self.is_ref(ty) {
            return self.has_life[self.real(self.inner[ty as usize]) as usize];
        }
        ty != STR && self.has_life[ty as usize]
    }

    // ---- notes ----

    pub fn clear_notes(&mut self) {
        // the first of each is none, and then there is what lasts for ever
        self.notes = 2;
        self.note_is[0] = 0;
        self.note_path[0] = 0;
        self.note_outer[0] = 0;
        self.note_inner[0] = 0;
        self.note_is[1] = 0;
        self.note_path[1] = 0;
        self.note_outer[1] = 1;
        self.note_inner[1] = 1;
        self.paths = 2;
        self.path_up[1] = 0;
        self.path_home[1] = 0;
        self.homes = 1;
        self.home_is[0] = 0;
        self.home_outer[0] = 0;
        self.home_inner[0] = 0;
        self.home_path[0] = 1;
        self.regions = 2;
        self.region_is[1] = OUTSIDE;
        self.flows = 1;
        self.knows = 0;
        self.quiet = false;
        self.maybe = false;
        self.extends = false;
        self.gives_up = false;
        for k in 0..16 {
            self.life_region[k] = 0;
        }
        self.extend_at = NONE;
        self.deep = 1;
        self.let_deep = 1;
    }

    pub fn note(&mut self, kind: u32, path: u32, outer: u32, inner: u32) -> u32 {
        let n = self.notes;
        if n as usize >= NOTES {
            self.fail(Why::TooMany);
        }
        let i = n as usize;
        self.note_is[i] = kind << 24 | self.at;
        self.note_path[i] = path;
        self.note_outer[i] = outer;
        self.note_inner[i] = inner;
        self.notes = n + 1;
        n
    }

    pub fn kind_of(&self, n: u32) -> u32 {
        self.note_is[n as usize] >> 24
    }

    // Is this the note of a place, and not of a value?
    fn is_place(&self, n: u32) -> bool {
        self.note_path[n as usize] != 0 && self.kind_of(n) <= READ
    }

    pub fn set_kind(&mut self, n: u32, kind: u32) {
        let i = n as usize;
        self.note_is[i] = self.note_is[i] & 0xFFFFFF | kind << 24;
    }

    pub fn new_region(&mut self, is: u32) -> u32 {
        let r = self.regions;
        if r as usize >= REGIONS {
            self.fail(Why::TooMany);
        }
        self.region_is[r as usize] = is;
        self.regions += 1;
        r
    }

    // What has the first life can get to something that has the second.
    pub fn flow_on(&mut self, from: u32, to: u32) {
        if from < 2 || to == 0 || from == to {
            return;
        }
        let k = self.flows as usize;
        if k >= FLOWS {
            self.fail(Why::TooMany);
        }
        self.flow_from[k] = from | self.notes << 12;
        self.flow_to[k] = to;
        self.flows += 1;
    }

    pub fn new_path(&mut self, up: u32, kind: u32, at: u32, size: u32) -> u32 {
        let p = self.paths;
        let i = p as usize;
        if i >= PATHS {
            self.fail(Why::TooMany);
        }
        self.path_up[i] = up | kind << 16;
        self.path_at[i] = at;
        self.path_size[i] = size;
        self.path_home[i] = self.path_home[up as usize];
        self.path_ty[i] = UNIT;
        self.paths += 1;
        p
    }

    // ---- variables ----

    // A new variable, with a name or without, and lives for what its type has.
    fn add_home(&mut self, is: u32, outer: u32, inner: u32) -> u32 {
        let h = self.homes;
        let i = h as usize;
        if i >= HOMES {
            self.fail(Why::TooManyVariables);
        }
        self.homes += 1;
        self.home_is[i] = is;
        self.home_deep[i] = self.deep;
        self.home_guess[i] = false;
        self.home_outer[i] = outer;
        self.home_inner[i] = inner;
        let p = self.new_path(0, WHOLE, 0, 0);
        self.path_home[p as usize] = h;
        self.home_path[i] = p;
        h
    }

    pub fn named_home(&mut self, ty: u32, is: u32) -> u32 {
        let ty = self.real(ty);
        let of = OF_HOME | self.homes << 8;
        let outer = if self.outer_life(ty) { self.new_region(of) } else { 0 };
        let inner = if self.inner_life(ty) { self.new_region(of) } else { 0 };
        let h = self.add_home(is, outer, inner);
        self.path_ty[self.home_path[h as usize] as usize] = ty;
        h
    }

    // A variable is read here, or something is done with it that shows further on.
    pub fn mention(&mut self, i: usize, at: u32) -> u32 {
        let h = self.local_home[i] as usize;
        let n = self.note(READ, self.home_path[h], self.home_outer[h], self.home_inner[h]);
        self.note_is[n as usize] = READ << 24 | at;
        n
    }

    // The newest variable gets its first value.
    pub fn first_value(&mut self, e: Expr) {
        if self.real(e.ty) == NEVER {
            return;
        }
        let h = self.local_home[self.locals as usize - 1] as usize;
        let ty = self.local_ty[self.locals as usize - 1];
        self.value_in(h, e, ty);
    }

    // The same for one that is there already.
    pub fn value_in(&mut self, h: usize, e: Expr, ty: u32) {
        let outer = self.home_outer[h];
        let inner = self.home_inner[h];
        if outer | inner != 0 {
            self.write_note(self.home_path[h], e, outer, inner, ty);
        }
    }

    fn write_note(&mut self, path: u32, e: Expr, outer: u32, inner: u32, ty: u32) {
        let has = self.lives_of(e);
        self.note(WRITE, path, has.0, has.1);
        self.flow_both(has, outer, inner, ty);
    }

    // After `place = e`, or `place += e` with nothing for `e`.
    pub fn wrote(&mut self, place: Expr, e: Expr) {
        let n = place.from as usize;
        let path = self.note_path[n];
        if path == 0 {
            return;
        }
        self.changes(path);
        self.write_note(path, e, self.note_outer[n], self.note_inner[n], place.ty);
    }

    // It was only named, and not read.
    pub fn unread(&mut self, e: Expr) {
        if e.from > 1 && self.kind_of(e.from) == READ {
            self.set_kind(e.from, NOTHING_YET);
        }
    }

    // The lives that a value has.
    pub fn lives_of(&mut self, e: Expr) -> (u32, u32) {
        let ty = self.real(e.ty);
        if e.from == 0 && self.has_life[ty as usize] && self.file != PRELUDE && !self.draft && ty != NEVER {
            // Where it is from was lost on the way. That may not be missed.
            self.fail(Why::NotYet);
        }
        let n = e.from as usize;
        (if self.outer_life(ty) { self.note_outer[n] } else { 0 }, if self.inner_life(ty) { self.note_inner[n] } else { 0 })
    }

    // A value with these lives goes where the lives are `outer` and `inner`. What is behind a &mut
    // can be changed on both sides. The prelude's own structs only join what they are given, and
    // what it calls says the rest in its signature.
    pub fn flow_both(&mut self, has: (u32, u32), outer: u32, inner: u32, ty: u32) {
        self.flow_on(has.0, outer);
        self.flow_on(has.1, inner);
        if has.1 > 1 && self.has_mut[self.real(ty) as usize] && self.file != PRELUDE {
            self.flow_on(inner, has.1);
        }
    }

    // ---- places in a variable ----

    // Another note of the same place.
    pub fn same_note(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        let i = n as usize;
        self.note(NOTHING_YET, self.note_path[i], self.note_outer[i], self.note_inner[i])
    }

    pub fn read_again(&mut self, n: u32) -> u32 {
        let to = self.same_note(n);
        if to != 0 && self.note_path[to as usize] != 0 {
            self.set_kind(to, READ);
        }
        to
    }

    // From a place, or a value, to a part of it that has this type.
    pub fn go_in(&mut self, e: Expr, kind: u32, at: u32, size: u32, ty: u32) {
        let n = e.from as usize;
        if n < 2 {
            return;
        }
        let ty = self.real(ty);
        let inner = self.note_inner[n];
        if self.is_place(e.from) {
            self.note_path[n] = self.new_path(self.note_path[n], kind, at, size);
            self.path_ty[self.note_path[n] as usize] = ty;
        }
        self.note_outer[n] = if self.outer_life(ty) { inner } else { 0 };
        self.note_inner[n] = if self.inner_life(ty) { inner } else { 0 };
    }

    // The same for a part that says 'static if `for_ever`.
    pub fn go_part(&mut self, e: Expr, at: u32, size: u32, ty: u32, for_ever: bool) {
        self.go_in(e, PART, at, size, ty);
        let n = e.from as usize;
        if for_ever && n > 1 {
            if self.note_outer[n] != 0 {
                self.note_outer[n] = 1;
            }
            if self.note_inner[n] != 0 {
                self.note_inner[n] = 1;
            }
        }
    }

    // What a reference points to. `e` is the reference.
    pub fn go_through(&mut self, e: Expr) -> u32 {
        let ty = self.real(e.ty) as usize;
        let mut to = e;
        if e.from == 0 {
            return 0;
        }
        if !self.is_place(e.from) {
            // a reference that isn't in a variable gets one without a name
            let n = e.from as usize;
            let h = self.add_home(TEMP, self.note_outer[n], self.note_inner[n]) as usize;
            to.from = self.note(READ, self.home_path[h], self.home_outer[h], self.home_inner[h]);
        }
        let life = self.note_outer[to.from as usize];
        self.go_in(to, if self.shape[ty] == Shape::RefMut { THROUGH_MUT } else { THROUGH }, 0, life, self.inner[ty]);
        to.from
    }

    // After an index. The place was noted before the index was worked out, and is read after it.
    // `calls` if that is what index() does, for a Vec or a range.
    pub fn go_element(&mut self, e: Expr, calls: bool, ty: u32) -> u32 {
        let n = e.from;
        if !self.is_place(n) {
            self.go_in(e, ELEMENT, 0, 0, ty);
            return n;
        }
        if n + 1 == self.notes {
            self.go_in(e, ELEMENT, 0, 0, ty);
            return n;
        }
        let mut to = e;
        let mut held = 0;
        let life = if calls { self.new_region(0) } else { 0 };
        if calls {
            self.note(USES, 0, life, 0);
        }
        to.from = self.same_note(n);
        self.set_kind(to.from, READ);
        self.note_is[to.from as usize] = READ << 24 | self.note_is[n as usize] & 0xFFFFFF;
        if calls {
            // it is borrowed for that before the index is worked out
            self.set_kind(n, LEND);
            self.note_outer[n as usize] = life;
            self.note_inner[n as usize] = 0;
            held = n;
        } else {
            self.set_kind(n, NOTHING_YET);
        }
        self.go_in(to, ELEMENT, held, 0, ty);
        to.from
    }

    // This place will be changed. Where it is in a Vec, that was index_mut().
    fn changes(&mut self, path: u32) {
        let mut p = path;
        while p != 0 {
            let i = p as usize;
            if self.path_up[i] >> 16 == ELEMENT && self.path_at[i] != 0 {
                self.set_kind(self.path_at[i], LEND_MUT);
            }
            p = self.path_up[i] & 0xFFFF;
        }
    }

    // ---- values ----

    // The value is used here. If it can't be copied it is moved, and that can't be done to a part
    // of something that is behind a reference or in an array.
    pub fn used_up(&mut self, e: Expr) {
        let n = e.from;
        let ty = self.real(e.ty);
        if !self.is_place(n) || ty == NEVER || ty == UNIT {
            return;
        }
        if !self.can_copy[ty as usize] {
            let mut p = self.note_path[n as usize];
            while p != 0 {
                if self.path_up[p as usize] >> 16 >= ELEMENT {
                    self.fail(Why::NotCopy);
                }
                p = self.path_up[p as usize] & 0xFFFF;
            }
            self.set_kind(n, MOVE);
            self.writes += 1;
        }
    }

    // It was read from a variable, and is kept while other things are done. If the variable gets
    // another value then, this one goes on with lives of its own.
    pub fn own_lives(&mut self, n: u32, always: bool) {
        let i = n as usize;
        let mut change = always;
        let kind = self.kind_of(n);
        if self.note_path[i] == 0 || self.note_outer[i] | self.note_inner[i] == 0 || kind != READ && kind != SEEN && kind != MOVE {
            return;
        }
        let home = self.path_home[self.note_path[i] as usize];
        for k in n + 1..self.notes {
            if self.kind_of(k) == WRITE && self.path_home[self.note_path[k as usize] as usize] == home {
                change = true;
            }
        }
        if !change {
            return;
        }
        let outer = self.note_outer[i];
        let inner = self.note_inner[i];
        if outer != 0 {
            self.note_outer[i] = self.new_region(0);
            self.flow_on(outer, self.note_outer[i]);
        }
        if inner != 0 {
            let own = self.new_region(0);
            self.note_inner[i] = own;
            self.flow_on(inner, own);
            self.flow_on(own, inner);
        }
        if kind != MOVE {
            self.set_kind(n, COPIED);
        }
    }

    // A value that is taken out of where it is.
    pub fn as_value(&mut self, e: Expr) -> u32 {
        let n = e.from;
        if !self.is_place(n) {
            return n;
        }
        self.used_up(e);
        self.own_lives(n, true);
        self.carry((self.note_outer[n as usize], self.note_inner[n as usize]))
    }

    // Lives to go with a value.
    pub fn carry(&mut self, has: (u32, u32)) -> u32 {
        if has.0 | has.1 == 0 {
            return 0;
        }
        self.note(NOTHING_YET, 0, has.0, has.1)
    }

    // One side of an if or match, or a break, gives this. The lives that all of them give it are
    // in `all`, and are made for the first that has any.
    pub fn side(&mut self, e: Expr, all: (u32, u32)) -> (u32, u32) {
        let has = self.lives_of(e);
        if has.0 | has.1 == 0 {
            return all;
        }
        let mut to = all;
        if has.0 != 0 && to.0 == 0 {
            to.0 = self.new_region(0);
        }
        if has.1 != 0 && to.1 == 0 {
            to.1 = self.new_region(0);
        }
        self.note(GIVES, 0, to.0, to.1);
        self.note(USES, 0, has.0, has.1);
        self.flow_both(has, to.0, to.1, e.ty);
        to
    }

    // A struct, tuple or the like that is put together starts here.
    pub fn new_whole(&mut self) -> u32 {
        // while its outer life is for ever, all that went in it is
        self.note(NOTHING_YET, 0, 1, 0)
    }

    // This goes in it. What is in a field that says 'static has to last for ever.
    pub fn into_whole(&mut self, whole: u32, e: Expr, for_ever: bool) {
        let mut fixed = e.from == 1;
        if let Val::Const(_) = e.val {
            fixed |= e.from == 0;
        }
        if !fixed {
            self.note_outer[whole as usize] = 0;
        }
        let has = self.lives_of(e);
        if has.0 | has.1 == 0 {
            return;
        }
        if for_ever {
            self.flow_on(has.0, 1);
            self.flow_on(has.1, 1);
            return;
        }
        let to = self.begins_with(whole, has);
        self.flow_both(has, to, to, e.ty);
        self.closure_into(e.ty, to);
    }

    // The lifetime of what is in it. It begins with the first that has one, which is still there
    // then.
    pub fn begins_with(&mut self, whole: u32, has: (u32, u32)) -> u32 {
        let i = whole as usize;
        if self.note_inner[i] == 0 {
            self.note_inner[i] = self.new_region(0);
            self.note(GIVES, 0, 0, self.note_inner[i]);
            self.note(USES, 0, has.0, has.1);
        }
        self.note_inner[i]
    }

    // What goes with it when it is done. One that only has constants in it is one too.
    pub fn whole(&mut self, whole: u32) -> u32 {
        let i = whole as usize;
        let fixed = self.note_outer[i] == 1;
        self.note_outer[i] = 1;
        if self.note_inner[i] == 0 {
            self.note_inner[i] = 1;
        }
        if fixed { 1 } else { whole }
    }

    // ---- references ----

    // `&e`, or `&mut e`. Gives what goes with the reference.
    pub fn lend(&mut self, e: Expr, change: bool) -> u32 {
        self.lend_as(e, change, if change { LEND_MUT } else { LEND })
    }

    // The same for the value before a dot, or an argument.
    pub fn lend_soon(&mut self, e: Expr, change: bool) -> u32 {
        let kind = if !change { LEND } else if self.at_once { LEND_MUT } else { RESERVE };
        self.lend_as(e, change, kind)
    }

    fn lend_as(&mut self, e: Expr, change: bool, kind: u32) -> u32 {
        let longer = self.extends;
        self.extends = false;
        let mut n = e.from;
        if n == 1 && !change {
            return 1;
        }
        if !self.is_place(n) {
            // a value that isn't in a variable is kept in one without a name
            let i = n as usize;
            let outer = self.note_outer[i];
            let inner = self.note_inner[i];
            let mut is = TEMP;
            if longer {
                is = LONGER;
            }
            let h = self.add_home(is, outer, inner) as usize;
            if longer {
                self.home_deep[h] = self.let_deep;
            }
            n = self.note(READ, self.home_path[h], outer, inner);
        }
        let i = n as usize;
        let path = self.note_path[i];
        // the lives of what is in it are one now
        let outer = self.note_outer[i];
        let mut inner = self.note_inner[i];
        if inner == 0 {
            inner = outer;
        } else if outer != 0 {
            let both = self.new_region(0);
            self.flow_on(outer, both);
            self.flow_on(inner, both);
            if change {
                if outer != 1 {
                    self.flow_on(both, outer);
                }
                if inner != 1 {
                    self.flow_on(both, inner);
                }
            }
            inner = both;
        }
        self.note_inner[i] = inner;
        if self.path_home[path as usize] == 0 {
            // a const
            self.note_outer[i] = 1;
            self.set_kind(n, SEEN);
            return n;
        }
        if change {
            self.changes(path);
            self.writes += 1;
        }
        // It can't last longer than the references that it goes through, up to the first one that
        // can be copied. Behind one of those nothing can change, so nothing is borrowed.
        let mut life = 0;
        let mut p = path;
        while p != 0 {
            let up = self.path_up[p as usize];
            if up >> 16 == THROUGH {
                if life == 0 {
                    self.note_outer[i] = self.path_size[p as usize];
                    self.set_kind(n, SEEN);
                    return n;
                }
                self.flow_on(self.path_size[p as usize], life);
                break;
            }
            if up >> 16 == THROUGH_MUT {
                if life == 0 {
                    life = self.new_region(0);
                }
                self.flow_on(self.path_size[p as usize], life);
            }
            p = up & 0xFFFF;
        }
        if life == 0 {
            life = self.new_region(0);
        }
        self.note_outer[i] = life;
        self.set_kind(n, kind);
        n
    }

    // A &mut in a variable goes where a reference is wanted. It isn't moved: what goes there is a
    // new one, to the same.
    pub fn lend_again(&mut self, e: Expr, want: u32, soon: bool) -> Expr {
        if want == NONE || self.gives_up {
            return e;
        }
        let ty = self.real(e.ty);
        let want = self.real(want);
        let mut e = e;
        if self.shape[ty as usize] == Shape::RefMut && self.is_ref(want) && self.is_place(e.from) {
            let mut to = e;
            to.from = self.go_through(e);
            to.ty = self.inner[ty as usize];
            let change = self.shape[want as usize] == Shape::RefMut;
            e.from = if soon { self.lend_soon(to, change) } else { self.lend(to, change) };
        }
        e
    }

    // Did rustc not know the whole type of this variable yet where it was declared? What is put in
    // it may say what its type is, and then a &mut is moved and not lent again. Whether it does is
    // forgotten here, so any of them is.
    pub fn is_guess(&self, n: u32) -> bool {
        self.note_path[n as usize] != 0 && self.home_guess[self.path_home[self.note_path[n as usize] as usize] as usize]
    }

    // ---- calls ----

    // This fn was called with these, one note for each. Gives what goes with its result.
    pub fn called(&mut self, f: usize, given: &[u32; 12], ty: u32) -> u32 {
        let takes = self.takes(f) as usize;
        let first = self.fn_first[f] as usize;
        self.settle_lives(f);
        let out = self.fn_life[f];
        // the bits that are in more than one place matter
        let mut once = out >> HALF | out;
        let mut twice = once;
        let mut any = false;
        for k in 0..takes {
            if given[k] != 0 {
                self.own_lives(given[k], false);
                let life = self.param_life[first + k];
                let bits = life >> HALF | life;
                twice |= once & bits;
                once |= bits;
                any = true;
            }
        }
        let mut gives = (0, 0);
        let real = self.real(ty);
        if self.outer_life(real) {
            gives.0 = self.new_region(0);
        }
        if self.inner_life(real) {
            gives.1 = self.new_region(0);
        }
        let mut n = 0;
        if gives.0 | gives.1 != 0 {
            n = self.note(GIVES, 0, gives.0, gives.1);
        }
        if !any {
            return n;
        }
        if self.fn_taken[f] == CLOSURE | self.f {
            self.called_closure(f, given, gives);
            return n;
        }
        self.called_with(f, given, gives);
        twice &= 0x3FFF;
        for bit in 0..14 {
            if (twice | STATIC_BIT) >> bit & 1 == 0 {
                continue;
            }
            // this life in all the places where it is
            let mut life = if bit == 0 { 1 } else { 0 };
            for k in 0..takes {
                let has = self.param_life[first + k] >> bit;
                if given[k] == 0 || has & (1 << HALF | 1) == 0 {
                    continue;
                }
                let of = self.real(self.param_ty[first + k]);
                let outer = if self.outer_life(of) { self.note_outer[given[k] as usize] } else { 0 };
                let inner = if self.inner_life(of) { self.note_inner[given[k] as usize] } else { 0 };
                if outer | inner == 0 {
                    continue;
                }
                if life == 0 {
                    life = self.new_region(0);
                }
                if has >> HALF & 1 != 0 {
                    self.flow_on(outer, life);
                }
                if has & 1 != 0 {
                    self.flow_on(inner, life);
                    if self.has_mut[of as usize] {
                        self.flow_on(life, inner);
                    }
                }
            }
            if life > 1 {
                if out >> HALF + bit & 1 != 0 {
                    self.flow_on(life, gives.0);
                }
                if out >> bit & 1 != 0 {
                    self.flow_on(life, gives.1);
                    if self.has_mut[real as usize] {
                        self.flow_on(gives.1, life);
                    }
                }
            }
        }
        for k in 0..takes {
            if given[k] != 0 && self.kind_of(given[k]) == RESERVE {
                let i = given[k] as usize;
                self.note(ACTIVATE, self.note_path[i], self.note_outer[i], 0);
            }
        }
        for k in 0..takes {
            let i = given[k] as usize;
            if self.note_outer[i] | self.note_inner[i] > 1 {
                self.note(USES, 0, self.note_outer[i], self.note_inner[i]);
            }
        }
        n
    }

    // ---- signatures ----

    // Are there only lifetimes between these < and >?
    pub fn only_lives(&mut self) -> bool {
        if self.tok != Tok::Less {
            return false;
        }
        let mark = self.mark();
        self.advance();
        let only = self.tok == Tok::Life || self.tok == Tok::Static;
        while self.tok == Tok::Life || self.tok == Tok::Static || self.tok == Tok::Comma || self.tok == Tok::Colon || self.tok == Tok::Plus {
            self.advance();
        }
        let more = self.tok == Tok::More || self.tok == Tok::Shr;
        self.reread(&mark);
        only && more
    }

    pub fn name_life(&mut self, name: u32) {
        if name < TP_NAME {
            for i in self.life_base..self.life_end {
                if self.life_name[i as usize] == name {
                    self.fail(Why::Twice);
                }
            }
        }
        if self.life_end as usize >= LIVES {
            self.fail(Why::TooMany);
        }
        self.life_name[self.life_end as usize] = name;
        for k in 0..3 {
            self.life_same[self.life_end as usize][k] = 0;
        }
        self.life_end += 1;
    }

    pub fn name_tp(&mut self, name: u32) {
        self.name_life(name + TP_NAME);
    }

    // The lifetimes at the start of a list of type parameters. Gives false if that is all.
    pub fn take_lives(&mut self) -> bool {
        while self.tok == Tok::Life {
            if self.num == N_ANY {
                self.fail(Why::Expected);
            }
            self.name_life(self.num);
            self.advance();
            if self.tok == Tok::Colon {
                self.fail(Why::NotYet);
            }
            if !self.take(Tok::Comma) {
                return false;
            }
        }
        self.tok != Tok::More
    }

    // `<'a, T>` of a fn that is noted: which lives it names.
    pub fn life_params(&mut self) {
        if !self.take(Tok::Less) {
            return;
        }
        if self.take_lives() {
            loop {
                let name = self.expect_name();
                self.name_tp(name);
                if self.take(Tok::Colon) {
                    self.same_lives(name);
                    self.skip_bound(true);
                }
                if !self.take(Tok::Comma) || self.tok == Tok::More {
                    break;
                }
            }
            self.close_angle();
            let mark = self.mark();
            self.find_where(self.tps);
            self.reread(&mark);
            return;
        }
        self.close_angle();
    }

    // What type parameter `name` has to be able to do starts here. If that is
    // `Iterator<Item = X>` or `FromIterator<X>`, what it has in it lasts as long as what X names. Up to three names
    // are kept, and of them only one can be a lifetime or a type parameter.
    pub fn same_lives(&mut self, name: u32) {
        let mut i = self.life_end as usize;
        while i > self.life_base as usize {
            i -= 1;
            if self.life_name[i] == name + TP_NAME {
                break;
            }
        }
        let from = self.is(N_FROM_ITERATOR);
        if i == LIVES || !from && !self.is(N_ITERATOR) && !self.is(N_INTO_ITERATOR) || self.life_name[i] != name + TP_NAME {
            return;
        }
        let mark = self.mark();
        self.advance();
        let mut n = 0;
        if self.take(Tok::Less) && (from || self.take_name(N_ITEM) && self.take(Tok::Assign)) {
            let mut depth = 1u32;
            while depth != 0 && self.tok != Tok::End && self.tok != Tok::LBrace {
                let is = self.num;
                if self.take(Tok::PathSep) {
                    self.advance();
                    continue;
                }
                match self.tok {
                    Tok::Less => depth += 1,
                    Tok::More => depth -= 1,
                    Tok::Shr => depth -= if depth > 1 { 2 } else { 1 },
                    Tok::Life => n = self.same_one(i, n, is),
                    Tok::Name => if is == N_SELF_TYPE {
                        for k in self.life_base..self.impl_lives {
                            n = self.same_one(i, n, self.life_name[k as usize]);
                        }
                    } else {
                        n = self.same_one(i, n, is + TP_NAME);
                    },
                    _ => {}
                }
                self.advance();
            }
        }
        if n > 3 {
            self.life_same[i][0] = 0;
            self.life_same[i][1] = 0;
            self.life_same[i][2] = 0;
        }
        self.reread(&mark);
    }

    fn same_one(&mut self, i: usize, n: usize, name: u32) -> usize {
        if n < 3 {
            self.life_same[i][n] = name;
        }
        n + 1
    }

    fn same_as(&self, name: u32) -> u32 {
        let mut name = name;
        for deep in 0..4 {
            let mut is = 0;
            for i in self.life_base..self.life_end {
                if self.life_name[i as usize] == name {
                    for k in 0..3 {
                        let other = self.life_same[i as usize][k];
                        for j in self.life_base..self.life_end {
                            if other != 0 && self.life_name[j as usize] == other && other != is {
                                if is != 0 {
                                    return name;
                                }
                                is = other;
                            }
                        }
                    }
                }
            }
            if is == 0 {
                return name;
            }
            name = is;
        }
        name
    }

    // The bit of a lifetime, or of a type parameter.
    pub fn life_bit(&mut self, name: u32) -> u32 {
        let name = self.same_as(name);
        let mut lives = 0;
        let mut tps = 0;
        let mut found = 0;
        for i in self.life_base..self.life_end {
            let has = self.life_name[i as usize];
            if has == name {
                found = if has >= TP_NAME { FIRST_TP + tps } else { FIRST_LIFE + lives };
            }
            if has >= TP_NAME {
                if FIRST_TP + tps < LAST_TP {
                    tps += 1;
                }
            } else {
                lives += 1;
            }
        }
        if lives > FIRST_TP - FIRST_LIFE {
            self.fail(Why::TooMany);
        }
        if found == 0 {
            if self.binding || name >= TP_NAME {
                return 0;
            }
            self.fail(Why::Unknown);
        }
        1 << found
    }

    pub fn tp_bit(&mut self, name: u32) -> u32 {
        self.life_bit(name + TP_NAME)
    }

    // A field was read that names these: does it say 'static?
    pub fn stays(&mut self) -> bool {
        let bits = self.life_outer | self.life_inner;
        if bits & STATIC_BIT != 0 && bits != STATIC_BIT {
            self.fail(Why::NotYet);
        }
        bits != 0 && bits & STATIC_BIT != 0
    }

    // Every lifetime of a struct or enum has to be somewhere in it.
    pub fn all_named(&mut self) {
        for i in self.life_base..self.life_end {
            let name = self.life_name[i as usize];
            if name < TP_NAME && self.life_bit(name) & self.life_named == 0 {
                self.fail(Why::Unknown);
            }
        }
    }

    // After an &: the lifetime of the reference, if it says one.
    pub fn read_life(&mut self) -> u32 {
        if self.take(Tok::Static) {
            return STATIC_BIT;
        }
        let name = self.num;
        if self.take(Tok::Life) {
            if name != N_ANY {
                let bit = self.life_bit(name);
                self.life_named |= bit;
                return bit;
            }
        }
        self.no_life()
    }

    // A lifetime that isn't shown.
    pub fn no_life(&mut self) -> u32 {
        self.is_static = false;
        self.elided += 1;
        ELIDED
    }

    // `'a, 'b` at the start of what is between < and > after a type. How many there were is
    // checked against the type, or kept for when that is known.
    pub fn type_lives(&mut self, ty: u32) -> u32 {
        let mut n = 0;
        let mut bits = 0;
        while self.tok == Tok::Life || self.tok == Tok::Static {
            bits |= self.read_life();
            n += 1;
            if !self.take(Tok::Comma) {
                break;
            }
        }
        if n != 0 {
            self.has_lives(ty, n);
        }
        bits
    }

    // This type has `n` lifetimes: it is where that is said, or used like that.
    pub fn has_lives(&mut self, ty: u32, n: u32) {
        let old = self.life_count[ty as usize];
        if old != 0 && old != n + 1 || old == 0 && self.shape[ty as usize] != Shape::Named {
            self.fail(Why::Arguments);
        }
        self.life_count[ty as usize] = n + 1;
    }

    // What `Self` names: all that its impl does.
    pub fn self_lives(&mut self) -> u32 {
        let mut bits = 0;
        for i in self.life_base..self.impl_lives {
            bits |= self.life_bit(self.life_name[i as usize]);
        }
        bits
    }

    // The life that was just read for a type, to keep with a fn.
    pub fn read_lives(&mut self, before: u32) -> u32 {
        let there = if self.life_outer & ELIDED != 0 { 1 } else { 0 } + if self.life_inner & ELIDED != 0 { 1 } else { 0 };
        self.life_outer << HALF | self.life_inner | if self.elided - before > there { MANY } else { 0 }
    }

    // A reference in a result that doesn't say its lifetime has the one of &self, or the only one
    // that goes in. After this, ELIDED is the bit of that one, and the others that aren't named
    // have none. A struct can have lifetimes that aren't even shown.
    pub fn settle_lives(&mut self, f: usize) {
        let mut out = self.fn_life[f];
        if out & DONE != 0 {
            return;
        }
        let first = self.fn_first[f] as usize;
        let takes = self.takes(f) as usize;
        if self.inner_life(self.fn_result[f]) && out & 0xFFFF == 0 {
            out |= ELIDED;
        }
        let wants = (out >> HALF | out) & ELIDED != 0;
        let mut count = 0;
        let mut named = 0;
        let mut whose = 0;
        for k in 0..takes {
            let ty = self.param_ty[first + k];
            let mut life = self.param_life[first + k];
            if self.inner_life(ty) && life & 0xFFFF == 0 {
                life |= ELIDED;
            }
            if life >> HALF & ELIDED != 0 {
                count += 1;
                whose = k;
            }
            if life & MANY != 0 && self.has_mut[ty as usize] {
                // which of them is which isn't known here
                self.fail(Why::NotYet);
            }
            if life & ELIDED != 0 {
                count += if life & MANY != 0 { 2 } else { 1 };
                whose = k;
            }
            named |= (life >> HALF | life) & 0xFC | (life >> HALF | life) & STATIC_BIT;
            self.param_life[first + k] = life;
        }
        let mut keep = NONE;
        let mut mask = 0;
        if wants {
            let by_self = self.has_self(f) && self.is_ref(self.param_ty[first]);
            if by_self {
                let life = self.param_life[first] >> HALF;
                if life & ELIDED != 0 {
                    keep = 0;
                    mask = ELIDED << HALF;
                } else {
                    named = life;
                }
            } else if count == 1 && named == 0 {
                keep = whose as u32;
                mask = ELIDED << HALF | ELIDED;
            } else if count != 0 || named == 0 || named & named - 1 != 0 {
                self.fail(Why::Expected);
            }
            if keep == NONE {
                // it is one with a name
                if out & ELIDED != 0 {
                    out |= named;
                }
                if out >> HALF & ELIDED != 0 {
                    out |= named << HALF;
                }
                out &= !(ELIDED << HALF | ELIDED);
            }
        }
        for k in 0..takes {
            let has = self.param_life[first + k] & !MANY;
            self.param_life[first + k] = if k as u32 == keep { has & (mask | !(ELIDED << HALF | ELIDED)) } else { has & !(ELIDED << HALF | ELIDED) };
        }
        self.fn_life[f] = out & !MANY | DONE;
    }

    // ---- the fn that is written ----

    // The life of a bit in its signature. Nothing in the fn says how long that is.
    pub fn outside(&mut self, bit: u32) -> u32 {
        if bit == 0 {
            return 1;
        }
        if self.life_region[bit as usize] == 0 {
            self.life_region[bit as usize] = self.new_region(OUTSIDE);
        }
        self.life_region[bit as usize]
    }

    // The lives of parameter `k`, which is the newest variable.
    pub fn param_lives(&mut self, f: usize, k: u32) {
        let h = self.local_home[self.locals as usize - 1] as usize;
        let life = self.param_life[(self.fn_first[f] + k) as usize];
        self.outside_in(self.home_outer[h], self.home_inner[h], life, true);
    }

    fn outside_in(&mut self, outer: u32, inner: u32, life: u32, variable: bool) {
        // what isn't named is only known to be different from all others
        let mut other = 0;
        let mut other_in = 0;
        if outer != 0 && life >> HALF == 0 {
            other = self.new_region(OUTSIDE);
            self.flow_on(other, outer);
        }
        if inner != 0 && life & 0xFFFF == 0 {
            other_in = self.new_region(OUTSIDE);
            self.flow_on(other_in, inner);
        }
        for bit in 0..14 {
            if outer != 0 && life >> HALF + bit & 1 != 0 {
                let from = self.outside(bit);
                self.flow_on(from, outer);
            }
            if inner != 0 && life >> bit & 1 != 0 {
                let from = self.outside(bit);
                self.flow_on(from, inner);
            }
        }
        if variable {
            // what is put in it further on has to last as long too
            self.must_last(outer, life >> HALF & 0x3FFF);
            self.must_last(inner, life & 0x3FFF);
            if other != 0 {
                let to = self.new_region(MUST_LAST | other << 8);
                self.flow_on(outer, to);
            }
            if other_in != 0 {
                let to = self.new_region(MUST_LAST | other_in << 8);
                self.flow_on(inner, to);
            }
        }
        // what is behind a reference lasts at least as long as that does
        if outer != 0 && inner != 0 {
            for a in 0..15 {
                let long = if a == 14 { other_in } else if life >> a & 1 != 0 { self.outside(a) } else { 0 };
                if long > 1 {
                    for b in 0..15 {
                        let short = if b == 14 { other } else if life >> HALF + b & 1 != 0 { self.outside(b) } else { 0 };
                        if short != 0 && self.knows as usize + 1 < KNOWS {
                            self.know_long[self.knows as usize] = long;
                            self.know_short[self.knows as usize] = short;
                            self.knows += 1;
                        }
                    }
                }
            }
        }
    }

    // What the fn gives has to last as long as its signature says.
    pub fn result_lives(&mut self, f: usize) {
        let life = self.fn_life[f];
        let ty = self.real(self.result);
        self.out_outer = if self.outer_life(ty) { self.new_region(0) } else { 0 };
        self.out_inner = if self.inner_life(ty) { self.new_region(0) } else { 0 };
        self.lasts(self.out_outer, self.out_inner, life);
        if self.out_outer != 0 && self.out_inner != 0 {
            let outer = self.new_region(0);
            let inner = self.new_region(0);
            self.outside_in(outer, inner, life & !DONE, false);
        }
    }

    fn lasts(&mut self, outer: u32, inner: u32, life: u32) {
        self.must_last(outer, life >> HALF & 0x3FFF);
        self.must_last(inner, life & 0x3FFF);
        for bit in 1..14 {
            if inner != 0 && life >> bit & 1 != 0 {
                let from = self.outside(bit);
                self.flow_on(from, inner);
            }
        }
    }

    // What gets here from outside has to last as long as these.
    fn must_last(&mut self, from: u32, bits: u32) {
        if from == 0 || bits == 0 {
            return;
        }
        for bit in 1..14 {
            if bits >> bit & 1 != 0 {
                self.outside(bit);
            }
        }
        let to = self.new_region(MUST_LAST_AS | bits << 8);
        self.flow_on(from, to);
    }

    pub fn gave(&mut self, e: Expr) {
        let has = self.lives_of(e);
        self.flow_both(has, self.out_outer, self.out_inner, e.ty);
    }

    // `let a: &'a T`, for the newest variable, with what its type names.
    pub fn said_lives(&mut self, outer: u32, inner: u32) {
        let named = !ELIDED;
        if (outer | inner) & named & 0xFF == 0 || self.draft {
            return;
        }
        let h = self.local_home[self.locals as usize - 1] as usize;
        self.lasts(self.home_outer[h], self.home_inner[h], (outer & named & 0xFF) << HALF | inner & named & 0xFF);
    }

    // ---- statements ----

    // The values without a name from this statement are gone.
    pub fn temps_end(&mut self, from: u32) {
        for h in from..self.homes {
            if self.home_is[h as usize] == TEMP {
                self.note(TEMPS_END, from, 0, 0);
                return;
            }
        }
    }

    // What was made in this expression isn't there longer after all.
    pub fn shorten(&mut self, from: u32) {
        for h in from..self.homes {
            // the ones of a block in it are gone already
            if self.home_is[h as usize] == LONGER && self.home_deep[h as usize] <= self.deep {
                self.home_is[h as usize] = TEMP;
                self.home_deep[h as usize] = self.deep;
            }
        }
    }

    // ---- jumps ----

    // A jump was written, whose place in its list is `at`.
    pub fn note_jump(&mut self, at: u32, always: bool) {
        if !self.quiet {
            self.note(if always && !self.maybe { GO } else { MAYBE }, at, 0, 0);
        }
    }

    // The jump that was just noted leaves the fn.
    pub fn leaves(&mut self) {
        let n = self.notes - 1;
        self.set_kind(n, LEAVE);
    }

    // Where a loop comes back to.
    pub fn note_head(&mut self) -> u32 {
        self.note(LAND, 0, 0, 0)
    }

    // These jumps go to this note.
    pub fn lead(&mut self, list: u32, to: u32) {
        let mut at = list;
        while at != 0 {
            let mut k = self.notes;
            while k > 2 {
                k -= 1;
                let kind = self.kind_of(k);
                if self.note_path[k as usize] == at && (kind == GO || kind == MAYBE) {
                    self.leads(k, to);
                    break;
                }
            }
            at = self.next_in(at);
        }
    }

    fn leads(&mut self, jump: u32, to: u32) {
        self.note_outer[jump as usize] = to;
        self.note_inner[jump as usize] = self.note_path[to as usize];
        self.note_path[to as usize] = jump;
    }

    // Back to the start of a loop, always.
    pub fn lead_back(&mut self, head: u32) {
        let k = self.note(GO, 0, 0, 0);
        self.leads(k, head);
    }

    // ---- is it all right? ----

    pub fn check_notes(&mut self) {
        for r in 0..self.regions as usize {
            self.region_flow[r] = 0;
            self.region_last[r] = 0;
            self.region_seen[r] = 0;
        }
        for k in 1..self.flows as usize {
            let from = (self.flow_from[k] & 0xFFF) as usize;
            self.flow_next[k] = self.region_flow[from];
            self.region_flow[from] = k as u32;
        }
        for h in 0..self.homes as usize {
            self.home_hit[h] = false;
        }
        for n in 0..self.notes {
            let i = n as usize;
            let kind = self.kind_of(n);
            self.note_seen[i] = 0;
            self.note_live[i] = 0;
            if kind <= ACTIVATE && kind != NOTHING_YET {
                let h = self.path_home[self.note_path[i] as usize] as usize;
                self.region_last[self.home_outer[h] as usize] = n;
                self.region_last[self.home_inner[h] as usize] = n;
                if kind == MOVE || kind == WRITE || kind == LEND_MUT || kind == RESERVE {
                    self.home_hit[h] = true;
                }
            }
            if kind == WRITE || kind == USES || kind == ACTIVATE {
                self.region_last[self.note_outer[i] as usize] = n;
                self.region_last[self.note_inner[i] as usize] = n;
            }
        }
        self.region_stamp = 0;
        self.follow_lives();
        // what can be reached at all? Nothing is checked in the rest
        self.walk(1, REACH);
        for n in 2..self.notes {
            if self.note_seen[n as usize] != 1 {
                self.set_kind(n, if self.kind_of(n) == GO { GO } else { NOTHING_YET });
            }
        }
        for n in 2..self.notes {
            let path = self.note_path[n as usize];
            match self.kind_of(n) {
                MOVE => {
                    self.why = Why::Moved;
                    self.walk(n, GONE);
                }
                BEGINS => {
                    self.why = Why::Unset;
                    self.walk(n, GONE);
                }
                WRITE => if self.home_is[self.path_home[path as usize] as usize] == LATE && self.path_up[path as usize] == 0 {
                    self.walk(n, ONCE);
                },
                LEND | LEND_MUT | RESERVE | ACTIVATE => self.check_loan(n),
                _ => {}
            }
        }
        self.check_outside();
    }

    // For each life: the first variable that has one it can get to, or 0 if that is outside the
    // fn, and the last note where something without a variable has one.
    fn follow_lives(&mut self) {
        for r in 1..self.regions as usize {
            let is = self.region_is[r];
            self.region_first[r] = NONE;
            if is & 0xFF == OF_HOME {
                self.region_first[r] = is >> 8;
                self.region_last[r] = 0;
            } else if is != 0 {
                self.region_first[r] = 0;
                self.region_last[r] = 0;
            }
        }
        // most go to one that came later
        let mut more = true;
        while more {
            more = false;
            for k in 1..self.flows {
                let i = (self.flows - k) as usize;
                let from = (self.flow_from[i] & 0xFFF) as usize;
                let to = self.flow_to[i] as usize;
                if self.region_first[to] < self.region_first[from] {
                    self.region_first[from] = self.region_first[to];
                    more = true;
                }
                if self.region_last[to] > self.region_last[from] {
                    self.region_last[from] = self.region_last[to];
                    more = true;
                }
            }
        }
    }

    // Go along every way from a note on. What is looked for depends on `what`.
    fn walk(&mut self, from: u32, what: u32) {
        self.stamp += 1;
        if what == REACH {
            self.stamp = 1;
        }
        let path = self.note_path[from as usize];
        let mut waits = 0;
        let mut at = from + 1;
        loop {
            while at < self.notes && self.note_seen[at as usize] != self.stamp {
                self.note_seen[at as usize] = self.stamp;
                let kind = self.kind_of(at);
                if what != REACH && !(if what == LOAN { self.loan_goes_on(from, at, kind) } else { self.goes_on(path, at, kind, what) }) {
                    break;
                }
                let to = self.note_outer[at as usize];
                if kind == GO {
                    at = if to == 0 { self.notes } else { to };
                    continue;
                }
                if kind == STOP || kind == LEAVE {
                    break;
                }
                if kind == MAYBE && to != 0 {
                    self.wait(waits, to);
                    waits += 1;
                }
                at += 1;
            }
            if waits == 0 {
                return;
            }
            waits -= 1;
            at = self.note_wait[waits as usize];
        }
    }

    fn wait(&mut self, n: u32, at: u32) {
        if n as usize >= WAITS {
            self.fail(Why::TooMany);
        }
        self.note_wait[n as usize] = at;
    }

    // Is this variable gone after this note?
    fn is_gone(&self, home: u32, at: u32, kind: u32) -> bool {
        let first = self.note_path[at as usize];
        if kind == ENDS {
            return home >= first && self.home_deep[home as usize] >= self.note_outer[at as usize];
        }
        kind == TEMPS_END && home >= first && self.home_is[home as usize] == TEMP
    }

    // From where a place has no value, or a variable has got its only one.
    fn goes_on(&mut self, path: u32, at: u32, kind: u32, what: u32) -> bool {
        let home = self.path_home[path as usize];
        if kind == ENDS || kind == TEMPS_END {
            return !self.is_gone(home, at, kind);
        }
        if kind == NOTHING_YET || kind >= ACTIVATE && kind != BEGINS {
            return true;
        }
        let other = self.note_path[at as usize];
        if self.path_home[other as usize] != home {
            return true;
        }
        if kind == BEGINS {
            return false;
        }
        let how = self.relation(path, other);
        if how == APART {
            return true;
        }
        if what == ONCE {
            if kind == WRITE && self.path_up[other as usize] == 0 {
                self.fail_at(Why::NotMut, self.note_is[at as usize] & 0xFFFFFF);
            }
            return true;
        }
        if kind == WRITE && how != INSIDE {
            return false;
        }
        self.fail_at(self.why, self.note_is[at as usize] & 0xFFFFFF);
    }

    // How the second of two places in a variable is to the first.
    fn relation(&self, a: u32, b: u32) -> u32 {
        let mut p = a;
        let mut q = b;
        let deep = self.depth(a);
        let mut more = self.depth(b);
        let mut how = AROUND;
        if more > deep {
            how = INSIDE;
        }
        while more > deep {
            q = self.path_up[q as usize] & 0xFFFF;
            more -= 1;
        }
        while more < deep {
            if self.path_up[p as usize] >> 16 >= THROUGH {
                how = BEFORE;
            }
            p = self.path_up[p as usize] & 0xFFFF;
            more += 1;
        }
        while p != q && p != 0 {
            let i = p as usize;
            let j = q as usize;
            if self.path_up[i] >> 16 == PART && self.path_up[j] >> 16 == PART
                && (self.path_at[i] + self.path_size[i] <= self.path_at[j] || self.path_at[j] + self.path_size[j] <= self.path_at[i]) {
                return APART;
            }
            p = self.path_up[i] & 0xFFFF;
            q = self.path_up[j] & 0xFFFF;
        }
        how
    }

    fn depth(&self, path: u32) -> u32 {
        let mut n = 0;
        let mut p = path;
        while p != 0 {
            p = self.path_up[p as usize] & 0xFFFF;
            n += 1;
        }
        n
    }

    fn has_element(&self, path: u32) -> bool {
        let mut p = path;
        while p != 0 {
            if self.path_up[p as usize] >> 16 == ELEMENT {
                return true;
            }
            p = self.path_up[p as usize] & 0xFFFF;
        }
        false
    }

    // In the `if` of an arm, what the match looks at can't be changed. That has the notes from
    // `first` on.
    pub fn check_guard(&mut self, e: Expr, first: u32) {
        if !self.is_place(e.from) {
            return;
        }
        let path = self.note_path[e.from as usize];
        for n in first..self.notes {
            let kind = self.kind_of(n);
            if kind == WRITE || kind == LEND_MUT || kind == RESERVE {
                let other = self.note_path[n as usize];
                if self.path_home[other as usize] == self.path_home[path as usize] && self.relation(path, other) != APART {
                    self.fail_at(Why::Borrowed, self.note_is[n as usize] & 0xFFFFFF);
                }
            }
        }
    }

    // ---- borrows ----

    // All the lives that something with this life can get to. They go in `reach`, and have this
    // stamp in `region_seen`. Gives how many.
    fn reach_from(&mut self, life: u32) -> u32 {
        self.region_stamp += 1;
        self.reach[0] = life;
        self.region_seen[life as usize] = self.region_stamp;
        let mut n = 1;
        let mut k = 0;
        while k < n {
            let mut f = self.region_flow[self.reach[k as usize] as usize];
            k += 1;
            while f != 0 {
                let to = self.flow_to[f as usize];
                if self.region_seen[to as usize] != self.region_stamp {
                    self.region_seen[to as usize] = self.region_stamp;
                    self.reach[n as usize] = to;
                    self.region_into[to as usize] = f;
                    n += 1;
                }
                f = self.flow_next[f as usize];
            }
        }
        n
    }

    fn check_loan(&mut self, n: u32) {
        let path = self.note_path[n as usize];
        let home = self.path_home[path as usize];
        let life = self.note_outer[n as usize] as usize;
        let last = self.region_last[life];
        let first_home = self.region_first[life];
        self.for_ever = first_home == 0;
        // Most are over before anything else is done with the variable.
        if first_home > home && !self.home_hit[home as usize] && self.home_is[home as usize] != TEMP || first_home == NONE {
            let mut quiet = true;
            for at in n + 1..last {
                let kind = self.kind_of(at);
                if !quiet {
                    break;
                }
                if kind == ENDS || kind == TEMPS_END {
                    quiet &= !self.is_gone(home, at, kind);
                } else if kind != NOTHING_YET && kind <= ACTIVATE && self.path_home[self.note_path[at as usize] as usize] == home {
                    quiet = false;
                }
            }
            if quiet {
                return;
            }
        }
        self.reach_from(life as u32);
        if !self.for_ever {
            // Where is one of those lives still going to be used? One that no variable has is only
            // used in the same expression, and not the next time round.
            let some = first_home != NONE;
            for at in if some { 2 } else { n + 1 }..if some { self.notes } else { last + 1 } {
                let kind = self.kind_of(at);
                let i = at as usize;
                if kind != NOTHING_YET && kind <= ACTIVATE {
                    let p = self.note_path[i];
                    if kind != WRITE || self.path_up[p as usize] != 0 {
                        let h = self.path_home[p as usize] as usize;
                        self.live_before(self.home_outer[h], at, n);
                        self.live_before(self.home_inner[h], at, n);
                    }
                }
                if kind == WRITE || kind == USES || kind == ACTIVATE {
                    self.live_before(self.note_outer[i], at, n);
                    self.live_before(self.note_inner[i], at, n);
                }
            }
        }
        self.walk(n, LOAN);
    }

    // If this is one of the lives in `reach`: mark all from where the way leads to this note
    // without it getting another value.
    fn live_before(&mut self, life: u32, from: u32, loan: u32) {
        if life == 0 || self.region_seen[life as usize] != self.region_stamp {
            return;
        }
        self.stamp += 1;
        let mut waits = 0;
        let mut at = from;
        loop {
            while self.note_seen[at as usize] != self.stamp {
                self.note_seen[at as usize] = self.stamp;
                self.note_live[at as usize] = loan;
                if self.kind_of(at) == LAND {
                    let mut jump = self.note_path[at as usize];
                    while jump != 0 {
                        self.wait(waits, jump);
                        waits += 1;
                        jump = self.note_inner[jump as usize];
                    }
                }
                let before = at - 1;
                let kind = self.kind_of(before);
                if before < 2 || kind == GO || kind == STOP || kind == LEAVE || self.sets(before, kind, life) {
                    break;
                }
                at = before;
            }
            if waits == 0 {
                return;
            }
            waits -= 1;
            at = self.note_wait[waits as usize];
        }
    }

    // Does what has this life get a new value here?
    fn sets(&self, at: u32, kind: u32, life: u32) -> bool {
        let i = at as usize;
        if kind == WRITE || kind == BEGINS {
            let p = self.note_path[i] as usize;
            let h = self.path_home[p] as usize;
            return self.path_up[p] == 0 && (self.home_outer[h] == life || self.home_inner[h] == life);
        }
        if kind == GIVES || kind == COPIED {
            return self.note_outer[i] == life || self.note_inner[i] == life;
        }
        if kind == LEND || kind == LEND_MUT || kind == RESERVE {
            // and what is in it, if that isn't what the variable has
            let h = self.path_home[self.note_path[i] as usize] as usize;
            return self.note_outer[i] == life || self.note_inner[i] == life && self.home_outer[h] != life && self.home_inner[h] != life;
        }
        false
    }

    // Something is borrowed by the note `loan`. Is what is done here all right, and does the
    // borrow go on after it?
    fn loan_goes_on(&mut self, loan: u32, at: u32, kind: u32) -> bool {
        if !self.for_ever && self.note_live[at as usize] != loan {
            return false;
        }
        let path = self.note_path[loan as usize];
        let home = self.path_home[path as usize];
        if kind == ENDS || kind == TEMPS_END || kind == LEAVE {
            if kind != LEAVE && !self.is_gone(home, at, kind) {
                return true;
            }
            if self.relation(path, self.home_path[home as usize]) == BEFORE {
                // only the reference is gone. The next time round that is another one
                return false;
            }
            self.fail_at(Why::TooShort, self.note_is[loan as usize] & 0xFFFFFF);
        }
        if kind == NOTHING_YET || kind > ACTIVATE {
            return true;
        }
        let other = self.note_path[at as usize];
        if self.path_home[other as usize] != home {
            return true;
        }
        let is = self.kind_of(loan);
        let reads = kind <= SEEN || kind == LEND || kind == RESERVE;
        if reads && (is == LEND || is == RESERVE) {
            return true;
        }
        if kind == ACTIVATE && self.note_outer[at as usize] == self.note_outer[loan as usize] {
            return true;
        }
        let how = self.relation(path, other);
        if how == APART {
            return true;
        }
        if kind != WRITE || how != BEFORE {
            self.fail_at(Why::Borrowed, self.note_is[at as usize] & 0xFFFFFF);
        }
        // the reference that it went through is another one now
        self.has_element(other)
    }

    // The lives in the signature are for the caller to choose, so nothing can go from one to
    // another unless the signature says that it lasts longer.
    fn check_outside(&mut self) {
        for r in 2..self.regions {
            if self.region_is[r as usize] == OUTSIDE && self.gets_out(r) {
                let count = self.reach_from(r);
                for k in 1..count {
                    let to = self.reach[k as usize];
                    let is = self.region_is[to as usize];
                    let mut good = true;
                    if is == OUTSIDE {
                        good = self.lasts_longer(r, to, 0);
                    } else if is & 0xFF == MUST_LAST {
                        good = self.lasts_longer(r, is >> 8, 0);
                    } else if is & 0xFF == MUST_LAST_AS {
                        good = self.lasts_as(r, is >> 8);
                    }
                    if !good {
                        let n = self.flow_from[self.region_into[to as usize] as usize] >> 12;
                        self.fail_at(Why::TooShort, self.note_is[if n < self.notes { n } else { self.notes - 1 } as usize] & 0xFFFFFF);
                    }
                }
            }
        }
    }

    fn gets_out(&self, r: u32) -> bool {
        let mut f = self.region_flow[r as usize] as usize;
        while f != 0 {
            if self.region_first[self.flow_to[f] as usize] == 0 {
                return true;
            }
            f = self.flow_next[f] as usize;
        }
        false
    }

    // Where a type names more than one lifetime further in, they are one here. A type parameter
    // isn't a problem: nothing but its own values can be where it is. With two names it would have
    // to be known which is where.
    fn lasts_as(&mut self, r: u32, bits: u32) -> bool {
        let named = bits & 0xFF;
        let all = named & named.wrapping_sub(1) != 0;
        for bit in 0..14 {
            if bits >> bit & 1 != 0 {
                let short = self.outside(bit);
                let good = self.lasts_longer(r, short, 0);
                if all && !good {
                    self.fail(Why::NotYet);
                }
                if good && !all {
                    return true;
                }
            }
        }
        all
    }

    fn lasts_longer(&self, long: u32, short: u32, deep: u32) -> bool {
        if long == short {
            return true;
        }
        if deep < 4 {
            for k in 0..self.knows as usize {
                if self.know_long[k] == long && self.lasts_longer(self.know_short[k], short, deep + 1) {
                    return true;
                }
            }
        }
        false
    }
}

// What `walk` looks for.
const REACH: u32 = 0;
const GONE: u32 = 1; // a place without a value is used
const ONCE: u32 = 2; // a variable gets a second value
const LOAN: u32 = 3; // something that is borrowed is changed

// What `relation` gives.
const APART: u32 = 0;
const AROUND: u32 = 1; // the second is the first, or has it in it
const INSIDE: u32 = 2; // it is in the first
const BEFORE: u32 = 3; // it is around the first, with a reference between them
