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
//   flow.rs    blocks, statements, if, match and loops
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
mod items;
use machine::*;
use place::*;

const NAMES: usize = 930;
const BUCKETS: usize = 256; // find_name counts on this
const TYPES: usize = 90;
const MEMBERS: usize = 620;
const PAYLOADS: usize = 40;
const FNS: usize = 300;
const PARAMS: usize = 680;
const TAKEN: usize = 60;
const LOCALS: usize = 64;
const STRINGS: usize = 64;
const FIXES: usize = 200;
const CHECKED: usize = 6;
const TPS: usize = 12; // type parameters that mean something at one time
const BINDS: usize = 120; // the types that all made types and functions were made with
const GIVEN: usize = 16; // types between < and > that are being read
const NONE: u16 = 0xFFFF; // no type
const IS_ENUM: u16 = 8; // with what a struct or enum with type parameters derives: it is an enum
const FREE: u16 = 0xFFFF; // in `own` of a Subject: a new value, that a pattern can take anything out of
const TEMPLATE: u16 = 0xFFFF; // the place of a fn with type parameters, which has no code of its own
const PLACED: u16 = 0x8000; // in fn_at: the rest is where the fn is, and not the calls that wait for that
const WITH_SELF: u16 = 0x8000; // in fn_params
const MADE: u16 = 0x8000; // in fn_taken: the fn was made from the one whose number is the rest
const PUB: u16 = 0x1000; // with a name or member: it is pub. Four bits before it say in which file
const MACHINE: u16 = 0x8000; // the bit of the machine in `sees`
const LINE: u16 = 48; // the length of the lines in the library, and where in them the name is
const NAME_AT: u16 = 6;

// Registers. R0 is always zero. R1 to R3 are for a moment's use. Values that an expression is
// still working on are in FIRST to LAST. Arguments and results travel there too. Variables are
// in the ones from VARS down to LAST + 1, and the rest of them are on the stack. A function puts
// back the variable registers it used. `self` comes in THIS and not with the other arguments, so
// that a method which calls another one of its own has nothing to move.
const FIRST: u16 = 4;
const LAST: u16 = 8;
const VARS: u16 = 12;
const THIS: u16 = 13; // self, in a fn that has one. A fn leaves it as it was.
const SP: u16 = 14;
const LINK: u16 = 15;
const ARGS: u16 = 5; // how many arguments go in registers

// Instructions: the word with its registers left out.
const HL: u16 = 0x0001;
const RT: u16 = 0x0003;
const CP: u16 = 0x0004;
const JX: u16 = 0x0006;
const CX: u16 = 0x0007;
const LW: u16 = 0x0010;
const LN: u16 = 0x0020;
const TF: u16 = 0x0030;
const CR: u16 = 0x0050;
const PU: u16 = 0x0060;
const PO: u16 = 0x0070;
const KY: u16 = 0x0080;
const MV: u16 = 0x0100;
const LT: u16 = 0x0200;
const AN: u16 = 0x0400;
const OR: u16 = 0x0500;
const XR: u16 = 0x0600;
const SH: u16 = 0x0700;
const SR: u16 = 0x0800;
const NT: u16 = 0x0900;
const TX: u16 = 0x0A00;
const BE: u16 = 0x0B00;
const EQ: u16 = 0x0C00;
const BN: u16 = 0x0D00;
const BL: u16 = 0x0E00;
const BA: u16 = 0x0F00;
const LI: u16 = 0x1000;
const AW: u16 = 0x2000;
const AI: u16 = 0x3000;
const LD: u16 = 0x4000;
const ST: u16 = 0x5000;
const AD: u16 = 0x6000;
const SU: u16 = 0x7000;
const MU: u16 = 0x8000;
const DV: u16 = 0x9000;
const MD: u16 = 0xA000;
const JZ: u16 = 0xB000;
const NZ: u16 = 0xC000;
const JP: u16 = 0xD000;
const CL: u16 = 0xE000;
const IE: u16 = 0xF000;
const NOT: u16 = 0x0080; // in IE: jump if it is not equal

// The keywords, in the order of `keyword` in read.rs, and then the names the compiler knows.
// They are the first names in the table, so a name's number says what it is.
const WORDS: &str = "as break const continue else enum false fn for if impl in let loop match mod mut pub return struct trait true use while \
self Self static super crate _ u8 u16 usize bool char str machine main derive Clone Copy PartialEq len as_bytes \
text text_len text_file load store copy halt call key os allow path clone Option Result Vec Box heap size_of cast take panic assert ";
const KEYWORDS: u16 = 24;
const N_SELF: u16 = 25;
const N_SELF_TYPE: u16 = 26;
const N_STATIC: u16 = 27;
const N_SUPER: u16 = 28;
const N_CRATE: u16 = 29;
const N_ANY: u16 = 30;
const N_U8: u16 = 31;
const N_U16: u16 = 32;
const N_USIZE: u16 = 33;
const N_BOOL: u16 = 34;
const N_CHAR: u16 = 35;
const N_STR: u16 = 36;
const N_MACHINE: u16 = 37;
const N_MAIN: u16 = 38;
const N_DERIVE: u16 = 39;
const N_CLONE: u16 = 40;
const N_COPY_TRAIT: u16 = 41;
const N_PARTIAL_EQ: u16 = 42;
const N_LEN: u16 = 43;
const N_AS_BYTES: u16 = 44;
const N_TEXT: u16 = 45;
const N_TEXT_LEN: u16 = 46;
const N_TEXT_FILE: u16 = 47;
const N_LOAD: u16 = 48;
const N_STORE: u16 = 49;
const N_COPY: u16 = 50;
const N_HALT: u16 = 51;
const N_CALL: u16 = 52;
const N_KEY: u16 = 53;
const N_OS: u16 = 54;
const N_LAST: u16 = 54; // a program can't give these names to its own things
const N_ALLOW: u16 = 55;
const N_PATH: u16 = 56;
const N_CLONE_FN: u16 = 57;
const N_OPTION: u16 = 58;
const N_RESULT: u16 = 59;
const N_VEC: u16 = 60;
const N_BOX: u16 = 61;
const N_HEAP: u16 = 62; // from here on: what only the prelude can ask for
const N_SIZE_OF: u16 = 63;
const N_CAST: u16 = 64;
const N_TAKE: u16 = 65;
const N_PANIC: u16 = 66;
const N_ASSERT: u16 = 67;
const N_WORDS: u16 = 67; // how many there are in WORDS

#[derive(Clone, Copy, PartialEq)]
enum Tok {
    End, Name, Num, Char, Byte, Str, Static,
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
    NoMain, NotYet, Missing, NotCopy, NoType, Order, Moved, Borrowed,
}

// Types are numbers. These come first, and the others get a number as they turn up.
const UNIT: u16 = 0;
const U16: u16 = 1;
const BOOL: u16 = 2;
const CHAR: u16 = 3;
const NEVER: u16 = 4; // what comes after it is not reached
const USIZE: u16 = 5; // 16 bits here
const NUM: u16 = 6; // a number written without a type
const U8: u16 = 7;
const STR: u16 = 8; // &str, the address of its length, which the characters come after
const BYTES: u16 = 9; // &[u8], the same thing
const SELF: u16 = 10; // Self, inside a trait
const FIRST_TYPE: u16 = 11;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Word,
    Named,  // used, but not seen yet
    Array,  // of `inner`, `count` of them
    Ref,    // to `inner`
    RefMut,
    Struct, // with `count` fields. `inner` is what it was made from, if it was
    Enum,   // with `count` variants
    Template, // a struct or enum with type parameters: `inner` is its file and `count` its place
    Open,   // a number type that is still to be settled. `count` is 1 once that matters.
    Same,   // it was settled: the same as `inner`
}

// What a name is, outside types. It is kept above the name's type and file, in global_ty.
const NOTHING: u16 = 0;
const IS_CONST: u16 = 0x2000;
const IS_FN: u16 = 0x4000;
const IS_TYPE: u16 = 0x6000;
const IS_TRAIT: u16 = 0x8000;
const IS_VARIANT: u16 = 0xA000; // a variant of an enum in the prelude, like Some. Its value is the enum
const KIND: u16 = 0xE000;

// What a name can be inside a type. `at` is a field's place, a variant's number, or a method's
// number among the functions.
#[derive(Clone, Copy, PartialEq)]
enum Member { Field, Variant, Method }

// Where a value is.
#[derive(Clone, Copy)]
enum Val {
    Unit,
    Const(u16),
    Reg(u16),     // in a register that is only for this
    Var(u16),     // in the register of a variable
    Local(u16),   // memory at SP + n
    Fixed(u16),   // memory of main's, n words in
    At(u16, u16), // memory at register + n
    Test(u16),    // a bool not worked out yet: true if this jump would be taken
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
    ty: u16,
    can_set: bool,
    owner: Owner,
    yes: u16,
    no: u16,
}

// A point in the source and in the code, to go back to.
#[derive(Clone, Copy)]
struct Mark {
    tok: Tok,
    num: u16,
    at: u16,
    next: u16,
    pc: u16,
    top: u16,
    frame: u16,
    data: u16,
    strings: u16,
    fixes: u16,
    moved: u16,
}

// Which variants or fields have been seen: a bit for each. `all` is for a pattern that takes
// anything.
#[derive(Clone, Copy)]
struct Seen {
    bits: [u16; 10],
    count: u16,
    all: bool,
}

fn no_seen() -> Seen {
    Seen { bits: [0; 10], count: 0, all: false }
}

impl Seen {
    fn add(&mut self, n: u16) -> bool {
        let bit = 1 << (n & 15);
        let i = (n >> 4) as usize;
        if self.bits[i] & bit != 0 {
            return false;
        }
        self.bits[i] |= bit;
        self.count += 1;
        true
    }
}

fn plain(val: Val, ty: u16) -> Expr {
    Expr { val, ty, can_set: false, owner: Owner::Shared, yes: 0, no: 0 }
}

// What a match is about. `r` has its value, or its first word if it doesn't fit a register.
struct Subject {
    e: Expr,
    r: u16,
    by_ref: bool,
    own: u16, // one more than the variable that it is in, 0 if a value can't be moved out of it, or FREE
}

struct Compiler {
    // The sixteen that are used most come first: reaching those takes one word of code, and the
    // others three.
    tok: Tok,
    num: u16, // a number's value, or a name's number
    at: u16,
    next: u16,
    pc: u16,
    top: u16,     // the last register in use for values, the last one there is, and the most used
    frame: u16, // words of the stack in use, and the most there were
    file: u16,
    this: u16,       // the type that Self is
    vars: u16,    // the lowest register in use for variables
    locals: u16,
    fns: u16,
    data: u16, // words of memory for main in use, and the most there were
    no_struct: bool, // in `if a {`, the { is not the start of a struct
    tps: u16,        // type parameters, and which of them have a meaning where the source is read now
    var_writes: u16, // and to a variable in a register

    // the source: the token being looked at, where it starts, and where the next one might
    end: u16,

    // the code
    last: u16,
    top_most: u16,
    landed: u16,  // the last place a jump was pointed at
    stored: u16,  // where the code was when a register was last written to a near place
    oldest: u16,  // the first jump of the list that was pointed last
    checked: u16, // how many variables are known to be below a limit
    renamed: u16, // the place after an instruction whose result can still go elsewhere

    // the fn being written
    frame_most: u16,
    vars_most: u16,
    writes: u16,     // how often something was written to memory or a fn was called
    returns: u16, // jumps to its end
    result: u16,
    result_at: Val, // the address for a result that doesn't fit a register
    in_main: bool,
    calls: bool,
    this_used: bool, // a fn without self put something in THIS
    this_place: bool, // the value before a dot is a place, and its address is wanted
    f: u16,
    data_most: u16,
    strings: u16,
    const_strings: u16,
    fixes: u16,
    hint: u16,       // what the type that is read next should be, or NONE. Type parameters get their meaning from it
    want: u16,       // what the expression that starts at `want_at` should be, or NONE
    want_at: u16,
    of_type: u16,    // the type whose fn is called, or NONE
    binding: bool,   // finding out what type parameters stand for: a type that is not known yet is NEVER
    making: bool,    // a fn is noted again, for the types it is used with
    impl_at: u16,    // where the type parameters of the impl are, or 0
    tp_base: u16,
    tp_end: u16,
    back: Mark,      // where to go on after reading a fn with type parameters
    back_file: u16,
    back_this: u16,
    back_base: u16,
    back_end: u16,
    far: bool,       // a short jump in this fn was pointed too far
    bad: [u16; 4],   // the jumps on a test with 0 that have to be two words, as their place is too far
    bads: u16,
    bad_new: u16,    // the first one that was found this time
    long: bool,      // so it is written again, with long ones
    tail: [u16; 4],  // where a fn ended that puts back the registers that this one has to
    tail_from: [u16; 4],
    taken_from: u16, // the names after & in the fn being written, in taken_name
    taken_to: u16,
    binds: u16,
    given: u16,
    made_first: u16, // for the fn being written: where in `bind` its own types are
    impl_tps: u16,   // and how many type parameters its impl has
    keep: u16,       // the types up to here are used by something that stays

    // the loop being written
    in_loop: bool,
    prelude: bool,   // the prelude was read
    part_key: u16,   // a variant and one of its parts, and what the arms of a match so far took of that part
    part_seen: Seen,
    heaps: u16,      // the places in the code that want the address of the free memory
    // A variable whose value was given away, as its type isn't Copy, can't be used. It gets a bit
    // then, which is set here from where it is given away to where it gets a new value. If there
    // are more such variables than bits, the others are not looked after.
    moved: u16,
    owned: u16,      // the bits that variables have
    revive: u16,     // the bit of the variable that is before an =
    unmatched: u16,  // `moved` for when the condition that was just read is false
    left: u16,       // `moved` at the breaks of this loop
    loop_from: u16,  // `moved` where this loop began
    loop_locals: u16, // the variables from outside it
    broke: bool,
    breaks: u16,
    continues: u16,

    noted: bool, // it is the second time over the source
    machine: bool, // `mod machine` was there
    library: bool, // `use os::*`, with the system's own functions

    // Which modules can be seen from where: a bit for each file, and the last for the machine.
    modules: [u16; 16], // their names
    uses: [u16; 16], // what a file has a `use` for
    shares: [u16; 16], // and with `pub use`
    sees: u16, // the ones that can be seen from this file
    is_pub: bool, // the item that is next
    traits: bool,
    compares: bool, // the type has derive(PartialEq)
    is_static: bool, // false after a reference type without 'static
    files: u16,
    source: u16, // the text file that is the first, or its address
    main: u16,
    names: u16,
    types: u16,
    members: u16,
    payloads: u16,
    params: u16,
    taken: u16,
    derives: u16, // 1 for Copy, 2 for PartialEq

    name_at: [u16; NAMES],   // where it was first seen in its file. The first ones are in WORDS
    name_link: [u16; NAMES], // the next name with the same hash, and above that its length and a bit of the hash
    word: [u16; 32],        // the letters of the name that was just read
    buckets: [u16; BUCKETS],
    global_val: [u16; NAMES], // a const's value, or the number of the fn or type
    global_ty: [u16; NAMES],
    name_member: [u16; NAMES], // the last member of any type with this name, and above that the name's file

    shape: [Shape; TYPES],
    inner: [u16; TYPES],
    count: [u16; TYPES],
    size: [u16; TYPES],
    one: [bool; TYPES],      // fits in a register
    can_copy: [bool; TYPES],
    can_compare: [bool; TYPES],
    can_clone: [bool; TYPES], // it is Clone and not Copy, and a copy of its words is a clone
    has_ref: [bool; TYPES],  // there is a reference in it
    bound: [u16; TYPES],     // for a made type: where in `bind` its types are
    bind: [u16; BINDS],
    tp_name: [u16; TPS],
    tp_ty: [u16; TPS], // NONE until it is known
    given_ty: [u16; GIVEN],

    member_of: [u16; MEMBERS],   // the type it belongs to, and above that which kind it is
    member_link: [u16; MEMBERS], // another with the same name, in 10 bits. Above them: how many payloads a
                                 // variant has, or the file of a field or method, and 16 if it is pub
    member_at: [u16; MEMBERS],
    member_ty: [u16; MEMBERS],    // a field's type, or the first of a variant's payloads
    payload_ty: [u16; PAYLOADS],

    // A fn with type parameters has no types here. It keeps where its impl's type parameters are
    // in fn_first, where its name is in the source in fn_result, and its file above its name.
    fn_first: [u16; FNS], // its parameters in param_ty. A made fn has two more: Self, and its types in `bind`
    fn_params: [u16; FNS], // how many it has, and WITH_SELF if the first is self
    fn_result: [u16; FNS],
    fn_at: [u16; FNS],     // the calls that were written before its place was known, or PLACED and its place
    fn_name: [u16; FNS],
    fn_taken: [u16; FNS],  // the names after & in it, in taken_name. For a made fn, MADE and what it was made from
    param_ty: [u16; PARAMS],
    taken_name: [u16; TAKEN],

    local_name: [u16; LOCALS],
    local_ty: [u16; LOCALS],
    local_mut: [bool; LOCALS],
    local_own: [u16; LOCALS], // its bit in `moved`, or 0

    string_at: [u16; STRINGS], // in the source, first the consts and then the fn's own
    string_file: [u16; STRINGS],
    string_use: [u16; STRINGS], // the word of code that wants its address
    fix: [u16; FIXES], // words of code that are a place in main's memory
    copies: [u16; 17], // calls to copy this many words
    saves: [u16; 25],  // calls from where a fn starts, to save registers and take arguments
    moves: u16,        // how many arguments of the fn being written go to the registers for variables, in order
    local_val: [Val; LOCALS],
    checked_at: [u16; CHECKED],
    checked_below: [u16; CHECKED],
    checked_pc: [u16; CHECKED], // where the check is

    // the last array that was filled with one number: where its code starts and ends, and so on
    filled_from: u16,
    filled_to: u16,
    filled_fixes: u16,
    filled_at: Val,
    filled_words: u16,
    filled_with: u16,
}

impl Compiler {
    fn fail(&self, why: Why) -> ! {
        self.fail_at(why, self.at)
    }

    fn fail_at(&self, why: Why, at: u16) -> ! {
        store(REPORT, why as u16);
        store(REPORT + 1, at);
        store(REPORT + 2, self.file);
        halt()
    }
}

fn main() {
    let mut c = Compiler {
        tok: Tok::End, num: 0, at: 0, next: 0, end: 0,
        pc: 0, top: FIRST - 1, last: LAST, top_most: 0, vars: VARS + 1, landed: 0, stored: 0, oldest: 0, checked: 0, renamed: 0,
        frame: 0, frame_most: 0, vars_most: VARS + 1, writes: 0, var_writes: 0, locals: 0, returns: 0,
        result: UNIT, result_at: Val::Unit, in_main: false, calls: false, this_used: false, this_place: false, f: 0, data: 0, data_most: 0,
        strings: 0, const_strings: 0, fixes: 0, this: UNIT, hint: NONE, want: NONE, want_at: NONE, of_type: NONE, binding: false, making: false,
        impl_at: 0, tps: 0, tp_base: 0, tp_end: 0,
        back: Mark { tok: Tok::End, num: 0, at: 0, next: 0, pc: 0, top: 0, frame: 0, data: 0, strings: 0, fixes: 0, moved: 0 },
        back_file: 0, back_this: 0, back_base: 0, back_end: 0, far: false, bad: [0; 4], bads: 0, bad_new: NONE, long: false, tail: [0; 4], tail_from: [0; 4], taken_from: 0, taken_to: 0, binds: 0, given: 0, made_first: 0, impl_tps: 0, keep: 0, no_struct: false,
        moved: 0, owned: 0, revive: 0, unmatched: 0, left: 0, loop_from: 0, loop_locals: 0, prelude: false, heaps: 0, part_key: NONE, part_seen: no_seen(), in_loop: false, broke: false, breaks: 0, continues: 0,
        noted: false, machine: false, library: false, modules: [0; 16], uses: [0; 16], shares: [0; 16],
        sees: 0, is_pub: false, traits: false, compares: false, is_static: false, file: 0, files: 1, source: load(SOURCE), main: FNS as u16, names: 0, types: 0, members: 0, payloads: 0,
        fns: 0, params: 0, taken: 0, derives: 0,
        name_at: [0; NAMES], name_link: [0; NAMES], word: [0; 32],
        buckets: [0; BUCKETS], global_val: [0; NAMES],
        global_ty: [0; NAMES], name_member: [0; NAMES],
        shape: [Shape::Word; TYPES], inner: [0; TYPES], count: [0; TYPES], size: [0; TYPES],
        one: [false; TYPES], can_copy: [false; TYPES], can_compare: [false; TYPES], can_clone: [false; TYPES], has_ref: [false; TYPES],
        bound: [0; TYPES], bind: [0; BINDS], tp_name: [0; TPS], tp_ty: [0; TPS], given_ty: [0; GIVEN],
        member_of: [0; MEMBERS], member_link: [0; MEMBERS],
        member_at: [0; MEMBERS], member_ty: [0; MEMBERS],
        payload_ty: [0; PAYLOADS],
        fn_first: [0; FNS], fn_params: [0; FNS], fn_result: [0; FNS], fn_at: [0; FNS],
        fn_name: [0; FNS],
        fn_taken: [0; FNS], param_ty: [0; PARAMS], taken_name: [0; TAKEN],
        local_name: [0; LOCALS], local_ty: [0; LOCALS], local_mut: [false; LOCALS], local_own: [0; LOCALS],
        string_at: [0; STRINGS], string_file: [0; STRINGS], string_use: [0; STRINGS], fix: [0; FIXES], copies: [0; 17], saves: [0; 25], moves: 0,
        local_val: [Val::Unit; LOCALS], checked_at: [0; CHECKED], checked_below: [0; CHECKED], checked_pc: [0; CHECKED],
        filled_from: 0, filled_to: 0, filled_fixes: 0, filled_at: Val::Unit, filled_words: 0, filled_with: 0,
    };
    c.add_words();
    c.add_types();
    c.compile();
    halt();
}
