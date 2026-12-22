// A compiler for a part of Rust, for the computer in CSS. It is written in that part of Rust.
//
// It reads the source with text() and writes machine code to memory from OUT. It goes over the
// source twice: once to note what there is (items.rs), once to write the code. There is no
// syntax tree. Code is written as each expression is read (expr.rs).
//
//   place.rs   where things are in memory
//   read.rs    characters to tokens, and the table of names
//   types.rs   types, and the fields, variants and methods that belong to them
//   code.rs    instructions, jumps, registers and places in memory
//   expr.rs    operators, and everything else that gives a value
//   call.rs    calls, and functions with type parameters
//   closure.rs closures, and what type parameters like F: Fn(A) -> B say
//   iter.rs    iterators and ranges
//   flow.rs    blocks, statements, if, match and loops
//   pattern.rs patterns, and whether a match takes everything
//   borrow.rs  whether what was moved or borrowed is used, and how long references last
//   items.rs   consts, structs, enums, traits and functions
//
// Whatever it accepts should be Rust that means the same to rustc. If it can't do something it
// has to say so. What it doesn't check is listed in README.md.

#[path = "../machine.rs"]
mod machine;
mod place;
mod read;
mod types;
mod code;
mod expr;
mod call;
mod flow;
mod pattern;
mod borrow;
mod closure;
mod iter;
mod items;
mod check;
use closure::*;
use machine::*;
use place::*;

const NAMES: usize = 2304;
const STD_NAMES: usize = 128; // the ones that `use std::` can bring in are among these, from Debug on
const BUCKETS: usize = 256; // find_name counts on this
const TYPES: usize = 640;
const MEMBERS: usize = 1664;
const PAYLOADS: usize = 160;
const FNS: usize = 900;
const PARAMS: usize = 2100;
const TAKEN: usize = 224;
const LOCALS: usize = 64;
const STRINGS: usize = 96;
const WORD: u32 = 0x100; // in string_file: not a string, but one word, which is in string_at
const CONST: u32 = 0x400; // or a const, whose number is in string_at
const PIECE: u32 = 0x800; // or a piece of the text of a format!(), up to a { or }, in the file with the rest of it
const NAME: u32 = 0x1000; // or a name, whose number is in string_at
const ITEMS: u32 = 0x200; // or an array of numbers in the file with the rest of the number
const FIXES: usize = 256;
const CHECKED: usize = 6;
const KNOWN: usize = 512;
const HIDDEN: u32 = 0x10000; // with the name of a variable: it can't be seen now
const PATS: usize = 384;
const ROWS: usize = 512;
const CELLS: usize = 1024;
const LOOPS: usize = 12; // loops inside each other
const TPS: usize = 32; // type parameters that mean something at one time
const BINDS: usize = 1280; // the types that all made types and functions were made with
const NOTES: usize = 1600; // what a fn does with its variables: see borrow.rs
const PATHS: usize = 640;
const HOMES: usize = 192;
const REGIONS: usize = 512; // less than 4096
const FLOWS: usize = 640;
const KNOWS: usize = 32;
const WAITS: usize = 256;
const LIVES: usize = 48;
const CAPS: usize = 64; // what closures captured
const GIVEN: usize = 16; // types between < and > that are being read
const NONE: u32 = 0xFFFFFFFF; // no type
const IS_ENUM: u32 = 8; // with what a struct or enum with type parameters derives: it is an enum
const STALE: u32 = 0xFFFFFFFF; // the size of a type that was made from something that has changed
const TEMPLATE: u32 = 0xFFFFFFFF; // the place of a fn with type parameters, which has no code of its own
const BY_DERIVE: u32 = 1; // in member_at of a Trait that a type has. Else it is where its impl has type parameters
const ITS_CONST: u32 = 0xFFFFFFFE; // in fn_at, for a const of a trait. Its value is in fn_first, if fn_params says it has one
const PLACED: u32 = 0x80000000; // in fn_at: the rest is where the fn is, and not the calls that wait for that
const WITH_SELF: u32 = 0x8000; // in fn_params
const MADE: u32 = 0x8000; // in fn_taken: the fn was made from the one whose number is the rest
const CLOSURE: u32 = 0x10000; // and then it is the one of a closure, and the rest is the fn around that
const IMPLIED: u32 = 0x10000000; // the name of a type parameter written as `impl Fn()`, with its place
const ALIAS: u32 = 0x100000; // with a name: `type A = B`
const HOME: u32 = 12; // with a name or member: from this bit on there are four for its file
const PUB: u32 = 0x10000; // and then one that says it is pub
const MACHINE: u32 = 0x8000; // the bit of the machine in `sees`
const LINE: u32 = 48; // the length of the lines in the library, and where in them the name is
const NAME_AT: u32 = 6;

// Registers. R0 is always zero. R1 to R3 are for a moment's use. Values that an expression is
// still working on are in FIRST to LAST. Arguments and results travel there too. Variables are
// in the ones from VARS down to LAST + 1, and the rest of them are on the stack. A function puts
// back the variable registers it used. `self` comes in THIS and not with the other arguments, so
// that a method which calls another one of its own has nothing to move.
const FIRST: u32 = 4;
const LAST: u32 = 8;
const VARS: u32 = 12;
const THIS: u32 = 13; // self, in a fn that has one. A fn leaves it as it was.
const SP: u32 = 14;
const LINK: u32 = 15;
const ARGS: u32 = 5; // how many arguments go in registers

// Instructions: the word with its registers left out.
const HL: u32 = 0x0001;
const RT: u32 = 0x0003;
const CP: u32 = 0x0004;
const JX: u32 = 0x0006;
const CX: u32 = 0x0007;
const LW: u32 = 0x0010;
const LN: u32 = 0x0020;
const TF: u32 = 0x0030;
const CR: u32 = 0x0050;
const PU: u32 = 0x0060;
const PO: u32 = 0x0070;
const KY: u32 = 0x0080;
const MV: u32 = 0x0100;
const LT: u32 = 0x0200;
const SL: u32 = 0x0300;
const AN: u32 = 0x0400;
const OR: u32 = 0x0500;
const XR: u32 = 0x0600;
const SH: u32 = 0x0700;
const SR: u32 = 0x0800;
const NT: u32 = 0x0900;
const TX: u32 = 0x0A00;
const BE: u32 = 0x0B00;
const EQ: u32 = 0x0C00;
const BN: u32 = 0x0D00;
const BL: u32 = 0x0E00;
const BA: u32 = 0x0F00;
const LI: u32 = 0x1000;
const AW: u32 = 0x2000;
const AI: u32 = 0x3000;
const LD: u32 = 0x4000;
const ST: u32 = 0x5000;
const AD: u32 = 0x6000;
const SU: u32 = 0x7000;
const MU: u32 = 0x8000;
const DV: u32 = 0x9000;
const MD: u32 = 0xA000;
const JZ: u32 = 0xB000;
const NZ: u32 = 0xC000;
const JP: u32 = 0xD000;
const CL: u32 = 0xE000;
const IE: u32 = 0xF000;
const NOT: u32 = 0x0080; // in IE: jump if it is not equal

// The keywords, in the order of `keyword` in read.rs, and then the names the compiler knows:
// they are the first line of the prelude, which is a text file and not in memory. They are the
// first names in the table, so a name's number says what it is.
const KEYWORDS: u32 = 24;
const N_SELF: u32 = 25;
const N_SELF_TYPE: u32 = 26;
const N_STATIC: u32 = 27;
const N_SUPER: u32 = 28;
const N_CRATE: u32 = 29;
const N_ANY: u32 = 30;
const N_U8: u32 = 31;
const N_U32: u32 = 32;
const N_USIZE: u32 = 33;
const N_BOOL: u32 = 34;
const N_CHAR: u32 = 35;
const N_STR: u32 = 36;
const N_U16: u32 = 37;
const N_I8: u32 = 38;
const N_I16: u32 = 39;
const N_I32: u32 = 40;
const N_ISIZE: u32 = 41;
const N_MACHINE: u32 = 42;
const N_MAIN: u32 = 43;
const N_DERIVE: u32 = 44;
const N_CLONE: u32 = 45;
const N_COPY_TRAIT: u32 = 46;
const N_PARTIAL_EQ: u32 = 47;
const N_LEN: u32 = 48;
const N_AS_BYTES: u32 = 49;
const N_TEXT: u32 = 50;
const N_TEXT_LEN: u32 = 51;
const N_TEXT_FILE: u32 = 52;
const N_LOAD: u32 = 53;
const N_STORE: u32 = 54;
const N_COPY: u32 = 55;
const N_HALT: u32 = 56;
const N_CALL: u32 = 57;
const N_KEY: u32 = 58;
const N_INT: u32 = 59; // what the methods of all number types belong to, in the prelude
const N_SIGNED_INT: u32 = 60; // and of those with a sign, and those without
const N_UNSIGNED_INT: u32 = 61;
const N_MOVE: u32 = 62;
const N_WHERE: u32 = 63;
const N_FN: u32 = 64; // these three in this order
const N_FN_MUT: u32 = 65;
const N_FN_ONCE: u32 = 66;
const N_TYPE: u32 = 67;
const N_ITERATOR: u32 = 68;
const N_ITERATORS: u32 = 69; // what the methods of all iterators belong to, in the prelude
const N_INTO_ITERATOR: u32 = 70;
const N_FROM_ITERATOR: u32 = 71;
const N_OS: u32 = 72;
const N_LAST: u32 = 72; // a program can't give these names to its own things
const N_ALLOW: u32 = 73;
const N_PATH: u32 = 74;
const N_CLONE_FN: u32 = 75;
const N_OPTION: u32 = 76;
const N_RESULT: u32 = 77;
const N_VEC: u32 = 78;
const N_BOX: u32 = 79;
const N_STRING: u32 = 80;
const N_ITEM: u32 = 81;
const N_NEXT: u32 = 82;
const N_INTO_ITER: u32 = 83;
const N_INTO_ITER_TYPE: u32 = 84;
const N_ITER: u32 = 85;
const N_ITER_MUT: u32 = 86;
const N_RANGE: u32 = 87;
const N_RANGE_SAME: u32 = 88; // a..=b
const N_ITER_OF: u32 = 89; // what `into_iter` gives for a Vec, a & and a &mut
const N_ITER_REF: u32 = 90;
const N_ITER_REF_MUT: u32 = 91;
const N_OPTION_ITER: u32 = 92;
const N_AS_STR: u32 = 93;
const N_VEC_MACRO: u32 = 94;
const N_RANGE_FROM: u32 = 95; // a..
const N_TARGET: u32 = 96;
const N_OWN: u32 = 97; // an array as a Vec
const N_TIMES: u32 = 98; // vec![a; n]
const N_EMPTY: u32 = 99; // vec![]
const N_BY_REF: u32 = 100; // an iterator that is a &mut to one
const N_ANY_TYPE: u32 = 101; // what a type parameter stands for while its fn is checked: see check.rs
const N_EQ: u32 = 102;
const N_PARTIAL_ORD: u32 = 103;
const N_ORD: u32 = 104;
const N_DOUBLE_ENDED: u32 = 105;
const N_EXACT_SIZE: u32 = 106;
const N_DEFAULT: u32 = 107;
const N_SEND: u32 = 108;
const N_SYNC: u32 = 109;
const N_HEAP: u32 = 110; // from here on: what only the prelude can ask for
const N_SIZE_OF: u32 = 111;
const N_CAST: u32 = 112;
const N_TAKE: u32 = 113;
const N_PANIC: u32 = 114;
const N_ASSERT: u32 = 115;
const N_WRAPPING_ADD: u32 = 116;
const N_WRAPPING_SUB: u32 = 117;
const N_WRAPPING_MUL: u32 = 118;
const N_WRAPPING_NEG: u32 = 119;
const N_WRAPPING_DIV: u32 = 120;
const N_WRAPPING_REM: u32 = 121;
const N_WRAPPING_SHL: u32 = 122;
const N_WRAPPING_SHR: u32 = 123;
const N_MIN: u32 = 124;
const N_MAX: u32 = 125;
const N_BITS: u32 = 126;
const N_SLICE: u32 = 127; // what the methods of slices belong to, in the prelude
const N_DEBUG: u32 = 128;
const N_ASSERT_EQ: u32 = 129;
const N_ASSERT_NE: u32 = 130;
const N_UNREACHABLE: u32 = 131;
const N_TODO: u32 = 132;
const N_UNIMPLEMENTED: u32 = 133;
const N_MATCHES: u32 = 134;
const N_INLINE: u32 = 135;
const N_MUST_USE: u32 = 136;
const N_SIZED: u32 = 137;
const N_DERIVED: u32 = 138;
const N_RANK: u32 = 139;
const N_EACH: u32 = 140;
const N_PART: u32 = 141;
const N_BUILD: u32 = 142;
const N_TAG: u32 = 143;
const N_PART_DEFAULT: u32 = 144;
const N_NAME_OF: u32 = 145; // what it is called, in a derive
const N_FIELD: u32 = 146; // and a part of it
const N_EQ_FN: u32 = 147;
const N_PARTIAL_CMP: u32 = 148;
const N_DEFAULT_FN: u32 = 149;
const N_CLAMP: u32 = 150;
const N_ADD_STR: u32 = 151;
const N_ADD_ASSIGN_STR: u32 = 152;
const N_CUT: u32 = 153; // `s[a..b]` of text, and the two after it `s[..b]` and `s[..=b]`
const N_PATTERN: u32 = 156; // what can be looked for in text
const N_PARSED: u32 = 157; // and what parse() can give
const N_ENDS: u32 = 158; // a range of places
const N_FORMAT: u32 = 159;
const N_WRITE_TO: u32 = 160;
const N_WRITELN: u32 = 161;
const N_TO_STRING: u32 = 162;
const N_SHOW: u32 = 163; // fmt() of Display
const N_SHOW_DEBUG: u32 = 164; // and of Debug
const N_NEW_ONE: u32 = 165; // of a Formatter, and what comes now too
const N_PIECE: u32 = 166;
const N_SPEC: u32 = 167;
const N_FILL: u32 = 168;
const N_WIDE: u32 = 169;
const N_MOST_OF: u32 = 170;
const N_ONE: u32 = 171;
const N_ONE_DEBUG: u32 = 172;
const N_HEX: u32 = 173; // and then HEX, bits and octal
const N_UPPER_HEX: u32 = 174;
const N_BINARY: u32 = 175;
const N_OCTAL: u32 = 176;
const N_UNIT_TEXT: u32 = 177;
const N_LINE: u32 = 178;
const N_BEGIN: u32 = 179;
const N_END: u32 = 180;
const N_ALL_TEXT: u32 = 181;
const N_WRITE_OUT: u32 = 182;
const READY: u32 = 99; // in `operand`
const N_ORDER: u32 = 183;
const N_FORMATTER: u32 = 189;
const N_ERROR: u32 = 190;
const N_FMT_RESULT: u32 = 191;
const N_STD: u32 = 192;
const N_OPS: u32 = 193;
const N_CMP: u32 = 194;
const N_MEM: u32 = 195;
const N_FMT: u32 = 196;
const N_ORDERING: u32 = 197;
const N_MIN_FN: u32 = 198;
const N_MAX_FN: u32 = 199;
const N_SWAP: u32 = 200;
const N_REPLACE: u32 = 201;
const N_TAKE_FN: u32 = 202;
const N_FORMATTER_STD: u32 = 203;
const N_ERROR_STD: u32 = 204;
const N_ADD: u32 = 205;
const N_NEG: u32 = 245;
const N_NOT: u32 = 247;
const N_INDEX: u32 = 249;
const N_INDEX_MUT: u32 = 251;
const N_OUTPUT: u32 = 253;
const N_DISPLAY: u32 = 254;
const N_WRITE: u32 = 255;
const N_0: u32 = 256; // from here on the names of the fields of `struct A(u32, u32)`
const N_WORDS: u32 = 267; // how many there are

#[derive(Clone, Copy, PartialEq)]
enum Tok {
    End, Name, Num, Char, Byte, Str, Static,
    Life, At,
    As, Break, Const, Continue, Else, Enum, False, Fn, For, If, Impl, In, Let, Loop, Match, Mod, Mut, Pub,
    Return, Struct, Trait, True, Use, While,
    LParen, RParen, LBrace, RBrace, LBracket, RBracket, Comma, Semi, Colon, PathSep, Arrow, FatArrow,
    Dot, DotDot, DotDotSame, Hash, Question,
    Plus, Minus, Star, Slash, Percent, And, Or, Xor, Shl, Shr, AndAnd, OrOr, Not,
    Assign, PlusSet, MinusSet, StarSet, SlashSet, PercentSet, AndSet, OrSet, XorSet, ShlSet, ShrSet,
    Same, NotSame, Less, LessSame, More, MoreSame,
}

#[derive(Clone, Copy, PartialEq)]
enum Why {
    None, Character, Number, Expected, Item, Type, Expression, Unknown, Twice, Mismatch, NotMut, NotPlace,
    NotConst, Arguments, Index, Zero, Break, TooDeep, TooManyVariables, TooMuchData, TooLong, TooMany,
    NoMain, NotYet, Missing, NotCopy, NoType, Order, Moved, Borrowed, TooShort, Unset,
}

// Types are numbers. These come first, and the others get a number as they turn up.
const UNIT: u32 = 0;
const U32: u32 = 1;
const BOOL: u32 = 2;
const CHAR: u32 = 3;
const NEVER: u32 = 4; // what comes after it is not reached
const USIZE: u32 = 5; // 32 bits here
const NUM: u32 = 6; // a number written without a type
const U8: u32 = 7;
const STR: u32 = 8; // &str, the address of its length, which the characters come after
const SELF: u32 = 10; // Self, inside a trait
const U16: u32 = 11;
const I32: u32 = 12; // also what a number is if nothing says its type
const ISIZE: u32 = 13;
const I16: u32 = 14;
const I8: u32 = 15;
const NEG: u32 = 16; // a number written without a type that has to be one with a sign
const FIRST_TYPE: u32 = 17;

// What `count` has for a number type that is still open.
const MATTERS: u32 = 1; // code was written that is different for other types
const ANY_TYPE: u32 = 16; // it doesn't have to be a number
const SIGNED: u32 = 2; // it has to be one with a sign
const BIG: u32 = 8; // a number in the source is too big for an i32

// With an instruction: its operands and result are of this type (kind() in types.rs). It has a
// second word then, the place to go to if the result doesn't fit. Without one, FREE_KIND is
// added, and the result is cut to the type.
const KIND_AT: u32 = 16;
const FREE_KIND: u32 = 8;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Word,
    Named,  // used, but not seen yet
    Array,  // of `inner`, `count` of them
    Ref,    // to `inner`
    RefMut,
    Slice,  // of `inner`, behind a reference, which is two words then: where it is, and how many there are
    Tuple,  // of `count` types, from `bound` on in `bind`
    Struct, // with `count` fields. `inner` is what it was made from, if it was
    Enum,   // with `count` variants
    Closure, // `inner` is its place in the source and `count` its fn
    Template, // a struct or enum with type parameters: `inner` is its file and `count` its place
    Open,   // a number type that is still to be settled. `count` is what is known of it, `inner` where it is from
    Same,   // it was settled: the same as `inner`
}

// What a name is, outside types. It is kept above the name's type and file, in global_ty.
const NOTHING: u32 = 0;
const IS_CONST: u32 = 0x20000;
const IS_FN: u32 = 0x40000;
const IS_TYPE: u32 = 0x60000;
const IS_TRAIT: u32 = 0x80000;
const IS_VARIANT: u32 = 0xA0000; // a variant of an enum in the prelude, like Some. Its value is the enum
const KIND: u32 = 0xE0000;

// What a name can be inside a type. `at` is a field's place, a variant's number, or a method's
// number among the functions.
#[derive(Clone, Copy, PartialEq)]
enum Member { Field, Variant, Method, Type, Trait, Const }

// Where a value is.
#[derive(Clone, Copy)]
enum Val {
    Unit,
    Const(u32),
    Reg(u32),     // in a register that is only for this
    Var(u32),     // in the register of a variable
    Local(u32),   // memory at SP + n
    Fixed(u32),   // memory of main's, n words in
    At(u32, u32), // memory at register + n
    Test(u32),    // a bool not worked out yet: true if this jump would be taken
}

// Whose memory a value is in. It matters when the value is used where it is, without a copy.
#[derive(Clone, Copy, PartialEq)]
enum Owner {
    Shared, // something else may change it
    Steady, // a variable that never changes
    Fresh,  // nothing else uses it
}

// What reading an expression gives. For a bool, `yes` and `no` are jumps already written, to be
// pointed at the code for true and for false. Each jump's second word holds the place of the
// next in the list, and 0 ends it.
#[derive(Clone, Copy)]
struct Expr {
    val: Val,
    ty: u32,
    can_set: bool,
    owner: Owner,
    yes: u32,
    no: u32,
    from: u32, // the note of where it is from, or of the lives it has: see borrow.rs
}

// A point in the source and in the code, to go back to.
#[derive(Clone, Copy)]
struct Mark {
    tok: Tok,
    num: u32,
    at: u32,
    next: u32,
    pc: u32,
    top: u32,
    frame: u32,
    data: u32,
    strings: u32,
    fixes: u32,
    notes: u32,
    paths: u32,
    homes: u32,
    regions: u32,
    flows: u32,
}

// Which variants or fields have been seen: a bit for each. `all` is for a pattern that takes
// anything.
#[derive(Clone, Copy)]
struct Seen {
    bits: [u32; 10],
    count: u32,
    all: bool,
}

fn no_mark() -> Mark {
    Mark { tok: Tok::End, num: 0, at: 0, next: 0, pc: 0, top: 0, frame: 0, data: 0, strings: 0, fixes: 0, notes: 2, paths: 2, homes: 1, regions: 2, flows: 1 }
}

// This one takes anything.
fn no_pat() -> Pat {
    Pat { is: NONE, first: 0, count: 0, of: 0 }
}

fn no_seen() -> Seen {
    Seen { bits: [0; 10], count: 0, all: false }
}

impl Seen {
    fn add(&mut self, n: u32) -> bool {
        let bit = 1 << (n & 31);
        let i = (n >> 5) as usize;
        if self.bits[i] & bit != 0 {
            return false;
        }
        self.bits[i] |= bit;
        self.count += 1;
        true
    }
}

fn plain(val: Val, ty: u32) -> Expr {
    Expr { val, ty, can_set: false, owner: Owner::Shared, yes: 0, no: 0, from: 0 }
}

// What a pattern is matched with. `r` has its value, or its first word if that says which variant
// it is, or 0 if it isn't in a register yet.
#[derive(Clone, Copy)]
struct Subject {
    e: Expr,
    whole: Expr, // before any reference was followed, for a name that takes all of it
    r: u32,
    by_ref: bool,
    whole_ref: bool,
}

// What a pattern takes: see pattern.rs.
#[derive(Clone, Copy)]
struct Pat {
    is: u32,
    first: u32,
    count: u32,
    of: u32,
}

// Where something was read, and what names meant there.
#[derive(Clone, Copy)]
struct Back {
    mark: Mark,
    file: u32,
    this: u32,
    base: u32,
    end: u32,
    lives: (u32, u32, u32),
    binding: bool,
    op: u32,
}

// A trait that closures have, as it stands after a type parameter. What isn't known yet is NEVER.
#[derive(Clone, Copy)]
struct Signature {
    at: u32, // the closure in the source that it is for
    count: u32,
    kind: u32,
    ty: [u32; 6],
    life: [u32; 6],
    result: u32,
    result_life: u32,
}

struct Compiler {
    // The sixteen that are used most come first: reaching those takes one word of code, and the
    // others three.
    tok: Tok,
    num: u32, // a number's value, or a name's number
    at: u32,
    next: u32,
    pc: u32,
    top: u32,     // the last register in use for values, the last one there is, and the most used
    frame: u32, // words of the stack in use, and the most there were
    file: u32,
    this: u32,       // the type that Self is
    vars: u32,    // the lowest register in use for variables
    locals: u32,
    fns: u32,
    data: u32, // words of memory for main in use, and the most there were
    no_range: bool, // a .. after the next expression isn't part of it
    no_struct: bool, // in `if a {`, the { is not the start of a struct
    tps: u32,        // type parameters, and which of them have a meaning where the source is read now
    var_writes: u32, // and to a variable in a register

    // the source: the token being looked at, where it starts, and where the next one might
    end: u32,

    // the code
    last: u32,
    top_most: u32,
    landed: u32,  // the last place a jump was pointed at
    stored: u32,  // where the code was when a register was last written to a near place
    oldest: u32,  // the first jump of the list that was pointed last
    checked: u32, // how many variables are known to be below a limit
    renamed: u32, // the place after an instruction whose result can still go elsewhere
    made_at: u32, // and where that instruction is
    change_at: u32, // what comes after a `&mut`
    minus_at: u32, // where what comes after a - starts
    refer_at: u32, // and after a &
    cut_at: u32, // and after a part of some text
    halved: bool, // that was a number like 128i8, which is only right after a -. It has its sign
    // The types that numbers turned out to have after code was written for them as i32s: where
    // each is from, and its type. The fn is written again then.
    known_at: [u32; KNOWN],
    known_ty: [u32; KNOWN],
    knowns: u32,
    redo: bool,

    // the fn being written
    frame_most: u32,
    vars_most: u32,
    writes: u32,     // how often something was written to memory or a fn was called
    returns: u32, // jumps to its end
    result: u32,     // NONE in a closure until something says it
    result_from: u32, // where that closure is
    result_at: Val, // the address for a result that doesn't fit a register
    in_main: bool,
    calls: bool,
    this_used: bool, // a fn without self put something in THIS
    this_place: bool, // the value before a dot is a place, and its address is wanted
    f: u32,
    data_most: u32,
    strings: u32,
    const_strings: u32,
    fixes: u32,
    hint: u32,       // what the type that is read next should be, or NONE. Type parameters get their meaning from it
    want: u32,       // what the expression that starts at `want_at` should be, or NONE
    want_at: u32,
    of_type: u32,    // the type whose fn is called, or NONE
    binding: bool,   // finding out what type parameters stand for: a type that is not known yet is NEVER
    making: bool,    // a fn is noted again, for the types it is used with
    impl_at: u32,    // where the type parameters of the impl are, or 0
    tp_base: u32,
    tp_end: u32,
    back: Back,      // where to go on after reading a fn with type parameters
    far: bool,       // a short jump in this fn was pointed too far
    bad: [u32; 4],   // the jumps on a test with 0 that have to be two words, as their place is too far
    bads: u32,
    bad_new: u32,    // the first one that was found this time
    long: bool,      // so it is written again, with long ones
    tail: [u32; 4],  // where a fn ended that puts back the registers that this one has to
    tail_from: [u32; 4],
    taken_from: u32, // the names after & in the fn being written, in taken_name
    taken_to: u32,
    binds: u32,
    given: u32,
    made_first: u32, // for the fn being written: where in `bind` its own types are
    impl_tps: u32,   // and how many type parameters its impl has
    keep: u32,       // the types up to here are used by something that stays

    prelude: bool,   // the prelude was read
    // patterns
    pat: Pat,
    pats: [Pat; PATS],
    pats_used: u32,
    row: [u32; ROWS],
    rows_used: u32,
    cell_item: [u32; CELLS],
    cell_next: [u32; CELLS],
    cells_used: u32,
    alt: u32, // in the second of two patterns with | between them: one more than the first variable of the first
    alt_end: u32,
    alt_names: u32, // which of those it has named so far, a bit each
    draft: bool,     // the fn is only read to find out types, and then written again
    draft_fns: u32,  // how many there were before that
    draft_params: u32,
    draft_prelude: bool,
    pass_types: u32, // the types from here on were made in this pass
    in_body: bool,   // types can be left out, as `_`
    after_ref: bool, // the type that is next is behind a reference
    single: bool, // a | isn't part of the pattern that is next
    pat_first: u32, // the variables from this one on need different names
    heaps: u32,      // the places in the code that want the address of the free memory
    // What borrow.rs keeps of the fn being written: see there.
    notes: u32,
    note_is: [u32; NOTES], // where it is in the source, and above that its kind
    note_path: [u32; NOTES],
    note_outer: [u32; NOTES],
    note_inner: [u32; NOTES],
    note_seen: [u32; NOTES],
    note_live: [u32; NOTES],
    note_wait: [u32; WAITS],
    paths: u32,
    path_up: [u32; PATHS],
    path_at: [u32; PATHS],
    path_size: [u32; PATHS],
    path_home: [u32; PATHS], // the variable it is in
    path_ty: [u32; PATHS],
    homes: u32,
    home_is: [u32; HOMES],
    home_deep: [u32; HOMES], // how many blocks and the like it is in
    home_outer: [u32; HOMES],
    home_inner: [u32; HOMES],
    home_path: [u32; HOMES],
    home_hit: [bool; HOMES],
    home_guess: [bool; HOMES], // see is_guess
    guess: bool,
    gives_up: bool, // a &mut is moved to where it goes
    by_ref: bool, // the type of the parameter that was read last has an & around it
    regions: u32,
    region_is: [u32; REGIONS],
    region_flow: [u32; REGIONS],
    region_first: [u32; REGIONS],
    region_last: [u32; REGIONS],
    region_seen: [u32; REGIONS],
    region_into: [u32; REGIONS],
    reach: [u32; REGIONS],
    flows: u32,
    flow_from: [u32; FLOWS],
    flow_to: [u32; FLOWS],
    flow_next: [u32; FLOWS],
    knows: u32,
    know_long: [u32; KNOWS],
    know_short: [u32; KNOWS],
    stamp: u32,
    region_stamp: u32,
    why: Why,
    for_ever: bool,
    quiet: bool,
    maybe: bool,
    extend_at: u32, // a value that is borrowed here is there as long as the variable of this let
    extend_ref: bool, // and an & is around that
    extends: bool,
    longer: bool,
    soon: bool, // the reference that is made next is for the value before a dot
    deep: u32,
    let_deep: u32,
    out_outer: u32,
    out_inner: u32,
    life_region: [u32; 16],
    // the lifetimes and type parameters that have a name where the source is read now
    life_name: [u32; LIVES],
    life_same: [[u32; 3]; LIVES], // what else one of these can be called
    life_base: u32,
    life_end: u32,
    impl_lives: u32, // the ones of the impl are before this
    life_outer: u32, // what the type that was just read names
    life_inner: u32,
    life_named: u32,
    life_list: u32,
    elided: u32,

    // What closures captured: see closure.rs.
    caps: u32,
    cap_name: [u32; CAPS],
    cap_ty: [u32; CAPS],
    cap_is: [u32; CAPS],
    signature: Signature, // what the closure that is next should be like
    caught: [u32; 16], // the variables of the fn being written that a closure wants the address of
    caught_count: u32,
    closures: u32, // how many there are whose fn wasn't written yet
    stale: [u32; 8], // closures that are another size now
    stale_count: u32,
    renewed: u32,
    at_once: bool, // a &mut for the value before a ( is one from the start
    implied: u32, // 1 where `impl Fn()` can stand for a type parameter, and 2 if it did
    in_trait: bool, // the fn that is noted is the body of one in a trait
    bare: bool, // a call has no ( and )
    squares: bool, // or [a; b] instead
    by_bound: u32, // this type parameter, less one, says what the fn that is called gives

    // The loops that are being written, from 1 on, and blocks with a label.
    loops: u32,
    loop_base: u32, // the ones up to this are outside the closure that is being read
    label: u32,      // the label of the one that is next, or 0
    loop_label: [u32; LOOPS],
    loop_kind: [u32; LOOPS],
    loop_breaks: [u32; LOOPS],
    loop_continues: [u32; LOOPS],
    loop_deep: [u32; LOOPS],
    loop_lives: [(u32, u32); LOOPS], // and the lives that those have
    loop_ty: [u32; LOOPS],     // what its breaks give
    loop_want: [u32; LOOPS],
    loop_mark: [Mark; LOOPS],

    noted: bool, // it is the second time over the source
    machine: bool, // `mod machine` was there
    library: bool, // `use os::*`, with the system's own functions

    // Which modules can be seen from where: a bit for each file, and the last for the machine.
    modules: [u32; 16], // their names
    uses: [u32; 16], // what a file has a `use` for
    shares: [u32; 16], // and with `pub use`
    brought: [u32; STD_NAMES], // for a name of std: a bit for each file that has a `use` for it
    of_param: bool, // the type before a :: is a type parameter
    op: u32, // the trait of std that the impl here is for, which says what Self::Output is
    operand: u32, // a call has its argument after an operator, up to one that binds less than this. 1 is an index
    bound_at: u32, // what comes after the name of the trait in an impl
    compares: u32, // the argument of a call is the right side of a comparison, whose left side was behind so many references, and 1
    compare_ty: u32, // and what that is expected to be
    rank: u32, // which of less, equal and more give true in it, or 0 for ==
    ready: Expr, // when `operand` is READY: that argument
    piece_at: u32, // or, if this isn't 0, a piece of text in piece_file
    piece_file: u32,
    part_name: u32, // for derive: the name of that part, or 0
    part_at: u32, // for derive: which part of the type it is about now
    part_ty: u32,
    any_part: bool, // a type parameter has every trait
    sees: u32, // the ones that can be seen from this file
    is_pub: bool, // the item that is next
    traits: bool,
    is_static: bool, // false after a reference type without 'static
    files: u32,
    source: u32, // the text file that is the first, or its address
    main: u32,
    names: u32,
    types: u32,
    members: u32,
    payloads: u32,
    params: u32,
    taken: u32,
    derives: u32, // 1 for Copy, 2 for PartialEq, 4 for Clone, and from 16 on Eq, PartialOrd, Ord, Debug and Default
    checking: bool, // the fns with type parameters are checked first
    lacks: bool, // a type doesn't have what a bound says
    main_bound: u32, // where in a list of bounds the one is that says most, or 0

    name_at: [u32; NAMES],   // where it was first seen in its file
    name_link: [u32; NAMES], // the next name with the same hash, and above that its length and four hash bits
    word: [u32; 32],        // the letters of the name that was just read
    buckets: [u32; BUCKETS],
    global_val: [u32; NAMES], // a const's value, or the number of the fn or type
    global_ty: [u32; NAMES],
    name_member: [u32; NAMES], // the last member of any type with this name, and above that the name's file

    shape: [Shape; TYPES],
    inner: [u32; TYPES],
    count: [u32; TYPES],
    size: [u32; TYPES],
    one: [bool; TYPES],      // fits in a register
    can_copy: [bool; TYPES],
    can_compare: [bool; TYPES],
    can_clone: [bool; TYPES], // it is Clone and not Copy, and a copy of its words is a clone
    has_ref: [bool; TYPES],  // there is a reference in it
    has_life: [bool; TYPES], // and not only with 'static
    has_mut: [bool; TYPES],  // there is a &mut in it
    life_count: [u32; TYPES], // one more than how many lifetimes it has, if it has any
    bound: [u32; TYPES],     // for a made type or a tuple: where in `bind` its types are
    bind: [u32; BINDS],
    tp_name: [u32; TPS],
    tp_ty: [u32; TPS], // NONE until it is known
    tp_bound: [u32; TPS], // where in which file it says what that has to be able to do, or 0
    tp_file: [u32; TPS],
    given_ty: [u32; GIVEN],

    member_of: [u32; MEMBERS],   // the type it belongs to, and above that which kind it is
    member_link: [u32; MEMBERS], // another with the same name, in 12 bits. Above them: how many payloads a
                                 // variant has, or the file of a field or method, and 16 if it is pub
    member_at: [u32; MEMBERS],
    member_ty: [u32; MEMBERS],    // a field's type, or the first of a variant's payloads
    payload_ty: [u32; PAYLOADS],
    payload_name: [u32; PAYLOADS], // 0 for one without a name
    payload_stays: [bool; PAYLOADS], // it says 'static
    member_stays: [bool; MEMBERS], // and for a field. A const of a type parameter has it too: its value isn't known

    // A trait starts with one that isn't a fn: fn_first says where in the source what comes after
    // its name is. For a fn that has a body there, fn_at is the number of the next one, which is
    // that body. That one is made for each type like a fn with type parameters.
    //
    // A fn with type parameters has no types here. It keeps where its impl's type parameters are
    // in fn_first, where its name is in the source in fn_result, and its file above its name.
    fn_first: [u32; FNS], // its parameters in param_ty. A made fn has two more: Self, and its types in `bind`
    fn_params: [u32; FNS], // how many it has, and WITH_SELF if the first is self
    fn_result: [u32; FNS],
    fn_at: [u32; FNS],     // the calls that were written before its place was known, or PLACED and its place
    fn_name: [u32; FNS],
    fn_taken: [u32; FNS],  // the names after & in it, in taken_name. For a made fn, MADE and what it was made from
    param_ty: [u32; PARAMS],
    param_life: [u32; PARAMS], // which lives its type names: see borrow.rs
    fn_life: [u32; FNS], // and what the fn gives
    taken_name: [u32; TAKEN],

    local_name: [u32; LOCALS],
    local_ty: [u32; LOCALS],
    local_mut: [bool; LOCALS],
    local_home: [u32; LOCALS],
    local_far: [bool; LOCALS], // a closure has its address

    string_at: [u32; STRINGS], // in the source, first the consts and then the fn's own
    string_file: [u32; STRINGS],
    string_use: [u32; STRINGS], // the word of code that wants its address. For a const: where it is, once it is written
    fix: [u32; FIXES], // words of code that are a place in main's memory
    copies: [u32; 17], // calls to copy this many words
    ends: [u32; 32],   // where calls are that don't come back, to go to again
    saves: [u32; 25],  // calls from where a fn starts, to save registers and take arguments
    moves: u32,        // how many arguments of the fn being written go to the registers for variables, in order
    local_val: [Val; LOCALS],
    checked_at: [u32; CHECKED],
    checked_below: [u32; CHECKED],
    checked_pc: [u32; CHECKED], // where the check is

    // the last array that was filled with one number: where its code starts and ends, and so on
    filled_from: u32,
    filled_to: u32,
    filled_fixes: u32,
    filled_at: Val,
    filled_words: u32,
    filled_with: u32,
}

impl Compiler {
    fn fail(&self, why: Why) -> ! {
        self.fail_at(why, self.at)
    }

    fn fail_at(&self, why: Why, at: u32) -> ! {
        store(REPORT, why as u32);
        store(REPORT + 1, at);
        store(REPORT + 2, self.file);
        halt()
    }
}

fn main() {
    let mut checking = true;
    loop {
        let mut c = Compiler {
            tok: Tok::End, num: 0, at: 0, next: 0, end: 0,
            pc: 0, top: FIRST - 1, last: LAST, top_most: 0, vars: VARS + 1, landed: 0, stored: 0, oldest: 0, checked: 0, renamed: 0, made_at: 0, minus_at: NONE, refer_at: NONE, cut_at: NONE, change_at: NONE, halved: false,
            known_at: [0; KNOWN], known_ty: [0; KNOWN], knowns: 0, redo: false,
            frame: 0, frame_most: 0, vars_most: VARS + 1, writes: 0, var_writes: 0, locals: 0, returns: 0,
            result: UNIT, result_from: 0, result_at: Val::Unit, in_main: false, calls: false, this_used: false, this_place: false, f: 0, data: 0, data_most: 0,
            strings: 0, const_strings: 0, fixes: 0, this: UNIT, hint: NONE, want: NONE, want_at: NONE, of_type: NONE, binding: false, making: false,
            impl_at: 0, tps: 0, tp_base: 0, tp_end: 0,
            back: Back { mark: no_mark(), file: 0, this: 0, base: 0, end: 0, lives: (0, 0, 0), binding: false, op: 0 },
            far: false, bad: [0; 4], bads: 0, bad_new: NONE, long: false, tail: [0; 4], tail_from: [0; 4], taken_from: 0, taken_to: 0, binds: 0, given: 0, made_first: 0, impl_tps: 0, keep: 0, no_range: false, no_struct: false,
            prelude: false, heaps: 0,
            notes: 2, note_is: [0; NOTES], note_path: [0; NOTES], note_outer: [0; NOTES], note_inner: [0; NOTES], note_seen: [0; NOTES], note_live: [0; NOTES], note_wait: [0; WAITS],
            paths: 2, path_up: [0; PATHS], path_at: [0; PATHS], path_size: [0; PATHS], path_home: [0; PATHS], path_ty: [0; PATHS],
            homes: 1, home_is: [0; HOMES], home_deep: [0; HOMES], home_outer: [0; HOMES], home_inner: [0; HOMES], home_path: [0; HOMES], home_hit: [false; HOMES], home_guess: [false; HOMES], guess: false, gives_up: false, by_ref: false,
            regions: 2, region_is: [0; REGIONS], region_flow: [0; REGIONS], region_first: [0; REGIONS], region_last: [0; REGIONS], region_seen: [0; REGIONS], region_into: [0; REGIONS], reach: [0; REGIONS],
            flows: 1, flow_from: [0; FLOWS], flow_to: [0; FLOWS], flow_next: [0; FLOWS], knows: 0, know_long: [0; KNOWS], know_short: [0; KNOWS],
            stamp: 0, region_stamp: 0, why: Why::None, for_ever: false, quiet: false, maybe: false, extend_at: NONE, extend_ref: false, extends: false, longer: false, soon: false, deep: 1, let_deep: 1, out_outer: 0, out_inner: 0,
            life_region: [0; 16], life_name: [0; LIVES], life_same: [[0; 3]; LIVES], life_base: 0, life_end: 0, impl_lives: 0, life_outer: 0, life_inner: 0, life_named: 0, life_list: 0, elided: 0,
            pat: no_pat(), pats: [no_pat(); PATS], pats_used: 1, row: [0; ROWS], rows_used: 0, cell_item: [0; CELLS], cell_next: [0; CELLS], cells_used: 0, alt: 0, alt_end: 0, alt_names: 0, draft: false, draft_fns: 0, draft_params: 0, draft_prelude: false, pass_types: 0, in_body: false, after_ref: false, single: false, pat_first: 0,
            caps: 0, cap_name: [0; CAPS], cap_ty: [0; CAPS], cap_is: [0; CAPS], signature: no_signature(), caught: [0; 16], caught_count: 0, closures: 0, stale: [0; 8], stale_count: 0, renewed: NONE, at_once: false, implied: 0, in_trait: false, bare: false, squares: false, by_bound: 0,
            loops: 0, loop_base: 0, label: 0, loop_label: [0; LOOPS], loop_kind: [0; LOOPS], loop_breaks: [0; LOOPS], loop_continues: [0; LOOPS], loop_deep: [0; LOOPS], loop_lives: [(0, 0); LOOPS],
            loop_ty: [0; LOOPS], loop_want: [0; LOOPS], loop_mark: [no_mark(); LOOPS],
            noted: false, machine: false, library: false, modules: [0; 16], uses: [0; 16], shares: [0; 16], brought: [0; STD_NAMES],
            of_param: false, op: 0, operand: 0, bound_at: 0, compares: 0, compare_ty: 0, rank: 0, ready: plain(Val::Unit, UNIT), piece_at: 0, piece_file: 0, part_name: 0, part_at: 0, part_ty: 0, any_part: false,
            sees: 0, is_pub: false, traits: false, is_static: false, file: 0, files: 1, source: load(SOURCE), main: FNS as u32, names: 0, types: 0, members: 0, payloads: 0,
            fns: 0, params: 0, taken: 0, derives: 0, checking, lacks: false, main_bound: 0,
            name_at: [0; NAMES], name_link: [0; NAMES], word: [0; 32],
            buckets: [0; BUCKETS], global_val: [0; NAMES],
            global_ty: [0; NAMES], name_member: [0; NAMES],
            shape: [Shape::Word; TYPES], inner: [0; TYPES], count: [0; TYPES], size: [0; TYPES],
            one: [false; TYPES], can_copy: [false; TYPES], can_compare: [false; TYPES], can_clone: [false; TYPES], has_ref: [false; TYPES], has_life: [false; TYPES], has_mut: [false; TYPES], life_count: [0; TYPES],
            bound: [0; TYPES], bind: [0; BINDS], tp_name: [0; TPS], tp_ty: [0; TPS], tp_bound: [0; TPS], tp_file: [0; TPS], given_ty: [0; GIVEN],
            member_of: [0; MEMBERS], member_link: [0; MEMBERS],
            member_at: [0; MEMBERS], member_ty: [0; MEMBERS],
            payload_ty: [0; PAYLOADS], payload_name: [0; PAYLOADS], payload_stays: [false; PAYLOADS], member_stays: [false; MEMBERS],
            fn_first: [0; FNS], fn_params: [0; FNS], fn_result: [0; FNS], fn_at: [0; FNS],
            fn_name: [0; FNS],
            fn_taken: [0; FNS], param_ty: [0; PARAMS], param_life: [0; PARAMS], fn_life: [0; FNS], taken_name: [0; TAKEN],
            local_name: [0; LOCALS], local_ty: [0; LOCALS], local_mut: [false; LOCALS], local_home: [0; LOCALS], local_far: [false; LOCALS],
            string_at: [0; STRINGS], string_file: [0; STRINGS], string_use: [0; STRINGS], fix: [0; FIXES], copies: [0; 17], ends: [0; 32], saves: [0; 25], moves: 0,
            local_val: [Val::Unit; LOCALS], checked_at: [0; CHECKED], checked_below: [0; CHECKED], checked_pc: [0; CHECKED],
            filled_from: 0, filled_to: 0, filled_fixes: 0, filled_at: Val::Unit, filled_words: 0, filled_with: 0,
        };
        c.add_words();
        c.add_types();
        if c.compile() {
            halt();
        }
        checking = false;
    }
}
