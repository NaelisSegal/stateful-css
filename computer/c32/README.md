# Cascade C32

A 32-bit computer in CSS. It has 262,144 writable words (1 MiB), four times as
many words as the [clocked C12](../c12-clock/README.md). That leaves room for
both the [Rust compiler](../rust32/README.md) and the compiler it writes.
The browser gets HTML and CSS only. No script runs a program, handles a key
or stores a word.

## Run it

From the repository root, with recent Node and rustc installed, choose a build.

| Command | Page to open in Chrome |
| --- | --- |
| `node computer/c32/build.mjs` | `computer/c32/index.html` — press Run to multiply 12345678 by 9ABCDEF1 in hex. The low 32 bits are 366176F8. |
| `node computer/c32/os.mjs` | `computer/c32/os/index.html` — click the keys for `r hello` and Enter to compile and run Rust. |
| `node computer/tests/c32.mjs build` | `computer/c32/index.html` — press Run to start compiling the compiler. This replaces the multiplication demo and may take more than a day. |

The shell uses the [same commands and editor](../os/README.md) as C12. Its
examples and library use u32 for machine words. The compiler runs at 10000
and the program at 20010, with 97,440 words through 37CAF for code, variables
and heap. The screen starts at 37CE0. Addresses here are hexadecimal.

The bare machine boots an image, with file 0 shown on the left. The keys edit
its end. Use `C12_BOOT` for a different file of hex words (an @ followed by an
address skips to that word) and `C12_SOURCE` for up to 16 colon-separated text
files. `C12_OUT` selects an existing output folder. The C12 assembler stays on
the C12 page.

## Processor

The [instruction table](../c12-clock/PROCESSOR.md#instructions) still applies
with the following rules. The [stage](stage.css.in) is the implementation.

* Each instruction occupies a word, with its opcode and register fields in
  the low 16 bits. In most the upper half is ignored. A second word, including
  a literal or jump target, supplies all 32 bits. Short displacements still
  count words. A store can change the next instruction.
* Arithmetic, shifts, MV, BL and BA can name a number type in the upper half of their word:
  1 u8, 2 i8, 3 u16, 4 i16, 5 u32 and 6 i32. They read their operands as that type and cut the
  result to it. Arithmetic and shifts then take a second word, and go there if the exact result
  isn't in the type, for a division by zero, or if a shift is as long as the type. So a sum that
  is checked for overflow is one instruction. With 8 more there is no check and no second word.
  Signed division rounds toward zero. `MV` with a type and 8 more is Rust's `as`.
* All sixteen registers and memory words are 32 bits. Arithmetic wraps modulo
  2^32. SL compares signed two's-complement values. LT, BL, BA, DV and MD are
  unsigned. Shifts use five bits of the count and SR fills with zeros.
* Loads, stores, jumps and TF take the low 18 address bits. Text files can
  hold 262,143 bytes each. CP and CT check the full endpoints before copying.
  They never wrap. A step can copy 16 lines of eight words, preserving overlap.
* RE starts at 3FFFF. PU faults at or below 38000 or above 3FFFF. PO faults
  at or above 3FFFF. The last word is reserved for panel output by convention.
  The 32,767 stack words below it are ordinary writable memory.
* The C12 clock, input replay, pause, faults, and register conventions carry
  over. One step ends after 128 instructions or 16 stores, or earlier on a
  control event such as a change of text file.

## How the bits survive Chrome

[The probe](../tests/wide-probe.mjs) found that 1,000,001 can become
1,000,000 after a registered CSS sum. An 18-bit address fits inside the exact
range. A data word travels as two 16-bit values, including both generations
of the store log. No distance on a timeline needs to exceed 524,288 px.

Each result is split immediately into registered low and high halves. A later
stage gets the unregistered expression `calc(low + 65536 * high)`. Register
forwarding, the RAM lookup, and memory animations pass that expression as
tokens. This also bounds the size of a chain of dependent sums. A comparison
reduces the difference to its sign before a style query sees it.

For multiplication, write the inputs as a + 65536b and c + 65536d. The term
2^32 bd vanishes on wrapping. The expression (a + 65536b)c + 65536ad stays
below 2^49, inside Chrome's exact arithmetic range. A left shift by a power of
two adds zero bits and keeps the same number of significant bits.

The tradeoff is speed and page size. The default build has 625 feedback
values and about 30 MiB of wiring CSS. The compiler clears its tables on
startup, so even a short program can take a minute. The shell uses smaller
tables to reduce that cost.

## Checks

```sh
export CDP=http://127.0.0.1:9222
node computer/tests/wide-probe.mjs
node computer/tests/c32.mjs alu
node computer/tests/c32.mjs types     # SEED=2 for other values, ROUNDS=8 for more
node computer/tests/rust32.mjs
node computer/tests/c32.mjs model
node computer/tests/c32.mjs compiler
node computer/c32/os.mjs --test
node computer/tests/c32.mjs itself    # long Chrome self-build
```

The ALU and compiler tests compare sampled registers and PC with the model
at the same instruction count and independently read the stored memory lines
at halt. The shell test checks the screen, PC and instruction counter after
running hello. Each browser test owns and closes its tab.

In Chrome 159 on a Mac, the arithmetic test ran 2,503 instructions. The
shell compiled and ran hello in 51,226 instructions and matched all 800
screen words. The full compiler also compiled a small input in Chrome.
The [self-build result](../rust32/README.md#what-has-run) is from the model.
