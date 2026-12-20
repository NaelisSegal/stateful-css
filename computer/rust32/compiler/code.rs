// Instructions, jumps, registers and places in memory.
use super::*;

// Pending short jumps share a linked list with full-width code offsets.
// Tag their opcodes until point() installs the final displacement.
const SHORT: u32 = 0x10000000;

pub fn not_jump(w: u32) -> u32 {
    if w & 0xF000 == IE {
        return w ^ NOT;
    }
    let regs = w & 0xFFFF00FF;
    match w & 0xFF00 {
        BE => BN | regs,
        BN => BE | regs,
        BL => BA | regs,
        _ => BL | regs,
    }
}

// The place n words further on.
pub fn offset(val: Val, n: u32) -> Val {
    match val {
        Val::Local(at) => Val::Local(at + n),
        Val::Fixed(at) => Val::Fixed(at + n),
        Val::At(r, at) => Val::At(r, at + n),
        _ => val,
    }
}

// A number for a variable that never changes, to remember things about it by. 0 if it isn't one.
pub fn steady_key(e: Expr) -> u32 {
    if e.owner != Owner::Steady {
        return 0;
    }
    match e.val {
        Val::Var(r) => r,
        Val::Local(n) => 16 + n,
        Val::Fixed(n) => 144 + n,
        // through the address of something that was passed in and can't change
        Val::At(r, n) => if r > LAST && n < 256 { 0x40000 + (r << 8) + n } else { 0 },
        _ => 0,
    }
}

pub fn same_place(a: Val, b: Val) -> bool {
    match a {
        Val::Local(x) => if let Val::Local(y) = b { x == y } else { false },
        Val::Fixed(x) => if let Val::Fixed(y) = b { x == y } else { false },
        _ => false,
    }
}

impl Compiler {
    // ---- instructions ----

    pub fn emit(&mut self, w: u32) {
        if self.pc >= MOST {
            self.fail(Why::TooLong);
        }
        store(OUT + self.pc, w);
        self.pc += 1;
    }

    // Like LI: a register in the second digit, then a byte.
    pub fn emit_a(&mut self, op: u32, a: u32, low: u32) {
        self.emit(op | a << 8 | low & 0xFF);
    }

    // Like MV: two registers at the end.
    pub fn emit_bc(&mut self, op: u32, b: u32, c: u32) {
        self.emit(op | b << 4 | c);
    }

    // Like AD: a = b op c. Its result can still be sent to another register.
    pub fn emit_abc(&mut self, op: u32, a: u32, b: u32, c: u32) {
        self.emit(op | a << 8 | b << 4 | c);
        self.made_at = self.pc - 1;
        self.renamed = self.pc;
    }

    // An instruction that knows the type of its numbers. With `check` it goes to the panic if
    // the result isn't one of them. Without, the result is cut to fit.
    pub fn emit_typed(&mut self, w: u32, kind: u32, check: bool) {
        if check {
            self.emit(w | kind << KIND_AT);
            self.emit(ORIGIN + self.panic_at());
        } else if kind == 5 {
            self.emit(w);
        } else {
            self.emit(w | (kind + FREE_KIND) << KIND_AT);
        }
    }

    pub fn number(&mut self, reg: u32, n: u32) {
        if n < 256 {
            self.emit_a(LI, reg, n);
        } else {
            self.emit(LW | reg);
            self.emit(n);
        }
    }

    pub fn add_number(&mut self, reg: u32, n: u32) {
        if n == 0 {
            return;
        }
        if n < 128 || n >= 4294967168 {
            self.emit_a(AI, reg, n);
        } else {
            self.sum(reg, reg, 0, n);
        }
    }

    // a = b + c + n
    pub fn sum(&mut self, a: u32, b: u32, c: u32, n: u32) {
        self.emit(AW | a << 8 | b << 4 | c);
        self.emit(n);
    }

    // Put a value that was worked out in `from`, which isn't needed after this, in another
    // register. If the last instruction made it, that one can do so directly.
    pub fn send(&mut self, to: u32, from: u32) {
        if to == from {
            return;
        }
        if self.is_temp(from) && self.renamed == self.pc && self.landed != self.pc {
            let w = load(OUT + self.made_at);
            if w >> 8 & 15 == from {
                store(OUT + self.made_at, w & 0xFFFFF0FF | to << 8);
                return;
            }
        }
        self.emit_bc(MV, to, from);
    }

    // ---- jumps ----

    // A place that will be jumped to.
    pub fn here(&mut self) -> u32 {
        self.landed = self.pc;
        self.pc
    }

    // Is this variable known to be below a limit? It is after it was checked as an index, for as
    // long as every way to the code being written goes past that check, and the variable is there.
    pub fn is_below(&self, key: u32, limit: u32) -> bool {
        for k in 0..self.checked as usize {
            if self.checked_at[k] == key && self.checked_below[k] <= limit {
                return true;
            }
        }
        false
    }

    pub fn note_below(&mut self, key: u32, limit: u32) {
        if key == 0 {
            return;
        }
        let k = self.checked as usize;
        if k == CHECKED {
            return;
        }
        self.checked += 1;
        self.checked_at[k] = key;
        self.checked_below[k] = limit;
        self.checked_pc[k] = self.pc;
    }

    // Forget the checks from this place in the code on.
    pub fn forget(&mut self, pc: u32) {
        while self.checked != 0 && self.checked_pc[self.checked as usize - 1] >= pc {
            self.checked -= 1;
        }
    }

    // Write a jump and add it to a list. Gives the new list.
    pub fn jump(&mut self, w: u32, list: u32) -> u32 {
        // To compare with 0 and jump a little way is one word. Like jump_on, it holds the distance
        // to the jump before it for now. One that turned out to be too far is in `bad`.
        let back = self.pc - list;
        if w & 0xF07F == IE && !self.long && (list == 0 || back < 256) {
            let mut k = 0;
            while k < self.bads && self.bad[k as usize] != self.pc {
                k += 1;
            }
            if k == self.bads {
                self.emit(SHORT | if w & NOT != 0 { NZ } else { JZ } | w & 0x0F00 | if list == 0 { 0 } else { back });
                return self.pc - 1;
            }
        }
        self.emit(w);
        self.emit(list);
        self.pc - 1
    }

    // A jump to a place further on, added to a list that holds nothing else. It is one word,
    // and until the place is known, the distance to the jump before it in the list is where the
    // distance to jump will be. If the place turns out too far for that, the whole fn is written
    // again with long jumps.
    pub fn jump_on(&mut self, list: u32) -> u32 {
        let back = self.pc - list;
        if self.long || list != 0 && back > 4095 {
            return self.jump(JX, list);
        }
        self.emit(SHORT | JP | if list == 0 { 0 } else { back });
        self.pc - 1
    }

    // The jump before this one in its list.
    fn next_in(&self, at: u32) -> u32 {
        let w = load(OUT + at);
        if w < SHORT {
            return w;
        }
        let back = w & if w < SHORT + JP { 0xFF } else { 0xFFF };
        if back == 0 { 0 } else { at - back }
    }

    // This one-word jump has to be two, so its fn is written again.
    fn spoil(&mut self, at: u32) {
        if at < self.bad_new {
            self.bad_new = at;
        }
    }

    // Point every jump in the list at the next instruction.
    pub fn land(&mut self, list: u32) {
        let mut list = list;
        if list == 0 {
            return;
        }
        // a jump to the next instruction isn't needed
        if list + 1 == self.pc && self.landed != self.pc {
            if load(OUT + list) >= SHORT {
                list = self.next_in(list);
                self.pc -= 1;
            } else if load(OUT + list - 1) == JX {
                list = load(OUT + list);
                self.pc -= 2;
            }
        }
        self.oldest = self.pc;
        self.point(list, self.pc);
        self.landed = self.pc;
        // a jump that was written before a check goes around it
        if self.checked != 0 {
            self.forget(self.oldest);
        }
    }

    pub fn point(&mut self, list: u32, place: u32) {
        let mut at = list;
        while at != 0 {
            let next = self.next_in(at);
            let w = load(OUT + at);
            let distance = place.wrapping_sub(at + 1);
            if w >= SHORT + JP {
                if distance > 2047 && distance < 0xFFFFF800 {
                    self.far = true;
                }
                store(OUT + at, JP | distance & 0xFFF);
            } else if w >= SHORT {
                if distance > 127 && distance < 0xFFFFFF80 {
                    self.spoil(at);
                }
                store(OUT + at, w & 0xFF00 | distance & 0xFF);
            } else {
                store(OUT + at, ORIGIN + place);
            }
            self.oldest = at;
            at = next;
        }
    }

    // Join two lists.
    pub fn join(&mut self, a: u32, b: u32) -> u32 {
        if a == 0 {
            return b;
        }
        let mut at = a;
        loop {
            let next = self.next_in(at);
            if next == 0 {
                break;
            }
            at = next;
        }
        // a jump of one word can only say how far before it the next one is
        let w = load(OUT + at);
        let back = at.wrapping_sub(b);
        if w < SHORT {
            store(OUT + at, b);
        } else if b != 0 {
            if at < b || back > 255 || w >= SHORT + JP {
                self.spoil(at);
            } else {
                store(OUT + at, w | back);
            }
        }
        a
    }

    pub fn jump_back(&mut self, place: u32) {
        let distance = self.pc + 1 - place;
        if distance <= 2048 {
            self.emit(JP | 4096 - distance);
        } else {
            self.emit(JX);
            self.emit(ORIGIN + place);
        }
    }

    // Take back all code from the mark on, and go back to its place in the source.
    pub fn go_back(&mut self, mark: &Mark) {
        self.reread(mark);
        self.pc = mark.pc;
        self.top = mark.top;
        self.frame = mark.frame;
        self.data = mark.data;
        self.strings = mark.strings;
        self.fixes = mark.fixes;
        self.moved = mark.moved;
        self.renamed = 0;
        self.landed = mark.pc;
        self.forget(mark.pc);
        self.filled_to = 0;
        self.returns = self.before(self.returns);
        self.heaps = self.before(self.heaps);
        for i in 1..self.loops as usize + 1 {
            self.loop_breaks[i] = self.before(self.loop_breaks[i]);
            self.loop_continues[i] = self.before(self.loop_continues[i]);
        }
        for n in 0..17 {
            self.copies[n] = self.before(self.copies[n]);
        }
        for f in 0..self.fns as usize {
            if self.fn_at[f] < PLACED {
                self.fn_at[f] = self.before(self.fn_at[f]);
            }
        }
    }

    // What is left of a list of jumps without the code from `pc` on.
    fn before(&self, list: u32) -> u32 {
        let mut at = list;
        while at >= self.pc && at != 0 {
            at = self.next_in(at);
        }
        at
    }

    // ---- registers ----

    // Is this a register for values, and not for a variable?
    pub fn is_temp(&self, r: u32) -> bool {
        r >= FIRST && r <= self.last
    }

    pub fn new_reg(&mut self) -> u32 {
        if self.top >= self.last {
            self.fail(Why::TooDeep);
        }
        self.top += 1;
        if self.top > self.top_most {
            self.top_most = self.top;
        }
        self.top
    }

    // The register of a place if it is one that can be changed, or a new one.
    fn reg_of(&mut self, val: Val) -> u32 {
        if let Val::At(r, _) = val {
            if self.is_temp(r) {
                return r;
            }
        }
        self.new_reg()
    }

    // ---- memory ----

    // Read or write the word at a place. May use R1.
    fn access(&mut self, op: u32, reg: u32, val: Val) {
        match val {
            Val::Local(n) => self.access_at(op, reg, SP, n),
            Val::At(base, n) => self.access_at(op, reg, base, n),
            Val::Fixed(n) => {
                self.fixed_address(1, n);
                self.emit_abc(op, reg, 1, 0);
            }
            _ => self.fail(Why::NotPlace),
        }
    }

    fn access_at(&mut self, op: u32, reg: u32, base: u32, n: u32) {
        if n < 16 {
            // what was only just written from this register is still in it
            if op == LD && self.stored == self.pc && self.landed != self.pc && load(OUT + self.pc - 1) == ST | reg << 8 | base << 4 | n {
                return;
            }
            self.emit_abc(op, reg, base, n);
            if op == ST {
                self.stored = self.pc;
            }
        } else {
            self.sum(1, base, 0, n);
            self.emit_abc(op, reg, 1, 0);
        }
        if op == ST {
            self.renamed = 0;
        }
    }

    pub fn fetch(&mut self, reg: u32, val: Val) {
        match val {
            Val::Var(r) => self.emit_bc(MV, reg, r),
            Val::Reg(r) => self.emit_bc(MV, reg, r),
            _ => self.access(LD, reg, val),
        }
    }

    pub fn put(&mut self, reg: u32, val: Val) {
        if let Val::Var(r) = val {
            self.var_writes += 1;
            self.send(r, reg);
        } else {
            self.writes += 1;
            self.access(ST, reg, val);
            self.renamed = 0;
        }
    }

    // Main's memory comes after the code, so its address is filled in at the end.
    fn fixed_address(&mut self, reg: u32, n: u32) {
        self.emit(LW | reg);
        self.fixed(n);
    }

    // A word of code that is a place in main's memory.
    pub fn fixed(&mut self, n: u32) {
        if self.fixes as usize >= FIXES {
            self.fail(Why::TooMany);
        }
        self.fix[self.fixes as usize] = self.pc;
        self.fixes += 1;
        self.emit(n);
    }

    // The address of a place, in this register.
    pub fn address_in(&mut self, reg: u32, val: Val) {
        let mut base = SP;
        let mut n = 0;
        match val {
            Val::Local(at) => n = at,
            Val::At(r, at) => {
                base = r;
                n = at;
            }
            Val::Fixed(at) => {
                self.fixed_address(reg, at);
                return;
            }
            _ => self.fail(Why::NotPlace),
        }
        if reg == base {
            self.add_number(reg, n);
        } else if n == 0 {
            self.emit_bc(MV, reg, base);
        } else {
            self.sum(reg, base, 0, n);
        }
    }

    pub fn address(&mut self, val: Val) -> u32 {
        let r = self.reg_of(val);
        self.address_in(r, val);
        r
    }

    // The same place, so that the first 16 words from it can be reached.
    fn near(&mut self, reg: u32, val: Val, size: u32) -> Val {
        let far = match val {
            Val::Local(n) => n + size > 16,
            Val::At(_, n) => n + size > 16,
            _ => true,
        };
        if far {
            self.address_in(reg, val);
            return Val::At(reg, 0);
        }
        val
    }

    // Copy words. Uses R1 to R3.
    pub fn copy_words(&mut self, to: Val, from: Val, size: u32) {
        self.writes += 1;
        if size > 3 && size <= 16 {
            self.address_in(2, from);
            self.address_in(3, to);
            self.copies[size as usize] = self.jump(CX, self.copies[size as usize]);
            self.calls = true;
        } else if size <= 3 {
            let from = self.near(2, from, size);
            let to = self.near(3, to, size);
            for i in 0..size {
                self.access(LD, 1, offset(from, i));
                self.access(ST, 1, offset(to, i));
            }
        } else {
            self.move_words(to, from, size);
        }
    }

    // Copy words to a place that may overlap the first one.
    pub fn move_words(&mut self, to: Val, from: Val, size: u32) {
        self.address_in(1, from);
        self.address_in(2, to);
        self.number(3, size);
        self.emit(CP);
        self.writes += 1;
    }

    // Copying up to 16 words from R2 to R3, with a place to come in for each number of them. CP
    // would take up a whole step of the computer.
    pub fn write_copier(&mut self) {
        if self.copies[0] != 0 {
            // Are the R3 words at R1 the same as those at R2? Then R3 is 0 after this.
            self.point(self.copies[0], self.pc);
            self.emit(PU | 4);
            self.emit(PU | 5);
            self.emit_abc(LD, 4, 1, 0);
            self.emit_abc(LD, 5, 2, 0);
            self.emit_bc(BN, 4, 5);
            self.emit(ORIGIN + self.pc + 5);
            self.emit_a(AI, 1, 1);
            self.emit_a(AI, 2, 1);
            self.emit_a(AI, 3, 0xFF);
            self.emit(NZ | 3 << 8 | 0xF8);
            self.emit(PO | 5);
            self.emit(PO | 4);
            self.emit(RT);
        }
        let mut most = 16;
        while most > 3 && self.copies[most] == 0 {
            most -= 1;
        }
        if most == 3 {
            return;
        }
        while most > 0 {
            self.point(self.copies[most], self.pc);
            most -= 1;
            self.emit_abc(LD, 1, 2, most as u32);
            self.emit_abc(ST, 1, 3, most as u32);
        }
        self.emit(RT);
    }

    // ---- places for variables ----

    // Main runs only once, so its big things have a fixed place. The rest is on the stack.
    pub fn new_place(&mut self, ty: u32) -> Val {
        let size = self.size[ty as usize];
        if self.in_main && size > 8 {
            if size > 0x1FFFF - self.data {
                self.fail(Why::TooMuchData);
            }
            self.data += size;
            if self.data > self.data_most {
                self.data_most = self.data;
            }
            return Val::Fixed(self.data - size);
        }
        self.new_local(size)
    }

    pub fn new_local(&mut self, size: u32) -> Val {
        // the frame is made and dropped with AI, which can add up to 127
        if size > 127 - self.frame {
            self.fail(Why::TooManyVariables);
        }
        self.frame += size;
        if self.frame > self.frame_most {
            self.frame_most = self.frame;
        }
        Val::Local(self.frame - size)
    }

    // Where to keep a variable: in a register if there is one, and it fits, and nothing in this
    // fn takes its address.
    pub fn new_home(&mut self, name: u32, ty: u32) -> Val {
        if !self.one[ty as usize] {
            return self.new_place(ty);
        }
        // a fn without self has THIS for a variable too, as the last one
        let spare = self.last == LAST && !self.has_self(self.f as usize);
        if self.vars == if spare { LAST } else { self.last + 1 } {
            return self.new_local(1);
        }
        for i in self.taken_from..self.taken_to {
            if self.taken_name[i as usize] == name {
                return self.new_local(1);
            }
        }
        self.vars -= 1;
        if spare && self.vars == LAST {
            self.this_used = true;
            return Val::Var(THIS);
        }
        if self.vars < self.vars_most {
            self.vars_most = self.vars;
        }
        Val::Var(self.vars)
    }

    pub fn declare(&mut self, name: u32, ty: u32, val: Val, can_set: bool) {
        let n = self.locals as usize;
        if n >= LOCALS {
            self.fail(Why::TooManyVariables);
        }
        // a constant in a pattern is something to compare with
        if self.what_is(name) == IS_CONST {
            self.fail(Why::Twice);
        }
        self.local_name[n] = name;
        self.local_ty[n] = ty;
        self.local_val[n] = val;
        self.local_mut[n] = can_set;
        self.local_own[n] = 0;
        self.locals += 1;
    }

    // A value is given away here. If it isn't Copy it has to be a new one, or be in a variable
    // that it can be moved out of, and all of that variable is used up then.
    pub fn used_up(&mut self, e: Expr) {
        if e.owner == Owner::Fresh || self.can_copy[e.ty as usize] {
            return;
        }
        let own = self.owner_of(e.val);
        if own == 0 {
            self.fail(Why::NotCopy);
        }
        self.give_away(own);
    }

    // The variable with this number less one has no value from here on.
    pub fn give_away(&mut self, own: u32) {
        let i = own as usize - 1;
        if self.local_own[i] == 0 {
            let free = !self.owned;
            if free == 0 {
                return;
            }
            // the lowest bit that is free
            self.local_own[i] = free & (!free).wrapping_add(1);
            self.owned |= self.local_own[i];
        }
        self.moved |= self.local_own[i];
    }

    // One more than the number of the variable that has this place in it, or 0.
    pub fn owner_of(&self, val: Val) -> u32 {
        let mut i = self.locals;
        while i > 0 {
            i -= 1;
            let size = self.size[self.local_ty[i as usize] as usize];
            match self.local_val[i as usize] {
                Val::Local(a) => if let Val::Local(b) = val {
                    if b >= a && b - a < size {
                        return i + 1;
                    }
                },
                Val::At(r, a) => if let Val::At(q, b) = val {
                    if r == q && b >= a && b - a < size {
                        return i + 1;
                    }
                },
                _ => {}
            }
        }
        0
    }

    // ---- values ----

    // Get a value into a register that is only for it. It is the next one, or the one it is in.
    pub fn to_reg(&mut self, e: Expr) -> u32 {
        match e.val {
            Val::Reg(r) => r,
            Val::Const(n) => {
                let r = self.new_reg();
                self.number(r, n);
                r
            }
            Val::Test(w) => {
                let r = self.new_reg();
                self.test_to(r, w, e);
                r
            }
            Val::Unit => self.fail(Why::Mismatch),
            _ => {
                let r = self.reg_of(e.val);
                self.fetch(r, e.val);
                r
            }
        }
    }

    // A register with the value, to read and not to change.
    pub fn any_reg(&mut self, e: Expr) -> u32 {
        match e.val {
            Val::Var(r) => r,
            Val::Const(0) => 0,
            _ => self.to_reg(e),
        }
    }

    // A bool from a jump that would be taken if it is true.
    fn test_to(&mut self, r: u32, w: u32, e: Expr) {
        if e.yes != 0 || e.no != 0 {
            let yes = self.jump(w, e.yes);
            self.land(e.no);
            self.emit_a(LI, r, 0);
            let end = self.jump_on(0);
            self.land(yes);
            self.emit_a(LI, r, 1);
            self.land(end);
            return;
        }
        let mut b = w >> 4 & 15;
        let mut c = w & 15;
        let mut not = w & 0xFF00 == BN || w & 0xFF00 == BA;
        let mut op = if w & 0xFF00 == BL || w & 0xFF00 == BA { if w >> KIND_AT != 0 { SL } else { LT } } else { EQ };
        if w & 0xF000 == IE {
            b = w >> 8 & 15;
            // R2 may be what is tested
            c = 1;
            not = w & NOT != 0;
            op = EQ;
            self.number(1, w & 0x7F);
        }
        if b != r {
            self.emit_bc(MV, 3, b);
            b = 3;
        }
        self.emit_bc(op, b, c);
        if not && b == r {
            self.emit_a(LI, 1, 1);
            self.emit_bc(XR, r, 1);
        } else if not {
            self.emit_a(LI, r, 1);
            self.emit_bc(XR, r, b);
        } else if b != r {
            self.emit_bc(MV, r, b);
        }
    }

    // Write a value to a place, or to the register of a variable.
    pub fn set(&mut self, place: Val, e: Expr) {
        let ty = self.real(e.ty);
        if ty == NEVER || ty == UNIT {
            self.drop_value(e);
            return;
        }
        if !self.one[ty as usize] {
            self.used_up(e);
            self.copy_words(place, e.val, self.size[ty as usize]);
            return;
        }
        let top = self.top;
        if let Val::Var(r) = place {
            match e.val {
                Val::Const(n) => {
                    self.var_writes += 1;
                    self.number(r, n);
                    return;
                }
                Val::Var(_) | Val::Local(_) | Val::Fixed(_) | Val::At(_, _) => {
                    self.var_writes += 1;
                    self.fetch(r, e.val);
                    return;
                }
                _ => {}
            }
        }
        let r = self.any_reg(e);
        self.put(r, place);
        self.top = top;
    }

    // The end of an expression whose value isn't used.
    pub fn drop_value(&mut self, e: Expr) {
        self.land(e.yes);
        self.land(e.no);
    }

    // Make a bool a jump that isn't written yet.
    pub fn test(&mut self, e: Expr) -> Expr {
        self.check_value(e, BOOL);
        match e.val {
            Val::Test(_) | Val::Const(_) | Val::Unit => e,
            _ => {
                let r = self.any_reg(e);
                if self.is_temp(r) {
                    self.top = r - 1;
                }
                plain(Val::Test(IE | r << 8 | NOT), BOOL)
            }
        }
    }

    // Write the jump for when it is false, and let true run on. Gives the jumps for false.
    pub fn unless(&mut self, e: Expr) -> u32 {
        let e = self.test(e);
        let no = match e.val {
            Val::Test(w) => self.jump(not_jump(w), e.no),
            Val::Const(0) => self.jump(JX, e.no),
            _ => e.no,
        };
        self.land(e.yes);
        no
    }

    pub fn when(&mut self, e: Expr) -> u32 {
        let e = self.test(e);
        let yes = match e.val {
            Val::Test(w) => self.jump(w, e.yes),
            Val::Const(1) => self.jump(JX, e.yes),
            _ => e.yes,
        };
        self.land(e.no);
        yes
    }

    // Jump to a list if a register is not this number, or if it is.
    pub fn jump_if(&mut self, reg: u32, n: u32, equal: bool, list: u32) -> u32 {
        if n < 128 {
            return self.jump(IE | reg << 8 | n | if equal { 0 } else { NOT }, list);
        }
        self.number(1, n);
        self.jump(if equal { BE } else { BN } | reg << 4 | 1, list)
    }
}
