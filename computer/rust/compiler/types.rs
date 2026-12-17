// Types, and the fields, variants and methods that belong to them.
use super::*;

impl Compiler {
    fn add_type(&mut self, shape: Shape, inner: u16, count: u16, size: u16) -> u16 {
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
        t as u16
    }

    pub fn add_types(&mut self) {
        for i in 0..FIRST_TYPE {
            let size = if i == UNIT || i == NEVER || i == SELF { 0 } else { 1 };
            self.add_type(Shape::Word, 0, 0, size);
        }
        self.has_ref[STR as usize] = true;
        self.has_ref[BYTES as usize] = true;
        self.can_compare[STR as usize] = false;
        self.can_compare[BYTES as usize] = false;
    }

    // An array or a reference. The same one is the same number.
    pub fn make_type(&mut self, shape: Shape, inner: u16, count: u16) -> u16 {
        let mut t = FIRST_TYPE;
        while t < self.types {
            let i = t as usize;
            if self.inner[i] == inner && self.shape[i] == shape && self.count[i] == count {
                return t;
            }
            t += 1;
        }
        if shape == Shape::Array {
            let size = self.size[inner as usize];
            if self.shape[inner as usize] == Shape::Named {
                self.fail(Why::Order);
            }
            if size == 0 || count > 0x7FFF / size {
                self.fail(Why::TooMuchData);
            }
            self.add_type(shape, inner, count, size * count);
            let i = t as usize;
            self.one[i] = false;
            self.can_compare[i] = false;
            self.can_copy[i] = self.can_copy[inner as usize];
            self.has_ref[i] = self.has_ref[inner as usize];
        } else {
            self.add_type(shape, inner, 0, 1);
            self.has_ref[t as usize] = true;
            self.can_compare[t as usize] = false;
        }
        t
    }

    // The type with this name, which may not have been seen yet.
    fn named_type(&mut self, name: u16) -> u16 {
        let i = name as usize;
        match self.global[i] {
            Global::Type => {
                if self.shape[self.global_val[i] as usize] != Shape::Named {
                    self.check_seen(self.global_ty[i]);
                }
                self.global_val[i]
            }
            Global::Nothing => {
                if self.noted {
                    self.fail(Why::Type);
                }
                let t = self.add_type(Shape::Named, self.file, 0, 0);
                self.count[t as usize] = self.at;
                self.global[i] = Global::Type;
                self.global_val[i] = t;
                t
            }
            _ => self.fail(Why::Type),
        }
    }

    // Start on a struct or enum.
    pub fn new_type(&mut self, shape: Shape) -> u16 {
        let name = self.num;
        if self.tok != Tok::Name || name <= N_LAST {
            self.fail(Why::Expected);
        }
        for k in 1..self.files {
            if self.modules[k as usize] == name {
                self.fail(Why::Twice);
            }
        }
        let t = self.named_type(name);
        if self.shape[t as usize] != Shape::Named {
            self.fail(Why::Twice);
        }
        self.global_ty[name as usize] = self.home();
        self.compares = self.derives & 2 != 0;
        // Clone by itself, and not for all of it, isn't here. Copy can't be without it.
        if self.derives & 5 != 0 && self.derives & 5 != 5 {
            self.fail(Why::NotYet);
        }
        self.advance();
        self.shape[t as usize] = shape;
        self.count[t as usize] = 0;
        self.can_copy[t as usize] = self.derives & 1 != 0;
        self.can_compare[t as usize] = self.derives & 2 != 0;
        self.derives = 0;
        t
    }

    // Every type that was used has to be somewhere.
    pub fn check_types(&mut self) {
        for t in FIRST_TYPE..self.types {
            if self.shape[t as usize] == Shape::Named {
                self.file = self.inner[t as usize];
                self.fail_at(Why::Type, self.count[t as usize]);
            }
        }
    }

    pub fn read_type(&mut self) -> u16 {
        let name = self.num;
        if self.take(Tok::Name) {
            return match name {
                N_U16 => U16,
                N_USIZE => USIZE,
                N_U8 => U8,
                N_BOOL => BOOL,
                N_CHAR => CHAR,
                N_SELF_TYPE => {
                    if self.this == UNIT {
                        self.fail(Why::Type);
                    }
                    self.this
                }
                _ => {
                    if name <= N_LAST {
                        self.fail(Why::Type);
                    }
                    self.named_type(name)
                }
            };
        }
        if self.take(Tok::And) {
            if !self.take(Tok::Static) {
                self.is_static = false;
            }
            if self.take_name(N_STR) {
                return STR;
            }
            let shape = if self.take(Tok::Mut) { Shape::RefMut } else { Shape::Ref };
            if shape == Shape::Ref && self.tok == Tok::LBracket {
                let mark = self.mark();
                self.advance();
                if self.take_name(N_U8) && self.take(Tok::RBracket) {
                    return BYTES;
                }
                self.reread(&mark);
            }
            let inner = self.read_type();
            return self.make_type(shape, inner, 0);
        }
        if self.take(Tok::LBracket) {
            let inner = self.read_type();
            if self.tok == Tok::RBracket {
                self.fail(Why::NotYet);
            }
            self.expect(Tok::Semi);
            let count = self.const_word();
            self.expect(Tok::RBracket);
            return self.make_type(Shape::Array, inner, count);
        }
        if self.take(Tok::LParen) {
            self.expect(Tok::RParen);
            return UNIT;
        }
        if self.take(Tok::Not) {
            return NEVER;
        }
        self.fail(Why::Type)
    }

    pub fn is_array(&self, ty: u16) -> bool {
        self.shape[ty as usize] == Shape::Array
    }

    pub fn is_ref(&self, ty: u16) -> bool {
        self.shape[ty as usize] == Shape::Ref || self.shape[ty as usize] == Shape::RefMut
    }

    // ---- numbers whose type isn't written ----

    // What a type was settled as, if it was open.
    pub fn real(&self, ty: u16) -> u16 {
        let mut t = ty;
        while self.shape[t as usize] == Shape::Same {
            t = self.inner[t as usize];
        }
        t
    }

    // The type of a new variable. `let a = 1` leaves open whether it is a u16 or a usize, until
    // it is used with something that says so.
    pub fn open(&mut self, ty: u16) -> u16 {
        if ty == NUM {
            return self.add_type(Shape::Open, self.at, 0, 1);
        }
        if self.is_array(ty) {
            let inner = self.inner[ty as usize];
            let new = self.open(inner);
            if new != inner {
                return self.make_type(Shape::Array, new, self.count[ty as usize]);
            }
        }
        ty
    }

    // rustc takes a number that nothing settles as an i32, which there isn't here.
    pub fn check_open(&mut self, first: u16) {
        for t in first..self.types {
            if self.shape[t as usize] == Shape::Open && self.count[t as usize] != 0 {
                self.fail_at(Why::NoType, self.inner[t as usize]);
            }
        }
    }

    // It matters what this type is, if it is open.
    pub fn used(&mut self, ty: u16) {
        let ty = self.real(ty);
        if self.shape[ty as usize] == Shape::Open {
            self.count[ty as usize] = 1;
        }
    }

    fn settle(&mut self, open: u16, ty: u16) -> bool {
        if ty == open {
            return true;
        }
        // code that was written already doesn't keep it to 8 bits
        if ty == U8 {
            self.fail(Why::NoType);
        }
        if ty != U16 && ty != USIZE && self.shape[ty as usize] != Shape::Open {
            return false;
        }
        if self.count[open as usize] != 0 {
            self.used(ty);
        }
        self.shape[open as usize] = Shape::Same;
        self.inner[open as usize] = ty;
        true
    }

    pub fn is_number(&self, ty: u16) -> bool {
        let ty = self.real(ty);
        ty == U16 || ty == USIZE || ty == NUM || ty == U8 || self.shape[ty as usize] == Shape::Open
    }

    // Can a value of type `is` go where `want` is wanted?
    fn fits(&mut self, is: u16, want: u16) -> bool {
        let is = self.real(is);
        let want = self.real(want);
        if is == want || is == NEVER {
            return true;
        }
        if is == NUM {
            return self.is_number(want);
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
            Shape::Ref => if b != a { return false; },
            Shape::RefMut => if b != a && b != Shape::Ref { return false; },
            _ => return false,
        }
        let inner = self.inner[is as usize];
        let other = self.inner[want as usize];
        // these weren't checked for being too big
        if inner == NUM && self.real(other) == U8 {
            self.fail(Why::NoType);
        }
        // further in, they have to be the same
        if self.is_ref(inner) && self.shape[inner as usize] != self.shape[other as usize] {
            return false;
        }
        inner != NEVER && self.fits(inner, other)
    }

    pub fn check(&mut self, is: u16, want: u16) {
        if !self.fits(is, want) {
            self.fail(Why::Mismatch);
        }
    }

    // The same for a value, where a number in the source may be too big for a u8.
    pub fn check_value(&mut self, e: Expr, want: u16) {
        self.check(e.ty, want);
        if let Val::Const(n) = e.val {
            if n > 255 && self.real(want) == U8 {
                self.fail(Why::Number);
            }
        }
    }

    // the type of two values that have to be the same
    pub fn both(&mut self, a: u16, b: u16) -> u16 {
        let a = self.real(a);
        let b = self.real(b);
        if a == NEVER || a == NUM && b != NEVER || self.shape[a as usize] == Shape::RefMut && self.shape[b as usize] == Shape::Ref {
            self.check(a, b);
            return self.real(b);
        }
        self.check(b, a);
        self.real(a)
    }

    // ---- what belongs to a type ----

    pub fn find_member(&self, ty: u16, name: u16, kind: Member) -> u16 {
        let mut m = self.name_member[name as usize];
        while m != 0 {
            if self.member_of[m as usize] == ty && self.member[m as usize] == kind {
                return m;
            }
            m = self.member_next[m as usize];
        }
        0
    }

    pub fn add_member(&mut self, ty: u16, name: u16, kind: Member, at: u16) -> u16 {
        if self.find_member(ty, name, kind) != 0 {
            self.fail(Why::Twice);
        }
        self.members += 1;
        let m = self.members as usize;
        if m >= MEMBERS {
            self.fail(Why::TooMany);
        }
        self.member[m] = kind;
        self.member_of[m] = ty;
        self.member_next[m] = self.name_member[name as usize];
        self.member_at[m] = at;
        self.name_member[name as usize] = m as u16;
        m as u16
    }

    // Note what a part of a struct or enum means for the whole.
    fn add_part(&mut self, t: u16, part: u16) {
        let p = part as usize;
        if self.shape[p] == Shape::Named {
            self.fail(Why::Order);
        }
        if self.size[p] == 0 && self.shape[p] != Shape::Array {
            self.fail(Why::NotYet);
        }
        if self.has_ref[p] {
            self.has_ref[t as usize] = true;
        }
        if self.can_copy[t as usize] && (!self.can_copy[p] || self.shape[p] == Shape::RefMut) {
            self.fail(Why::NotCopy);
        }
        if self.compares && !self.can_compare[p] {
            self.fail(Why::NotYet);
        }
    }

    // The type of a field. A reference in it has to say that it is 'static.
    fn part_type(&mut self) -> u16 {
        self.is_static = true;
        let ty = self.read_type();
        if !self.is_static {
            self.fail(Why::Expected);
        }
        ty
    }

    pub fn struct_item(&mut self) {
        let t = self.new_type(Shape::Struct);
        self.can_compare[t as usize] = false;
        self.one[t as usize] = false;
        self.expect(Tok::LBrace);
        let mut at = 0;
        let mut order = 0;
        while !self.take(Tok::RBrace) {
            self.is_pub = self.take(Tok::Pub);
            let name = self.expect_name();
            let m = self.add_member(t, name, Member::Field, at);
            self.expect(Tok::Colon);
            let ty = self.part_type();
            self.add_part(t, ty);
            self.member_ty[m as usize] = ty;
            self.member_info[m as usize] = order | self.home();
            order += 1;
            let size = self.size[ty as usize];
            if size > 0x7FFF - at {
                self.fail(Why::TooMuchData);
            }
            at += size;
            if !self.take(Tok::Comma) {
                self.expect(Tok::RBrace);
                break;
            }
        }
        if order == 0 || order > 128 {
            self.fail(Why::NotYet);
        }
        self.count[t as usize] = order;
        self.size[t as usize] = at;
    }

    // The first word says which variant it is. If no variant holds anything, that is all.
    pub fn enum_item(&mut self) {
        let t = self.new_type(Shape::Enum);
        self.expect(Tok::LBrace);
        let mut n = 0;
        let mut most = 0;
        while !self.take(Tok::RBrace) {
            let name = self.expect_name();
            let m = self.add_member(t, name, Member::Variant, n) as usize;
            self.member_ty[m] = self.payloads;
            let mut size = 0;
            let mut count = 0;
            if self.take(Tok::LParen) {
                while !self.take(Tok::RParen) {
                    let ty = self.part_type();
                    self.add_part(t, ty);
                    size += self.size[ty as usize];
                    if self.payloads as usize >= PAYLOADS || size > 100 {
                        self.fail(Why::TooMany);
                    }
                    self.payload_ty[self.payloads as usize] = ty;
                    self.payloads += 1;
                    count += 1;
                    if !self.take(Tok::Comma) {
                        self.expect(Tok::RParen);
                        break;
                    }
                }
                if count == 0 {
                    self.fail(Why::NotYet);
                }
            }
            self.member_info[m] = count;
            if size > most {
                most = size;
            }
            n += 1;
            if !self.take(Tok::Comma) {
                self.expect(Tok::RBrace);
                break;
            }
        }
        if n == 0 || n > 128 {
            self.fail(Why::NotYet);
        }
        let i = t as usize;
        self.count[i] = n;
        self.size[i] = most + 1;
        self.one[i] = most == 0;
        if most != 0 {
            self.can_compare[i] = false;
        }
    }
}
