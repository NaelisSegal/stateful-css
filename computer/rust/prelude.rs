// What a program can use without saying where it is from: Option and Result here. The compiler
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
