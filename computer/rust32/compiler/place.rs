// Where things are in memory while the compiler runs. These are for a computer that has nothing
// else in it. The one in the operating system (os/) has other numbers here.

pub const ORIGIN: u32 = 0; // where the program will be when it runs
pub const REPORT: u32 = 0x20000; // what went wrong (0 is nothing), where, in which file; then the
                                // length of the code, and of the memory its main wants after it
pub const SOURCE: u32 = 0x20005; // holds the number of the first text file, or its address
pub const OUT: u32 = 0x20010; // the code
pub const MOST: u32 = 0x17FF0; // and how long it can be. The stack comes down to meet it.
pub const LIBRARY: u32 = 0; // the text file with the functions of an operating system, or 0
pub const PRELUDE: u32 = 14; // the text file with Option, Vec and the like, which is read when a program names one
