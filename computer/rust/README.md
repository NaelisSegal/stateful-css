# A small Rust compiler

[compiler/](compiler/main.rs) is a compiler for a part of Rust. It is written in that part of
Rust, and makes machine code for the [clocked computer](../c12-clock/PROCESSOR.md). rustc can
build it, to run on a Mac or PC, and it can compile itself, to run on the computer. The
[operating system](../os/README.md) uses it to compile what you type.

The rule is that whatever it accepts is Rust that does the same when rustc builds it. If it can't
do something it says so. There is [one exception](#what-it-doesnt-check).

## What it can compile

* `u16`, `usize` (16 bits here), `u8`, `bool`, `char`, `&str` and `&[u8]`
* structs, enums that carry data, and arrays, also inside each other
* type parameters, for structs, enums, impls and functions, with `::<>` and bounds like
  `T: Size`
* `Option` and `Result` with their usual methods, and `?`
* `Box`, `Vec` and `String`: `Box::new`, `*b`, `v.push(x)`, `v[i]`, `v.pop()`,
  `String::from("..")`, `s.push_str("..")`, `s.as_str()` and more
* moves: a value that isn't `Copy` is in one place, and using it after it was given away is an
  error
* `match`, with ranges, `|`, guards and patterns inside patterns. Every case has to be there.
  `if let` and `while let`
* `impl`, methods, and traits with methods for several types
* `#[derive(Clone, Copy, PartialEq)]`, with `==` on whole structs, enums and arrays, and on `&str`
* `&` and `&mut`, passed around, returned and kept in structs if they are `&'static`
* all the operators with their `=` forms, `as`, `if` and blocks with a value, `while`, `loop`,
  `for i in a..b`, `for x in v` over an array or a `Vec` (also `&v` and `&mut v`), `break`,
  `continue`, `return`, `const`, shadowing, recursion
* `panic!()` and `assert!(..)`, without a message
* several files with `mod`, `pub` and `use a::*;`

The functions in [machine.rs](machine.rs), such as `load`, `store`, `text` and `key`, are single
instructions on the computer.

An index past the end or a division by zero is a panic. Sums wrap, as they do in a release build
by rustc. An error gives a reason and a place in the source. It stops at the first one.

## The prelude

`Option`, `Result`, `Box`, `Vec` and `String` are not in the compiler. They are Rust, in
[prelude.rs](prelude.rs), which is one more text file of the computer. The compiler reads it when
a program uses a name it doesn't have, and compiles only the functions that get called. So a
program that uses none of it is as small as before. The first line of that file is the list of
words the compiler knows. That keeps them out of its memory.

`Box`, `Vec` and `String` get memory after the program's own, up towards the stack. Asking for more
than there is is a panic. Nothing is given back: there is no `Drop`, so a program that makes and
forgets many of them runs out.

## What it can't

* Closures, iterators (`.iter()`, `.map()`), tuples, slices other than `&[u8]`, signed numbers,
  `u32`, `impl Drop`, `vec![]`, `format!` and messages in `panic!`.
* `let x;` without a value, `break` with a value or a label.
* A number whose type nothing says. rustc would make it an `i32`, which isn't here. The same for
  `let v = Vec::new();` when only a later line says what is in it: write `let v: Vec<u16>`.
* `?` gives back the same kind of error. It doesn't turn one into another with `From`.
* `==` on two `String`s: use `a.as_str() == b.as_str()`.
* Taking one field that isn't `Copy` out of a struct uses up the whole struct.
* A const has to come before what uses it, and so does a struct that is inside another.
* Traits in a program with several files, and `use` of single names.
* There is a limit for everything: names, variables, types. It says which kind is too many.

## What it doesn't check

It has no borrow checker yet. It lets through a program that returns a reference to its own
variable, or that changes a value while something else refers to it. rustc turns those down.

## How it works

It goes over the source twice: once to note what there is, once to write the code. A struct or
function with type parameters is read again, where it is in the source, for each set of types it
is used with. There is no
syntax tree. Values that are being worked on are in R4 to R8, and variables in R9 to RD and then
on the stack. The big tables of `main` come after the code. The [first file](compiler/main.rs)
says what each of the others does.

Small functions that call nothing keep their variables in the registers for values, so they have
nothing to save. A struct is passed as an address and copied only if the function changes it.

## Compiling itself

```sh
CDP=http://127.0.0.1:9222 node computer/tests/rust-itself.mjs FOLDER
CDP=http://127.0.0.1:9222 node computer/tests/rust-itself.mjs FOLDER changed
```

The page's memory starts with A, the compiler's code, and its text files are the compiler's
source. Run is the only click. The run ends when the page stops. B, the code it made, is then
compared with A. Every step it took is also checked against
a JavaScript model of the processor.

It worked on the page for the compiler as it was on 17 December 2026 (headless Chrome on a Mac).
Since then it has grown: type parameters, moves, the prelude. That one is 25,199 words and makes
itself word for word on the JavaScript model, in 39.9 million instructions. On the page that
would be about 13 hours, and it has not been run there yet.

- As it is: 24,867,298 instructions in 482 minutes, about 860 a second. B is 23,156 words, every
  one the same as in A. The memory at the end matched the model's, all 65,536 words.
- Changed: one line of the compiler's source changed, so that `a = 4` without `mut` gets the
  message for "not a place" in place of "not mutable". The run took 484 minutes. B differed from A,
  and when tried on that program, A says NotMut and B says NotPlace. So the page really compiles
  the source it is given. It does not copy A.

## Checking it

```sh
node computer/tests/rust.mjs                    # everything below, 60 random programs
FUZZ=700 SEED=1000 node computer/tests/rust.mjs random
node computer/tests/c12-clock.mjs rust          # the programs in tests/ on the CSS page
```

Each program is built twice, by rustc and by this compiler. Both have to leave the same words in
memory, or both have to panic. The random programs use structs, enums, `match`, methods, traits and
references, and have side effects in all sorts of places. 444 programs that are wrong have to be
turned down by both. In the last 3,600 random programs none did something else here.
