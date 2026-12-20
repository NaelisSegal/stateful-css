// Where things are in memory while the compiler runs. These are for a computer that has nothing
// else in it. The one in the operating system (os/) has other numbers here.

pub const ORIGIN: u16 = 0; // where the program will be when it runs
pub const REPORT: u16 = 0x9500; // what went wrong (0 is nothing), where, in which file; then the
                                // length of the code, and of the memory its main wants after it
pub const SOURCE: u16 = 0x9505; // holds the number of the first text file, or its address
pub const OUT: u16 = 0x9510; // the code
pub const MOST: u16 = 0x6000; // and how long it can be. The stack comes down to meet it.
pub const LIBRARY: u16 = 0; // the text file with the functions of an operating system, or 0
