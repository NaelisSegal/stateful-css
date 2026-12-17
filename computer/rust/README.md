# A small Rust compiler

The start of the [self-hosting compiler](../c12/GOAL.md). [compiler.rs](compiler.rs)
is ordinary Rust. For now rustc builds it and it runs on a Mac or PC. What it makes
is machine code for the [clocked computer's processor](../c12-clock/PROCESSOR.md).
It can't compile itself yet.

## What it can compile

* `u16`, `usize` (16 bits here), `bool` and `char`
* `let`, `let mut`, shadowing, `const`, and all the operators with their `=` forms
* `if` (with a value too), `while`, `loop`, `for i in a..b`, `break`, `continue`, `return`
* functions with up to ten arguments, in any order in the file, with recursion
* arrays, arrays of arrays, `&` and `&mut`
* `text`, `text_len`, `load`, `store` and `halt` from [machine.rs](machine.rs), which are
  single instructions on the computer

An index past the end and a division by zero stop the program, with fault 1 at
address 3. Sums wrap, as they do in a release build by rustc.

An error gives a reason and a place in the source. It stops at the first one.

## What it can't

* Structs, enums, `match`, traits, strings, `impl`: these are next.
* Arrays as arguments or results, only references to them.
* Functions other than `main` have room for 127 words of variables.
* A const has to come before the consts and types that use it.
* `x[f()] = …`, if `f` comes later in the file.
* It doesn't check borrows, or that a variable is set before it is read. rustc does. It also
  treats a number whose type isn't written as either `u16` or `usize`, where rustc settles
  on one.

## How it works

It goes over the source twice, once to note the consts and functions and once to write
the code. There is no syntax tree. Values being worked on are in registers R4 to RD, and
variables are on the stack, apart from the arrays in `main`, which start at 6000.

In Rust the value of `place = value` is worked out before the place. The place comes
first in the source, so if it took any code, that code is dropped and the place is read
again after the value.

## Checking it

```sh
node computer/tests/rust.mjs                    # everything below, 60 random programs
FUZZ=700 SEED=1000 node computer/tests/rust.mjs random
node computer/tests/c12-clock.mjs rust          # the programs in tests/ on the CSS page
```

Each program is built twice, by rustc and by this compiler. Both have to leave the same
words in memory, or both have to panic. The random ones have side effects in indexes,
arguments and both sides of assignments. Wrong programs have to be turned down by both.

## What compiled code spends its time on

From 18 to 31% of the instructions in the test programs fetch a variable from the stack.
Keeping the most used ones in registers would remove most of those, and needs no change
to the processor.

The processor lacks a load and a store with a whole word as the offset. Reaching an array
at a fixed place takes a load of the address, an add and then the read, and so does any
variable more than 15 words up the stack. The compiler's own data will be one big struct,
so nearly everything it touches will be that far away.
