# A small operating system

A command line, files, an editor and a Rust compiler, on the [clocked computer](../c12-clock/README.md).
It is [written in Rust](main.rs), in the part of Rust that [the compiler here](../rust/README.md)
can compile. The page has no JavaScript.

Open `index.html` in a recent Chrome and click the keys. Type `help` and Enter.

| Command | |
| --- | --- |
| `list` | the files |
| `edit name` | change a file, or make a new one |
| `run name` | compile it and run it |
| `delete name` | |
| `clear` | empty the screen |

The first letter is enough: `r hello`. Shift makes the next letter a capital. Shift and then `/`,
`6`, `4`, `-` or `'` gives `?`, `^`, `$`, `~` or a backquote. In the editor, Enter keeps the indent and Esc goes back.
A line can be 39 characters long, as wide as the screen; the editor says *Line full* at the bottom when
it is, and Rust lets you break a line anywhere between words.

Compiling the shortest example takes about 40 seconds, and the longest, `draw`, about 100. Running a
program again without changing it starts at once. **Undo** takes back a click, also while a program
runs, which is how you stop one that never ends. The page has 1,000 clicks.

Your files are in the computer's memory, and that comes from the clicks. A copy of the live page,
with its open attributes, has them all and plays the clicks again when you open it.

**Restart**, and a program that stops with a fault such as a full stack, start the system again and
keep your files, also one you were in the middle of editing. Opening the page again, or Undo, plays
every click from the start, so they get slower the longer you use one page.

## Programs

```rust
use os::*;

fn main() {
    print("Hello from Rust!\n");
}
```

`use os::*;` brings in [os.rs](os.rs): `print`, `number`, `put`, `clear`, `go`, `dot`,
`read_key`, `read_number`, `random` and the names of the keys. They are the system's own
functions, so a program doesn't carry a copy. The examples are in [programs/](programs).

`Option`, `Result`, `Box`, `Vec` and `String` are there too, from [prelude.rs](prelude.rs). A
program that uses them takes longer to compile, as the compiler reads that file: about a
million instructions for a small one.

A program gets about 14,700 words for its code, its variables and what its `Vec`s hold. Only one
runs at a time, and nothing stops it from writing over the system or the files. Restart doesn't help
then, but Undo does.

## How it works

The system keeps a copy of its list of files at 1600, and the files from 1740. When it starts it
looks there first, and keeps the files if the copy makes sense.

The screen is 800 words of memory from DCE0, 40 across and 20 down. CSS counters show them as
characters. A word of 256 to 271 is one of the sixteen ways to fill the quarters of a cell, which
makes 80 by 40 dots.

`run` writes down where the file's text is and calls the compiler, which is another program in
memory. If there is no error it calls what the compiler made. A program returns to the system when
its `main` ends, and also if it panics.

For `use os::*;` the compiler looks up a name when a program uses it, in [library.rs](library.rs).
That is a list of what is in os.rs, with the address of each function. All its lines are as long, so
finding one is quick.

## Building and checking

```sh
node computer/os/seed.mjs          # boot.hex, library.rs, prelude.rs, with the compiler built by rustc
node computer/os/build.mjs         # the page
node computer/tests/os.mjs         # on the model: 20,000 random keys in the editor, files, programs
node computer/tests/os-page.mjs    # the page against the model, in headless Chrome
```

The compiler in `boot.hex` is the same source as in [rust/compiler](../rust/compiler/main.rs), with
smaller tables and other addresses, compiled by itself. In the tests, what it makes of a program has
to be what the one built by rustc makes, and rustc's own version of the program has to leave the same
on the screen.
