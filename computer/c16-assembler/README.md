# C16 assembler and execution experiments

Open [index.html](index.html) in recent Chrome. The original game is in [c16](../c16/README.md).

## What now runs on the computer

The two-pass assembler is a C16 program. No JS runs in the page. The guest reads 12 structured source records out of RAM. Its first pass assigns addresses to labels. The second looks up two-letter names, packs register and immediate fields into instruction words, and resolves branches against the symbol table. It writes a trailing HALT, clears all 16 registers and waits with the PC at B0. The next Continue fetches the emitted instructions using the same CPU that just ran the assembler.

The front panel in CSS provides structured source entry, reboot, instruction stepping and output. It writes the two ASCII characters of a mnemonic in one word. It does no label resolution, instruction encoding or execution on behalf of the guest. There is no free-text lexer. A user program can write over the monitor or its own source. There is no memory protection. The resident program is a bootstrap assembler with a simple loader. A kernel, filesystem and high-level compiler remain future work.

Try Continue five times, then once more. The example sums 1 through 10 and writes 55 to FC. Select line 1, field C, and hex digit 5. Continue through assembly and execution again for 15. New clears source, Reboot keeps source and Restore demo restores the entire boot image. Undo reverses one front-panel action. The page reserves 192 actions. A saved copy of live HTML needs the matching relative stylesheets. Reloading the original clears the session.

## Architecture decision

In an ordinary programming language this is a small virtual machine plus a cross-checking interpreter. Its closest counterpart in this repository is computer/tests/c16.mjs. A mutable array stores RAM, a second array stores registers, and a switch in a loop fetches each word, updates the arrays and chooses the next PC. The assembler binary is identical on both implementations.

The CSS version is easiest to reason about as a fixed-depth circuit with an input history. A register change produces a new property value farther down the document. The browser resolves dependencies and layout. It provides no conventional writable array or while loop to the stylesheet.

| Operation | Ordinary interpreter | C16 in the stylesheet |
| --- | --- | --- |
| Fetch | Index RAM by PC | Select one of 16 banks of 16 words after checking pending writes |
| Store | Mutate an array slot | Emit a destination and value. The latest matching write wins within the batch |
| Backward jump | Set PC in the same loop | Set the next stage's PC. Execution revisits an address using a different stage |
| Longer runs | Keep looping until a stop | Repeat a 24-stage circuit on eight more nested elements and pass state through alternating banks |
| Pause | Break out of the loop | Set the next block's budget to zero, including when WAIT is the last instruction in a block |
| Save | Serialize RAM and CPU state | Retain open HTML inputs and replay their effects against identical stylesheets |
| Increased memory | Allocate more bytes | Add properties, selectors, commit wiring and layout containers. The 8-bit instruction address also needs a banking convention |

One 216-stage flat circuit would need 23,220 pairs of earlier and later stages per read path. A 24-stage circuit has 276. Nine uses of the latter visit up to 2,484 pairs per path and share the same CSS definitions. Each boundary also commits registers and memory, so those counts are structural, not a speed measurement. Only the outer action increments the history counter. The 8 extra steps preserve the engine's original bank parity. Each stretch has 32 outer inputs and 138 layout containers. Longer stretches approach Chrome's HTML parser depth limit.

## Measured on this Mac

The final boot image takes 929 C16 instructions to assemble the example. The emitted loop takes another 35. Two tests ran all 964 instructions to the same result in the same browser page design.

| Input used | Actions including execution | Total measured time |
| --- | ---: | ---: |
| Run 24 | 41 | 13.764 s |
| Continue, up to 216 | 6 | 3.225 s |

These are separate single runs. Each time includes activating the HTML input and reading back all compared fields. Neither includes human time between presses. This is about 4.3 times faster in these runs. The last assembly batch executes 65 instructions and stops at WAIT. The next action launches the emitted program.

For comparison, the ordinary JS interpreter ran the same firmware and user code in about 0.004–0.005 ms per complete run averaged over 10,000 warm Node runs on this machine. That measurement includes initialization and instruction tracing but no DOM, interaction, state comparison, history or display. It is a CPU baseline, not a language speed ratio.

A second experiment timed one click to a synchronized cycle-count read, then undid the input outside the timer. Median of five readings per key, all from the same starting machine state in each variant.

| Key | Workbench | Temporary build with no extra steps |
| --- | ---: | ---: |
| Select line 1, zero instructions | 260 ms | 216 ms |
| Step, one instruction | 279 ms | 234 ms |
| Run 24 | 345 ms | 274 ms |
| Continue | 456 ms for 216 | 278 ms for 24 |

The temporary build also had a hand-edited input limit of seven. It returned 28. Removing eight extra elements per action reduced some of the cost of even an idle click. Most of the zero-instruction latency remained. The test cannot split style resolution, input decoding and layout into separate costs. Measure those before expanding the address bus. Grouping instructions helps programs, while an editor benefits from keeping ordinary selections cheap.

## Memory and source format

| Hex | Contents |
| --- | --- |
| 00–6F | Two-pass firmware, register cleanup and faults |
| 70–81 | 18 packed mnemonic names |
| 82–93 | Instruction templates in matching order |
| 94–9F | Fast path for NO, HL handling and mnemonic lookup entry |
| A0–AF | Symbol table. Zero is undefined |
| B0–BB | 12 emitted words, one per row |
| BC | Guard HALT |
| BD–BF | Scratch |
| C0–FB | Twelve five-word source records |
| FC | Output |
| FD | Status. 1 scanning, 2 emitting, 3 assembled, 4 duplicate label, 5 unknown mnemonic, 6 unresolved label |
| FE | One-based source line |
| FF | Spare |

Each record contains label plus one (zero for blank), ASCII pair, and the separate A, B and C nibbles. The on-screen keypad constrains those types. Arbitrary data.css edits outside the field ranges are unsupported. NO occupies a row and emits zero. HL emits 0200. For JZ, NZ, JP and WT, C names a label and B is ignored. A is used for the conditional register and ignored by the processor for JP. WT discards A as well. See the on-page guide and the [C16 README](../c16/README.md) for arithmetic semantics. Nonzero status values on assembly failure stop execution. An emitted prefix can remain in memory, but execution never transfers into it. Editing resets the boot state while keeping source.

## Verification

Run from the repo root.

* `node computer/c16/build.mjs` regenerates the original shared wiring and game. `node computer/c16-assembler/build.mjs` regenerates the assembler page. The original game page, generated CSS and channel sheet retained their previous hashes.
* `node computer/tests/firmware.mjs` runs the hand-authored guest image with a JS C16 interpreter. It compares the result to an independent test-only encoder across 288 mixed instruction programs and runs sums for all 256 initial values, plus three fault cases.
* `node computer/tests/workbench.mjs edit` prints the function for a DevTools evaluate_script call. Use a fresh page for each of edit, input, fast and slow. Together they compared 121 actions against the interpreter, checking every RAM word, register, PC, cycle count, halt flag, row, field and history count. The input suite builds a separate program from a blank page, feeds it all six inputs, then replaces its WAIT loop with HALT.
* `computer/tests/timing.js` is a browser evaluation function for the single-click experiment. To replicate the control, set substeps to zero in a temporary copy of game.mjs and rebuild that copy.
* Serializing the live HTML after three Continue presses and reopening it restored all 281 checked fields at instruction 648. Continuing returned 55. Changing only word 193 to 23130 (ZZ) in a copy of data.css triggered the unknown mnemonic fault on line 1.

## Next hardware constraint

This boot image already uses 160 of the 256 words for resident code and constants. A 12-word program can exercise the assembler but cannot host it. The next useful change is separate firmware and user banks with a common calling convention. Keep the 8-bit local addresses and add a bank register for external data plus an explicit far transfer. Test with a loader that assembles into a different bank and returns on a software trap. Count the added state-transfer cost before choosing a bank count. The machine still needs a return convention and durable storage before an OS can host a compiler of any useful size.
