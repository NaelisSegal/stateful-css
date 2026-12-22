// Patterns: what they name, the jumps for when they don't match, and whether the arms of a match
// take everything there is.
use super::*;
use code::*;

// What a pattern takes, kept for that last question. `is` is the number of a variant, 0 for a
// struct or tuple, or one of the four below. A pattern for each part is in `pats` from `first`
// on. With a `count` of 0, the parts can be anything. `of` is the variant's member.
pub const ANY: u32 = 0xFFFFFFFF;
const SOME: u32 = 0xFFFFFFFE; // a string: never all of them
const EITHER: u32 = 0xFFFFFFFD; // one of two other patterns
const NUMBERS: u32 = 0xFFFFFFFC; // the numbers from `first` up to `count`. With a sign, 0 is the least

pub fn pat(is: u32, first: u32, count: u32, of: usize) -> Pat {
    Pat { is, first, count, of: of as u32 }
}

impl Compiler {
    // Is the token `_`?
    pub fn is_any(&self) -> bool {
        self.is(N_ANY)
    }

    fn new_pats(&mut self, n: u32) -> u32 {
        let first = self.pats_used;
        if first + n > PATS as u32 {
            self.fail(Why::TooMany);
        }
        for k in first..first + n {
            self.pats[k as usize] = pat(ANY, 0, 0, 0);
        }
        self.pats_used += n;
        first
    }

    // ---- what is matched ----

    // Read what a match is about.
    pub fn subject(&mut self) -> Subject {
        let e = self.before_brace();
        self.matched(e)
    }

    pub fn matched(&mut self, e: Expr) -> Subject {
        let mut e = e;
        e.ty = self.open_value(e);
        let ty = self.real(e.ty);
        e.ty = ty;
        self.used(ty);
        if self.one[ty as usize] {
            let r = self.any_reg(e);
            if let Val::Var(_) = e.val {
            } else {
                let from = e.from;
                e = plain(Val::Reg(r), ty);
                e.from = from;
            }
            return Subject { e, whole: e, r, by_ref: false, whole_ref: false };
        }
        if ty == UNIT || ty == NEVER {
            self.fail(Why::NotYet);
        }
        let mut s = Subject { e, whole: e, r: 0, by_ref: false, whole_ref: false };
        self.first_word(&mut s);
        s
    }

    // Get the first word into the next register, if patterns look at that.
    fn first_word(&mut self, s: &mut Subject) {
        let ty = s.e.ty as usize;
        if s.r == 0 && (self.one[ty] || self.shape[ty] == Shape::Enum) {
            s.r = match s.e.val {
                Val::Var(r) => r,
                Val::Reg(r) => r,
                _ => {
                    let r = self.new_reg();
                    self.fetch(r, s.e.val);
                    r
                }
            };
        }
    }

    // A pattern that isn't a reference goes on to what a reference points to. Names in it are
    // references then.
    pub fn look_through(&mut self, s: &mut Subject) {
        while self.is_ref(s.e.ty) {
            let can_set = !s.by_ref || s.e.can_set;
            s.e.from = self.same_note(s.e.from);
            s.e = self.follow(s.e);
            s.e.ty = self.real(s.e.ty);
            s.e.can_set = s.e.can_set && can_set;
            s.by_ref = true;
            s.r = 0;
        }
        self.first_word(s);
    }

    // ---- one pattern ----

    // At a (: is it only around one pattern, and not a tuple?
    fn in_brackets(&mut self) -> bool {
        let mark = self.mark();
        self.advance();
        let mut depth = 0u32;
        let mut one = self.tok != Tok::RParen && self.tok != Tok::DotDot;
        while one && (depth != 0 || self.tok != Tok::RParen) {
            match self.tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                Tok::Comma => if depth == 0 { one = false },
                Tok::End => self.fail(Why::Expected),
                _ => {}
            }
            self.advance();
        }
        self.reread(&mark);
        one
    }

    // Is this a name for a value, and not the name of something there is?
    pub fn is_new_name(&mut self) -> bool {
        if self.tok == Tok::Mut {
            return true;
        }
        if self.tok != Tok::Name || self.num <= N_SELF_TYPE {
            return false;
        }
        let mut kind = self.what_is(self.num);
        if kind == NOTHING && !self.prelude && text(self.at) < 97 {
            // it may be Some or None
            self.load_prelude();
            kind = self.what_is(self.num);
        }
        if kind == NOTHING {
            // a path starts with something there is
            let mark = self.mark();
            self.advance();
            let path = self.tok == Tok::PathSep;
            self.reread(&mark);
            if path {
                return false;
            }
        }
        kind != IS_CONST && kind != IS_TYPE && kind != IS_VARIANT
    }

    // Read a pattern, with what it names. Gives the jumps for when it doesn't match, and leaves
    // what it takes in `pat`.
    pub fn pattern(&mut self, s: &Subject) -> u32 {
        self.pat_first = self.locals;
        self.inner_pattern(s)
    }

    // One without a | outside brackets.
    pub fn one_pattern(&mut self, s: &Subject) -> u32 {
        self.single = true;
        self.inner_pattern(s)
    }

    pub fn inner_pattern(&mut self, s: &Subject) -> u32 {
        let first = self.locals;
        let single = self.single;
        self.single = false;
        // is this inside the second of two patterns with | between them?
        let inside = self.alt != 0;
        let before = self.alt_names;
        let mut named = 0;
        let mut t = *s;
        let mut yes = 0;
        let mut all = pat(ANY, 0, 0, 0);
        let mut again = false;
        if !single {
            self.take(Tok::Or);
        }
        loop {
            // For one number, or one variant: which. Or from `low` up to `high`.
            let mut low = 0;
            let mut high = 0;
            let mut no = 0;
            let mut simple = false;
            if self.is_any() {
                self.advance();
                self.pat = pat(ANY, 0, 0, 0);
            } else if self.tok == Tok::And || self.tok == Tok::AndAnd {
                no = self.ref_pattern(s);
            } else if self.is_new_name() {
                no = self.name_pattern(s);
            } else if self.tok == Tok::LParen && self.in_brackets() {
                self.advance();
                no = self.inner_pattern(s);
                self.expect(Tok::RParen);
            } else {
                self.look_through(&mut t);
                let ty = t.e.ty;
                self.known_by_now(ty);
                let shape = self.shape[ty as usize];
                if shape == Shape::Tuple {
                    self.expect(Tok::LParen);
                    let count = self.count[ty as usize];
                    no = self.parts(&t, 0, 0, count, Tok::RParen);
                } else if shape == Shape::Array {
                    self.expect(Tok::LBracket);
                    let count = self.count[ty as usize];
                    no = self.parts(&t, 0, 0, count, Tok::RBracket);
                } else if shape == Shape::Struct {
                    no = self.struct_pattern(&t);
                } else if shape == Shape::Enum {
                    let m = self.variant_name(ty);
                    low = self.member_at[m];
                    high = low;
                    simple = self.any_parts(m);
                    self.pat = pat(low, 0, 0, m);
                    if !simple {
                        no = self.variant_test(&t, low);
                        let names = self.payload_name[self.member_ty[m] as usize] != 0;
                        let more = if names { self.named_parts(&t, m) } else {
                            self.expect(Tok::LParen);
                            self.parts(&t, m, 1, self.payloads_of(m), Tok::RParen)
                        };
                        no = self.join(more, no);
                    }
                } else if ty == STR {
                    let text = self.primary();
                    let same = self.same_text(t.r, text);
                    no = self.unless(same);
                    self.pat = pat(SOME, 0, 0, 0);
                } else if self.shape[ty as usize] == Shape::Slice {
                    self.fail(Why::NotYet);
                } else {
                    simple = true;
                    let limits = self.limits(ty);
                    low = limits.0;
                    high = limits.1;
                    self.pat = limits.2;
                }
            }
            if again {
                // both are kept, next to each other
                let two = self.new_pats(2);
                self.pats[two as usize] = all;
                self.pats[two as usize + 1] = self.pat;
                self.pat = pat(EITHER, two, 2, 0);
            }
            all = self.pat;
            let more = self.tok == Tok::Or && !single;
            let test = simple && more && low == high;
            if test {
                // this is enough
                yes = self.jump_if(t.r, low, true, yes);
            } else if simple {
                no = if low == high && self.shape[t.e.ty as usize] == Shape::Enum { self.variant_test(&t, low) } else { self.range_test(&t, low, high) };
            }
            // The other patterns have to name the same things. They go to the same places.
            if inside {
                if again && self.alt_names != named {
                    self.fail(Why::Unknown);
                }
                named = self.alt_names;
                if more {
                    self.alt_names = before;
                }
            } else if again && self.locals != first {
                if self.alt == 0 || self.alt_names != (1 << self.locals - first) - 1 {
                    self.fail(Why::Unknown);
                }
                self.alt_names = 0;
                if !more {
                    self.alt = 0;
                }
            } else if more && self.locals != first {
                if self.locals - first > 31 {
                    self.fail(Why::TooMany);
                }
                self.alt = first + 1;
                self.alt_end = self.locals;
                self.alt_names = 0;
            }
            if !more {
                self.land(yes);
                return no;
            }
            again = true;
            self.advance();
            if !test {
                yes = self.jump_on(yes);
                self.land(no);
            }
        }
    }

    // An enum with one variant needs no test.
    fn variant_test(&mut self, s: &Subject, n: u32) -> u32 {
        if self.count[s.e.ty as usize] == 1 {
            return 0;
        }
        self.jump_if(s.r, n, false, 0)
    }

    fn range_test(&mut self, s: &Subject, low: u32, high: u32) -> u32 {
        if low == high {
            return self.jump_if(s.r, low, false, 0);
        }
        let signed = self.kind(s.e.ty) & 1 == 0;
        let sign = if signed { 6 << KIND_AT } else { 0 };
        let mut no = 0;
        if low != if signed { 0x80000000 } else { 0 } {
            self.number(1, low);
            no = self.jump(sign | BL | s.r << 4 | 1, 0);
        }
        if high != if signed { 0x7FFFFFFF } else { 0xFFFFFFFF } {
            self.number(1, high);
            no = self.jump(sign | BL | 1 << 4 | s.r, no);
        }
        no
    }

    // `3`, `3..=5`, `3..5`, `3..` or `..=5`: the first and the last of them, and what it takes.
    fn limits(&mut self, ty: u32) -> (u32, u32, Pat) {
        let signed = self.kind(ty) & 1 == 0;
        let mut low = if signed { 0x80000000 } else { 0 };
        let mut high = if signed { 0x7FFFFFFF } else { 0xFFFFFFFF };
        let open = self.tok == Tok::DotDot || self.tok == Tok::DotDotSame;
        if !open {
            low = self.constant(ty);
        }
        if ty == BOOL && (open || self.tok == Tok::DotDot || self.tok == Tok::DotDotSame) {
            self.fail(Why::Mismatch);
        }
        if self.take(Tok::DotDotSame) {
            high = self.constant(ty);
        } else if !self.take(Tok::DotDot) {
            return (low, low, if ty == BOOL { pat(low, 0, 0, 0) } else { self.numbers(ty, low, low) });
        } else if self.tok == Tok::Num || self.tok == Tok::Char || self.tok == Tok::Byte || self.tok == Tok::Minus || self.tok == Tok::Name {
            high = self.constant(ty);
            if high == low {
                self.fail(Why::Number);
            }
            high = high.wrapping_sub(1);
        } else if open {
            self.fail(Why::Expected);
        } else {
            return (low, high, self.numbers(ty, low, high));
        }
        if signed && (high as i32) < low as i32 || !signed && high < low {
            self.fail(Why::Number);
        }
        // rustc doesn't say how big a usize is: with numbers alone nobody gets to its end
        let mut all = self.numbers(ty, low, high);
        if ty == USIZE || ty == ISIZE {
            if all.first == 0 && !open && signed {
                all.first = 1;
            }
            if all.count == 0xFFFFFFFF {
                all.count = 0xFFFFFFFE;
            }
        }
        (low, high, all)
    }

    fn numbers(&self, ty: u32, low: u32, high: u32) -> Pat {
        let sign = if self.kind(ty) & 1 == 0 { 0x80000000 } else { 0 };
        pat(NUMBERS, low ^ sign, high ^ sign, 0)
    }

    // A number in a pattern.
    fn constant(&mut self, ty: u32) -> u32 {
        let less = self.take(Tok::Minus);
        if less {
            self.minus_at = self.at;
        }
        match self.tok {
            Tok::Num | Tok::Char | Tok::Byte | Tok::True | Tok::False | Tok::Name => {}
            _ => self.fail(Why::Mismatch),
        }
        let mut e = self.primary();
        if less {
            e = self.minus(e);
        }
        self.check_value(e, ty);
        self.const_value(e)
    }

    // `&a`: what the reference points to. A name in it gets a copy.
    fn ref_pattern(&mut self, s: &Subject) -> u32 {
        self.known_by_now(s.e.ty);
        let two = self.tok == Tok::AndAnd;
        self.advance();
        let change = self.take(Tok::Mut);
        let mut t = *s;
        t.e = s.whole;
        t.e.from = self.same_note(t.e.from);
        for k in 0..if two { 2 } else { 1 } {
            let ty = self.real(t.e.ty);
            if !self.is_ref(ty) || (self.shape[ty as usize] == Shape::RefMut) != (change && (!two || k == 1)) {
                self.fail(Why::Mismatch);
            }
            t.e = self.follow(t.e);
        }
        t.e.ty = self.real(t.e.ty);
        t.whole = t.e;
        t.by_ref = false;
        t.whole_ref = false;
        t.r = 0;
        self.one_pattern(&t)
    }

    // `a`, `mut a` or `a @ pattern`
    fn name_pattern(&mut self, s: &Subject) -> u32 {
        let can_set = self.take(Tok::Mut);
        let name = self.expect_name();
        self.bind(name, s, can_set);
        self.pat = pat(ANY, 0, 0, 0);
        if self.take(Tok::At) {
            return self.one_pattern(s);
        }
        0
    }

    // The name of a variant: its member.
    fn variant_name(&mut self, ty: u32) -> usize {
        let mut name = self.num;
        if self.tok == Tok::Name && self.global_ty[name as usize] & KIND == IS_VARIANT {
            // Some, and not Option::Some
            if self.global_val[name as usize] != self.inner[ty as usize] {
                self.fail(Why::Mismatch);
            }
            self.advance();
        } else {
            self.type_name(ty);
            self.expect(Tok::PathSep);
            name = self.expect_name();
        }
        let m = self.find_member(ty, name, Member::Variant) as usize;
        if m == 0 {
            self.fail(Why::Unknown);
        }
        m
    }

    // The name of a type in a pattern, which has to be the type of what is matched.
    fn type_name(&mut self, ty: u32) {
        if self.tok != Tok::Name {
            self.fail(Why::Mismatch);
        }
        self.hint = ty;
        let alias = self.global_ty[self.num as usize] & ALIAS != 0;
        let of = self.read_type();
        if alias && self.tok != Tok::PathSep && self.tok != Tok::LBrace {
            self.fail(Why::Mismatch);
        }
        if self.real(of) != ty {
            self.fail(Why::Mismatch);
        }
    }

    // Skip the parts of a variant if they are all `_`, or `..`, or if there are none.
    fn any_parts(&mut self, m: usize) -> bool {
        let count = self.payloads_of(m);
        if count == 0 {
            return true;
        }
        let mark = self.mark();
        if self.tok == Tok::LBrace {
            self.advance();
            if self.take(Tok::DotDot) && self.take(Tok::RBrace) && self.payload_name[self.member_ty[m] as usize] != 0 {
                return true;
            }
            self.reread(&mark);
            return false;
        }
        self.expect(Tok::LParen);
        if self.take(Tok::DotDot) && self.take(Tok::RParen) {
            return true;
        }
        let mut n = 0;
        while self.is_any() {
            self.advance();
            n += 1;
            if !self.take(Tok::Comma) {
                break;
            }
        }
        if n == count && self.take(Tok::RParen) && self.payload_name[self.member_ty[m] as usize] == 0 {
            return true;
        }
        self.reread(&mark);
        false
    }

    fn struct_pattern(&mut self, s: &Subject) -> u32 {
        let ty = s.e.ty;
        self.type_name(ty);
        let count = self.count[ty as usize];
        if self.tok == Tok::LBrace {
            return self.named_parts(s, 0);
        }
        self.pat = pat(0, 0, 0, 0);
        if self.take(Tok::LParen) {
            if self.find_member(ty, N_0, Member::Field) == 0 {
                self.fail(Why::Mismatch);
            }
            return self.parts(s, 0, 0, count, Tok::RParen);
        }
        if count != 0 {
            self.fail(Why::Mismatch);
        }
        0
    }

    // ---- patterns inside a pattern ----

    // The type of a part. `m` is the variant's member, or 0.
    fn part_at(&self, ty: u32, m: u32, i: u32) -> u32 {
        if m != 0 {
            return self.payload_ty[(self.member_ty[m as usize] + i) as usize];
        }
        match self.shape[ty as usize] {
            Shape::Tuple => self.tuple_part(ty, i),
            Shape::Array => self.inner[ty as usize],
            _ => self.member_ty[self.field_at(ty, i)] & 0xFFF,
        }
    }

    // Patterns for parts in their order, up to the ) or ]. The first is `at` words in. A .. is
    // for as many as are left.
    fn parts(&mut self, s: &Subject, m: usize, at: u32, count: u32, close: Tok) -> u32 {
        let slots = self.new_pats(count);
        let mut at = at;
        let mut i = 0;
        let mut no = 0;
        let mut rest = false;
        while !self.take(close) {
            if self.tok == Tok::DotDot {
                if rest {
                    self.fail(Why::Expected);
                }
                rest = true;
                self.advance();
                let mut after = 0;
                if self.tok == Tok::Comma {
                    let mark = self.mark();
                    self.advance();
                    after = if self.tok == close { 0 } else { self.count_items() };
                    self.reread(&mark);
                }
                while i + after < count {
                    at += self.size[self.part_at(s.e.ty, m as u32, i) as usize];
                    i += 1;
                }
            } else {
                if i == count {
                    self.fail(Why::Mismatch);
                }
                if close == Tok::RBracket && self.is_open_range() {
                    self.fail(Why::NotYet);
                }
                let ty = self.part_at(s.e.ty, m as u32, i);
                let stays = self.part_stays(s.e.ty, m, i);
                let more = self.part(s, ty, at, slots + i, stays);
                no = self.join(more, no);
                at += self.size[ty as usize];
                i += 1;
            }
            if !self.take(Tok::Comma) {
                self.expect(close);
                break;
            }
        }
        if i != count {
            self.fail(Why::Mismatch);
        }
        self.pat = pat(if m == 0 { 0 } else { self.member_at[m] }, slots, count, m);
        no
    }

    // `3..`, which rustc doesn't take in an array.
    fn is_open_range(&mut self) -> bool {
        let mark = self.mark();
        while self.tok == Tok::Minus || self.tok == Tok::Num || self.tok == Tok::Char || self.tok == Tok::Byte || self.tok == Tok::Name {
            self.advance();
        }
        let mut open = self.tok == Tok::DotDot;
        if open {
            self.advance();
            open = self.tok == Tok::Comma || self.tok == Tok::RBracket;
        }
        self.reread(&mark);
        open
    }

    // One of them, which is `at` words in. What it takes goes in this slot.
    fn part(&mut self, s: &Subject, ty: u32, at: u32, slot: u32, stays: bool) -> u32 {
        let inner = self.part_of(s, ty, at, stays);
        let top = self.top;
        let no = self.inner_pattern(&inner);
        self.top = top;
        self.pats[slot as usize] = self.pat;
        no
    }

    // Does this part say 'static?
    fn part_stays(&self, ty: u32, m: usize, i: u32) -> bool {
        if m != 0 {
            return self.payload_stays[(self.member_ty[m] + i) as usize];
        }
        self.shape[ty as usize] == Shape::Struct && self.member_stays[self.field_at(ty, i)]
    }

    fn part_of(&mut self, s: &Subject, ty: u32, at: u32, stays: bool) -> Subject {
        let mut e = s.e;
        e.val = offset(s.e.val, at);
        e.ty = self.real(ty);
        e.owner = Owner::Shared;
        e.from = self.same_note(s.e.from);
        self.go_part(e, at, self.size[e.ty as usize], e.ty, stays);
        Subject { e, whole: e, r: 0, by_ref: s.by_ref, whole_ref: s.by_ref }
    }

    // `{ a: pattern, b, .. }`, for a struct or for the variant of this member.
    fn named_parts(&mut self, s: &Subject, m: usize) -> u32 {
        let count = if m == 0 { self.count[s.e.ty as usize] } else { self.payloads_of(m) };
        let slots = self.new_pats(count);
        let mut seen = no_seen();
        let mut no = 0;
        self.expect(Tok::LBrace);
        while !self.take(Tok::RBrace) {
            if self.take(Tok::DotDot) {
                seen.count = count;
                self.expect(Tok::RBrace);
                break;
            }
            let can_set = self.take(Tok::Mut);
            let name = self.expect_name();
            let field = self.named_part(s.e.ty, m, name);
            if !seen.add(field.0) {
                self.fail(Why::Twice);
            }
            let stays = self.part_stays(s.e.ty, m, field.0);
            if !can_set && self.take(Tok::Colon) {
                let more = self.part(s, field.2, field.1, slots + field.0, stays);
                no = self.join(more, no);
            } else {
                let inner = self.part_of(s, field.2, field.1, stays);
                self.bind(name, &inner, can_set);
            }
            if !self.take(Tok::Comma) {
                self.expect(Tok::RBrace);
                break;
            }
        }
        if seen.count != count {
            self.fail(Why::Missing);
        }
        self.pat = pat(if m == 0 { 0 } else { self.member_at[m] }, slots, count, m);
        no
    }

    // A field with this name, or a part of a variant: its number, where it is, and its type.
    pub fn named_part(&mut self, ty: u32, m: usize, name: u32) -> (u32, u32, u32) {
        if m == 0 {
            let f = self.find_member(ty, name, Member::Field);
            self.check_member(f);
            let has = self.member_ty[f as usize];
            return (has >> 12, self.member_at[f as usize], has & 0xFFF);
        }
        let first = self.member_ty[m] as usize;
        let mut at = 1;
        for i in 0..self.payloads_of(m) as usize {
            let part = self.payload_ty[first + i];
            if self.payload_name[first + i] == name {
                return (i as u32, at, part);
            }
            at += self.size[part as usize];
        }
        self.fail(Why::Unknown)
    }

    // ---- names ----

    // The variables from this one on are from one pattern, so they need different names.
    pub fn check_names(&mut self, first: u32) {
        let mut i = first;
        while i + 1 < self.locals {
            if self.local_name[i as usize] == self.local_name[self.locals as usize - 1] && self.local_name[i as usize] > N_ANY {
                self.fail(Why::Twice);
            }
            i += 1;
        }
    }

    // A name in a pattern: a new variable with the value, or a reference if what is matched was
    // reached through one.
    fn bind(&mut self, name: u32, s: &Subject, can_set: bool) {
        if name < N_MACHINE {
            self.fail(Why::Expected);
        }
        let top = self.top;
        let mut e = s.whole;
        e.from = self.read_again(e.from);
        let mut ty = self.real(e.ty);
        if s.whole_ref {
            ty = self.make_type(if e.can_set { Shape::RefMut } else { Shape::Ref }, ty, 0);
        }
        // in the second of two patterns with | between them, it is the variable of the first
        let mut old = NONE;
        if self.alt != 0 {
            for i in self.alt - 1..self.alt_end {
                if self.local_name[i as usize] == name {
                    old = i;
                }
            }
            if old == NONE || self.local_mut[old as usize] != can_set {
                self.fail(Why::Unknown);
            }
            let want = self.local_ty[old as usize];
            self.check(ty, want);
            self.check(want, ty);
            let bit = 1 << old - (self.alt - 1);
            if self.alt_names & bit != 0 {
                self.fail(Why::Twice);
            }
            self.alt_names |= bit;
        }
        let home = if old == NONE { self.new_home(name, ty) } else { self.local_val[old as usize] };
        if s.whole_ref {
            // the register with the address is still wanted, so this takes another
            let r = if let Val::Var(v) = home { v } else { self.new_reg() };
            self.address_in(r, e.val);
            self.put(r, home);
            e.from = self.lend(e, e.can_set);
        } else {
            e.owner = Owner::Shared;
            // it may be taken out of what is matched
            self.used_up(e);
            if let Val::Reg(r) = e.val {
                // the register is still wanted if this doesn't match after all
                if let Val::Var(v) = home {
                    self.emit_bc(MV, v, r);
                    self.var_writes += 1;
                } else {
                    self.put(r, home);
                }
            } else {
                self.set(home, e);
            }
        }
        self.top = top;
        e.ty = ty;
        if old == NONE {
            self.declare(name, ty, home, can_set, 0);
            self.first_value(e);
            self.check_names(self.pat_first);
        } else {
            self.value_in(self.local_home[old as usize] as usize, e, ty);
        }
    }

    // ---- does it take everything? ----

    // Start on a match, and go back to this at its end.
    pub fn pats_now(&self) -> (u32, u32, u32) {
        (self.pats_used, self.rows_used, self.cells_used)
    }

    pub fn pats_back(&mut self, to: (u32, u32, u32)) {
        self.pats_used = to.0;
        self.rows_used = to.1;
        self.cells_used = to.2;
    }

    // Add what an arm takes, which is in `pat`.
    pub fn note_arm(&mut self, seen: &mut Seen) {
        self.note_pat(self.pat, seen);
    }

    fn note_pat(&mut self, p: Pat, seen: &mut Seen) {
        match p.is {
            ANY => {
                seen.all = true;
                return;
            }
            SOME => return,
            NUMBERS => {
                self.keep_row(p);
                return;
            }
            EITHER => {
                self.note_pat(self.pats[p.first as usize], seen);
                self.note_pat(self.pats[p.first as usize + 1], seen);
                return;
            }
            _ => {}
        }
        let mut whole = true;
        for k in p.first..p.first + p.count {
            if self.pats[k as usize].is != ANY {
                whole = false;
            }
        }
        if whole {
            seen.add(p.is);
        }
        self.keep_row(p);
    }

    fn keep_row(&mut self, p: Pat) {
        let slot = self.new_pats(1);
        self.pats[slot as usize] = p;
        let row = self.cell(slot, 0);
        self.add_row(row);
    }

    // Do the arms take every value of this type? `from` is where their rows start.
    pub fn is_all(&mut self, ty: u32, seen: &Seen, from: u32) -> bool {
        let ty = self.behind(ty);
        if seen.all {
            return true;
        }
        let shape = self.shape[ty as usize];
        let count = if ty == BOOL { 2 } else if shape == Shape::Enum { self.count[ty as usize] } else { 1 };
        if seen.count == count {
            return true;
        }
        let types = self.cell(ty, 0);
        self.takes_all(from, types)
    }

    // What a reference points to: patterns go through it.
    pub fn behind(&self, ty: u32) -> u32 {
        let mut ty = self.real(ty);
        while self.is_ref(ty) {
            ty = self.real(self.inner[ty as usize]);
        }
        ty
    }

    // Is the pattern in `pat` one that always matches?
    pub fn always(&mut self, ty: u32) -> bool {
        let mut seen = no_seen();
        let from = self.rows_used;
        self.note_arm(&mut seen);
        self.is_all(ty, &seen, from)
    }

    // A list: one thing, and the rest.
    fn cell(&mut self, item: u32, next: u32) -> u32 {
        self.cells_used += 1;
        if self.cells_used as usize >= CELLS {
            self.fail(Why::TooMany);
        }
        self.cell_item[self.cells_used as usize] = item;
        self.cell_next[self.cells_used as usize] = next;
        self.cells_used
    }

    fn add_row(&mut self, list: u32) {
        if self.rows_used as usize >= ROWS {
            self.fail(Why::TooMany);
        }
        self.row[self.rows_used as usize] = list;
        self.rows_used += 1;
    }

    // Each row is a list of patterns, for values of the types in `types`. Is there a row for
    // every combination of values? Look at the first type: for each of its variants, the rows
    // that take it have to take every combination of what is in it and the types after it.
    fn takes_all(&mut self, from: u32, types: u32) -> bool {
        let to = self.rows_used;
        if from == to || types == 0 {
            return from != to;
        }
        let ty = self.cell_item[types as usize];
        let mut said = false;
        for k in from..to {
            if self.first_of(k).is != ANY {
                said = true;
            }
        }
        if said && self.one[ty as usize] && ty != BOOL && ty != STR && self.shape[ty as usize] != Shape::Enum {
            return self.takes_numbers(from, types);
        }
        let mut variants = 1;
        if said && ty == BOOL {
            variants = 2;
        } else if said && self.shape[ty as usize] == Shape::Enum {
            variants = self.count[ty as usize];
        }
        let cells = self.cells_used;
        for c in 0..variants {
            // a row that says what is in this variant
            let mut shown = pat(ANY, 0, 0, 0);
            for k in from..to {
                if shown.count == 0 {
                    shown = self.shows(self.first_of(k), c);
                }
            }
            let mut columns = self.cell_next[types as usize];
            let mut j = shown.count;
            while j > 0 {
                j -= 1;
                let part = self.behind(self.part_at(ty, shown.of, j));
                columns = self.cell(part, columns);
            }
            for k in from..to {
                self.add_parts(self.first_of(k), self.cell_next[self.row[k as usize] as usize], c, shown.count);
            }
            let all = self.takes_all(to, columns);
            self.rows_used = to;
            self.cells_used = cells;
            if !all {
                return false;
            }
        }
        true
    }

    // The same, when the first type is a number. Go from the least number up, each time to the
    // next one where a pattern begins or ends.
    fn takes_numbers(&mut self, from: u32, types: u32) -> bool {
        let to = self.rows_used;
        let cells = self.cells_used;
        let ty = self.cell_item[types as usize];
        let kind = self.kind(ty);
        let mut start = 0;
        let mut most = 0xFFFFFFFF;
        if ty == CHAR {
            most = 0x10FFFF;
        } else if kind < 5 {
            // u8 to i16
            let half = if kind < 3 { 0x80 } else { 0x8000 };
            start = if kind & 1 == 1 { 0 } else { 0x80000000 - half };
            most = start + half * 2 - 1;
        }
        loop {
            if ty == CHAR && start == 0xD800 {
                // these aren't characters
                start = 0xE000;
            }
            let mut end = if ty == CHAR && start < 0xD800 { 0xD7FF } else { most };
            for k in from..to {
                end = self.until(self.first_of(k), start, end);
            }
            for k in from..to {
                self.add_parts(self.first_of(k), self.cell_next[self.row[k as usize] as usize], start, 0);
            }
            let all = self.takes_all(to, self.cell_next[types as usize]);
            self.rows_used = to;
            self.cells_used = cells;
            if !all || end == most {
                return all;
            }
            start = end + 1;
        }
    }

    // How far from `start` up is it the same for this pattern, if that is before `end`?
    fn until(&self, p: Pat, start: u32, end: u32) -> u32 {
        if p.is == EITHER {
            return self.until(self.pats[p.first as usize], start, self.until(self.pats[p.first as usize + 1], start, end));
        }
        if p.is == NUMBERS && p.first > start && p.first <= end {
            return p.first - 1;
        }
        if p.is == NUMBERS && p.first <= start && p.count >= start && p.count < end { p.count } else { end }
    }

    fn first_of(&self, row: u32) -> Pat {
        self.pats[self.cell_item[self.row[row as usize] as usize] as usize]
    }

    // The pattern of variant `c` in this one that has patterns for its parts.
    fn shows(&self, p: Pat, c: u32) -> Pat {
        if p.is == EITHER {
            let one = self.shows(self.pats[p.first as usize], c);
            return if one.count != 0 { one } else { self.shows(self.pats[p.first as usize + 1], c) };
        }
        if p.is == c { p } else { pat(ANY, 0, 0, 0) }
    }

    // Add the row that is left of one when its first value is variant `c`: patterns for what is
    // in that, and then the rest. None if it doesn't take that variant.
    fn add_parts(&mut self, p: Pat, rest: u32, c: u32, count: u32) {
        if p.is == EITHER {
            self.add_parts(self.pats[p.first as usize], rest, c, count);
            self.add_parts(self.pats[p.first as usize + 1], rest, c, count);
            return;
        }
        if p.is == NUMBERS {
            if p.first <= c && p.count >= c {
                self.add_row(rest);
            }
            return;
        }
        if p.is != c && p.is != ANY {
            return;
        }
        let mut list = rest;
        let mut j = count;
        while j > 0 {
            j -= 1;
            // the first of `pats` is for anything
            list = self.cell(if p.count == 0 { 0 } else { p.first + j }, list);
        }
        self.add_row(list);
    }
}
