# Cascade C12

The [long-term goal](GOAL.md) is a self-hosting compiler for a Rust subset
with data-carrying enums, pattern matching and a small trait system.

Open [index.xhtml](index.xhtml) in a recent desktop Chrome. Keep the surrounding files in place. The page runs from disk with scripts blocked. The 12 in C12 is the address width. Words and registers are 16 bits.

Press **Run 216** nine times. The processor executes 1,820 instructions and pauses after assembling the text on the left. The memory panel at 800 now contains the emitted instructions. Press once more. The program calls a subroutine to sum 1 through 10, returns and writes **0037 / 55** to FFF. The full run takes 1,857 instructions.

**Step** executes one instruction. **Undo** reverses one whole input, including its memory writes. **Restart** resets registers and execution while keeping RAM, including the source and previous output. **Clear** sets the source length to zero. It leaves the old bytes beyond the end. Reload to restore the original image.

## Write a program

Choose Clear, then use the on-screen keys to enter the following. Press Enter between lines. The final newline is optional.

```
LI 1 2A
LA FFF
ST 1D0
HL
```

Run until the assembler pauses. Run once more for **002A / 42**. The first line puts hexadecimal 2A in R1. The second puts address FFF in RD. The third stores R1 at RD plus zero. The last halts.

For longer programs, edit a plain text file and run these commands from the repo root. The builder copies literal ASCII characters into the boot image. Reload the page after each build.

```sh
C12_SOURCE=computer/c12/factorial.asm node computer/c12/build.mjs
# Restore the default program
node computer/c12/build.mjs
```

[The factorial program](factorial.asm) computes 6! recursively. It starts RE at F00. Each call saves RF and the argument in two consecutive words, advances RE by two, then calls itself. On return it subtracts two, reloads RF and the argument and multiplies. The final result is 720 and RE is back at F00. This is a software convention. The processor only supplies a link register.

## Source language

Use uppercase ASCII with LF line endings. Put a two-letter mnemonic at the beginning of a line, then the exact number of hexadecimal digits in the table. Spaces after the mnemonic are optional. Blank lines are allowed. There are no comments. The panel appends characters and deletes from the end. Editing restarts assembly.

A line containing `:A` binds A to the next instruction. Names run from A to Z. Use `CL @A`, `JP @A` or `LA @A` for absolute addresses, and `NZ 1@A` or `JZ 1@A` for signed relative offsets. The assembler scans once for labels, then reads mnemonic pairs, parses digits, resolves operands and emits one word per instruction. It appends a halt, clears the registers and waits at PC 045. The next instruction jumps to 800. Faults halt with the source line in RE.

## Instruction set

A, B and C each identify one register by a hex digit. K is one hex digit, II is a byte and PPP is a 12-bit address. Arithmetic wraps to 16 bits. Addresses wrap at 4096. R0 is writable. The assembler uses it as zero. The processor increments the PC before branches and calls. A call saves that incremented PC in RF.

| Source | Word | Effect |
|---|---|---|
| NO, HL, WT, RT | 0000 through 0003 | No operation, halt, pause until next input, jump to RF |
| MV BC | 01BC | Copy C to B |
| LT BC, SL BC, EQ BC | 02BC, 03BC, 0CBC | Set B to 1 or 0 for unsigned B < C, signed B < C, B = C |
| AN BC, OR BC, XR BC | 04BC through 06BC | Replace B with AND, OR or XOR of B and C |
| SH BC, SR BC | 07BC, 08BC | Shift B left or logically right by the low four bits of C |
| NT BC | 09BC | Set B to the bitwise complement of C |
| JR B0, CR B0 | 0AB0, 0BB0 | Jump or call through B. The last digit is ignored |
| LI A II, HI A II | 1AII, 2AII | Load an unsigned byte, or replace the high byte only |
| AI A II | 3AII | Add a signed byte to A |
| LD ABK, ST ABK | 4ABK, 5ABK | Read into A or store A at B plus unsigned K |
| AD ABC, SU ABC, MU ABC | 6ABC, 7ABC, 8ABC | Set A to the sum, difference or product of B and C |
| DV ABC, MD ABC | 9ABC, AABC | Unsigned quotient or remainder of B and C. A zero divisor gives zero |
| JZ A II, NZ A II | BAII, CAII | Branch if A is zero or nonzero. Add signed II to the incremented PC |
| JP PPP, CL PPP, LA PPP | DPPP, EPPP, FPPP | Jump, call or load RD with PPP |
| DW HHHH | HHHH | Emit the raw word |

## Memory and the CSS circuit

| Address | Boot convention |
|---|---|
| 000–0D7 | Hand-written assembler and its fault handlers |
| 100–160 | Mnemonic table and sentinel |
| 300–319 | Label addresses |
| 400–7FF | Up to 1,024 ASCII characters, one per word |
| 800 onward | Emitted program and trailing halt |
| F00 onward | Example stack |
| FFF | Output observed by the panel |

All 4,096 words are writable, including the assembler. No hardware protection separates these regions. A program can overwrite the loader or itself. At boot R1 and R2 delimit the half-open source range.

Only the register file and small control fields use the engine's alternating banks and 10 layout containers. RAM lives in ordinary inherited CSS custom properties. A missing word reads as zero. A read selects one of 64 pages, then one of its 64 words. Each instruction emits a single address and value. Registers use internal destinations 4096 through 4111. Within a block, fetches, register reads and loads search earlier writes newest first. This lets a store change an instruction about to be fetched.

After 24 stages a child element inherits the write ports. RAM is committed in 32 pages of 128 words. The block works out one flag for each page it stored into, and a container style query on that flag selects the page. Within a selected page each word takes its newest matching value or inherits its previous value. The next block reads that snapshot. Front-panel character deposits use a separate port. No RAM word is packed into a layout box while a chain is being played. The generated stylesheet still scales with the address space and the number of stages.

One Run can execute nine such blocks. A pause or halt suppresses later stages and blocks. Idle blocks skip the circuit. Stage-specific function names and separate read paths avoid Chrome returning zeros when a dependent call reuses a CSS function.

## Limits and verification

* Tested with Chrome 158. The page is XHTML because one chain of turns nests far deeper than the HTML parser's 512 levels. Chrome's XML parser stops at 5,000 levels, so a single chain holds at most 262 turns.
* The page is therefore two chains of 150 turns: 300 actions, including edits and memory navigation, and at most 64,800 instructions if every action runs a full batch. `C12_STRETCHES=4 node computer/c12/build.mjs` builds four chains (600 actions, 129,600 instructions). Each chain adds about 0.85 MB to the page and 0.3 MB to its channel sheet. The text panel shows only the end of long sources.
* RAM cannot be inherited from one chain into the next, so it crosses a boundary through layout. The finished chain's last element draws 2,048 boxes, two words a box. The next chain reads them down 2,048 nested containers before its first turn.
* Clicks get slower in each later chain. Measured on a four-chain page on this Mac, Run 216 took about 35 to 45 ms in chain 1, 250 ms in chain 2, 640 ms in chain 3 and 1 second in chain 4. An edit took about the same as a Run in chains 2 to 4, and 10 to 30 ms in chain 1. The action that finishes a chain took 0.65, 1.5 and 2.4 seconds. The cause is known and not yet fixed: the keys and readouts a turn draws are fixed-position boxes, and placing them makes Chrome lay out again every container that takes its size from an anchor, in every chain played so far. In a test page, content in normal flow inside a `contain: strict` box did not have this cost.
* Checkboxes reduced idle input cost in this experiment. Their live checked state does not serialize as open attributes did in C16. There is no durable save. Undo is the reset button of the previous turn's form, shown on the turn that is waiting. It releases a slot.
* This is a guest assembler for user programs. It cannot yet rebuild its own full image. The current source window, fixed load address and instruction budget constrain that next step.

From the repo root, run `node computer/tests/c12-firmware.mjs` for the mutable-array interpreter tests. They check expected machine words, 256 immediate patterns, labels, error cases, branch limits and recursion.

For browser comparisons, run `node computer/tests/c12-run.mjs demo edit isa boundary cross tail`. It opens a fresh tab for each suite in a Chrome started with remote debugging on port 9222 and runs the function that `computer/tests/c12-browser.mjs` prints. `cross` assembles across the first chain boundary and takes Undo back over it. `tail` plays every prepared turn. The ISA and boundary suites install literal test images before the first input. For `factorial`, set `C12_SOURCE=computer/c12/factorial.asm` for both the build and the test command. Rebuild normally afterward.

Each test compares all 4,096 words, 16 registers, PC, halt, cycles, source length, memory window and turn after every click against [the reference interpreter](../tests/c12.mjs). The seven suites passed on this Mac on 14 December 2026: 834 clicks on a four-chain page for the first six, and 21 for `factorial` on the two-chain page. Timings come from a tab driven over a bare CDP socket. Timings taken through the DevTools MCP made deep pages look three to five times slower than they are.
