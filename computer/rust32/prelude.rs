// as break const continue else enum false fn for if impl in let loop match mod mut pub return struct trait true use while self Self static super crate _ u8 u32 usize bool char str u16 i8 i16 i32 isize machine main derive Clone Copy PartialEq len as_bytes text text_len text_file load store copy halt call key __int __signed __unsigned move where Fn FnMut FnOnce type Iterator __iterator IntoIterator FromIterator os allow path clone Option Result Vec Box String Item next into_iter IntoIter iter iter_mut __Range __RangeInclusive __IntoIter __Iter __IterMut __OptionIter as_str vec __RangeFrom Target __own __times __empty __by_ref __Any Eq PartialOrd Ord DoubleEndedIterator ExactSizeIterator Default Send Sync heap size_of cast __take panic assert wrapping_add wrapping_sub wrapping_mul wrapping_neg wrapping_div wrapping_rem wrapping_shl wrapping_shr MIN MAX BITS __slice Debug assert_eq assert_ne unreachable todo unimplemented matches inline must_use Sized __Derived __rank __each __part __build __tag __default eq partial_cmp default clamp __add __add_assign __Ordering __min __max __swap __replace __taken std ops cmp mem fmt Ordering min max swap replace take Add add AddAssign add_assign Sub sub SubAssign sub_assign Mul mul MulAssign mul_assign Div div DivAssign div_assign Rem rem RemAssign rem_assign BitAnd bitand BitAndAssign bitand_assign BitOr bitor BitOrAssign bitor_assign BitXor bitxor BitXorAssign bitxor_assign Shl shl ShlAssign shl_assign Shr shr ShrAssign shr_assign Neg neg Not not Index index IndexMut index_mut Output 0 1 2 3 4 5 6 7 8 9 10 11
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
    pub fn default() -> Option<T> {
        None
    }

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

    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Option<U> {
        match self {
            Some(x) => Some(f(x)),
            None => None,
        }
    }

    pub fn and_then<U, F: FnOnce(T) -> Option<U>>(self, f: F) -> Option<U> {
        match self {
            Some(x) => f(x),
            None => None,
        }
    }

    pub fn filter<F: FnOnce(&T) -> bool>(self, f: F) -> Option<T> {
        match self {
            Some(x) => if f(&x) { Some(x) } else { None },
            None => None,
        }
    }

    pub fn unwrap_or_else<F: FnOnce() -> T>(self, f: F) -> T {
        match self {
            Some(x) => x,
            None => f(),
        }
    }

    pub fn map_or<U, F: FnOnce(T) -> U>(self, other: U, f: F) -> U {
        match self {
            Some(x) => f(x),
            None => other,
        }
    }

    pub fn is_some_and<F: FnOnce(T) -> bool>(self, f: F) -> bool {
        match self {
            Some(x) => f(x),
            None => false,
        }
    }

    pub fn or(self, other: Option<T>) -> Option<T> {
        match self {
            Some(x) => Some(x),
            None => other,
        }
    }

    pub fn or_else<F: FnOnce() -> Option<T>>(self, f: F) -> Option<T> {
        match self {
            Some(x) => Some(x),
            None => f(),
        }
    }

    pub fn ok_or_else<E, F: FnOnce() -> E>(self, f: F) -> Result<T, E> {
        match self {
            Some(x) => Ok(x),
            None => Err(f()),
        }
    }

    pub fn into_iter(self) -> __OptionIter<T> {
        __OptionIter { it: self }
    }

    pub fn copied(self) -> Option<T::Target> {
        match self {
            Some(x) => Some(*x),
            None => None,
        }
    }

    pub fn cloned(self) -> Option<T::Target> {
        match self {
            Some(x) => Some(x.clone()),
            None => None,
        }
    }

    pub fn iter_mut(&mut self) -> __OptionIter<&mut T> {
        __OptionIter { it: self.as_mut() }
    }

    pub fn iter(&self) -> __OptionIter<&T> {
        __OptionIter { it: self.as_ref() }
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
        let was = __take::<Option<T>>(cast::<usize>(self));
        *self = None;
        was
    }

    pub fn replace(&mut self, value: T) -> Option<T> {
        let was = __take::<Option<T>>(cast::<usize>(self));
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

    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Result<U, E> {
        match self {
            Ok(x) => Ok(f(x)),
            Err(e) => Err(e),
        }
    }

    pub fn map_err<O, F: FnOnce(E) -> O>(self, f: F) -> Result<T, O> {
        match self {
            Ok(x) => Ok(x),
            Err(e) => Err(f(e)),
        }
    }

    pub fn and_then<U, F: FnOnce(T) -> Result<U, E>>(self, f: F) -> Result<U, E> {
        match self {
            Ok(x) => f(x),
            Err(e) => Err(e),
        }
    }

    pub fn unwrap_or_else<F: FnOnce(E) -> T>(self, f: F) -> T {
        match self {
            Ok(x) => x,
            Err(e) => f(e),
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

// `use std::mem::swap;` and the like bring these in, without the __.
pub fn __swap<T>(a: &mut T, b: &mut T) {
    let was = __take::<T>(cast::<usize>(a));
    *a = __take::<T>(cast::<usize>(b));
    *b = was;
}

pub fn __replace<T>(place: &mut T, value: T) -> T {
    let was = __take::<T>(cast::<usize>(place));
    *place = value;
    was
}

pub fn __min<T: Ord>(a: T, b: T) -> T {
    if b < a { b } else { a }
}

pub fn __max<T: Ord>(a: T, b: T) -> T {
    if b < a { a } else { b }
}

// ---- what std's traits say ----

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum __Ordering {
    Less = -1,
    Equal = 0,
    Greater = 1,
}

impl __Ordering {
    pub fn reverse(self) -> __Ordering {
        match self {
            __Ordering::Less => __Ordering::Greater,
            __Ordering::Equal => __Ordering::Equal,
            __Ordering::Greater => __Ordering::Less,
        }
    }

    pub fn then(self, other: __Ordering) -> __Ordering {
        if self == __Ordering::Equal { other } else { self }
    }

    pub fn then_with<F: FnOnce() -> __Ordering>(self, f: F) -> __Ordering {
        if self == __Ordering::Equal { f() } else { self }
    }

    pub fn is_eq(self) -> bool {
        self == __Ordering::Equal
    }

    pub fn is_ne(self) -> bool {
        self != __Ordering::Equal
    }

    pub fn is_lt(self) -> bool {
        self == __Ordering::Less
    }

    pub fn is_gt(self) -> bool {
        self == __Ordering::Greater
    }

    pub fn is_le(self) -> bool {
        self != __Ordering::Greater
    }

    pub fn is_ge(self) -> bool {
        self != __Ordering::Less
    }
}

// What derive gives a type, and what a tuple or a number has. `Self` is the type. The words with __ are
// explained in check.rs: __each repeats what comes after it for each part.
pub struct __Derived<I> {
    it: I,
}

impl<__Derived> __Derived {
    pub fn eq(&self, other: &Self) -> bool {
        if __tag(self) != __tag(other) {
            return false;
        }
        __each {
            if self.__part != other.__part {
                return false;
            }
        };
        true
    }

    pub fn partial_cmp(&self, other: &Self) -> Option<__Ordering> {
        let a = __tag(self);
        let b = __tag(other);
        if a != b {
            return Some(if a < b { __Ordering::Less } else { __Ordering::Greater });
        }
        __each {
            let is = (&self.__part).partial_cmp(&other.__part);
            if is != Some(__Ordering::Equal) {
                return is;
            }
        };
        Some(__Ordering::Equal)
    }

    pub fn cmp(&self, other: &Self) -> __Ordering {
        let a = __tag(self);
        let b = __tag(other);
        if a != b {
            return if a < b { __Ordering::Less } else { __Ordering::Greater };
        }
        __each {
            let is = (&self.__part).cmp(&other.__part);
            if is != __Ordering::Equal {
                return is;
            }
        };
        __Ordering::Equal
    }

    // Is it less (1), equal (2) or more (4)?
    pub fn __rank(&self, other: &Self, which: u32) -> bool {
        match self.partial_cmp(other) {
            Some(is) => which >> (is as i32 + 1) as u32 & 1 != 0,
            None => false,
        }
    }

    pub fn max(self, other: Self) -> Self {
        if (&other).cmp(&self) == __Ordering::Less { self } else { other }
    }

    pub fn min(self, other: Self) -> Self {
        if (&other).cmp(&self) == __Ordering::Less { other } else { self }
    }

    pub fn clone(&self) -> Self {
        __build((&self.__part).clone())
    }

    pub fn default() -> Self {
        __build(__default())
    }
}

// One value, somewhere else.
pub struct Box<T> {
    at: u32,
}

impl<T> Box<T> {
    pub fn clone(&self) -> Box<T> {
        Box::new((&**self).clone())
    }

    pub fn new(value: T) -> Box<T> {
        let mut b: Box<T> = Box { at: alloc(size_of::<T>()) };
        *b = value;
        b
    }

    pub fn eq(&self, other: &Box<T>) -> bool {
        **self == **other
    }

    pub fn partial_cmp(&self, other: &Box<T>) -> Option<__Ordering> {
        (**self).partial_cmp(&**other)
    }

    pub fn cmp(&self, other: &Box<T>) -> __Ordering {
        (**self).cmp(&**other)
    }
}

// Values in a row, as many as were pushed. `at` is where its length is, and they come after it.
pub struct Vec<T> {
    at: u32,
    room: u32,
}

impl<T> Vec<T> {
    pub fn default() -> Vec<T> {
        Vec::new()
    }

    pub fn clone(&self) -> Vec<T> {
        self.to_vec()
    }

    pub fn new() -> Vec<T> {
        Vec::with_capacity(4)
    }

    pub fn __empty() -> Vec<T> {
        Vec::with_capacity(4)
    }

    pub fn __times(x: T, n: usize) -> Vec<T> {
        let mut all = Vec::with_capacity(n);
        for i in 1..n {
            all.push((&x).clone());
        }
        if n != 0 {
            all.push(x);
        }
        all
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
        Some(__take::<T>(self.at + 1 + (len - 1) * size_of::<T>()))
    }

    pub fn into_iter(self) -> __IntoIter<T> {
        let to = self.len();
        __IntoIter { all: self, from: 0, to }
    }

    fn from_iter<I: Iterator<Item = T>>(it: I) -> Vec<T> {
        let mut all: Vec<T> = Vec::new();
        for x in it {
            all.push(x);
        }
        all
    }

    pub fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        for x in it.into_iter() {
            self.push(x);
        }
    }

    pub fn extend_from_slice(&mut self, all: &[T]) {
        for i in 0..all.len() {
            self.push((&all[i]).clone());
        }
    }

    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut f: F) {
        let len = self.len();
        let size = size_of::<T>();
        let mut kept = 0;
        for i in 0..len {
            if f(&self[i]) {
                copy(self.at + 1 + i as u32 * size, self.at + 1 + kept * size, size);
                kept += 1;
            }
        }
        store(self.at, kept);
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
        let value = __take::<T>(at);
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
        self.push(__take::<T>(self.at + 1));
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
        let c = c as u32;
        if c < 128 {
            self.byte(c);
        } else {
            if c < 0x800 {
                self.byte(0xC0 | c >> 6);
            } else {
                if c < 0x10000 {
                    self.byte(0xE0 | c >> 12);
                } else {
                    self.byte(0xF0 | c >> 18);
                    self.byte(0x80 | c >> 12 & 63);
                }
                self.byte(0x80 | c >> 6 & 63);
            }
            self.byte(0x80 | c & 63);
        }
    }

    fn byte(&mut self, c: u32) {
        self.fit(1);
        let len = load(self.at);
        store(self.at + 1 + len, c);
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
        let mut it = self.chars();
        let c = it.next_back();
        let len = it.to as u32;
        store(self.at, len);
        c
    }

    pub fn clone(&self) -> String {
        String::from(self.as_str())
    }

    pub fn default() -> String {
        String::new()
    }

    pub fn partial_cmp(&self, other: &String) -> Option<__Ordering> {
        Some(self.cmp(other))
    }

    pub fn cmp(&self, other: &String) -> __Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }

    fn from_iter<I: Iterator<Item = char>>(it: I) -> String {
        let mut s = String::new();
        for c in it {
            s.push(c);
        }
        s
    }

    pub fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }

    pub fn __add(self, text: &str) -> String {
        let mut all = self;
        all.push_str(text);
        all
    }

    pub fn __add_assign(&mut self, text: &str) {
        self.push_str(text);
    }
}

// ---- numbers ----

// The methods that every number type has. `Self` is the type. wrapping_add and the like are in
// the compiler.
impl str {
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn chars<'a>(&'a self) -> __Chars<'a, u8> {
        __Chars { all: self.as_bytes(), from: 0, to: self.len() }
    }

    pub fn bytes<'a>(&'a self) -> __Cloned<__Iter<'a, u8>> {
        self.as_bytes().iter().cloned()
    }

    pub fn partial_cmp(&self, other: &str) -> Option<__Ordering> {
        Some(self.as_bytes().cmp(other.as_bytes()))
    }

    pub fn cmp(&self, other: &str) -> __Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }

    pub fn __rank(&self, other: &str, which: u32) -> bool {
        which >> (self.cmp(other) as i32 + 1) as u32 & 1 != 0
    }

    pub fn to_string(&self) -> String {
        String::from(self)
    }

    pub fn to_owned(&self) -> String {
        String::from(self)
    }
}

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
            all.push((&self[i]).clone());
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

    pub fn eq(&self, other: &[T]) -> bool {
        if self.len() != other.len() {
            return false;
        }
        for i in 0..self.len() {
            if self[i] != other[i] {
                return false;
            }
        }
        true
    }

    pub fn partial_cmp(&self, other: &[T]) -> Option<__Ordering> {
        let mut i = 0;
        while i < self.len() && i < other.len() {
            let is = (&self[i]).partial_cmp(&other[i]);
            if is != Some(__Ordering::Equal) {
                return is;
            }
            i += 1;
        }
        Some(self.len().cmp(&other.len()))
    }

    pub fn cmp(&self, other: &[T]) -> __Ordering {
        let mut i = 0;
        while i < self.len() && i < other.len() {
            let is = (&self[i]).cmp(&other[i]);
            if is != __Ordering::Equal {
                return is;
            }
            i += 1;
        }
        self.len().cmp(&other.len())
    }

    pub fn __rank(&self, other: &[T], which: u32) -> bool {
        match self.partial_cmp(other) {
            Some(is) => which >> (is as i32 + 1) as u32 & 1 != 0,
            None => false,
        }
    }

    pub fn sort_by<F: FnMut(&T, &T) -> __Ordering>(&mut self, mut f: F) {
        for i in 1..self.len() {
            let mut j = i;
            while j > 0 && f(&self[j], &self[j - 1]) == __Ordering::Less {
                self.swap(j, j - 1);
                j -= 1;
            }
        }
    }

    pub fn sort_unstable_by<F: FnMut(&T, &T) -> __Ordering>(&mut self, f: F) {
        self.sort_by(f);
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

    pub fn sort_by_key<K, F: FnMut(&T) -> K>(&mut self, mut f: F) {
        for i in 1..self.len() {
            let mut j = i;
            while j > 0 && f(&self[j]) < f(&self[j - 1]) {
                self.swap(j, j - 1);
                j -= 1;
            }
        }
    }

    pub fn __own(&self) -> Vec<T> {
        let size = size_of::<T>();
        let n = self.len();
        let all = Vec::with_capacity(n);
        if n != 0 {
            copy(cast::<u32>(&self[0]), all.at + 1, n as u32 * size);
        }
        store(all.at, n as u32);
        all
    }

    pub fn windows<'a>(&'a self, size: usize) -> __Pieces<'a, T> {
        assert!(size != 0);
        __Pieces { all: self, size, step: 1, from: 0, whole: true }
    }

    pub fn chunks<'a>(&'a self, size: usize) -> __Pieces<'a, T> {
        assert!(size != 0);
        __Pieces { all: self, size, step: size, from: 0, whole: false }
    }

    pub fn iter<'a>(&'a self) -> __Iter<'a, T> {
        __Iter { all: self, from: 0, to: self.len() }
    }

    pub fn iter_mut<'a>(&'a mut self) -> __IterMut<'a, T> {
        let to = self.len();
        __IterMut { all: self, from: 0, to }
    }

    pub fn sort_unstable(&mut self) {
        self.sort();
    }
}

// ---- iterators ----

// The compiler knows a type that has an Item as an iterator, and that it can do what is here.
// `__iterator` stands for its type.
pub struct __iterator<I> {
    iter: I,
}

impl<__iterator> __iterator {
    pub fn into_iter(self) -> Self {
        self
    }

    pub fn by_ref(&mut self) -> &mut Self {
        self
    }

    pub fn __by_ref<'b>(&'b mut self) -> __ByRef<'b, Self> {
        // it lasts as long as 'b, and what is in it as long as Self: the cast keeps these apart
        __ByRef { iter: cast::<&mut Self>(cast::<u32>(self)) }
    }

    pub fn map<B, F: FnMut(Self::Item) -> B>(self, f: F) -> __Map<Self, F> {
        __Map { iter: self, f }
    }

    pub fn filter<F: FnMut(&Self::Item) -> bool>(self, f: F) -> __Filter<Self, F> {
        __Filter { iter: self, f }
    }

    pub fn filter_map<B, F: FnMut(Self::Item) -> Option<B>>(self, f: F) -> __FilterMap<Self, F> {
        __FilterMap { iter: self, f }
    }

    pub fn take_while<F: FnMut(&Self::Item) -> bool>(self, f: F) -> __TakeWhile<Self, F> {
        __TakeWhile { iter: self, f, done: false }
    }

    pub fn skip_while<F: FnMut(&Self::Item) -> bool>(self, f: F) -> __SkipWhile<Self, F> {
        __SkipWhile { iter: self, f, done: false }
    }

    pub fn enumerate(self) -> __Enumerate<Self> {
        __Enumerate { iter: self, n: 0 }
    }

    pub fn rev(self) -> __Rev<Self> {
        let mut it = self;
        if false {
            it.next_back();
        }
        __Rev { iter: it }
    }

    pub fn take(self, n: usize) -> __Take<Self> {
        __Take { iter: self, n }
    }

    pub fn skip(self, n: usize) -> __Skip<Self> {
        __Skip { iter: self, n }
    }

    pub fn step_by(self, n: usize) -> __StepBy<Self> {
        assert!(n != 0);
        __StepBy { iter: self, n, first: true }
    }

    pub fn zip<U: IntoIterator>(self, other: U) -> __Zip<Self, U::IntoIter> {
        __Zip { a: self, b: other.into_iter() }
    }

    pub fn chain<U: IntoIterator<Item = Self::Item>>(self, other: U) -> __Chain<Self, U::IntoIter> {
        __Chain { a: self, b: other.into_iter(), second: false }
    }

    pub fn flatten(self) -> __Flatten<Self> {
        __Flatten { iter: self, now: None }
    }

    pub fn flat_map<B, F: FnMut(Self::Item) -> B>(self, f: F) -> __Flatten<__Map<Self, F>> {
        __Flatten { iter: __Map { iter: self, f }, now: None }
    }

    pub fn inspect<F: FnMut(&Self::Item)>(self, f: F) -> __Inspect<Self, F> {
        __Inspect { iter: self, f }
    }

    pub fn partition<B: FromIterator<Self::Item> + Extend, F: FnMut(&Self::Item) -> bool>(self, mut f: F) -> (B, B) {
        let mut yes: B = Vec::new();
        let mut no: B = Vec::new();
        for x in self {
            if f(&x) { yes.push(x); } else { no.push(x); }
        }
        (yes, no)
    }

    pub fn cloned(self) -> __Cloned<Self> {
        let mut it = self;
        if false {
            let x = it.next().unwrap().clone();
        }
        __Cloned { iter: it }
    }

    pub fn copied(self) -> __Copied<Self> {
        let mut it = self;
        if false {
            let x = *it.next().unwrap();
        }
        __Copied { iter: it }
    }

    pub fn peekable(self) -> __Peekable<Self> {
        __Peekable { iter: self, next: None }
    }

    pub fn collect<C: FromIterator<Self::Item>>(self) -> C {
        C::from_iter(self)
    }

    pub fn for_each<F: FnMut(Self::Item)>(self, mut f: F) {
        for x in self {
            f(x);
        }
    }

    pub fn fold<B, F: FnMut(B, Self::Item) -> B>(self, first: B, mut f: F) -> B {
        let mut all = first;
        for x in self {
            all = f(all, x);
        }
        all
    }

    pub fn reduce<F: FnMut(Self::Item, Self::Item) -> Self::Item>(self, mut f: F) -> Option<Self::Item> {
        let mut it = self;
        let mut all = it.next()?;
        for x in it {
            all = f(all, x);
        }
        Some(all)
    }

    pub fn sum<S: FromIterator<Self::Item>>(self) -> S {
        let mut n: S = 0;
        for x in self {
            n += x;
        }
        n
    }

    pub fn product<S: FromIterator<Self::Item>>(self) -> S {
        let mut n: S = 1;
        for x in self {
            n *= x;
        }
        n
    }

    pub fn count(self) -> usize {
        let mut n = 0;
        for x in self {
            n += 1;
        }
        n
    }

    pub fn last(self) -> Option<Self::Item> {
        let mut last = None;
        for x in self {
            last = Some(x);
        }
        last
    }

    pub fn nth(&mut self, n: usize) -> Option<Self::Item> {
        for i in 0..n {
            if self.next().is_none() {
                return None;
            }
        }
        self.next()
    }

    pub fn all<F: FnMut(Self::Item) -> bool>(&mut self, mut f: F) -> bool {
        while let Some(x) = self.next() {
            if !f(x) {
                return false;
            }
        }
        true
    }

    pub fn any<F: FnMut(Self::Item) -> bool>(&mut self, mut f: F) -> bool {
        while let Some(x) = self.next() {
            if f(x) {
                return true;
            }
        }
        false
    }

    pub fn find<F: FnMut(&Self::Item) -> bool>(&mut self, mut f: F) -> Option<Self::Item> {
        while let Some(x) = self.next() {
            if f(&x) {
                return Some(x);
            }
        }
        None
    }

    pub fn find_map<B, F: FnMut(Self::Item) -> Option<B>>(&mut self, mut f: F) -> Option<B> {
        while let Some(x) = self.next() {
            let found = f(x);
            if found.is_some() {
                return found;
            }
        }
        None
    }

    pub fn position<F: FnMut(Self::Item) -> bool>(&mut self, mut f: F) -> Option<usize> {
        let mut n = 0;
        while let Some(x) = self.next() {
            if f(x) {
                return Some(n);
            }
            n += 1;
        }
        None
    }

    // Of some that are the same: the first, and for max the last.
    pub fn min(self) -> Option<Self::Item> {
        let mut it = self;
        let mut best = it.next()?;
        for x in it {
            if x < best {
                best = x;
            }
        }
        Some(best)
    }

    pub fn max(self) -> Option<Self::Item> {
        let mut it = self;
        let mut best = it.next()?;
        for x in it {
            if !(x < best) {
                best = x;
            }
        }
        Some(best)
    }

    pub fn min_by_key<K, F: FnMut(&Self::Item) -> K>(self, mut f: F) -> Option<Self::Item> {
        let mut it = self;
        let mut best = it.next()?;
        let mut key = f(&best);
        for x in it {
            let k = f(&x);
            if k < key {
                best = x;
                key = k;
            }
        }
        Some(best)
    }

    pub fn max_by_key<K, F: FnMut(&Self::Item) -> K>(self, mut f: F) -> Option<Self::Item> {
        let mut it = self;
        let mut best = it.next()?;
        let mut key = f(&best);
        for x in it {
            let k = f(&x);
            if !(k < key) {
                best = x;
                key = k;
            }
        }
        Some(best)
    }
}

// a..b
#[derive(Clone)]
pub struct __Range<T> {
    pub start: T,
    pub end: T,
}

impl<T> Iterator for __Range<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.start < self.end {
            let n = self.start;
            self.start = n + 1;
            Some(n)
        } else {
            None
        }
    }
}

impl<T> __Range<T> {
    pub fn next_back(&mut self) -> Option<T> {
        if self.start < self.end {
            self.end -= 1;
            Some(self.end)
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        if self.start < self.end { (self.end - self.start) as usize } else { 0 }
    }

    pub fn is_empty(&self) -> bool {
        !(self.start < self.end)
    }

    pub fn contains(&self, n: &T) -> bool {
        self.start <= *n && *n < self.end
    }
}

// a..=b
#[derive(Clone)]
pub struct __RangeInclusive<T> {
    low: T,
    high: T,
    done: bool,
}

impl<T> Iterator for __RangeInclusive<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.is_empty() {
            return None;
        }
        let n = self.low;
        if n < self.high { self.low = n + 1; } else { self.done = true; }
        Some(n)
    }
}

impl<T> __RangeInclusive<T> {
    pub fn next_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let n = self.high;
        if self.low < n { self.high = n - 1; } else { self.done = true; }
        Some(n)
    }

    pub fn is_empty(&self) -> bool {
        self.done || self.high < self.low
    }

    pub fn contains(&self, n: &T) -> bool {
        self.low <= *n && *n <= self.high
    }
}

pub struct __Iter<'a, T> {
    all: &'a [T],
    from: usize,
    to: usize,
}

impl<'a, T> Iterator for __Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.from == self.to {
            return None;
        }
        self.from += 1;
        Some(&self.all[self.from - 1])
    }
}

impl<'a, T> __Iter<'a, T> {
    pub fn next_back(&mut self) -> Option<&'a T> {
        if self.from == self.to {
            return None;
        }
        self.to -= 1;
        Some(&self.all[self.to])
    }

    pub fn len(&self) -> usize {
        self.to - self.from
    }
}

pub struct __IterMut<'a, T> {
    all: &'a mut [T],
    from: usize,
    to: usize,
}

impl<'a, T> Iterator for __IterMut<'a, T> {
    type Item = &'a mut T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.from == self.to {
            return None;
        }
        self.from += 1;
        Some(cast::<&mut T>(cast::<u32>(&self.all[self.from - 1])))
    }
}

impl<'a, T> __IterMut<'a, T> {
    pub fn next_back(&mut self) -> Option<&'a mut T> {
        if self.from == self.to {
            return None;
        }
        self.to -= 1;
        Some(cast::<&mut T>(cast::<u32>(&self.all[self.to])))
    }

    pub fn len(&self) -> usize {
        self.to - self.from
    }
}

pub struct __IntoIter<T> {
    all: Vec<T>,
    from: usize,
    to: usize,
}

impl<T> Iterator for __IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.from == self.to {
            return None;
        }
        self.from += 1;
        Some(__take::<T>(cast::<u32>(&self.all[self.from - 1])))
    }
}

impl<T> __IntoIter<T> {
    pub fn next_back(&mut self) -> Option<T> {
        if self.from == self.to {
            return None;
        }
        self.to -= 1;
        Some(__take::<T>(cast::<u32>(&self.all[self.to])))
    }

    pub fn len(&self) -> usize {
        self.to - self.from
    }
}

pub struct __Map<I, F> {
    iter: I,
    f: F,
}

impl<B, I: Iterator, F: FnMut(I::Item) -> B> Iterator for __Map<I, F> {
    type Item = B;
    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(x) => Some((self.f)(x)),
            None => None,
        }
    }
}

impl<B, I: Iterator, F: FnMut(I::Item) -> B> __Map<I, F> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        match self.iter.next_back() {
            Some(x) => Some((self.f)(x)),
            None => None,
        }
    }
}

pub struct __Filter<I, F> {
    iter: I,
    f: F,
}

impl<I: Iterator, F: FnMut(&I::Item) -> bool> Iterator for __Filter<I, F> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(x) = self.iter.next() {
            if (self.f)(&x) {
                return Some(x);
            }
        }
        None
    }
}

impl<I: Iterator, F: FnMut(&I::Item) -> bool> __Filter<I, F> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(x) = self.iter.next_back() {
            if (self.f)(&x) {
                return Some(x);
            }
        }
        None
    }
}

pub struct __FilterMap<I, F> {
    iter: I,
    f: F,
}

impl<B, I: Iterator, F: FnMut(I::Item) -> Option<B>> Iterator for __FilterMap<I, F> {
    type Item = B;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(x) = self.iter.next() {
            let found = (self.f)(x);
            if found.is_some() {
                return found;
            }
        }
        None
    }
}

pub struct __TakeWhile<I, F> {
    iter: I,
    f: F,
    done: bool,
}

impl<I: Iterator, F: FnMut(&I::Item) -> bool> Iterator for __TakeWhile<I, F> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if !self.done {
            if let Some(x) = self.iter.next() {
                if (self.f)(&x) {
                    return Some(x);
                }
                self.done = true;
            }
        }
        None
    }
}

pub struct __SkipWhile<I, F> {
    iter: I,
    f: F,
    done: bool,
}

impl<I: Iterator, F: FnMut(&I::Item) -> bool> Iterator for __SkipWhile<I, F> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(x) = self.iter.next() {
            if self.done || !(self.f)(&x) {
                self.done = true;
                return Some(x);
            }
        }
        None
    }
}

pub struct __Enumerate<I> {
    iter: I,
    n: usize,
}

impl<I: Iterator> Iterator for __Enumerate<I> {
    type Item = (usize, I::Item);
    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(x) => {
                self.n += 1;
                Some((self.n - 1, x))
            }
            None => None,
        }
    }
}

impl<I: Iterator> __Enumerate<I> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        let left = self.iter.len();
        match self.iter.next_back() {
            Some(x) => Some((self.n + left - 1, x)),
            None => None,
        }
    }

    pub fn len(&self) -> usize {
        self.iter.len()
    }
}

pub struct __Rev<I> {
    iter: I,
}

impl<I: Iterator> Iterator for __Rev<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl<I: Iterator> __Rev<I> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    pub fn len(&self) -> usize {
        self.iter.len()
    }
}

pub struct __Take<I> {
    iter: I,
    n: usize,
}

impl<I: Iterator> Iterator for __Take<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        self.iter.next()
    }
}

pub struct __Skip<I> {
    iter: I,
    n: usize,
}

impl<I: Iterator> Iterator for __Skip<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        let n = self.n;
        self.n = 0;
        self.iter.nth(n)
    }
}

pub struct __StepBy<I> {
    iter: I,
    n: usize,
    first: bool,
}

impl<I: Iterator> Iterator for __StepBy<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        let n = if self.first { 0 } else { self.n - 1 };
        self.first = false;
        self.iter.nth(n)
    }
}

pub struct __Zip<A, B> {
    a: A,
    b: B,
}

impl<A: Iterator, B: Iterator> Iterator for __Zip<A, B> {
    type Item = (A::Item, B::Item);
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(a) = self.a.next() {
            if let Some(b) = self.b.next() {
                return Some((a, b));
            }
        }
        None
    }
}

pub struct __Chain<A, B> {
    a: A,
    b: B,
    second: bool,
}

impl<A: Iterator, B: Iterator<Item = A::Item>> Iterator for __Chain<A, B> {
    type Item = A::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if !self.second {
            let x = self.a.next();
            if x.is_some() {
                return x;
            }
            self.second = true;
        }
        self.b.next()
    }
}

pub struct __Cloned<I> {
    iter: I,
}

impl<'a, T, I: Iterator<Item = &'a T>> Iterator for __Cloned<I> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(x) => Some(x.clone()),
            None => None,
        }
    }
}

impl<'a, T, I: Iterator<Item = &'a T>> __Cloned<I> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        match self.iter.next_back() {
            Some(x) => Some(x.clone()),
            None => None,
        }
    }

    pub fn len(&self) -> usize {
        self.iter.len()
    }
}

pub struct __Copied<I> {
    iter: I,
}

impl<'a, T, I: Iterator<Item = &'a T>> Iterator for __Copied<I> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(x) => Some(*x),
            None => None,
        }
    }
}

impl<'a, T, I: Iterator<Item = &'a T>> __Copied<I> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        match self.iter.next_back() {
            Some(x) => Some(*x),
            None => None,
        }
    }

    pub fn len(&self) -> usize {
        self.iter.len()
    }
}

pub struct __Peekable<I> {
    iter: I,
    next: Option<Option<I::Item>>,
}

impl<I: Iterator> Iterator for __Peekable<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        match self.next.take() {
            Some(x) => x,
            None => self.iter.next(),
        }
    }
}

impl<I: Iterator> __Peekable<I> {
    pub fn peek(&mut self) -> Option<&I::Item> {
        if self.next.is_none() {
            self.next = Some(self.iter.next());
        }
        match &self.next {
            Some(x) => x.as_ref(),
            None => None,
        }
    }

    pub fn next_if<F: FnOnce(&I::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> {
        match self.next() {
            Some(x) => {
                if f(&x) {
                    return Some(x);
                }
                self.next = Some(Some(x));
            }
            None => self.next = Some(None),
        }
        None
    }
}

pub struct __Flatten<I> {
    iter: I,
    now: Option<I::Item::IntoIter>,
}

impl<I: Iterator> Iterator for __Flatten<I> {
    type Item = I::Item::IntoIter::Item;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(it) = &mut self.now {
                let x = it.next();
                if x.is_some() {
                    return x;
                }
            }
            match self.iter.next() {
                Some(all) => self.now = Some(all.into_iter()),
                None => return None,
            }
        }
    }
}

pub struct __Inspect<I, F> {
    iter: I,
    f: F,
}

impl<I: Iterator, F: FnMut(&I::Item)> Iterator for __Inspect<I, F> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        let x = self.iter.next()?;
        (self.f)(&x);
        Some(x)
    }
}

pub struct __OptionIter<T> {
    it: Option<T>,
}

impl<T> Iterator for __OptionIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        self.it.take()
    }
}

impl<T> __OptionIter<T> {
    pub fn next_back(&mut self) -> Option<T> {
        self.it.take()
    }

    pub fn len(&self) -> usize {
        if self.it.is_some() { 1 } else { 0 }
    }
}

// The windows or chunks of a slice.
pub struct __Pieces<'a, T> {
    all: &'a [T],
    size: usize,
    step: usize,
    from: usize,
    whole: bool,
}

impl<'a, T> Iterator for __Pieces<'a, T> {
    type Item = &'a [T];
    fn next(&mut self) -> Option<Self::Item> {
        let from = self.from;
        let left = self.all.len() - from;
        let mut size = self.size;
        if size > left {
            if self.whole || left == 0 {
                return None;
            }
            size = left;
        }
        self.from += if self.step < size { self.step } else { size };
        Some(&self.all[from..from + size])
    }
}

pub struct __Chars<'a, T> {
    all: &'a [T],
    from: usize,
    to: usize,
}

impl<'a, T> Iterator for __Chars<'a, T> {
    type Item = char;
    fn next(&mut self) -> Option<Self::Item> {
        if self.from == self.to {
            return None;
        }
        let mut c = self.all[self.from] as u32;
        self.from += 1;
        if c >= 128 {
            let more = if c < 0xE0 { 1 } else if c < 0xF0 { 2 } else { 3 };
            c = c & 63 >> more;
            for i in 0..more {
                c = c << 6 | self.all[self.from] as u32 & 63;
                self.from += 1;
            }
        }
        Some(cast::<char>(c))
    }
}

impl<'a, T> __Chars<'a, T> {
    pub fn next_back(&mut self) -> Option<char> {
        if self.from == self.to {
            return None;
        }
        self.to -= 1;
        let mut c = self.all[self.to] as u32;
        if c >= 128 {
            let mut shift = 6;
            let mut more = c;
            c = c & 63;
            while more < 0xC0 {
                self.to -= 1;
                more = self.all[self.to] as u32;
                c = c | (if more < 0xC0 { more & 63 } else if more < 0xE0 { more & 31 } else if more < 0xF0 { more & 15 } else { more & 7 }) << shift;
                shift += 6;
            }
        }
        Some(cast::<char>(c))
    }
}

// What more of them can do backwards, and how many are left.
impl<B, I: Iterator, F: FnMut(I::Item) -> B> __Map<I, F> {
    pub fn len(&self) -> usize {
        self.iter.len()
    }
}

impl<I: Iterator> __Take<I> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        while self.iter.len() > self.n {
            self.iter.next_back();
        }
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        self.iter.next_back()
    }

    pub fn len(&self) -> usize {
        let len = self.iter.len();
        if len < self.n { len } else { self.n }
    }
}

impl<I: Iterator> __Skip<I> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        if self.iter.len() > self.n { self.iter.next_back() } else { None }
    }

    pub fn len(&self) -> usize {
        let len = self.iter.len();
        if len > self.n { len - self.n } else { 0 }
    }
}

impl<A: Iterator, B: Iterator> __Zip<A, B> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        while self.a.len() > self.b.len() {
            self.a.next_back();
        }
        while self.b.len() > self.a.len() {
            self.b.next_back();
        }
        if let Some(a) = self.a.next_back() {
            if let Some(b) = self.b.next_back() {
                return Some((a, b));
            }
        }
        None
    }

    pub fn len(&self) -> usize {
        let a = self.a.len();
        let b = self.b.len();
        if a < b { a } else { b }
    }
}

impl<A: Iterator, B: Iterator<Item = A::Item>> __Chain<A, B> {
    pub fn next_back(&mut self) -> Option<Self::Item> {
        let x = self.b.next_back();
        if x.is_some() || self.second {
            return x;
        }
        self.a.next_back()
    }
}

// a..
#[derive(Clone)]
pub struct __RangeFrom<T> {
    pub start: T,
}

impl<T> Iterator for __RangeFrom<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        let n = self.start;
        self.start = n + 1;
        Some(n)
    }
}

pub struct __ByRef<'a, I> {
    iter: &'a mut I,
}

impl<'a, I: Iterator> Iterator for __ByRef<'a, I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

// What a type parameter can do is only known from its bounds while its fn is checked. These are
// the signatures for that, in the order of check.rs.
pub struct __Any {
    n: u32,
}

impl __Any {
    pub fn next(&mut self) -> Option<Self::Item> {}
    pub fn next_back(&mut self) -> Option<Self::Item> {}
    pub fn len(&self) -> usize {}
    pub fn into_iter(self) -> Self::IntoIter {}
    pub fn max(self, other: Self) -> Self {}
    pub fn min(self, other: Self) -> Self {}
}
