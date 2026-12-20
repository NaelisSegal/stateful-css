# Rust on C32

This is the [small Rust compiler](../rust/README.md) ported to the
[32-bit CSS computer](../c32/README.md). The original compiler and its
tests still target C12. The C32 sources in [compiler/](compiler/main.rs)
are regular Rust and are also the files given to the CSS computer.
There is no translation of the compiler source at boot.

It adds what people who write Rust would miss first:

* **All number types** up to 32 bits: u8, u16, u32, i8, i16, i32, usize and isize. The last two
  are 32 bits. A number that nothing gives a type is an i32. `let a = 200;` can also become a u8
  because of something further on. If code was already written for an i32, the function is
  written again, knowing better.
* **Types can be left out** where something further on says them: `let mut v = Vec::new();`,
  `let mut a = None;`, `Vec<_>`, and calls like `pick(1, 2)`. The function is read once with
  a stand-in for each type that isn't known, and then written. Nothing is left open that rustc
  wants to know.
* **Overflow is a panic**, as in a debug build. So is a shift by too much, dividing by zero,
  and `-n` and `MIN / -1` when they don't fit. A check costs a word and no extra instruction,
  as [the processor](../c32/README.md) does it. What can be seen when compiling is an error.
* **Methods of numbers**: wrapping_, checked_ and saturating_ sums, pow, abs, signum, min, max,
  clamp, rem_euclid, div_euclid, isqrt, ilog2, the bit counts, `i32::MAX`, `MIN` and `BITS`, and
  a few more. The wrapping_ ones are single instructions. The others are in the
  [prelude](prelude.rs), in Rust.

* **Tuples, and structs like `struct P(u32, i8);` and `struct Unit;`.** Variants can have names
  for their parts: `Line { from: u32, to: u32 }`.
* **Patterns inside patterns**, in match, if let, while let, let, `let … else`, for and
  parameters: tuples, structs, arrays, variants, `&a`, `a @ 1..=5`, `A(x, 1) | B { x, .. }`,
  and references that are looked through. The compiler finds out exactly whether the arms
  take everything, number ranges too, as rustc does.
* **Slices.** `&a[1..3]`, `&mut a[..]`, `&[1, 2, 3]`, and `&Vec<T>`, `&[T; 4]`, `&String` and
  `&Box<T>` where a `&[T]`, `&str` or `&T` is wanted. The methods that slices have are in the
  prelude: first, last, get, swap, reverse, fill, contains, sort, split_at and a few more.
  There can be a `const` array, and an array of numbers after an & is written once, next to
  the code.
* **Labels**, on loops and on blocks, and `break` with a value.

A part of a `&str` (`&s[1..3]`) is not there yet, and neither are patterns for slices, `<` on
tuples, and tuples of which a part is `()`.

abs_diff and the rotates are only there for types without a sign. If a trait of the program
gives a number type a method that numbers have already, the compiler says it can't do that.

## Memory during self-compilation

| Hex words | Use |
| --- | --- |
| 00000–1FFFF | compiler A and its tables, up to 131,072 words together |
| 20000–20004 | error, offset, file, code length, data length |
| 20005 | input file number or in-memory text address |
| 20010–37FFF | compiler B, up to 98,288 code words |
| 38000–3FFFE | stack |
| 3FFFF | output panel |

The [layout](compiler/place.rs) leaves about 46,000 words free below the report
with the current 37,695 words of code and 46,660 words of tables. The
compiler can grow until either the first region or the output region fills.
The OS has a [separate layout](../c32/os-image.mjs).

A forward jump awaiting a target uses its second word as a link. That link
can now exceed B000 and look like a short jump. Pending short instructions
carry a tag outside the address range until patched. Placed functions store
absolute addresses, so a call to a library below a high program origin
works too. Name and member links have 12 bits each. The current tables
allow 2,048 slots each, 600 functions and 1,024 types. A type's number can have
12 bits. These are separate limits from RAM.

## What has run

* `node computer/tests/c32.mjs model` builds A with the host version,
  executes A on the model using the same source files and compares B with A.
  The model reproduced all 37,695 words in 68,673,634 instructions.
* `node computer/tests/c32.mjs compiler` boots A in Chrome with a short Rust
  program as input. It compares the result to the host compiler and checks
  the CSS machine against the model, including all 262,144 memory words.
* `node computer/tests/rust32.mjs` builds every program with rustc too, as a debug build. Both
  have to leave the same memory, or both have to panic. There are the examples in
  [tests/](tests) and the old ones, 650 small programs of which most are wrong, random programs
  over all eight number types, random patterns, and a 67,031-word program. 280 of the last 300
  random programs agreed. rustc turned 18 down: 8 for a type that nothing says, which this
  compiler saw too, and 10 for a borrow, which it doesn't see yet. Of 520 random
  matches, lets and parameters, about a third left something out, and the compiler said so
  each time that rustc did. Programs over usize and isize are built for wasm32, where those
  have 32 bits as well.
* `C32=1 node computer/tests/os.mjs` types at the operating system on the model: random keys
  in the editor, random files, and programs compared with rustc.
* `node computer/tests/c32.mjs itself` runs the full self-build in Chrome.
  This long run has **not** been verified to completion on C32.

## Plan for more Rust

These changes are future work. Keep testing each addition both with rustc
and with the compiler compiling itself. An unsupported case should produce
a diagnostic before a program runs.

1. **Control flow and ownership.** Build a temporary graph per function
   with places for individual fields, reads, moves, writes and borrows.
   Intersect definite initialization at joins for `let x;` and iterate
   loop edges until stable. Track live loans backwards from uses, reject
   overlapping mutable access and references escaping a local, and check
   reborrows and returned references. Reuse the space after each function.
2. **Closures and iterators.** Lower a closure to a capture struct and
   a function with an environment argument. Infer shared, mutable and
   by-value captures with the same place analysis. Specialize iterator
   state and `next` for concrete types, then implement adapters in the
   prelude. Measure code growth per specialization. Start with borrowed
   slice traversal, map and filter, including early exit and mutable captures.
