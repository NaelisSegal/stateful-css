# Clocked C12

Build from the repository root with `node computer/c12-clock/build.mjs`.
Open the generated `computer/c12-clock/index.html` in a recent desktop Chrome
with its stylesheets alongside it. The builder copies the boot image and
generates CSS. The page runs without scripts.

Press **Run** to assemble the demo. When the panel says **Assembled**, press
**Run** again. It halts after 1,857 instructions with 0037 (55) at 0FFF.
**Step** executes one instruction. **Restart** resets the CPU and keeps RAM.
**Undo** removes the last input and replays the earlier ones from boot.
**Prev** and **Next** move the memory window by 16 words. **−1000** and
**+1000** move by 4,096 words. Both wrap at the ends of RAM.

## Addressing

Use the [C12 assembler syntax and opcodes](../c12/README.md#source-language).
On this page the PC and register-based addresses are 16 bits. Absolute JP,
CL and LA still encode 12 bits and select the low 4K. To store 42 at FFFF,
load both halves of RD and use ST.

```
LI 1 2A
LI D FF
HI D FF
ST 1D0
HL
```

All 65,536 words are writable, including the assembler and its 1,024-character
source buffer at 0400. The [next processor design](PROCESSOR.md) separates
text from RAM and adds block copy, long operands and stack instructions.
Those additions are implemented in a test model only.

## How it works

* Open `details` elements record the input. The tape has 600 slots in groups
  of 25. CSS displays the groups needed to read and append clicks. The same
  processor and panel serve the entire tape. There is no chain of RAM
  transfers between groups.
* The CPU evaluates at most 128 instructions or 16 stores per clock step.
  A store can be read or fetched by a later instruction in that same step.
  View timelines feed box positions back into the machine after layout.
  No wall-clock timer advances the program.
* [Memory](memory.mjs) groups six words in one animation. Each half holds
  three 16-bit words in an unregistered CSS expression of the form
  `calc(a + 65536 * b + 4294967296 * c)`. Keeping the expression as tokens
  avoids rounding the 48-bit value through CSS number serialization.
  A lookup selects a triple by hexadecimal digits, then extracts one word.
* A first write activates a bank of 64 lines. Unwritten words read their
  boot values or zero. Multiple stores to a line share a single bus entry,
  with the last write to each word winning. The following step pauses the
  animation and can still read the same line from the previous store log.
  Only four words of the last line are addressable.

A copy of the **live HTML** with its open attributes and the same CSS
reconstructs the machine by replay. Reopening the original starts over.
The save test serializes the live DOM. Browser Save As formats are untested.

## Verification

The browser tests use an existing hidden Chrome with remote debugging on
port 9222. Each suite owns and closes its tab. Run from the repository root.

```sh
node computer/c12-clock/build.mjs
node computer/tests/c12-clock.mjs
node computer/tests/processor.mjs
node computer/tests/c12-clock-bench.mjs
```

The browser tests decode the stored triples separately from the CSS lookup
and compare all RAM, the register file, PC, counts, text length and memory
window against the reference machine. To run just the memory and replay
checks, pass `packed wide stores save undo` to the clock test.

The [speed test](../tests/c12-clock-bench.mjs) writes 2,048 consecutive words
at 0800–0FFF in 8,196 instructions. It times Run through halt, then checks
every destination. Pass paths to built pages as arguments to run the same
image on each. This measures repeated stores over the same address range
on both machines. Programs that touch many more banks activate more
animations and can take longer.

### Store timings on 17 December 2026

Chrome 159 on the same Mac, default build sizes, three completed runs per
page. The host was busy. The table includes elapsed time and renderer main
thread CPU time, both in seconds. A run interrupted when the tab lost
visibility was discarded and repeated.

| Build | Elapsed runs | Median elapsed | Median CPU |
| --- | --- | ---: | ---: |
| 4K at `e6f9b05` | 25.112, 22.012, 18.733 | 22.012 | 8.544 |
| 64K packed | 25.847, 21.672, 21.600 | 21.672 | 8.972 |

CPU time rose 5%. The difference in elapsed time was smaller than the
variation between runs. One additional 64K run wrote F800–FFFF in 23.845
seconds. All 2,048 destinations matched in every completed run.

To repeat the comparison from this branch without changing the working tree,
build the older page in a temporary directory.

```sh
old=$(mktemp -d)
git archive e6f9b05 computer | tar -x -C "$old"
node "$old/computer/c12-clock/build.mjs"
node computer/tests/c12-clock-bench.mjs "$old/computer/c12-clock/index.html" computer/c12-clock/index.html
UPPER=1 ROUNDS=1 node computer/tests/c12-clock-bench.mjs
```

Run `node computer/tests/c12-clock.mjs panel latency` to check the panel
at desktop and phone widths and compare the first five Next clicks with
five on the last tape page. The timing test replays open attributes to
reach the last page and pauses RAM inspection while timing each group.
In the same Chrome session the medians were 404 ms for clicks 1–5 and
328 ms for clicks 576–580. The later sample showed no slowdown. This check
covers Next on the clocked page. Undo still has to replay prior inputs.
