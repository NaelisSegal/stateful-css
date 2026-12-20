// as break const continue else enum false fn for if impl in let loop match mod mut pub return struct trait true use while self Self static super crate _ u8 u32 usize bool char str u16 i8 i16 i32 isize machine main derive Clone Copy PartialEq len as_bytes text text_len text_file load store copy halt call key __int __signed __unsigned move where Fn FnMut FnOnce os allow path clone Option Result Vec Box String heap size_of cast take panic assert wrapping_add wrapping_sub wrapping_mul wrapping_neg wrapping_div wrapping_rem wrapping_shl wrapping_shr MIN MAX BITS __slice 0 1 2 3 4 5 6 7 8 9 10 11
// The line above is the compiler's: the words it knows, in the order of their numbers in main.rs.
//
// What a program can use without saying where it is from: Option, Result, Box, Vec and String. The compiler
// reads this file when a program uses a name that it doesn't have itself, and compiles only the
// functions that are called. It is written for this compiler. A real Rust has its own.

#[derive(Clone, Copy, PartialEq)]
pub enum Option<T> {
    None,
    Some(T),
}

impl<T> Option<T> {
    pub fn clone(&self) -> Option<T> {
        match self {
            Some(a) => Some(a.clone()),
            None => None,
        }
    }

    pub fn is_some(&self) -> bool {
        match self {
            Some(_) => true,
            None => false,
        }
    }

    pub fn is_none(&self) -> bool {
        !self.is_some()
    }

    pub fn unwrap(self) -> T {
        match self {
            Some(x) => x,
            None => panic!(),
        }
    }

    pub fn expect(self, why: &str) -> T {
        self.unwrap()
    }

    pub fn unwrap_or(self, other: T) -> T {
        match self {
            Some(x) => x,
            None => other,
        }
    }

    pub fn ok_or<E>(self, err: E) -> Result<T, E> {
        match self {
            Some(x) => Ok(x),
            None => Err(err),
        }
    }

    pub fn as_ref(&self) -> Option<&T> {
        match self {
            Some(x) => Some(x),
            None => None,
        }
    }

    pub fn as_mut(&mut self) -> Option<&mut T> {
        match self {
            Some(x) => Some(x),
            None => None,
        }
    }

    // Leaves a None, and gives what was there.
    pub fn take(&mut self) -> Option<T> {
        let was = take::<Option<T>>(cast::<usize>(self));
        *self = None;
        was
    }

    pub fn replace(&mut self, value: T) -> Option<T> {
        let was = take::<Option<T>>(cast::<usize>(self));
        *self = Some(value);
        was
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}

impl<T, E> Result<T, E> {
    pub fn clone(&self) -> Result<T, E> {
        match self {
            Ok(a) => Ok(a.clone()),
            Err(e) => Err(e.clone()),
        }
    }

    pub fn is_ok(&self) -> bool {
        match self {
            Ok(_) => true,
            Err(_) => false,
        }
    }

    pub fn is_err(&self) -> bool {
        !self.is_ok()
    }

    pub fn unwrap(self) -> T {
        match self {
            Ok(x) => x,
            Err(_) => panic!(),
        }
    }

    pub fn expect(self, why: &str) -> T {
        self.unwrap()
    }

    pub fn unwrap_err(self) -> E {
        match self {
            Ok(_) => panic!(),
            Err(e) => e,
        }
    }

    pub fn unwrap_or(self, other: T) -> T {
        match self {
            Ok(x) => x,
            Err(_) => other,
        }
    }

    pub fn ok(self) -> Option<T> {
        match self {
            Ok(x) => Some(x),
            Err(_) => None,
        }
    }

    pub fn err(self) -> Option<E> {
        match self {
            Ok(_) => None,
            Err(e) => Some(e),
        }
    }
}

// ---- memory that is asked for while the program runs ----

// The free memory starts after the program's own and goes up, towards the stack. What was
// given is not taken back.
// Where that memory ends, or 0 if it goes on up to the stack. An operating system has its own
// copy of this file with another number here.
const HEAP_END: u32 = 0;

fn alloc(words: u32) -> u32 {
    let here = [0u32; 1];
    let at = load(heap());
    let mut end = HEAP_END;
    if end == 0 {
        end = cast::<u32>(&here) - 64;
    }
    if words > end - at {
        panic!();
    }
    store(heap(), at + words);
    at
}

fn copy(from: u32, to: u32, words: u32) {
    for i in 0..words {
        store(to + i, load(from + i));
    }
}

// One value, somewhere else.
pub struct Box<T> {
    at: u32,
}

impl<T> Box<T> {
    pub fn clone(&self) -> Box<T> {
        let inner: &T = cast::<&T>(self.at);
        Box::new(inner.clone())
    }

    pub fn new(value: T) -> Box<T> {
        let mut b: Box<T> = Box { at: alloc(size_of::<T>()) };
        *b = value;
        b
    }
}

// Values in a row, as many as were pushed. `at` is where its length is, and they come after it.
pub struct Vec<T> {
    at: u32,
    room: u32,
}

impl<T> Vec<T> {
    pub fn clone(&self) -> Vec<T> {
        self.to_vec()
    }

    pub fn new() -> Vec<T> {
        Vec::with_capacity(4)
    }

    pub fn with_capacity(room: usize) -> Vec<T> {
        let at = alloc(room as u32 * size_of::<T>() + 1);
        store(at, 0);
        Vec { at, room: room as u32 }
    }

    pub fn len(&self) -> usize {
        load(self.at) as usize
    }

    pub fn is_empty(&self) -> bool {
        load(self.at) == 0
    }

    pub fn capacity(&self) -> usize {
        self.room as usize
    }

    pub fn push(&mut self, value: T) {
        let len = load(self.at);
        if len == self.room {
            let room = len * 2 + 4;
            let at = alloc(room * size_of::<T>() + 1);
            copy(self.at, at, len * size_of::<T>() + 1);
            self.at = at;
            self.room = room;
        }
        store(self.at, len + 1);
        self[len as usize] = value;
    }

    pub fn pop(&mut self) -> Option<T> {
        let len = load(self.at);
        if len == 0 {
            return None;
        }
        store(self.at, len - 1);
        Some(take::<T>(self.at + 1 + (len - 1) * size_of::<T>()))
    }

    pub fn clear(&mut self) {
        store(self.at, 0);
    }

    pub fn truncate(&mut self, len: usize) {
        if (len as u32) < load(self.at) {
            store(self.at, len as u32);
        }
    }

    // Takes one out, and the ones after it move up.
    pub fn remove(&mut self, i: usize) -> T {
        let len = load(self.at);
        if i as u32 >= len {
            panic!();
        }
        let size = size_of::<T>();
        let at = self.at + 1 + i as u32 * size;
        let value = take::<T>(at);
        copy(at + size, at, (len - 1 - i as u32) * size);
        store(self.at, len - 1);
        value
    }

    pub fn insert(&mut self, i: usize, value: T) {
        let len = load(self.at);
        if i as u32 > len {
            panic!();
        }
        // one more at the end makes the room, and then they move down
        let size = size_of::<T>();
        self.push(take::<T>(self.at + 1));
        let mut at = self.at + 1 + len * size;
        let to = self.at + 1 + i as u32 * size;
        while at > to {
            at -= 1;
            store(at + size, load(at));
        }
        self[i] = value;
    }
}

// Text that can grow. Where `at` is, it is as a str is: its length, then its characters.
pub struct String {
    at: u32,
    room: u32,
}

impl String {
    pub fn new() -> String {
        let at = alloc(9);
        store(at, 0);
        String { at, room: 8 }
    }

    pub fn from(text: &str) -> String {
        let mut s = String::new();
        s.push_str(text);
        s
    }

    pub fn len(&self) -> usize {
        load(self.at) as usize
    }

    pub fn is_empty(&self) -> bool {
        load(self.at) == 0
    }

    pub fn as_str(&self) -> &str {
        cast::<&str>(self.at)
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.as_str().as_bytes()
    }

    pub fn clear(&mut self) {
        store(self.at, 0);
    }

    fn fit(&mut self, more: u32) {
        let len = load(self.at);
        if len + more > self.room {
            let room = (len + more) * 2;
            let at = alloc(room + 1);
            copy(self.at, at, len + 1);
            self.at = at;
            self.room = room;
        }
    }

    pub fn push(&mut self, c: char) {
        self.fit(1);
        let len = load(self.at);
        store(self.at + 1 + len, c as u32);
        store(self.at, len + 1);
    }

    pub fn push_str(&mut self, text: &str) {
        let more = text.len() as u32;
        self.fit(more);
        let len = load(self.at);
        copy(cast::<u32>(text) + 1, self.at + 1 + len, more);
        store(self.at, len + more);
    }

    pub fn pop(&mut self) -> Option<char> {
        let len = load(self.at);
        if len == 0 {
            return None;
        }
        store(self.at, len - 1);
        Some(cast::<char>(load(self.at + len)))
    }

    pub fn clone(&self) -> String {
        String::from(self.as_str())
    }

    pub fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

// ---- numbers ----

// The methods that every number type has. `Self` is the type. wrapping_add and the like are in
// the compiler.
pub struct __int {
    n: u32,
}

impl __int {
    pub fn min(self, other: Self) -> Self {
        if other < self { other } else { self }
    }

    pub fn max(self, other: Self) -> Self {
        if other < self { self } else { other }
    }

    pub fn clamp(self, low: Self, high: Self) -> Self {
        assert!(low <= high);
        if self < low { low } else if self > high { high } else { self }
    }

    pub fn pow(self, by: u32) -> Self {
        let mut n: Self = 1;
        let mut square = self;
        let mut left = by;
        while left != 0 {
            if left & 1 == 1 {
                n *= square;
            }
            left >>= 1;
            if left != 0 {
                square *= square;
            }
        }
        n
    }

    pub fn rem_euclid(self, by: Self) -> Self {
        let left = self % by;
        if left < 0 { if by < 0 { left - by } else { left + by } } else { left }
    }

    pub fn div_euclid(self, by: Self) -> Self {
        let n = self / by;
        if self % by < 0 { if by > 0 { n - 1 } else { n + 1 } } else { n }
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        let sum = self.wrapping_add(other);
        if (other < 0) != (sum < self) { None } else { Some(sum) }
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let rest = self.wrapping_sub(other);
        if other != 0 && (other < 0) == (rest < self) { None } else { Some(rest) }
    }

    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let n = self.wrapping_mul(other);
        if other != 0 && (n.wrapping_div(other) != self || n < 0 && (self < 0) == (other < 0)) { None } else { Some(n) }
    }

    pub fn checked_div(self, other: Self) -> Option<Self> {
        if other == 0 || self < 0 && other < 0 && self.wrapping_div(other) < 0 { None } else { Some(self.wrapping_div(other)) }
    }

    pub fn checked_rem(self, other: Self) -> Option<Self> {
        if other == 0 || self < 0 && other < 0 && self.wrapping_div(other) < 0 { None } else { Some(self.wrapping_rem(other)) }
    }

    pub fn saturating_add(self, other: Self) -> Self {
        match self.checked_add(other) {
            Some(n) => n,
            None => if other < 0 { Self::MIN } else { Self::MAX },
        }
    }

    pub fn saturating_sub(self, other: Self) -> Self {
        match self.checked_sub(other) {
            Some(n) => n,
            None => if other < 0 { Self::MAX } else { Self::MIN },
        }
    }

    pub fn saturating_mul(self, other: Self) -> Self {
        match self.checked_mul(other) {
            Some(n) => n,
            None => if (self < 0) == (other < 0) { Self::MAX } else { Self::MIN },
        }
    }

    pub fn count_ones(self) -> u32 {
        let mut n = 0;
        for i in 0..Self::BITS {
            n += self as u32 >> i & 1;
        }
        n
    }

    pub fn leading_zeros(self) -> u32 {
        let mut n = 0;
        while n < Self::BITS && self as u32 >> Self::BITS - 1 - n & 1 == 0 {
            n += 1;
        }
        n
    }

    pub fn trailing_zeros(self) -> u32 {
        let mut n = 0;
        while n < Self::BITS && self as u32 >> n & 1 == 0 {
            n += 1;
        }
        n
    }

    pub fn count_zeros(self) -> u32 {
        Self::BITS - self.count_ones()
    }

    pub fn leading_ones(self) -> u32 {
        (!self).leading_zeros()
    }

    pub fn trailing_ones(self) -> u32 {
        (!self).trailing_zeros()
    }

    pub fn wrapping_pow(self, by: u32) -> Self {
        let mut n: Self = 1;
        let mut square = self;
        let mut left = by;
        while left != 0 {
            if left & 1 == 1 {
                n = n.wrapping_mul(square);
            }
            left >>= 1;
            square = square.wrapping_mul(square);
        }
        n
    }

    pub fn checked_pow(self, by: u32) -> Option<Self> {
        let mut n: Self = 1;
        let mut left = by;
        // these can be raised for ever
        if self == 0 || self == 1 {
            return if by == 0 { Some(1) } else { Some(self) };
        }
        if self < 0 && self.wrapping_add(1) == 0 {
            return if by & 1 == 0 { Some(1) } else { Some(self) };
        }
        while left != 0 {
            match n.checked_mul(self) {
                Some(next) => n = next,
                None => return None,
            }
            left -= 1;
        }
        Some(n)
    }

    pub fn checked_neg(self) -> Option<Self> {
        let zero: Self = 0;
        zero.checked_sub(self)
    }

    // The power of two below it
    pub fn ilog2(self) -> u32 {
        assert!(self > 0);
        Self::BITS - 1 - self.leading_zeros()
    }

    pub fn isqrt(self) -> Self {
        assert!(self >= 0);
        let mut low: Self = 0;
        let mut high = self;
        while low < high {
            let half = high - (high - low) / 2;
            if half <= self / half {
                low = half;
            } else {
                high = half - 1;
            }
        }
        low
    }
}

// The ones for types with a sign
pub struct __signed {
    n: u32,
}

impl __signed {
    pub fn abs(self) -> Self {
        if self < 0 { -self } else { self }
    }

    pub fn signum(self) -> Self {
        if self < 0 { -1 } else if self == 0 { 0 } else { 1 }
    }

    pub fn is_negative(self) -> bool {
        self < 0
    }

    pub fn is_positive(self) -> bool {
        self > 0
    }
}

// and for types without.
pub struct __unsigned {
    n: u32,
}

impl __unsigned {
    pub fn abs_diff(self, other: Self) -> Self {
        if self < other { other - self } else { self - other }
    }

    pub fn is_power_of_two(self) -> bool {
        self.count_ones() == 1
    }

    pub fn next_power_of_two(self) -> Self {
        let mut n: Self = 1;
        while n < self {
            n *= 2;
        }
        n
    }

    pub fn is_multiple_of(self, other: Self) -> bool {
        if other == 0 { self == 0 } else { self % other == 0 }
    }

    pub fn div_ceil(self, by: Self) -> Self {
        if self % by == 0 { self / by } else { self / by + 1 }
    }

    pub fn rotate_left(self, by: u32) -> Self {
        self.wrapping_shl(by) | self.wrapping_shr(Self::BITS - by % Self::BITS)
    }

    pub fn rotate_right(self, by: u32) -> Self {
        self.wrapping_shr(by) | self.wrapping_shl(Self::BITS - by % Self::BITS)
    }
}

// ---- slices ----

pub struct __slice<T> {
    n: T,
}

impl<T> [T] {
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        if i < self.len() { Some(&self[i]) } else { None }
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        if i < self.len() { Some(&mut self[i]) } else { None }
    }

    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }

    pub fn last(&self) -> Option<&T> {
        if self.len() == 0 { None } else { Some(&self[self.len() - 1]) }
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        let size = size_of::<T>();
        let one = cast::<u32>(&self[a]);
        let two = cast::<u32>(&self[b]);
        for i in 0..size {
            let word = load(one + i);
            store(one + i, load(two + i));
            store(two + i, word);
        }
    }

    pub fn reverse(&mut self) {
        let len = self.len();
        for i in 0..len / 2 {
            self.swap(i, len - 1 - i);
        }
    }

    pub fn fill(&mut self, value: T) {
        for i in 0..self.len() {
            self[i] = value;
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        for i in 0..self.len() {
            if self[i] == *value {
                return true;
            }
        }
        false
    }

    pub fn copy_from_slice(&mut self, other: &[T]) {
        assert!(self.len() == other.len());
        for i in 0..other.len() {
            self[i] = other[i];
        }
    }

    pub fn to_vec(&self) -> Vec<T> {
        let mut all: Vec<T> = Vec::with_capacity(self.len());
        for i in 0..self.len() {
            all.push(self[i].clone());
        }
        all
    }

    pub fn split_at(&self, at: usize) -> (&[T], &[T]) {
        (&self[..at], &self[at..])
    }

    pub fn starts_with(&self, other: &[T]) -> bool {
        if other.len() > self.len() {
            return false;
        }
        for i in 0..other.len() {
            if self[i] != other[i] {
                return false;
            }
        }
        true
    }

    // Equal ones stay in their order.
    pub fn sort(&mut self) {
        for i in 1..self.len() {
            let mut j = i;
            while j > 0 && self[j] < self[j - 1] {
                self.swap(j, j - 1);
                j -= 1;
            }
        }
    }

    pub fn sort_unstable(&mut self) {
        self.sort();
    }
}
