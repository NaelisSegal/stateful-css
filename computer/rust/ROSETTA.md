# Rosetta Code coverage

Measured on 17 December 2026, for the Rust that the [compiler here](README.md) takes, running in
the [operating system](../os/README.md) on the CSS computer. To compare with Realms, it uses the
same 120 tasks that Realms was measured on (`~/realms/docs/rosetta.md`: a random sample of the
1,361 tasks, `random.seed(17)`), with each task's description read from Rosetta Code.

**How sure this is.** Seven tasks were written and run (marked RUN below), and two programs from
outside the sample: all nine are in [rosetta/](rosetta), and `node computer/tests/rosetta.mjs`
runs each one in the system on the model and with rustc and checks that the screens are the same.
They all are. The other 113 verdicts are judged from the task and what the compiler can do. The
nine runs say that judging is a little hopeful: three of them needed a small change for
something that isn't there yet (slicing, tuples, a `0` whose type rustc would infer), so
"works now" below includes small changes like those.

## Result

| | tasks | share |
|---|---:|---:|
| Works now | 59 | 49% |
| Part of it now (the rest is too big, too slow, or not ASCII) | 8 | 7% |
| Only with a big workaround (big numbers by hand, a parser by hand) | 9 | 8% |
| After batch 1: mostly 32-bit numbers | 13 | 11% |
| After generics (`Option`) | 2 | 2% |
| After closures | 1 | 1% |
| Needs 64-bit numbers | 4 | 3% |
| Needs floats | 9 | 8% |
| Never: files, network, threads, the date, data far bigger than memory | 13 | 11% |
| Not a fair test | 2 | 2% |

So today about half the tasks work, and about 65% once the planned batches are in. Realms does
82%. With a sample of 120 the shares are good to about 9 points either way.

What would move the most: **32-bit numbers** (13 tasks, and they would finish several of the
"part" ones), then **floats** (9) and 64-bit numbers (4). I had put floats under "never in practice";
this count is a reason to look again. In software, an
`f64` sum takes a few hundred instructions, so a formula like Haversine would take seconds to a
minute here, while solving 100 equations (Resistor mesh) would take days.

What never works, and why:
- no files, network, environment, threads, or keys sent to other programs: 9 tasks. The page has
  only itself.
- the date: CSS has no way to read the clock.
- data far bigger than 64K words: a 466,000-word list, a 300 KB file, primes below 10^9.

## Speed

On the page, compiling costs about 200 instructions for each character of source, so a program
of 1,000 characters takes 3 to 4 minutes to compile at about 1,000 instructions a second. Most
tasks then run in seconds; the nine runs took 3 to 8 minutes each, all in. The 100 digits of pi
take about 24 minutes, almost all running. A million-trial simulation would take hours.

## The nine programs

| Program | | Instructions, compiling and running |
|---|---|---:|
| `substring.rs` | Substring | 172,558 |
| `bf.rs` | A Brainfuck interpreter that prints Hello World! (not in the sample) | 231,755 |
| `fridays.rs` | Last Friday of each month | 246,076 |
| `classes.rs` | Classes: a struct, impl, and a trait for two types | 248,845 |
| `bezier.rs` | Bitmap/Bézier curves/Cubic, drawn on the screen's dots | 320,624 |
| `longmult.rs` | Long multiplication: 2^64 × 2^64 | 349,291 |
| `kosaraju.rs` | Kosaraju's strongly connected components | 358,725 |
| `hq9.rs` | Execute HQ9+ | 495,320 |
| `pi.rs` | 100 digits of pi by a spigot (not in the sample) | 1,453,764 |

## Every task in the sample

| Task | Verdict | Note |
|---|---|---|
| 99 bottles of beer | works now | strings and numbers; the 99 verses scroll by on the 40-column screen |
| Abelian sandpile model/Identity | works now | 3×3 arrays of small numbers |
| Align columns | works now | the text in the program; widths and padding by hand |
| Almost prime | works now | trial division; the table fits u16 |
| Anadromes | never | needs the 466,000-word words.txt; memory is 64K words |
| Apply a callback to an array | after closures | needs fn pointers or closures (batch 5); a trait works today as a stand-in |
| Bernoulli's triangle | works now | row 14 tops out at 2^14, which fits u16 |
| Bernstein basis polynomials | needs floats | needs f64 |
| Bifid cipher | works now | 5×5 squares as arrays of bytes |
| Binomial transform | needs 64-bit numbers | the transformed sequences pass 2^32 |
| Bitmap/Bézier curves/Cubic | works now | RUN: integer de Casteljau drawn on the 80×40 dots |
| Blum integer | part of it now | first 50 now; the 26,828th (524,273) needs u32 and a sieve bigger than memory |
| Bron–Kerbosch algorithm | works now | sets as bits of a u16 |
| Call a function | part of it now | plain, fixed and method calls now; first-class functions and closures need batch 5 |
| Catmull–Clark subdivision surface | needs floats | needs f64 and maps |
| Circular primes | after batch 1 (32-bit numbers…) | the 19th circular prime is 199,933 |
| Conditional structures | works now | if, else, match, if let |
| Conjugate transpose | needs floats | complex numbers with square roots |
| Copy stdin to stdout | works now | keys to the screen: the page has no stdin, read_key stands in |
| CSV to HTML translation | works now | escaping by hand |
| Date format | never | a page in CSS has no way to read the date |
| Deming's funnel | needs floats | means and standard deviations |
| Descending primes | after batch 1 (32-bit numbers…) | the largest is 87,654,321 |
| Determine if a string has all the same characters | part of it now | ASCII cases now; the emoji cases need Unicode text, which the screen can't show |
| Determine if a string is squeezable | part of it now | ASCII cases now; guillemets and emoji can't be shown |
| Ethiopian multiplication | works now | 17 × 34 |
| Execute HQ9+ | works now | RUN: interpreter over a &str, with the 99 verses |
| Factorize string into Lyndon words | works now | Duval on a 128-byte string |
| FASTA format | works now | the FASTA text written into the program |
| Faulhaber's triangle | after batch 1 (32-bit numbers…) | rationals with signs; i32 is enough |
| Fibonacci n-step number sequences | works now | 10 terms of each fit u16 |
| First-class functions | needs floats | sin, cos, asin, acos |
| Flipping bits game | works now | read_key and random() |
| Greatest prime dividing the n-th cubefree number | part of it now | first 100 terms and the 1,000th now; the 1e5..1e7th need arrays far bigger than memory |
| Hash from two arrays | only with a big workaround | no HashMap: an array of pairs with a search |
| Haversine formula | needs floats | trigonometry |
| Held–Karp algorithm | works now | bit-mask DP over 4 cities |
| Hello world/Graphical | works now | the page's screen is the GUI object |
| Hello world/Newbie | works now | open the page, type, run |
| History variables | works now | a struct with an array of past values |
| Huffman coding | works now | the tree as arrays of indices |
| Image convolution | only with a big workaround | a small image in the program, integer kernel, shown on the dots |
| Increment a numerical string | works now | digit by digit, so any length |
| Josephus problem | works now | 41 prisoners |
| Kosaraju | works now | RUN: recursion over a struct of arrays; [0 0 0 3 3 5 5 7] |
| Lah numbers | after batch 1 (32-bit numbers…) | L(12,1) is 12! = 479,001,600 |
| Last Friday of each month | works now | RUN: Zeller; the 2012 list matches |
| Latin Squares in reduced form/Randomizing using Jacobson and Matthews' technique | part of it now | order 5 now; order 256 a thousand times is far too slow |
| Law of cosines - triples | part of it now | 1..13 now; the 10,000 extra needs u32 and 50 million steps |
| List rooted trees | works now | strings of brackets in arrays |
| Literals/Floating point | needs floats | float literals |
| Logical operations | works now | bool and, or, not, ^ |
| Long multiplication | works now | RUN: digit arrays; 2^64 × 2^64 matches |
| Lucas-Lehmer test | works now | the task allows the language's own precision: M2..M13 in u16 |
| Luhn test of credit card numbers | works now | digits of a string |
| Mad Libs | works now | typed on the on-screen keys; the 1,000 clicks limit the story |
| Magic constant | needs 64-bit numbers | the 1,000th constant needs u32, the 10^10 stretch 64 bits |
| MD5 | after batch 1 (32-bit numbers…) | 32-bit words; possible today only by pairing u16s by hand |
| Middle three digits | after batch 1 (32-bit numbers…) | negative numbers and 987,654,321 |
| Multi-base primes | after batch 1 (32-bit numbers…) | 36^4 = 1,679,616 |
| Möbius function | works now | values 1..99, the minus signs printed |
| Ormiston triples | never | primes below 10^9: far too big and slow |
| P-Adic square roots | needs 64-bit numbers | needs p^k up to 2^30 and products of those |
| P-value correction | needs floats | p-values |
| Palindrome dates | works now | years 2020..9999 as digits |
| Pangram checker | works now | 26 flags |
| Partition an integer x into n primes | after batch 1 (32-bit numbers…) | 99,809 is above 65,535 |
| Pell numbers | needs 64-bit numbers | P20 needs u32, the Pell primes more than 64 bits |
| Pierpont primes | after batch 1 (32-bit numbers…) | the 50th is about 60 million |
| Ranking methods | works now | fractional ranks printed as text |
| Reduced row echelon form | after batch 1 (32-bit numbers…) | signed rationals |
| Resistor mesh | needs floats | Gaussian elimination on 100 unknowns |
| Roman numerals/Decode | works now | table of letters |
| SEDOLs | works now | weights and checksums |
| Sequence of primes by trial division | works now | primes below 100 |
| Singly-linked list/Traversal | works now | a list linked by indices in an array; Box and Option come with batches 2 and 4 |
| Sleeping Beauty problem | part of it now | 10,000 trials take minutes; the usual 1,000,000 would take hours |
| Solve a Holy Knight's tour | works now | backtracking with Warnsdorff ordering |
| Sort an integer array | works now | a sort written by hand; there is no library sort |
| Sort using a custom comparator | works now | a sort with a named compare function |
| Sorting algorithms/Bead sort | works now | beads as counts |
| Sorting algorithms/Strand sort | works now | arrays with lengths |
| Specific characters | works now | counts of bytes |
| Spinning rod animation/Text | works now | frames with a busy wait |
| Stable marriage problem | works now | 10 and 10, preferences as arrays |
| Stirling numbers of the first kind | after batch 1 (32-bit numbers…) | S1(12,1) = 11! |
| Strip comments from a string | works now | bytes up to a marker |
| Substring | works now | RUN: without slicing (not there yet), with a start and an end |
| Sum and product of an array | works now | sum and product |
| Sum multiples of 3 and 5 | after batch 1 (32-bit numbers…) | 233,168 |
| Tau function | works now | divisors of 1..100 |
| Text processing/1 | never | the readings file is about 300 KB |
| Thue-Morse | works now | bits |
| Undefined values | after generics | Option is Rust's answer |
| Vigenère cipher/Cryptanalysis | only with a big workaround | integer scores instead of float frequencies |
| Vogel's approximation method | works now | integer costs |
| XML/Input | works now | a scanner over the fragment; É can't be shown |
| Zeckendorf arithmetic | works now | digit arrays |
| Bernoulli numbers | only with a big workaround | B60 needs numbers of ~40 digits: big numbers by hand, and slow |
| Bitmap/Write a PPM file | never | writing a file: no std::fs |
| Classes | works now | RUN: struct, impl, trait |
| Inner classes | after batch 1 (32-bit numbers…) | nested items need inline modules (batch 1) |
| Left factorials | only with a big workaround | big numbers by hand |
| Modular exponentiation | only with a big workaround | big numbers by hand, and hours of work |
| Pell's equation | only with a big workaround | big numbers by hand |
| Sequence: nth number with exactly n divisors | only with a big workaround | 41^12 is beyond 64 bits |
| XML/XPath | only with a big workaround | an XML parser by hand |
| DNS query | never | network |
| Echo server | never | network |
| Environment variables | never | environment variables |
| Fixed length records | never | files |
| Object serialization | never | files |
| Parallel calculations | never | threads |
| Rename a file | never | files |
| Simulate input/Keyboard | never | keys to other programs |
| Documentation | works now | // and /// comments |
| Naming conventions | not a fair test | a discussion |
| Null object | after generics | Option is Rust's answer |
| SQL-based authentication | not a fair test | a MySQL client |
| Variable size/Set | works now | u8, u16 and usize are sized types |
