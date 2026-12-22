// A fn with type parameters is checked by itself, as rustc does, before it is made for the types
// it is used with. Each type parameter stands for a type of its own then, that can do what its
// bounds say and nothing else. What is written for that isn't kept: if there was anything to
// check, the compiler starts again, and compiles.
use super::*;
use flow::*;
use code::*;
use items::*;
use borrow::*;
use read::*;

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

const NAMED_ONES: u32 = !(DONE | ELIDED) & 0xFFFF; // the bits of lifetimes that have a name

// What std::ops has, in the word list: each trait and then its method. For + and the like there is
// Add and then AddAssign.
pub fn is_op(name: u32) -> bool {
    name >= N_ADD && name < N_OUTPUT && name - N_ADD & 1 == 0
}

// The trait that has a method with this name, or 0.
pub fn op_with(name: u32) -> u32 {
    if name > N_ADD && name < N_OUTPUT && name - N_ADD & 1 == 1 {
        return name - 1;
    }
    match name {
        N_EQ_FN => N_PARTIAL_EQ,
        N_PARTIAL_CMP => N_PARTIAL_ORD,
        N_CMP => N_ORD,
        N_CLONE_FN => N_CLONE,
        N_DEFAULT_FN => N_DEFAULT,
        N_SHOW => N_DISPLAY,
        N_SHOW_DEBUG => N_DEBUG,
        _ => 0,
    }
}

pub fn method_of(op: u32) -> u32 {
    match op {
        N_PARTIAL_EQ => N_EQ_FN,
        N_PARTIAL_ORD => N_PARTIAL_CMP,
        N_ORD => N_CMP,
        N_CLONE => N_CLONE_FN,
        N_DEFAULT => N_DEFAULT_FN,
        N_DISPLAY => N_SHOW,
        N_DEBUG => N_SHOW_DEBUG,
        _ => op + 1,
    }
}

// The traits that are there without a `use`, and that an impl can be for.
fn is_there_anyway(name: u32) -> bool {
    match name {
        N_PARTIAL_EQ | N_EQ | N_PARTIAL_ORD | N_ORD | N_CLONE | N_DEFAULT => true,
        _ => false,
    }
}

// What derive can give: its bit, and its name.
pub fn derive_bit(k: u32) -> u32 {
    match k {
        0 => 1,
        1 => 2,
        _ => k + 2,
    }
}

pub fn derive_name(k: u32) -> u32 {
    match k {
        0 => N_PARTIAL_EQ,
        1 => N_CLONE,
        2 => N_EQ,
        3 => N_PARTIAL_ORD,
        4 => N_ORD,
        5 => N_DEBUG,
        _ => N_DEFAULT,
    }
}

// `<`, `^` or `>` in the { } of a format!
fn side_of(c: u32) -> u32 {
    match c {
        60 => 1,
        94 => 2,
        62 => 3,
        _ => 0,
    }
}

pub fn has_output(op: u32) -> bool {
    op >= N_ADD && (op < N_NEG && op - N_ADD & 2 == 0 || op >= N_NEG && op <= N_INDEX)
}

// The module that `use` finds a name in, or 0.
fn module_of(name: u32) -> u32 {
    match name {
        N_OPS | N_CMP | N_MEM | N_FMT => N_STD,
        N_DEBUG | N_DISPLAY | N_WRITE | N_FORMATTER_STD | N_ERROR_STD => N_FMT,
        N_ORDERING | N_MIN_FN | N_MAX_FN => N_CMP,
        N_SWAP | N_REPLACE | N_TAKE_FN => N_MEM,
        _ => if is_op(name) { N_OPS } else { 0 },
    }
}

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
        for m in 1..self.members as usize + 1 {
            let file = self.payloads_of(m) & 15;
            if self.member_of[m] >> 12 == Member::Trait as u32 && self.member_at[m] > BY_DERIVE && file != PRELUDE {
                self.check_impl(file, self.member_at[m]);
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
        let made = self.made_from(t, n);
        self.any_part = true;
        self.check_derives(made);
        self.any_part = false;
        self.tps = 0;
    }

    // An impl with type parameters: has a type that is all it asks for what its trait wants too?
    fn check_impl(&mut self, file: u32, at: u32) {
        self.clear_params();
        self.go_to(file, at);
        self.type_params(0, 0);
        self.stand_ins();
        let name = self.impl_trait();
        if name != 0 && name != N_ITERATOR {
            let ty = self.read_type();
            for step in 0..METHODS + 1 {
                self.enter_file(file, at, 0, UNIT);
                self.bounds_of(0, step);
                self.exit();
            }
            self.has_others(ty, name);
        }
        self.tps = 0;
    }

    // Have the parts of a struct or enum the traits that it gets with derive?
    pub fn check_derives(&mut self, t: u32) {
        let at = self.at;
        for k in 0..7 {
            let name = derive_name(k);
            let m = self.trait_of(t, name);
            if m == 0 || self.member_at[m] != BY_DERIVE {
                continue;
            }
            let mut good = match name {
                N_EQ | N_PARTIAL_ORD => self.has_trait(t, N_PARTIAL_EQ),
                N_ORD => self.has_trait(t, N_EQ) && self.has_trait(t, N_PARTIAL_ORD),
                _ => true,
            };
            let shape = self.shape[t as usize];
            for m in 1..self.members as usize + 1 {
                let is = self.member_of[m];
                let of = if shape == Shape::Enum { is == t | (Member::Variant as u32) << 12 } else { is == t | (Member::Field as u32) << 12 };
                let mut n = 0;
                while of && self.derive_part(t, m, n) {
                    let ty = self.part_ty;
                    good &= self.has_trait(ty, name);
                    n += 1;
                }
            }
            if !good {
                self.fail_at(Why::Mismatch, at);
            }
        }
    }

    // Part `n` of a tuple, a struct or variant `m` of an enum: where it is and its type go to part_at and
    // part_ty. For a struct, m can also be one of its fields, and then n is 0.
    fn derive_part(&mut self, t: u32, m: usize, n: u32) -> bool {
        let i = t as usize;
        let mut at = 0;
        match self.shape[i] {
            Shape::Struct => {
                let mut f = m;
                if m == 0 {
                    if n >= self.count[i] {
                        return false;
                    }
                    f = self.field_at(t, n);
                } else if n != 0 {
                    return false;
                }
                self.part_at = self.member_at[f];
                self.part_ty = self.member_ty[f] & 0xFFF;
                self.part_name = 0;
                if m == 0 {
                    self.part_name = self.name_of_member(f as u32);
                    if self.part_name >= N_0 && self.part_name <= N_WORDS {
                        self.part_name = 0;
                    }
                }
                return true;
            }
            Shape::Tuple => {
                if n >= self.count[i] {
                    return false;
                }
                for k in 0..n {
                    at += self.size[self.tuple_part(t, k) as usize];
                }
                self.part_ty = self.tuple_part(t, n);
                self.part_name = 0;
            }
            Shape::Enum => {
                if n >= self.payloads_of(m) {
                    return false;
                }
                at = 1;
                let first = self.member_ty[m] + n;
                for k in self.member_ty[m]..first {
                    at += self.size[self.payload_ty[k as usize] as usize];
                }
                self.part_ty = self.payload_ty[first as usize];
                self.part_name = self.payload_name[first as usize];
            }
            _ => return false,
        }
        self.part_at = at;
        true
    }

    // The name that has this member.
    fn name_of_member(&self, m: u32) -> u32 {
        for n in 1..self.names + 1 {
            let mut k = self.name_member[n as usize] & 0xFFF;
            while k != 0 {
                if k == m {
                    return n;
                }
                k = self.member_link[k as usize] & 0xFFF;
            }
        }
        0
    }

    // A name as text.
    fn name_text(&mut self, name: u32) -> Expr {
        let mut text = plain(Val::Reg(self.after_fn(name, NAME)), STR);
        text.from = 1;
        text
    }

    // `__name(self)` in a derive: the name of a struct, or that of the variant it is.
    fn own_name(&mut self, ty: u32) -> Expr {
        self.expect(Tok::LParen);
        let e = self.inside();
        self.expect(Tok::RParen);

        if self.shape[ty as usize] != Shape::Enum {
            let of = if self.is_made(ty) && self.shape[ty as usize] == Shape::Struct { self.inner[ty as usize] } else { ty };
            for n in 1..self.names + 1 {
                let is = self.global_ty[n as usize];
                if is & KIND == IS_TYPE && is & ALIAS == 0 && self.global_val[n as usize] == of {
                    return self.name_text(n);
                }
            }
            return self.name_text(0);
        }
        let e = self.follow_all(e);
        let top = self.top;
        let r = self.new_reg();
        self.fetch(r, e.val);
        let place = self.new_local(1);
        let mut done = 0;
        for m in 1..self.members as usize + 1 {
            if self.member_of[m] != ty | (Member::Variant as u32) << 12 {
                continue;
            }
            let no = self.jump_if(r, self.member_at[m], false, 0);
            let name = self.name_of_member(m as u32);
            let text = self.name_text(name);
            let of = self.to_reg(text);
            self.put(of, place);
            self.top = r;
            done = self.jump_on(done);
            self.land(no);
        }
        self.land(done);
        self.top = top;
        let mut text = plain(place, STR);
        text.from = 1;
        text
    }

    // ---- format! ----

    // A fmt() in an impl of Display or Debug has a name that says which.
    pub fn fmt_name(&self, name: u32) -> u32 {
        if name == N_FMT && (self.op == N_DISPLAY || self.op == N_DEBUG) { method_of(self.op) } else { name }
    }

    // The piece of text that an argument is.
    pub fn piece(&mut self) -> Expr {
        let mut text = plain(Val::Reg(self.after_fn(self.piece_at, self.piece_file | PIECE)), STR);
        text.from = 1;
        text
    }

    // A value of one word gets a place in the frame.
    fn kept(&mut self, e: Expr, base: u32) -> Expr {
        let place = self.new_local(1);
        let r = self.to_reg(e);
        self.put(r, place);
        self.top = base;
        let mut all = plain(place, e.ty);
        all.from = e.from;
        all
    }

    // Call a method of the Formatter, with the argument that is ready.
    fn tell(&mut self, to: Expr, name: u32) -> Expr {
        let base = self.top;
        self.by_method(to, name, base, READY)
    }

    // And without one
    fn ask(&mut self, to: Expr, name: u32) -> Expr {
        self.bare = true;
        let base = self.top;
        self.by_method(to, name, base, 0)
    }

    fn say(&mut self, to: Expr, name: u32, n: u32, ty: u32) {
        self.ready = plain(Val::Const(n), ty);
        self.tell(to, name);
    }

    // `format!("a {} b", x)`, `write!(to, ..)` or `writeln!(to, ..)`, after the (. All arguments are
    // worked out first, and each value has a place in the frame with its address. Then a Formatter is
    // told of the pieces and values one by one.
    pub fn format(&mut self, name: u32) -> Expr {
        if !self.prelude {
            self.load_prelude();
        }
        let base = self.top;
        self.want = NONE;
        let mut out = plain(Val::Unit, UNIT); // the String that it goes in
        let mut to = out;
        if name != N_FORMAT {
            let e = self.inside();
            let ty = self.behind(e.ty);
            let of = if ty == self.named_type(N_FORMATTER) { ty } else if self.is_made_string(ty) && self.is_brought(N_WRITE) { ty } else {
                self.fail(Why::NotYet);
            };
            let want = self.make_type(Shape::RefMut, of, 0);
            let is = self.real(e.ty);
            let e = if self.is_ref(is) { self.receiver(e, want) } else { self.reference(e, true) };
            to = self.kept(e, base);
            if self.is_made_string(ty) {
                out = to;
            }
        }
        if name == N_FORMAT || out.ty != UNIT {
            let of = self.named_type(N_FORMATTER);
            let f = self.find_method(of, N_NEW_ONE);
            self.of_type = of;
            self.bare = true;
            let e = self.call(f, plain(Val::Unit, UNIT), self.top);
            let e = self.reference(e, true);
            to = self.kept(e, base);
        }
        let mut args = [plain(Val::Unit, UNIT); 10];
        let mut names = [0u32; 10];
        let mut n = 0;
        let mut at = 0;
        let file = self.file;
        if name != N_WRITELN || self.tok != Tok::RParen {
            if name != N_FORMAT {
                self.expect(Tok::Comma);
            }
            at = self.num;
            // rustc has to see the text
            self.expect(Tok::Str);
        }
        while self.take(Tok::Comma) {
            if self.tok == Tok::RParen {
                break;
            }
            if n == 10 {
                self.fail(Why::TooMany);
            }
            let mark = self.mark();
            if self.tok == Tok::Name {
                names[n] = self.num;
                self.advance();
                if !self.take(Tok::Assign) {
                    names[n] = 0;
                    self.reread(&mark);
                }
            }
            for k in 0..n {
                if names[k] != 0 && names[k] == names[n] || names[k] != 0 && names[n] == 0 {
                    self.fail(Why::Arguments);
                }
            }
            let e = self.inside();
            args[n] = self.shown(e, base);
            n += 1;
        }
        self.expect(Tok::RParen);
        let after = self.mark();
        if name != N_FORMAT && out.ty == UNIT {
            self.ask(to, N_BEGIN);
        }
        let mut used = 0; // a bit for each argument
        let mut count = 0; // how many {} there were
        let mut told = false; // it was said how to show something
        let mut some = false;
        let mut next = at;
        while at != 0 {
            self.choose(file);
            self.next = next;
            let c = self.string_char();
            if (c == 123 || c == 125) && text(self.next) == c {
                self.next += 1;
            } else if c == 123 || c == 125 || c == 4294967295 {
                let open = self.next;
                if some {
                    self.piece_at = at;
                    self.piece_file = file;
                    self.tell(to, N_PIECE);
                    self.piece_at = 0;
                }
                if c == 125 {
                    self.fail(Why::Expected);
                }
                if c != 123 {
                    break;
                }
                // which one it is
                let mut e = plain(Val::Unit, UNIT);
                self.choose(file);
                self.next = open;
                let mut k = self.which(&names, n);
                if k == n as u32 {
                    e = self.caught(base);
                } else if k == NONE {
                    k = count;
                    count += 1;
                }
                if k > n as u32 || k == n as u32 && e.ty == UNIT {
                    self.fail(Why::Arguments);
                }
                if k < n as u32 {
                    used |= 1 << k;
                    e = args[k as usize];
                }
                let how = self.how(to, &names, &args, n, told, base, file);
                told = how.1;
                used |= how.2;
                next = self.next;
                self.ready = e;
                self.tell(to, how.0);
                at = next;
                some = false;
                continue;
            }
            some = true;
            next = self.next;
        }
        self.choose(self.file);
        self.reread(&after);
        if used != (1u32 << n) - 1 {
            self.fail(Why::Arguments);
        }
        if name == N_WRITELN {
            self.ask(to, N_LINE);
        }
        self.top = base;
        if name == N_FORMAT {
            return self.ask(to, N_ALL_TEXT);
        }
        if out.ty == UNIT {
            return self.ask(to, N_END);
        }
        self.ready = to;
        self.tell(out, N_WRITE_OUT)
    }

    // A reference to what is shown.
    fn shown(&mut self, e: Expr, base: u32) -> Expr {
        let ty = self.real(e.ty);
        if self.shape[ty as usize] == Shape::Slice || ty == UNIT || ty == NEVER {
            self.fail(Why::NotYet);
        }
        let e = self.reference(e, false);
        self.kept(e, base)
    }

    // After a { or before a $: the number of the argument. NONE if nothing is there, and `n` if it is a
    // name that isn't among them, which is in `num` then.
    fn which(&mut self, names: &[u32], n: usize) -> u32 {
        let mut c = text(self.next);
        if is_digit(c) {
            let mut k = 0;
            while is_digit(c) {
                k = k * 10 + c - 48;
                if k > 65535 {
                    self.fail(Why::Number);
                }
                self.next += 1;
                c = text(self.next);
            }
            return if k >= n as u32 { n as u32 + 1 } else { k };
        }
        if !is_letter(c) {
            return NONE;
        }
        self.advance();
        if self.tok != Tok::Name {
            self.fail(Why::Expected);
        }
        for k in 0..n {
            if names[k] == self.num {
                return k as u32;
            }
        }
        n as u32
    }

    // The value of a variable, or a const, whose name is in the text.
    fn caught(&mut self, base: u32) -> Expr {
        let next = self.next;
        let name = self.num;
        let at = self.at;
        self.tok = Tok::Comma;
        self.want = NONE;
        let e = self.name(name, at);
        let e = self.shown(e, base);
        self.choose(self.file);
        self.next = next;
        e
    }

    // What comes after a : in a { }, and the }. The Formatter is told. Gives its method for that, whether
    // something was said, and which arguments were used for it.
    fn how(&mut self, to: Expr, names: &[u32], args: &[Expr], n: usize, told: bool, base: u32, file: u32) -> (u32, bool, u32) {
        let mut name = N_ONE;
        let mut spec = 0;
        let mut fill = 0;
        let mut wide = NONE;
        let mut most = NONE;
        let mut width = plain(Val::Unit, UNIT);
        let mut used = 0;
        let mut c = text(self.next);
        if c == 58 {
            self.next += 1;
            let mut side = side_of(text(self.next + 1));
            c = text(self.next);
            if side != 0 {
                if c == 92 || c == 34 || c == 123 || c == 125 || c < 32 || c > 126 {
                    self.fail(Why::NotYet);
                }
                fill = c;
                self.next += 2;
            } else {
                side = side_of(c);
                if side != 0 {
                    self.next += 1;
                }
            }
            spec = side;
            if text(self.next) == 43 {
                spec += 4;
                self.next += 1;
            }
            if text(self.next) == 35 {
                spec += 8;
                self.next += 1;
            }
            if text(self.next) == 48 && text(self.next + 1) != 36 {
                spec += 16;
                self.next += 1;
            }
            // the width: a number, or an argument with a $ after it
            let mut end = self.next;
            while is_letter(text(end)) || is_digit(text(end)) {
                end += 1;
            }
            if end != self.next && text(end) == 36 {
                let k = self.which(names, n);
                if k > n as u32 {
                    self.fail(Why::Arguments);
                }
                if k == n as u32 {
                    width = self.caught(base);
                } else {
                    width = args[k as usize];
                    used = 1 << k;
                }
                self.next = end + 1;
            } else if is_digit(text(self.next)) {
                wide = self.few();
            }
            if text(self.next) == 46 {
                self.next += 1;
                if !is_digit(text(self.next)) {
                    self.fail(Why::NotYet);
                }
                most = self.few();
            }
            c = text(self.next);
            self.next += 1;
            name = match c {
                63 => N_ONE_DEBUG,
                120 => N_HEX,
                88 => N_UPPER_HEX,
                98 => N_BINARY,
                111 => N_OCTAL,
                _ => {
                    self.next -= 1;
                    N_ONE
                }
            };
            if name == N_ONE_DEBUG && spec & 8 != 0 {
                self.fail(Why::NotYet);
            }
        }
        if text(self.next) != 125 {
            self.fail(Why::NotYet);
        }
        self.next += 1;
        let next = self.next;
        let says = spec != 0 || wide != NONE || most != NONE || width.ty != UNIT;
        if says || told {
            self.say(to, N_SPEC, spec, U32);
        }
        if fill != 0 {
            self.say(to, N_FILL, fill, CHAR);
        }
        if wide != NONE {
            self.say(to, N_WIDE, wide, USIZE);
        }
        if width.ty != UNIT {
            let e = self.follow_all(width);
            self.check_value(e, USIZE);
            self.ready = self.kept(e, base);
            self.tell(to, N_WIDE);
        }
        if most != NONE {
            self.say(to, N_MOST_OF, most, USIZE);
        }
        self.choose(file);
        self.next = next;
        (name, says, used)
    }

    // A small number in the text.
    fn few(&mut self) -> u32 {
        let mut n = 0;
        while is_digit(text(self.next)) {
            n = n * 10 + text(self.next) - 48;
            if n > 65535 {
                self.fail(Why::Number);
            }
            self.next += 1;
        }
        n
    }

    // The words of the prelude that a derive is written with. Self is the type.
    //   __tag(x)           the number of the variant, the value of a number, or else 0
    //   __each { }         this for each part. Of an enum, only for the variant that self is
    //   __build(x)         a new one where each part is x, and of an enum the variant that self is
    //   x.__part           the part that it is about
    //   __default()        a new one of the type that the part has
    pub fn derive_word(&mut self, name: u32) -> Expr {
        let ty = self.real(self.this);
        let is_enum = self.shape[ty as usize] == Shape::Enum;
        let plain_word = self.shape[ty as usize] == Shape::Word;
        if name == N_NAME_OF {
            return self.own_name(ty);
        }
        if name == N_FIELD {
            self.skip_round();
            return self.name_text(self.part_name);
        }
        if name == N_TAG {
            self.expect(Tok::LParen);
            let e = self.inside();
            self.expect(Tok::RParen);
            let e = self.follow_all(e);
            if plain_word {
                return e;
            }
            if !is_enum {
                return plain(Val::Const(0), U32);
            }
            let r = self.new_reg();
            self.fetch(r, e.val);
            let mut tag = plain(Val::Reg(r), ty);
            if self.bound[ty as usize] != 0 && !self.is_made(ty) {
                tag = self.number_of(tag, ty);
            }
            return plain(tag.val, ISIZE);
        }
        if name == N_PART_DEFAULT {
            self.expect(Tok::LParen);
            self.expect(Tok::RParen);
            let of = self.real(self.part_ty);
            let f = self.find_method(of, N_DEFAULT_FN);
            self.of_type = of;
            self.bare = true;
            return self.call(f, plain(Val::Unit, UNIT), self.top);
        }
        let builds = name == N_BUILD;
        if builds && plain_word {
            self.skip_round();
            return plain(Val::Const(0), ty);
        }
        let mut place = Val::Unit;
        let mut whole = 0;
        if builds {
            whole = self.new_whole();
            place = self.new_place(ty);
            self.expect(Tok::LParen);
        }
        let text = self.mark();
        let mut read = false;
        let mut done = 0;
        for m in 0..if is_enum { self.members as usize + 1 } else { 1 } {
            if is_enum && self.member_of[m] != ty | (Member::Variant as u32) << 12 || is_enum && !builds && self.payloads_of(m) == 0 {
                continue;
            }
            self.top = text.top;
            let mut no = 0;
            if is_enum {
                let r = self.new_reg();
                self.fetch(r, Val::At(THIS, 0));
                no = self.jump_if(r, self.member_at[m], false, 0);
            }
            let mut n = 0;
            let mut end = if is_enum { 1 } else { 0 };
            while self.derive_part(ty, m, n) {
                self.top = text.top;
                self.reread(&text);
                read = true;
                if builds {
                    let of = self.part_ty;
                    end = self.part_at + self.size[of as usize];
                    self.value_to(offset(place, self.part_at), of, whole, false);
                } else {
                    let e = self.block();
                    self.check(e.ty, UNIT);
                }
                n += 1;
            }
            if builds {
                self.zeros(place, ty, end);
                if is_enum {
                    self.number(2, self.member_at[m]);
                    self.put(2, place);
                    done = self.jump_on(done);
                }
            }
            self.land(no);
        }
        self.land(done);
        self.top = text.top;
        if !read {
            // there are no parts
            self.reread(&text);
            let mut depth = 1u32;
            if !builds {
                self.advance();
            }
            while depth != 0 {
                match self.tok {
                    Tok::LParen | Tok::LBrace | Tok::LBracket => depth += 1,
                    Tok::RParen | Tok::RBrace | Tok::RBracket => depth -= 1,
                    _ => {}
                }
                if depth != 0 || !builds {
                    self.advance();
                }
            }
        }
        if !builds {
            return plain(Val::Unit, UNIT);
        }
        self.expect(Tok::RParen);
        self.made(place, ty, whole)
    }

    // ---- == and < for what isn't a word ----

    // Is there a method for == (or for < and the like) of this type?
    pub fn has_method_for(&mut self, ty: u32, equal: bool) -> bool {
        let i = ty as usize;
        let of = if equal { N_PARTIAL_EQ } else { N_PARTIAL_ORD };
        let has = match self.shape[i] {
            Shape::Word => return ty == STR && !equal,
            Shape::Struct | Shape::Enum | Shape::Tuple | Shape::Array | Shape::Slice => !self.is_opaque(ty) && !(equal && self.can_compare[i]),
            _ => false,
        };
        if has && !self.has_trait(ty, of) {
            self.fail(Why::Mismatch);
        }
        has
    }

    // The left side was read, and it was behind `deep` references.
    pub fn compare_parts(&mut self, op: Tok, left: Expr, deep: u32, base: u32, least: u32) -> Expr {
        let mut ty = self.real(left.ty);
        let equal = op == Tok::Same || op == Tok::NotSame;
        if !self.prelude {
            self.load_prelude();
        }
        if self.is_array(ty) || self.is_from(ty, N_VEC) {
            let inner = if self.is_array(ty) { self.inner[ty as usize] } else { self.arg_of(ty, 0) };
            ty = self.make_type(Shape::Slice, inner, 0);
        }
        self.want = NONE;
        let f = self.find_method(ty, if equal { N_EQ_FN } else { N_RANK });
        self.compares = deep + 1;
        self.rank = match op {
            Tok::Less => 1,
            Tok::LessSame => 3,
            Tok::More => 4,
            Tok::MoreSame => 6,
            _ => 0,
        };
        self.operand = least;
        self.of_type = ty;
        let e = self.call(f, left, base);
        if op == Tok::NotSame { self.not(e, NONE) } else { e }
    }

    // What a sequence is: 1 for a Vec, 2 for an array, 3 for a slice.
    fn row_kind(&self, ty: u32) -> u32 {
        if self.is_from(ty, N_VEC) {
            1
        } else if self.is_array(ty) {
            2
        } else if self.shape[ty as usize] == Shape::Slice {
            3
        } else {
            0
        }
    }

    // The right side of a comparison, as an argument. Rust has == for some types that are not the same,
    // like a Vec and a slice, but not all of them.
    pub fn right_side(&mut self, e: Expr, deep: u32, left: u32, same: bool) -> Expr {
        let left = self.real(left);
        let mut e = e;
        let mut far = 0;
        while self.is_ref(self.real(e.ty)) {
            e = self.follow(e);
            far += 1;
        }
        e.ty = self.real(e.ty);
        let a = self.row_kind(left);
        let b = self.row_kind(e.ty);
        let mut good = deep == far;
        if a != b && !same {
            good |= if a == 3 { deep == far + 1 } else { deep + 1 == far };
        }
        if !good || a != b && (same || a == 0 || b == 0 || a == 2 && b == 1) || a == 2 && b == 2 && self.count[left as usize] != self.count[e.ty as usize] {
            if self.shape[e.ty as usize] == Shape::Open {
                self.fail(Why::NoType);
            }
            self.fail(Why::Mismatch);
        }
        if e.ty == STR { e } else { self.reference(e, false) }
    }

    // == where the left side is a &str or a String.
    pub fn compare_text(&mut self, op: Tok, left: Expr, deep: u32, base: u32, least: u32) -> Expr {
        let mut left = left;
        let own = left.ty != STR;
        if own {
            self.bare = true;
            left = self.method(left, N_AS_STR, base);
        }
        left = self.park(left);
        let writes = self.var_writes;
        self.wants(STR);
        let mut right = self.binary(least);
        if self.var_writes != writes && left.can_set {
            self.fail(Why::NotYet);
        }
        let mut far = 0;
        while self.is_ref(self.real(right.ty)) {
            right = self.follow(right);
            far += 1;
        }
        right.ty = self.real(right.ty);
        let other = self.is_made_string(right.ty);
        if other {
            self.bare = true;
            let top = self.top;
            right = self.method(right, N_AS_STR, top);
        }
        if deep != far && (own == other || if own { deep != far + 1 } else { deep + 1 != far }) {
            self.fail(Why::Mismatch);
        }
        self.compare(op, left, right, base)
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

    // ---- std ----

    // `use std::a::{b, c}`, from the b on, or what is in the { }. `module` is the a.
    pub fn use_std(&mut self, module: u32) {
        if self.take(Tok::LBrace) {
            while !self.take(Tok::RBrace) {
                self.use_std(module);
                if !self.take(Tok::Comma) {
                    self.expect(Tok::RBrace);
                    break;
                }
            }
            return;
        }
        if self.tok != Tok::Name {
            self.fail(Why::NotYet);
        }
        let mut name = self.num;
        self.advance();
        if name == N_SELF && module != N_STD {
            name = module;
        } else {
            if self.take(Tok::PathSep) {
                if module_of(name) != N_STD || module != N_STD {
                    self.fail(Why::NotYet);
                }
                self.use_std(name);
                return;
            }
            if module == N_CMP && (name == N_PARTIAL_EQ || name == N_EQ || name == N_PARTIAL_ORD || name == N_ORD) {
                // these are there anyway
                return;
            }
            if module_of(name) != module {
                self.fail(Why::NotYet);
            }
        }
        if self.tok == Tok::As {
            self.fail(Why::NotYet);
        }
        let i = (name - N_DEBUG) as usize;
        if self.brought[i] >> self.file & 1 != 0 {
            self.fail(Why::Twice);
        }
        self.brought[i] |= 1 << self.file;
    }

    // Does this name mean the one of std here?
    fn is_brought(&self, name: u32) -> bool {
        if self.file == PRELUDE {
            return true;
        }
        if name < N_DEBUG || name >= N_0 {
            return false;
        }
        let files = self.brought[(name - N_DEBUG) as usize];
        files >> self.file & 1 != 0 || files & 1 != 0 && self.sees & 1 != 0 && self.global_ty[name as usize] & KIND == NOTHING
    }

    // After a name: if it is one of std, or the first of a path to one, what the prelude has it as.
    pub fn of_std(&mut self, name: u32) -> u32 {
        if self.file == PRELUDE || name < N_STD || name >= N_0 {
            return name;
        }
        let mut name = name;
        let brought = self.is_brought(name);
        if name <= N_FMT {
            if self.tok != Tok::PathSep || !brought && (name != N_STD || self.find_module(name) != 0) {
                return name;
            }
            while name >= N_STD && name <= N_FMT {
                self.expect(Tok::PathSep);
                let next = self.expect_name();
                if name == N_FMT && next == N_RESULT {
                    return N_FMT_RESULT;
                }
                if module_of(next) != name {
                    self.fail(Why::NotYet);
                }
                name = next;
            }
        } else if !brought {
            return name;
        }
        if name >= N_ORDERING && name <= N_ERROR_STD {
            return name - N_ORDERING + N_ORDER;
        }
        name
    }

    // The name of a trait, or a path to one of std. Those have to be brought in.
    fn trait_name(&mut self) -> u32 {
        let name = self.expect_name();
        let is = self.of_std(name);
        if is == name && (is == N_DEBUG || is == N_DISPLAY || is_op(is)) && !self.is_trait(is) && !self.is_brought(is) {
            self.fail(Why::Unknown);
        }
        is
    }

    // In an impl: is it for a trait? That gives its name, and goes on to what the impl is for. A
    // type can have the name of a trait that wasn't brought in.
    pub fn impl_trait(&mut self) -> u32 {
        if self.tok != Tok::Name {
            return 0;
        }
        let mark = self.mark();
        let word = self.num;
        self.advance();
        let name = self.of_std(word);
        let known = self.is_trait(name) || name == N_ITERATOR || is_there_anyway(name) || (is_op(name) || name == N_DEBUG || name == N_DISPLAY) && (name != word || self.is_brought(name));
        if !known {
            self.reread(&mark);
            return 0;
        }
        self.bound_at = self.at;
        if name != N_ITERATOR && !self.is_trait(name) {
            self.skip_angles();
        }
        self.expect(Tok::For);
        name
    }

    // An impl of a trait of std starts. Gives the type that its fn takes besides self.
    pub fn start_std(&mut self, ty: u32, name: u32, at: u32) -> u32 {
        if !self.prelude && !is_op(name) {
            // Ordering is there
            self.load_prelude();
        }
        if self.global_ty[name as usize] & KIND != NOTHING || self.shape[ty as usize] != Shape::Struct && self.shape[ty as usize] != Shape::Enum && self.shape[ty as usize] != Shape::Template
            || self.is_made(ty) {
            self.fail(Why::NotYet);
        }
        if name == N_INDEX_MUT && self.find_member(ty, N_INDEX, Member::Trait) == 0 {
            self.fail(Why::Order);
        }
        if self.impl_at != 0 {
            return ty;
        }
        self.rhs(ty, name, at)
    }

    // `<T>` after the name of such a trait: its T, or else Self.
    fn rhs(&mut self, ty: u32, name: u32, at: u32) -> u32 {
        let mark = self.mark();
        let file = self.file;
        self.go_to(file, at);
        let mut rhs = ty;
        if self.take(Tok::Less) {
            if name == N_NEG || name == N_NOT {
                self.fail(Why::Arguments);
            }
            rhs = self.read_type();
            self.close_angle();
            if !is_op(name) && rhs != ty {
                self.fail(Why::NotYet);
            }
        } else if name == N_INDEX || name == N_INDEX_MUT {
            self.fail(Why::Arguments);
        }
        self.reread(&mark);
        rhs
    }

    // The same for a fn of an impl with type parameters, which are known from `base` on.
    pub fn other_side(&mut self, f: usize, base: u32, this: u32) -> u32 {
        self.enter(f, self.fn_first[f], base, this);
        self.skip_angles();
        let name = self.impl_trait();
        let rhs = self.rhs(this, name, self.bound_at);
        self.exit();
        rhs
    }

    // The trait of std that this fn of a type is for, or 0.
    pub fn op_of(&self, f: usize, this: u32) -> u32 {
        let op = op_with(self.fn_name[f] & 0xFFF);
        if op == 0 || self.fn_name[f] >> 12 == PRELUDE || self.fn_first[f] == 0 || this == UNIT || this == NEVER || !self.has_op(this, op) {
            return 0;
        }
        op
    }

    // Is this fn what the trait of std says?
    pub fn is_like_std(&mut self, f: u32, this: u32, op: u32, rhs: u32) -> bool {
        let i = f as usize;
        let first = self.fn_first[i] as usize;
        if !is_op(op) {
            let mut gives = match op {
                N_PARTIAL_EQ => BOOL,
                N_PARTIAL_ORD | N_ORD => self.named_type(N_ORDER),
                N_DISPLAY | N_DEBUG => self.named_type(N_FMT_RESULT),
                _ => this,
            };
            if op == N_PARTIAL_ORD {
                self.give_type(gives);
                gives = self.made_from(self.global_val[N_OPTION as usize], 1);
            }
            let takes = match op {
                N_DEFAULT => 0,
                N_CLONE => 1,
                _ => 2,
            };
            let own = self.make_type(Shape::Ref, this, 0);
            let mut good = self.takes(i) == takes && self.has_self(i) == (takes != 0) && self.fits_in(self.fn_result[i], gives);
            for k in 0..takes as usize {
                let mut is = own;
                if k == 1 && (op == N_DISPLAY || op == N_DEBUG) {
                    is = self.named_type(N_FORMATTER);
                    is = self.make_type(Shape::RefMut, is, 0);
                }
                good = good && self.real(self.param_ty[first + k]) == is;
                if good && self.param_life[first + k] >> HALF & NAMED_ONES != 0 {
                    self.fail(Why::NotYet);
                }
            }
            return good;
        }
        let sets = op < N_NEG && (op - N_ADD) & 2 != 0;
        let one = op == N_NEG || op == N_NOT;
        let mut own = this;
        if sets || op == N_INDEX || op == N_INDEX_MUT {
            own = self.make_type(if op == N_INDEX { Shape::Ref } else { Shape::RefMut }, this, 0);
        }
        let mut gives = UNIT;
        if !sets {
            let of = if op == N_INDEX_MUT { N_INDEX } else { op };
            gives = self.type_in(this, of, of + 1);
            if gives == NONE {
                // it has to be before the fn
                self.fail(Why::Order);
            }
            if of == N_INDEX {
                gives = self.make_type(if op == N_INDEX { Shape::Ref } else { Shape::RefMut }, gives, 0);
            }
        }
        if !self.has_self(i) || self.takes(i) != if one { 1 } else { 2 } || self.real(self.param_ty[first]) != own {
            return false;
        }
        let takes = if one { rhs } else { self.param_ty[first + 1] };
        if !self.fits_in(takes, rhs) || !self.fits_in(self.fn_result[i], gives) {
            return false;
        }
        // with lifetimes of its own it could be another fn than the trait has
        if self.param_life[first] >> HALF & NAMED_ONES != 0 || op >= N_INDEX && self.fn_life[i] >> HALF & NAMED_ONES != 0 {
            self.fail(Why::NotYet);
        }
        true
    }

    // Does this type have its own way to do what this trait of std is for?
    pub fn has_op(&self, ty: u32, op: u32) -> bool {
        let ty = self.real(ty);
        let shape = self.shape[ty as usize];
        (shape == Shape::Struct || shape == Shape::Enum) && !self.is_trait(op) && self.says(ty, op)
    }

    // The method for an operator, or 0 if it is the usual one.
    pub fn own_op(&mut self, left: Expr, op: Tok, sets: bool) -> u32 {
        let name = N_ADD + (op as u32 - Tok::Plus as u32) * 4 + if sets { 2 } else { 0 };
        if self.has_op(left.ty, name) {
            return name + 1;
        }
        if op == Tok::Plus && self.is_made_string(self.real(left.ty)) {
            return if sets { N_ADD_ASSIGN_STR } else { N_ADD_STR };
        }
        0
    }

    // `left` and what comes next, up to what binds less than `least`, given to a method.
    pub fn by_method(&mut self, left: Expr, name: u32, base: u32, least: u32) -> Expr {
        let ty = self.behind(left.ty);
        self.operand = least;
        self.want = NONE;
        let f = self.find_method(ty, name);
        self.of_type = ty;
        self.call(f, left, base)
    }

    // After the [ of a place with an index of its own kind: is that place changed? It is if an = or the
    // like comes after it, or a `&mut` was before it. A method can do it too, but that isn't seen.
    pub fn changed_after(&mut self, before: bool) -> bool {
        let mark = self.mark();
        let mut depth = 1u32;
        loop {
            match self.tok {
                Tok::LBracket | Tok::LParen | Tok::LBrace => depth += 1,
                Tok::RBracket | Tok::RParen | Tok::RBrace => depth -= 1,
                Tok::End => depth = 0,
                _ => {}
            }
            self.advance();
            if depth == 0 {
                while self.take(Tok::Dot) {
                    self.advance();
                }
                if self.tok != Tok::LBracket {
                    break;
                }
            }
        }
        let is = set_operator(self.tok) != Tok::End || before && self.tok != Tok::LParen;
        self.reread(&mark);
        is
    }

    // `T::Output` or `Self::Output`.
    pub fn output_of(&mut self, ty: u32, of_param: bool) -> u32 {
        self.life_outer = self.life_inner;
        if ty == NEVER {
            return NEVER;
        }
        let mut is = NONE;
        let mut op = N_ADD;
        while op <= N_INDEX {
            let one = if self.is_number(ty) && op <= N_NOT { ty } else { self.type_in(ty, op, op + 1) };
            if one != NONE {
                if op == self.op && !of_param {
                    is = one;
                    break;
                }
                if is != NONE && (is != one || self.is_opaque(ty)) {
                    self.fail(Why::NotYet);
                }
                is = one;
            }
            op += 2;
        }
        // outside its impl it has to be said which trait is meant, unless a bound does
        if is == NONE || !of_param && op > N_INDEX {
            self.fail(Why::Type);
        }
        if self.has_ref[is as usize] {
            self.fail(Why::NotYet);
        }
        is
    }

    // `<Rhs, Output = X>` in a bound: what is noted for it is the X, as the type `name`.
    fn op_types(&mut self, t: u32, name: u32) {
        let is = self.op_bound(t);
        let mut gives = is.1;
        if !has_output(name) {
            return;
        }
        let m = self.find_member(t, name, Member::Type) as usize;
        if m != 0 {
            self.fail(Why::NotYet);
        }
        if gives == NONE {
            gives = self.opaque(Shape::Struct, 0);
        }
        self.add_member(t, name, Member::Type, gives);
    }

    // Reads that, and gives both types. The first is `t` if it isn't there, and the second NONE.
    fn op_bound(&mut self, t: u32) -> (u32, u32) {
        let mut rhs = t;
        let mut gives = NONE;
        if self.take(Tok::Less) {
            loop {
                if self.take_name(N_OUTPUT) {
                    self.expect(Tok::Assign);
                    gives = self.read_type();
                } else {
                    rhs = self.read_type();
                }
                if !self.take(Tok::Comma) {
                    break;
                }
            }
            self.close_angle();
        }
        (self.real(rhs), if gives == NONE { NONE } else { self.real(gives) })
    }

    // The method that a type with this bound has.
    fn op_fn(&mut self, t: u32, name: u32) {
        let mark = self.mark();
        let is = self.op_bound(t);
        self.reread(&mark);
        let first = self.params;
        let sets = name < N_NEG && (name - N_ADD) & 2 != 0;
        let own = if sets { self.make_type(Shape::RefMut, t, 0) } else { t };
        self.add_param(own);
        self.param_life[first as usize] = 0;
        if name < N_NEG {
            self.add_param(is.0);
            self.param_life[first as usize + 1] = 0;
        }
        let gives = if sets { UNIT } else { self.type_in(t, name, 0) };
        let g = self.bare_fn(name + 1, first, gives);
        self.fn_params[g] = WITH_SELF | if name < N_NEG { 2 } else { 1 };
        self.fn_life[g] = 0;
        self.is_pub = true;
        let m = self.add_member(t, name + 1, Member::Method, g as u32) as usize;
        self.member_link[m] |= self.home();
    }

    // Does this type have it, with these types?
    fn op_holds(&mut self, t: u32, name: u32) -> bool {
        let mark = self.mark();
        let is = self.op_bound(t);
        self.reread(&mark);
        let t = self.real(t);
        let open = self.shape[t as usize] == Shape::Open;
        if open && !self.is_number(t) {
            self.fail(Why::NoType);
        }
        let sets = name < N_NEG && (name - N_ADD) & 2 != 0;
        if self.is_number(t) || t == BOOL {
            let bits = name >= N_ADD + 20 && name < N_ADD + 32 || name == N_NOT;
            if open && name == N_NEG {
                self.note_open(t, SIGNED);
            }
            let signed = open || self.kind(t) & 1 == 0;
            return (t != BOOL || bits) && (name != N_NEG || signed) && self.fits_in(is.0, t) && (is.1 == NONE || self.fits_in(is.1, t));
        }
        if !self.has_op(t, name) {
            return false;
        }
        if has_output(name) && is.1 != NONE {
            let gives = self.type_in(t, name, name + 1);
            if !self.fits_in(gives, is.1) {
                return false;
            }
        }
        if name >= N_NEG {
            return true;
        }
        // what it takes besides self
        let f = self.find_method(t, name + 1) as usize;
        if self.fn_at[f] == TEMPLATE {
            let back = self.back;
            let base = self.tps;
            self.enter(f, self.fn_first[f], base, UNIT);
            self.type_params(0, 0);
            self.impl_self(t);
            self.exit();
            let rhs = self.other_side(f, base, t);
            self.tps = base;
            self.back = back;
            return self.fits_in(rhs, is.0);
        }
        let takes = self.param_ty[self.fn_first[f] as usize + 1];
        self.fits_in(takes, is.0)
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
        if !self.is_trait(name) {
            // those of std
            self.lacks |= !match name {
                N_EQ | N_PARTIAL_ORD => self.has_trait(t, N_PARTIAL_EQ),
                N_ORD => self.has_trait(t, N_EQ) && self.has_trait(t, N_PARTIAL_ORD),
                _ => true,
            };
            return;
        }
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

    pub fn is_opaque(&self, ty: u32) -> bool {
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
            let name = self.trait_name();
            if self.is_trait(name) && step != HOLDS && (!item || step >= ITEMS_ABLE && self.is_opaque(t)) {
                self.has_step(t, name, if item && step == ITEMS_ABLE { ABLE } else { step });
            } else if step == HOLDS {
                if is_op(name) {
                    if !self.op_holds(t, name) {
                        self.lacks = true;
                    }
                } else if !self.has_trait(t, name) {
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
            N_DEBUG | N_DISPLAY => if self.says(t, name) == false {
                self.add_member(t, name, Member::Trait, 0);
            },
            N_DEFAULT => if self.says(t, name) == false {
                self.add_member(t, name, Member::Trait, 0);
            },
            N_ADD..=N_NOT => if self.says(t, name) == false {
                self.add_member(t, name, Member::Trait, 0);
            },
            N_ITERATOR | N_INTO_ITERATOR | N_DOUBLE_ENDED | N_EXACT_SIZE | N_FN | N_FN_MUT | N_FN_ONCE | N_SEND | N_SYNC | N_SIZED => {}
            _ => self.fail(Why::NotYet),
        }
    }

    fn items_of(&mut self, t: u32, name: u32) {
        let into = name == N_INTO_ITERATOR;
        if is_op(name) && !self.is_trait(name) {
            self.op_types(t, name);
            return;
        }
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
        } else if is_op(name) {
            self.op_fn(t, name);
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
            return self.says(ty, name) && self.impl_holds(ty, name);
        }
        if self.any_part && self.is_opaque(ty) {
            return true;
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
                    Shape::Struct | Shape::Enum => if self.trait_of(ty, name) != 0 { self.impl_holds(ty, name) } else { self.own_method(ty, N_CLONE_FN) != 0 && self.parts_have(ty, name) && self.is_of_prelude(ty) },
                    _ => false,
                };
            }
            N_DEFAULT => return match shape {
                Shape::Word => true,
                Shape::Tuple => self.parts_have(ty, name),
                Shape::Open => {
                    self.fail(Why::NoType);
                }
                _ => self.is_made_string(ty) || self.is_from(ty, N_VEC) || self.is_from(ty, N_OPTION) || self.says(ty, name) && self.impl_holds(ty, name),
            },
            N_PARTIAL_EQ | N_EQ | N_PARTIAL_ORD | N_ORD => {}
            N_DEBUG => if self.is_opaque(ty) {
                return self.says(ty, name);
            },
            N_DISPLAY => {
                if self.is_ref(ty) {
                    return self.has_trait(self.inner[i], name);
                }
                if self.is_from(ty, N_BOX) {
                    return self.has_trait(self.arg_of(ty, 0), name);
                }
                if self.is_opaque(ty) || self.says(ty, name) {
                    return self.says(ty, name) && self.impl_holds(ty, name);
                }
                let m = if shape == Shape::Struct { self.own_method(ty, N_SHOW) } else { 0 };
                return shape == Shape::Open || shape == Shape::Word && ty != UNIT || m != 0 && self.payloads_of(m as usize) & 15 == PRELUDE;
            }
            N_DOUBLE_ENDED | N_EXACT_SIZE => {
                if !self.iterates(ty) {
                    return false;
                }
                let next = self.find_member(self.global_val[N_ANY_TYPE as usize], N_NEXT, Member::Method) as usize;
                let f = self.member_at[next] + if name == N_EXACT_SIZE { LEN } else { NEXT_BACK };
                return self.has_method(ty, self.fn_name[f as usize] & 0xFFF) != 0;
            }
            // these are looked at where they say what another type parameter is
            N_ITERATOR | N_INTO_ITERATOR | N_FROM_ITERATOR | N_FN | N_FN_MUT | N_FN_ONCE | N_SEND | N_SYNC | N_SIZED => return true,
            // a char, a &str or a &String
            N_PATTERN => {
                if ty == CHAR || ty == STR {
                    return true;
                }
                if shape != Shape::Ref {
                    return false;
                }
                let inner = self.real(self.inner[i]);
                return inner == STR || self.is_made_string(inner);
            }
            // a..b, a..=b or a.., of usize
            N_ENDS => {
                if !self.is_from(ty, N_RANGE) && !self.is_from(ty, N_RANGE_SAME) && !self.is_from(ty, N_RANGE_FROM) {
                    return false;
                }
                let of = self.arg_of(ty, 0);
                return self.fits(of, USIZE);
            }
            N_PARSED => {
                if self.is_ref(ty) {
                    // {:x} of a &u32
                    return self.has_trait(self.inner[i], name);
                }
                if shape == Shape::Open || self.is_number(ty) {
                    return true;
                }
                self.fail(Why::NotYet);
            }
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
                if known { self.parts_have(ty, name) } else { self.says(ty, name) && self.impl_holds(ty, name) }
            }
            _ => self.parts_have(ty, name),
        }
    }

    // Was it derived, or is there an impl?
    fn says(&self, ty: u32, name: u32) -> bool {
        self.find_member(ty, name, Member::Trait) != 0 || self.is_made(ty) && self.find_member(self.inner[ty as usize], name, Member::Trait) != 0
    }

    // The entry for that, or 0.
    fn trait_of(&self, ty: u32, name: u32) -> usize {
        let m = self.find_member(ty, name, Member::Trait);
        if m == 0 && self.is_made(ty) {
            return self.find_member(self.inner[ty as usize], name, Member::Trait) as usize;
        }
        m as usize
    }

    fn is_of_prelude(&self, ty: u32) -> bool {
        self.is_made(ty) && self.inner[self.inner[ty as usize] as usize] == PRELUDE || self.is_made_string(ty)
    }

    // A type that was made from one with type parameters has a trait. Is what it was made with all that
    // the impl asks for? With derive, that is the same trait.
    fn impl_holds(&mut self, ty: u32, name: u32) -> bool {
        if !self.is_made(ty) || self.find_member(ty, name, Member::Trait) != 0 {
            return true;
        }
        let m = self.trait_of(ty, name);
        let at = self.member_at[m];
        if at == BY_DERIVE {
            return self.parts_have(ty, name);
        }
        let file = self.payloads_of(m) & 15;
        let back = self.back;
        let base = self.tps;
        let read = self.reading();
        let lacks = self.lacks;
        self.enter_file(file, at, base, UNIT);
        self.type_params(0, 0);
        self.impl_self(ty);
        self.exit();
        self.lacks = false;
        self.enter_file(file, at, base, ty);
        self.bounds_of(base, HOLDS);
        self.exit();
        let holds = !self.lacks;
        self.lacks = lacks;
        self.tps = base;
        self.back = back;
        self.read_on(&read);
        holds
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
