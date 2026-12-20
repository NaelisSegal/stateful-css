// as break const continue else enum false fn for if impl in let loop match mod mut pub return struct trait true use while self Self static super crate _ u8 u16 usize bool char str machine main derive Clone Copy PartialEq len as_bytes text text_len text_file load store copy halt call key os allow path clone Option Result Vec Box heap size_of cast take panic assert 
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
const HEAP_END: u16 = 56496;

fn alloc(words: u16) -> u16 {
    let here = [0u16; 1];
    let at = load(heap());
    let mut end = HEAP_END;
    if end == 0 {
        end = cast::<u16>(&here) - 64;
    }
    if words > end - at {
        panic!();
    }
    store(heap(), at + words);
    at
}

fn copy(from: u16, to: u16, words: u16) {
    for i in 0..words {
        store(to + i, load(from + i));
    }
}

// One value, somewhere else.
pub struct Box<T> {
    at: u16,
}

impl<T> Box<T> {
    pub fn new(value: T) -> Box<T> {
        let mut b: Box<T> = Box { at: alloc(size_of::<T>()) };
        *b = value;
        b
    }
}

// Values in a row, as many as were pushed. `at` is where its length is, and they come after it.
pub struct Vec<T> {
    at: u16,
    room: u16,
}

impl<T> Vec<T> {
    pub fn new() -> Vec<T> {
        Vec::with_capacity(4)
    }

    pub fn with_capacity(room: usize) -> Vec<T> {
        let at = alloc(room as u16 * size_of::<T>() + 1);
        store(at, 0);
        Vec { at, room: room as u16 }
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
        if (len as u16) < load(self.at) {
            store(self.at, len as u16);
        }
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        if (i as u16) < load(self.at) {
            Some(&self[i])
        } else {
            None
        }
    }

    pub fn last(&self) -> Option<&T> {
        let len = load(self.at);
        if len == 0 {
            return None;
        }
        Some(&self[len as usize - 1])
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        let size = size_of::<T>();
        if a as u16 >= load(self.at) {
            panic!();
        }
        let first = take::<T>(self.at + 1 + a as u16 * size);
        self[a] = take::<T>(self.at + 1 + b as u16 * size);
        self[b] = first;
    }

    // Takes one out, and the ones after it move up.
    pub fn remove(&mut self, i: usize) -> T {
        let len = load(self.at);
        if i as u16 >= len {
            panic!();
        }
        let size = size_of::<T>();
        let at = self.at + 1 + i as u16 * size;
        let value = take::<T>(at);
        copy(at + size, at, (len - 1 - i as u16) * size);
        store(self.at, len - 1);
        value
    }

    pub fn insert(&mut self, i: usize, value: T) {
        let len = load(self.at);
        if i as u16 > len {
            panic!();
        }
        // one more at the end makes the room, and then they move down
        let size = size_of::<T>();
        self.push(take::<T>(self.at + 1));
        let mut at = self.at + 1 + len * size;
        let to = self.at + 1 + i as u16 * size;
        while at > to {
            at -= 1;
            store(at + size, load(at));
        }
        self[i] = value;
    }
}

// Text that can grow. Where `at` is, it is as a str is: its length, then its characters.
pub struct String {
    at: u16,
    room: u16,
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
        cast::<&[u8]>(self.at)
    }

    pub fn clear(&mut self) {
        store(self.at, 0);
    }

    fn fit(&mut self, more: u16) {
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
        store(self.at + 1 + len, c as u16);
        store(self.at, len + 1);
    }

    pub fn push_str(&mut self, text: &str) {
        let more = text.len() as u16;
        self.fit(more);
        let len = load(self.at);
        copy(cast::<u16>(text) + 1, self.at + 1 + len, more);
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
