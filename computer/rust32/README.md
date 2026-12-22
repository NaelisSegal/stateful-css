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
* **Ownership and borrowing**, checked as rustc does: what is used after it was moved, changed
  while it is borrowed, or kept for longer than it is there. Single fields can be moved and
  borrowed, and a borrow ends after its last use.
* **Lifetimes**: `fn f<'a>(a: &'a str, b: &str) -> &'a str`, `struct S<'a>`, `impl<'a> S<'a>`,
  and the rules for leaving them out.
* **`let x;`**, with a value further on, on every way to where it is used.

* **Closures**: `|x| x + n`, `move`, `F: Fn(A) -> B`, `FnMut`, `FnOnce`, `where`, `impl Fn(A)` as
  the type of a parameter, closures in structs and in each other, and the name of a fn where a
  closure is wanted. A closure captures single fields, as in Rust 2021. See
  [closure.rs](compiler/closure.rs).

* **Iterators**: `impl Iterator for` a type of your own, `for` over anything that is one or can
  become one, ranges as values, and chains: map, filter, filter_map, flat_map, flatten, zip,
  chain, enumerate, rev, skip, take, step_by, skip_while, take_while, inspect, peekable, cloned,
  copied, by_ref, and what ends them: collect into a Vec or String, sum, product, fold, reduce,
  count, min, max, the _by_key ones, any, all, find, find_map, position, nth, last, partition and
  for_each. They are ordinary Rust in the [prelude](prelude.rs), and nothing happens until
  something asks for the next one. `impl Iterator<Item = T>` can be the type of a parameter.
* **`vec![]`**, extend, retain, sort_by_key, windows, chunks, chars, bytes, and the methods of
  Option and Result that take a closure.

* **More of traits**: methods with a body in the trait, `trait A: B`, consts in traits and impls,
  and bounds that are checked for every use, those of the library too.
* **Operators of your own**: an impl of the traits in `std::ops`, from Add to IndexMut, and
  `T: Add<Output = T>`. `use std::…` works for names in ops, cmp, mem and fmt, and so do paths
  like `std::mem::swap(&mut a, &mut b)`.
* **Comparison**: == and < on everything that rustc can compare, `cmp`, Ordering, sort_by, and
  an impl of PartialEq, PartialOrd and Ord. **derive** gives Debug, Clone, Copy, PartialEq, Eq,
  PartialOrd, Ord and Default. What it does is in the prelude, once for all types.
* **Text**: `&s[a..b]`, split, splitn, split_once, lines, split_whitespace, trim, find, rfind,
  replace, strip_prefix, parse, repeat, join, char_indices, and more. What is looked for can be
  a `&str`, a `&String` or a char, and not a closure. The ascii methods of char and u8 are there,
  and those that need the tables of Unicode, like is_alphabetic, aren't.
* **`format!`, `write!` and `writeln!`**, with `{}`, `{:?}`, `{x}`, `{0}`, `{a}` for `a = 1`, and fill,
  side, `+`, `#`, `0`, width, `width$`, precision, and x, X, b and o. `impl fmt::Display`, `impl
  fmt::Debug`, and to_string(). Not there: `{:#?}`, `{:.*}`, `.precision$`, `print!`, and Formatter's
  debug_struct and the like. `{:?}` of text with a letter from U+0300 on is a panic here, as which of
  them rustc shows is in a big table.
* **Small things**: type aliases, numbers for variants (`A = 3`), assert_eq!, matches!, todo!,
  unreachable!, `/* */`, and `\x41` and `\u{e9}` in text. A letter that isn't ASCII can't be in the
  source as itself.

`-> impl Iterator`, a variant as a function (`.map(Some)`), extending a Vec of numbers with
references, and a closure that gives a chain with a closure in it are not there yet. The
compiler says so. Names that start with `__` are the compiler's own.

A closure can't give another closure yet, and `dyn Fn`, `-> impl Fn` and `fn(A) -> B` as a type
are not there. Its parameters need a type if they are patterns and nothing says what they are.

The [borrow checker](compiler/borrow.rs) is stricter than rustc in one way. A reference has a
lifetime of its own, and everything further in a value has one together. So after
`let t = (&a, &b);` both references are taken to last as long as the shorter one. Bounds on
lifetimes (`'b: 'a`, `T: 'a`) and `ref mut` are not there yet.

With iterators that shows in two places. What a closure in a chain borrows counts as part of
what the chain gives, so `all.iter().filter(|p| p.far > min).next()` can't be returned when
`min` is a variable of the fn: with `move |p|` it can. And a reference that is copied out of a
`Vec<&T>` by a chain is taken to last no longer than that Vec.

A fn with type parameters is [checked by itself](compiler/check.rs) first, with types that can
only do what its bounds say, and so are structs and enums. Bounds can be traits of the program,
Copy, Clone, Default, Debug, Display, PartialEq, Eq, PartialOrd, Ord, those of std::ops, Iterator, DoubleEndedIterator, ExactSizeIterator,
IntoIterator, Fn, FnMut, FnOnce, and `where I::Item: Copy`. If there is anything to check, the
compiler reads the program twice as often.

A line that is never reached and that can only panic, like `[1, 2][5]` after a return, is an error
here, and rustc lets some of those be.

Two things are known to differ. How often a closure before a `zip` is called, when the other side
ends first, is not something the standard library promises, and it can be once more here. And a
shift of a closure's parameter whose type only shows later, put in a Vec of numbers without a
type, can be a type error in rustc and not here.

Patterns for slices are not there yet, and neither are tuples of which a part is `()`.

abs_diff and the rotates are only there for types without a sign. If a trait of the program
gives a number type a method that numbers have already, the compiler says it can't do that.

## Memory during self-compilation

| Hex words | Use |
| --- | --- |
| 00000–23FFF | compiler A and its tables, up to 147,456 words together |
| 24000–24004 | error, offset, file, code length, data length |
| 24005 | input file number or in-memory text address |
| 24010–37FFF | compiler B, up to 81,904 code words |
| 38000–3FFFE | stack |
| 3FFFF | output panel |

The [layout](compiler/place.rs) leaves about 6,700 words free below the report
with the current 72,248 words of code and 68,522 words of tables. The
compiler can grow until either the first region or the output region fills.
The tables in main.rs can be made smaller: when it compiles itself it uses a third of its types and
half of its notes. But 1,961 of the 2,304 names are taken.
The OS has a [separate layout](../c32/os-image.mjs).

A forward jump awaiting a target uses its second word as a link. That link
can now exceed B000 and look like a short jump. Pending short instructions
carry a tag outside the address range until patched. Placed functions store
absolute addresses, so a call to a library below a high program origin
works too. Name and member links have 12 bits each. The current tables
allow 2,304 names, 1,664 members, 900 functions and 640 types. A type's number can have
12 bits. These are separate limits from RAM.

## What has run

* `node computer/tests/c32.mjs model` builds A with the host version,
  executes A on the model using the same source files and compares B with A.
  The model reproduced all 72,248 words in 233,623,367 instructions.
* `node computer/tests/c32.mjs compiler` boots A in Chrome with a short Rust
  program as input. It compares the result to the host compiler and checks
  the CSS machine against the model, including all 262,144 memory words.
* `node computer/tests/rust32.mjs` builds every program with rustc too, as a debug build. Both
  have to leave the same memory, or both have to panic. There are the examples in
  [tests/](tests) and the old ones, 900 small programs of which most are wrong, random programs
  over all eight number types, random patterns, and a 67,031-word program. Of 520 random
  matches, lets and parameters, about a third left something out, and the compiler said so
  each time that rustc did. Programs over usize and isize are built for wasm32, where those
  have 32 bits as well.
* `node computer/tests/rust32.mjs borrows` makes random functions that move, borrow and give
  back things, and asks rustc about each. Of the last 5,000, 2,954 were wrong and the compiler
  turned down all of them. Of the 2,009 that were right it turned down 3: two for the tuple above.
  With iterators in them, 7,013 of 12,900 were wrong and all were turned down. Of the 5,842 that
  were right it turned down 10, and four of those were a mistake that is mended.
* `node computer/tests/rust32.mjs generics` takes 33 programs with type parameters, and leaves out
  or changes each of their bounds. The compiler agrees with rustc about all of the 600 that gives.
* `node computer/tests/rust32.mjs iterators` makes random chains of iterators, over every
  number type, and compares what they leave in memory.
* `node computer/tests/rust32.mjs features` takes small programs for each thing above that came last:
  100 that are right, and 180 that rustc and the compiler both have to turn down.
* `node computer/tests/rust32.mjs values text format` makes random programs: types made of other types,
  that are compared, sorted and cloned; calls of the methods of text and lists; and values put in
  text by format!. They have to leave the same memory as with rustc. Of the last 150 for format! two
  were too big, and the others were the same, as were 180 for text and 80 for values.
* `C32=1 node computer/tests/os.mjs` types at the operating system on the model: random keys
  in the editor, random files, and programs compared with rustc.
* `node computer/tests/c32.mjs itself` runs the full self-build in Chrome.
  This long run has **not** been verified to completion on C32.

## Plan for more Rust

These changes are future work. Keep testing each addition both with rustc
and with the compiler compiling itself. An unsupported case should produce
a diagnostic before a program runs.

1. `-> impl Iterator` and `-> impl Fn`, `ref mut`, `'b: 'a`.
2. HashMap and VecDeque, From and Into, types that belong to a trait, patterns for slices.
