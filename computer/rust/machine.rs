// What a program can ask of the computer, for when it is built by rustc and runs on a Mac or PC.
// On the computer itself each of these is one instruction, and the compiler knows them by name.
//
//   MACHINE_TEXT   the file that text() reads
//   MACHINE_OUT    where halt() writes all of memory, two bytes to a word
#![allow(dead_code)]
use std::cell::RefCell;

struct Machine {
    memory: Vec<u16>,
    text: Vec<u8>,
}

thread_local! {
    static MACHINE: RefCell<Machine> = RefCell::new(Machine {
        memory: vec![0; 65536],
        text: std::env::var("MACHINE_TEXT").map(|f| std::fs::read(f).unwrap()).unwrap_or_default(),
    });
}

/// The byte of the text at this place, or 0 past the end.
pub fn text(at: u16) -> u16 {
    MACHINE.with(|m| m.borrow().text.get(at as usize).copied().unwrap_or(0) as u16)
}

pub fn text_len() -> u16 {
    MACHINE.with(|m| u16::try_from(m.borrow().text.len()).expect("the text is too long"))
}

pub fn load(at: u16) -> u16 {
    MACHINE.with(|m| m.borrow().memory[at as usize])
}

/// The panel shows the word at FFFF, so here it is printed.
pub fn store(at: u16, word: u16) {
    if at == 0xFFFF {
        println!("{}", word);
    }
    MACHINE.with(|m| m.borrow_mut().memory[at as usize] = word);
}

/// A program here has to end with this one, or memory isn't written out.
pub fn halt() -> ! {
    if let Ok(f) = std::env::var("MACHINE_OUT") {
        let bytes: Vec<u8> = MACHINE.with(|m| m.borrow().memory.iter().flat_map(|w| w.to_le_bytes()).collect());
        std::fs::write(f, bytes).unwrap();
    }
    std::process::exit(0)
}
