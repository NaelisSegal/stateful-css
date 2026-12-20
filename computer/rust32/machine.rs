// What a program can ask of the computer, for when it is built by rustc and runs on a Mac or PC.
// On the computer itself each of these is one instruction, and the compiler knows them by name.
//
//   MACHINE_TEXT   the files that text() reads, with : between them. Nothing between two : is an empty file
//   MACHINE_KEYS   the keys that are pressed
//   MACHINE_OUT    where halt() writes all of memory, four bytes to a word
#![allow(dead_code)]
use std::cell::RefCell;

struct Machine {
    memory: Vec<u32>,
    files: Vec<Vec<u8>>,
    file: usize,
    keys: Vec<u8>,
}

thread_local! {
    static MACHINE: RefCell<Machine> = RefCell::new(Machine {
        memory: vec![0; 262144],
        files: std::env::var("MACHINE_TEXT").map(|f| f.split(':').map(|f| if f.is_empty() { Vec::new() } else { std::fs::read(f).unwrap() }).collect()).unwrap_or_default(),
        file: 0,
        keys: std::env::var("MACHINE_KEYS").map(|k| k.bytes().rev().collect()).unwrap_or_default(),
    });
}

/// The byte of the text at this place, or 0 past the end.
pub fn text(at: u32) -> u32 {
    MACHINE.with(|m| {
        let m = m.borrow();
        if m.file > 15 {
            return m.memory[(m.file + 1 + at as usize) & 0x3FFFF];
        }
        m.files.get(m.file).and_then(|f| f.get(at as usize)).copied().unwrap_or(0) as u32
    })
}

pub fn text_len() -> u32 {
    MACHINE.with(|m| {
        let m = m.borrow();
        if m.file > 15 {
            return m.memory[m.file];
        }
        u32::try_from(m.files.get(m.file).map_or(0, |f| f.len())).expect("the text is too long")
    })
}

/// Choose the file that text() and text_len() are about. From 16 on it is the address of a text
/// in memory: its length and then a word for each character, with zeros after the last.
pub fn text_file(n: u32) {
    MACHINE.with(|m| m.borrow_mut().file = (n & 0x3FFFF) as usize);
}

/// Wait for a key. Here they come from MACHINE_KEYS, and the program ends when there are no more.
pub fn key() -> u32 {
    let next = MACHINE.with(|m| m.borrow_mut().keys.pop());
    match next {
        Some(c) => c as u32,
        None => halt(),
    }
}

/// Run a program that is in memory at this place. There is no such thing here.
pub fn call(_at: u32) -> u32 {
    unimplemented!()
}

pub fn load(at: u32) -> u32 {
    MACHINE.with(|m| m.borrow().memory[(at & 0x3FFFF) as usize])
}

/// The panel shows the word at 3FFFF, so here it is printed.
pub fn store(at: u32, word: u32) {
    if at & 0x3FFFF == 0x3FFFF {
        println!("{}", word);
    }
    MACHINE.with(|m| m.borrow_mut().memory[(at & 0x3FFFF) as usize] = word);
}

/// Copy words of memory. The two places can overlap.
pub fn copy(from: u32, to: u32, count: u32) {
    MACHINE.with(|m| m.borrow_mut().memory.copy_within(from as usize..from as usize + count as usize, to as usize));
}

/// A program here has to end with this one, or memory isn't written out.
pub fn halt() -> ! {
    if let Ok(f) = std::env::var("MACHINE_OUT") {
        let bytes: Vec<u8> = MACHINE.with(|m| m.borrow().memory.iter().flat_map(|w| w.to_le_bytes()).collect());
        std::fs::write(f, bytes).unwrap();
    }
    std::process::exit(0)
}
