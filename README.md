# Stateful CSS

CSS normally only styles a page. Here it runs programs. It keeps data, and each click works out the
new data from the old. There's no JavaScript.

    old data + a click = new data

You write that rule in CSS, and the engine in this repo does the remembering, which CSS can't
normally do. With that one idea you can build a database, a chess opponent, or a whole computer. All
three are here. The computer has its own small operating system, with files, a text editor and a
[compiler for part of Rust](#a-rust-compiler-that-compiles-itself-in-css). The compiler is written in
the same Rust it compiles, and it has compiled itself on the CSS computer.

**[Try the database](https://naelissegal.github.io/stateful-css/database/library/library.xhtml)**,
**[play chess](https://naelissegal.github.io/stateful-css/chess/chess.html)** or
**[use the computer](https://naelissegal.github.io/stateful-css/computer/os/index.html)** in Chrome. On the
computer, click the keys for `run hello` and Enter. It compiles a Rust program and runs it, in about a
minute.

## What's here

### A database

`database/` makes a database page from one file that describes its tables and fields. It can create,
read, update and delete rows (CRUD), with [some limits](#limits-of-the-database). On the page, CSS:

- **adds, changes and removes rows.** Each row gets a serial number that's never given out again.
- **keeps the rules:** required fields, unique fields, a maximum for numbers and a maximum length
  for text.
- **keeps references between tables.** You can't save a book whose author isn't there, and you
  can't remove an author while a book still names them. The books table shows each author's name
  (a join).
- **finds and sorts rows**, and can add up a number field.
- **treats each click as one transaction.** All of it happens, or none of it does. A click that
  breaks a rule changes nothing, and the page says which rule.

The library example has two tables, authors and books. A test plays it in headless Chrome and,
after every click, checks every value against a plain JavaScript version of the same database.
Last run: 374 clicks, 0 wrong. More in [`database/README.md`](database/README.md).

### Chess

The same engine, keeping a chess game instead of tables. The CSS works out all the rules of chess,
and the computer player is CSS too. It shows how far the engine can go: a page with 600 turns,
where every move is checked against the rules and the computer's replies are worked out in CSS.

### A computer

`computer/` is a processor and its memory, worked out in CSS. There are three main versions:

- **[The one with the operating system](computer/os/README.md)** has 65,536 words of memory and keeps
  running by itself after a click. It has a command line, files, an editor and a Rust compiler. You
  write a program with the on-screen keys, compile it and run it, all on the page.
- **[The 32-bit one](computer/c32/README.md)** is the newest, with 262,144 words of memory and a
  [bigger Rust compiler](computer/rust32/README.md). It isn't online: you build the page yourself with
  one command.
- **[The click-driven one](computer/c12/README.md)** came first of the three. You program it in
  assembly language, and each click runs up to 216 instructions.
  [Try it](https://naelissegal.github.io/stateful-css/computer/c12/index.xhtml).

Tests compare the memory and registers on the page with a plain JavaScript version of the same
processor. More in [`computer/README.md`](computer/README.md).

All of these need a recent version of Chrome (tested on Chrome 158). This code doesn't work in Firefox or
Safari, although it can with different code that's less clean (not in this repo). You can also
download this repo (Code > Download ZIP) and open the pages from it.

## A Rust compiler that compiles itself, in CSS

The goal was a Rust compiler that runs on the CSS computer and is written in the same Rust that it
compiles, so it can compile its own source code into a working copy of itself. That's called
self-hosting. **It worked on 17 December 2026.** On the page, the compiler compiled its own source into
the same machine code, word for word. It took 8 hours.

It compiles part of Rust, not all of it. The source is real Rust, so the normal Rust compiler can
check it.

There are two compilers:

- **[The small one](computer/rust/README.md)** is the one in the operating system. It has enums that
  carry data, `match` that refuses to compile if you miss a case, traits, generics, `Option` and
  `Result`, `Box`, `Vec` and `String`, and values that move.
- **[The 32-bit one](computer/rust32/README.md)** adds a borrow checker, the part of Rust that
  catches memory mistakes before a program runs. It also adds closures, iterators, slices, all the
  number types up to 32 bits, panics on overflow, your own operators, and `format!`.

**What hasn't been done yet:**

- The small compiler has grown since it compiled itself on the page. The newer version has only
  done it on a JavaScript model of the processor.
- The 32-bit compiler has also only compiled itself on the model. In Chrome it has compiled and run
  smaller programs. Compiling itself there may take more than a day.
- Some of Rust is still missing. Each compiler's README says what.

CSS can't save a file. So a small tool may copy the finished machine code from one page into the
next. It only copies. All the compiling has to happen in CSS. [`GOAL.md`](computer/c12/GOAL.md) says
what would count as proof.

## Limits of the database

- **The space is fixed.** CSS can't make new HTML elements, so every row and every click has to be
  in the page from the start. When they're used up, the page is full.
- **The data isn't stored as data.** Only the clicks are kept. A reload starts again, but a saved
  copy of the page keeps the clicks, so it keeps the data too.
- **Each copy of the page has its own data.** There's no server and nothing is shared.

## How it works now: like event sourcing

Event sourcing is a way of building apps where you don't store the data itself. You store a list of
every change that happened, in order, and work out the current data from that list. A bank account
works like this: the bank keeps the list of payments, and your balance is worked out from it.

Here the list of changes is the page's clicks. Each click opens a `<details>` element, and it stays
open. (The click-driven computer ticks checkboxes instead.) HTML only remembers which ones are open. CSS reads them in order and works out the data after
each one: which rows a table has, or where every chess piece is. CSS also decides which clicks count.
A click that breaks a rule changes nothing. The list of clicks lasts as long as the page does, so a
reload clears it.

There is one difference. In event sourcing the list usually only grows, and undoing something is a
new change added to the end. Here, Take back really removes the last click from the list, and CSS
works the data out again without it.

## More about chess

The stylesheet works out all the rules of chess, including castling, en passant, promotion and
every draw. You can play two players on one screen, or against the computer, which is CSS too.

**How strong the computer is.** We played it against Stockfish, a chess program that can be set to
play weaker. It played 400 games against Stockfish's weakest setting, called 1320, and 400 against
the setting called 1600, at a tenth of a second a move. It scored 47% against 1320 (wins plus half
the draws) and 9% against 1600. So it's a little weaker than Stockfish's weakest setting.

We don't give it a rating, because these results can't support one:

- **Stockfish's numbers aren't human ratings.** Stockfish measured its settings against other chess
  programs, at longer time limits than our games. A person rated 1320 might play quite differently.
- **There's nothing weaker to test against.** 1320 is Stockfish's lowest setting. Any number below
  it would be a guess worked out from games against that one setting.
- **The two settings don't agree.** The games against 1320 point to about 1300, and the games
  against 1600 point to about 1200.

Those games used a JavaScript copy of the computer player, because it's faster to test. The copy
chose the same move as the CSS in all 2,900 positions we compared.

## How it works

**Memory.** The page is a long row of turns. Each turn has one `<details>` element for each thing
you can click. Clicking one opens it, and it stays open. Which ones are open is all the page
remembers.

**Turns.** Each turn gets the data from the turn before it as CSS custom properties. It sees which
`<details>` is open, works out the new data and passes it on. If the rules don't allow the click,
its `<details>` still opens, but the data doesn't change and no turn is used. The next click in that
turn replaces it.

**Long games.** Turns are nested, and Chrome limits how deep HTML can nest. So every 100 turns, the
data is turned into the sizes of invisible boxes. The next 100 turns read those sizes using anchor
positioning and container units, and turn them back into data.

**The turns are made in advance, but the answers aren't.** They're empty slots, ready for clicks. New
chess positions and the computer's moves aren't stored in the page. CSS works them out as you play.

**A new click doesn't replay everything.** Each turn starts with the data from the turn before it.
When you open a saved page, CSS works the data out again from the saved clicks.
## Using it for other things

The engine doesn't know anything about chess. It can run anything that fits the rule at the top: old
data + a click = new data.

The database in `database/` is one example, with the CSS written out from a list of tables. The
stock list below shows the idea at its smallest. You choose:

1. **The data:** a list of whole numbers, each with a maximum.
2. **The clicks:** how many different things can be clicked.
3. **The rules:** CSS that says whether a click is allowed, and what the new data is.
4. **The view:** CSS that shows the data.

For example, here is one row of a stock list. `--used` is whether the row exists, and `--qty` is
how many there are. Click 1 creates the row, click 2 adds one and click 3 deletes the row.

In `game.mjs`:

```js
actions: 3,
fields: [
  { name: 'used', max: 1 },
  { name: 'qty', max: 99 },
],
```

In `rules.css`:

```css
.r {
  /* which click was it? each is 1 or 0 */
  --add:    calc(1 - min(1, abs(var(--k) - 1)));
  --change: calc(1 - min(1, abs(var(--k) - 2)));
  --remove: calc(1 - min(1, abs(var(--k) - 3)));

  /* is it allowed? */
  --legal: calc(
    var(--add) * (1 - var(--used)) +
    var(--change) * var(--used)
      * min(1, 99 - var(--qty)) +
    var(--remove) * var(--used));

  /* the new data */
  --used-new: calc(
    var(--used) + var(--add) - var(--remove));
  --qty-new: calc(
    (var(--qty) + var(--add) + var(--change))
    * (1 - var(--remove)));
}
```

These are the main parts, not a whole app. You also need starting values, a page template and a
view. Copy how `chess/games/chess` does it, then build it with Node:

    node engine/build.mjs chess/games/chess

**Text works too.** Store each letter as a number (A is 1, B is 2 and so on), make on-screen keys
the clicks, and show the letters with a CSS counter. We tested this with a name of up to 8 letters,
including backspace, take back, and reopening a copy of the live page's HTML.

More rows means more fields. A rule can also use several rows at once, such as adding up a total.
The comment at the top of `engine/engine.css` lists everything rules can use.

## What the build script does

CSS can't make new HTML elements, so all the turns have to be in the page from the start.
`build.mjs` writes out those turns, the starting data, and the CSS that stores the data and passes
it along. It doesn't work out any chess moves or rules. Some long, repetitive parts of `rules.css`
were also written out with a script. The CSS works out the game while you play.

The build replaces `data.css` and `state.css`. You can change the starting position in `data.css`
without building again, but a full build will replace your changes. Add `--page-only` to keep them.

## Limits

- **How much space.** You set the number of turns and the amount of data when you build it. Chess
  has 600 turns, enough for about 300 moves, counting each player's moves separately. Taking back a turn lets you use it again.
- **Data is stored as whole numbers** from -999,999 to 999,999. Each one can have up to 1,000,000
  different values.
- **Input is clicks**, including on-screen keys. CSS can't read what's typed in a normal text box.
- **Saving a copy** (chess, the database and the computer with the operating system; the click-driven computer can't do this). The open `<details>` elements hold the data, so a saved copy of the page's live HTML keeps it. We tested this by reopening a copy, not through
  Chrome's Save menu. There, use "Webpage, Complete". "HTML Only" and "Single File" aren't expected
  to keep the data. A reload loads the original page, where they're all closed.
- **Keeping data after a reload is easy to add, but not with CSS alone.** A few lines of JavaScript
  can remember which `<details>` are open and open them again. CSS still does everything else. We
  tested this with chess, including after a take back. It's not included, so the page has no
  JavaScript. To add it, you'd also need to change the page's security rule, which blocks scripts.
- **More rules and data make it slower.** The chess computer usually takes about 0.1 seconds to
  reply. The slowest reply we saw took about 1.4 seconds.

## Files

- `database/`: the database (see its README)
- `engine/`: the engine, the page's basic styles and the build script
- `computer/`: the computers, the operating system and the Rust compilers (see its README)
- `chess/chess.html`: the game
- `chess/games/chess/rules.css`: the rules of chess and the computer player
- `chess/games/chess/eval.css`: the numbers the computer uses to choose moves
- `chess/games/chess/data.css`: the starting position
- `chess/games/chess/view.css`: how the board looks
- `chess/games/chess/game.mjs` and `page.html`: what the build script uses to make the page
- `chess/games/chess/state.css` and `chess/chess.channel.css`: written by the build script

Inspired by Pascal Thormeier's
[CSS as the backend](https://dev.to/thormeier/dont-try-this-at-home-css-as-the-backend-what-3oih).
His CSS runs on a server, read by JavaScript. Here the browser runs the CSS, with no JavaScript.

This repo used to be called CSS CRUD.
