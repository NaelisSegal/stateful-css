# Clocked C12

Build from the repository root with `node computer/c12-clock/build.mjs`.
Open the generated `computer/c12-clock/index.html` in a recent desktop Chrome
with its stylesheets alongside it. The builder copies the boot image and
generates CSS. The page runs without scripts.

Press **Run** to assemble the demo. When the panel says **Assembled**, press
**Run** again. It halts with 0037 (55) at FFFF. **Step** executes one
instruction. **Restart** resets the processor and keeps memory. **Undo** removes
the last input and replays the earlier ones from boot. **Prev** and **Next** move
the memory window by 16 words, **−1000** and **+1000** by 4,096. Both wrap at the
ends of memory.

[PROCESSOR.md](PROCESSOR.md) has the instruction set, the stack, the text files
and the assembler's language. To load your own program, give the builder a file,
or up to 16 with a colon between them. Reload the page after it.

```sh
C12_SOURCE=computer/c12-clock/factorial.asm node computer/c12-clock/build.mjs
```

`C12_OUT` writes the page into another folder.

## How it works

* Open `details` elements record the input. The tape has 600 slots in groups
  of 25. CSS displays the groups needed to read and append clicks. The same
  processor and panel serve the entire tape.
* Each clock step runs up to 128 instructions, and ends early at the 16th
  store. A later instruction in the same step can read or fetch what was stored.
  View timelines feed box positions back into the machine after layout.
  No wall-clock timer advances the program.
* [One instruction](stage.css.in) is written once and typed out 128 times by the
  builder. It sorts the word into a class first, so that the later lines have
  one thing to check. PC, stack pointer and number of stores pass from one
  instruction to the next. The other registers are copied every 16.
* A block copy isn't part of that circuit. The step after a CP or CT fills the
  16 slots that carry memory lines back, so it moves 96 words.
* [Memory](memory.mjs) groups six words in one animation. Each half holds
  three 16-bit words in an unregistered CSS expression of the form
  `calc(a + 65536 * b + 4294967296 * c)`. Keeping the expression as tokens
  avoids rounding the 48-bit value through CSS number serialization.
  A lookup selects a triple by hexadecimal digits, then extracts one word.
* A first write activates a bank of 64 lines. Unwritten words read their
  boot values or zero. Multiple stores to a line share a single bus entry,
  with the last write to each word winning. The following step pauses the
  animation and can still read the same line from the previous store log.
* An empty bank still takes up its 64 places in the list of animations. If a
  line's animation moves to another place, Chrome reads its keyframes again and
  a paused line loses its words. The first version of this memory had that
  fault: writing to a new low bank could clear higher ones. The `banks` test
  covers it.
* The text sits on the root element as it came from the files, six bytes to a
  value. Nothing below it makes the browser look at it again until it is read.
  Typed characters go in memory lines past the 65,536th word.

A copy of the **live HTML** with its open attributes and the same CSS
reconstructs the machine by replay. Reopening the original starts over.
The save test serializes the live DOM. Browser Save As formats are untested.

## Verification

The browser tests need a headless Chrome with remote debugging, on port 9222 or
at the address in `CDP`. Each suite owns and closes its tab. Run from the
repository root.

```sh
node computer/c12-clock/build.mjs
node computer/tests/processor.mjs        # the reference model
node computer/tests/assembler.mjs        # the assembler, on the model
node computer/tests/c12-clock.mjs        # the page against the model
node computer/tests/c12-clock-bench.mjs  # speed
```

The browser tests read the stored triples separately from the CSS lookup. They
compare registers, PC, counts, faults, text length and memory window with the
model on every frame, and all of memory and the text whenever the machine stops
and every quarter second in between. `fuzz` runs random words as programs. Set
`SEED` and `FUZZ` for other ones and more of them.

Suites that only run when named: `long` runs a million instructions, `files`
needs a page built with two files, and `itself` one built with the assembler's
source. [PROCESSOR.md](PROCESSOR.md#assembling-itself) has that one's commands.

## Timings

Chrome 159 on an M-series Mac, 17 December 2026, default build. Median of three
runs, from the click on Run until it halts.

| Work | Instructions | Seconds | Instructions a second |
| --- | ---: | ---: | ---: |
| Arithmetic | 24,578 | 4.69 | 5,241 |
| Compare and jump | 21,506 | 5.07 | 4,245 |
| Calls that push and pop | 10,242 | 4.11 | 2,492 |
| Stores, one after another | 8,195 | 4.36 | 1,880 |
| Stores, spread over 55,000 words | 8,195 | 19.65 | 417 |
| Copy 1,024 words with a loop | 6,147 | 2.25 | 2,727 |
| Copy 1,024 words with CP | 4 | 0.37 | |
| Assemble the assembler | 99,582 | 31 | 3,200 |

Runs differ by about 10%.

**Storing slows down as memory fills.** A step that stores anything costs more
the more memory has been written, wherever the store goes. A loop of 18
instructions with one store at a random address ran at 2,849 instructions a
second over 2,048 words, 1,291 over 16,384 and 796 over 32,768. The version
before this one was the same. A compiler will fill a lot of memory, so this is
the next thing to improve.

Against the processor before it, the same machine code runs 5 to 15% slower per
instruction. In exchange, 27% of the instructions the assembler runs are a
compare and jump, each of which took two or three before.
