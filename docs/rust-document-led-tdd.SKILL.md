---
name: rust-document-led-tdd
description: This skill should be used when building, reworking, or auditing a Rust crate whose design must be settled before any working body exists — in-code module docs (`//!`), typed `todo!()` skeletons, compiler-driven gap discovery, unit tests, then bodies. Trigger on Rust 文档领先的TDD / 先写文档和空架子 / 把设计搞对 / Rust crate design, or whenever bodies, tests or dependency probes are written before the type and ownership relations are fixed, or when asked to check whether a Rust project followed document-led TDD. For a Gleam project use `gleam-document-led-tdd` instead.
agent_created: true
---

# Rust document-led TDD

Settle the design in code comments and type relations before writing a single
working line. A skeleton with every relation in place IS the design; a body
written before it is a guess.

**This is the Rust port of `gleam-document-led-tdd` (GDLTDD).** Same method,
Rust dialect. The Gleam skill stays the authority for Gleam projects; this
file is the authority for Rust projects. Where the two disagree, the
difference is deliberate and listed in §"What did not transfer".

Canonical file: `/Users/jk/gits/gl-center/knowledge/rust-document-led-tdd.SKILL.md`
— one inode, hard-linked into `~/.workbuddy/skills/rust-document-led-tdd/SKILL.md`.
**Edit in place** (append / in-place write, never an atomic-save editor: that
replaces the name and silently drops every other link).

Measurements below: rustc 1.95.0 / clippy 0.1.95, macOS aarch64,
2026-11-29. Port experience: the Electron → plushie Rust rewrite of
`tools_ai/yourPetLovesYourEyes`, 2026-11-28.

## The order

1. Write the `//!` module doc naming the `.planning` item, and `///` on every
   type, field and function. State what the module READS and WRITES — every
   upstream named there is a contract.
2. Write the skeleton only: types, fully annotated signatures, `todo!()`
   bodies. No working line anywhere, including conversions moved from another
   module. **`new` is welcome in Rust** — the Gleam ban does not transfer
   (§"What did not transfer"). What does transfer is the birth *question*
   (§"The birth question, Rust form").
3. `cargo check --all-targets` — the design-gap list, and only that. Then
   `cargo clippy --all-targets -- -W clippy::todo -D warnings` — the honest
   unimplemented list. **Never classify a class of warnings as "expected
   skeleton shape"** (GDLTDD owner R48): there, the only warning that
   exposed an AI-invented type was one single *Unused function argument*;
   in Rust the same warning is `unused variable: x`.
4. Walk the `use` statements backwards from this module to the top-level
   type. Add missing or wrongly-owned types and functions as skeletons too,
   then check again until 0 errors.
5. Write the unit tests that hold the design goals. Record RED.
6. Fill one body, compile, repeat to GREEN. `cargo fmt --all -- --check`,
   `cargo clippy --all-targets -- -W clippy::todo -D warnings` and
   `cargo test` are fixed gates from the FIRST skeleton onward — not a
   phase-specific reward.

## The gates

| Purpose | Gleam | Rust |
|---|---|---|
| type-check only | `gleam check` | `cargo check --all-targets` |
| warnings are errors | `gleam build --warnings-as-errors` (**build only**) | `cargo clippy --all-targets -- -W clippy::todo -D warnings` (**any clippy run**) |
| formatting | `gleam format --check src test` | `cargo fmt --all -- --check` |
| tests | `gleam test` | `cargo test` |
| doc rendering | `gleam docs build` | `cargo doc --no-deps` (+ `#![warn(missing_docs)]`) |
| machine-readable interface | `gleam export package-interface` | none stable (rustdoc JSON is nightly-only) |
| auditor | `gleam_dltdd` | not built yet (§"Auditing a Rust project") |

`cargo build` alone does **not** deny warnings. `RUSTFLAGS="-D warnings"
cargo build` does, but then only rustc's lints count; the skeleton gate wants
clippy. Measured: `cargo clippy --all-targets -- -D warnings` exits **101**
on any warning and **0** when clean.

## What did not transfer — Gleam-only rules, dropped on purpose

- **The `new` / `create` / `make` ban (GDLTDD owner R49).** In Rust `new` is
  the idiomatic constructor name; a crate without one reads as hostile, and
  the ruling was about Gleam values being "constructed where they are owned"
  — a rule Rust's ownership model already enforces. **Dropped.** The
  *question* survives in another shape (§"The birth question, Rust form").
- **`todo as "…"`** — Gleam's labelled todo. Rust's `todo!()` carries no
  label; the design note belongs in the `///` doc, not in the macro.
- **`////` / `///`** — Rust uses `//!` for the module doc, `///` for items.
- **`gleam build --warnings-as-errors` being build-only** — in Rust `-D
  warnings` works on every clippy invocation, and clippy (not cargo build)
  is where the lints live.
- **The `opaque` seal** and the *Unused private constructor* warning — Rust's
  privacy (`pub(crate)`, private fields) is the equivalent tool; there is no
  matching lint.
- **`gleam export package-interface` / `gleam docs build` / `gleam_dltdd`** —
  Gleam-specific commands with no stable Rust counterpart.

## What was added — Rust-only rules

### 1. The `todo!()` silence → the gate MUST carry `-W clippy::todo`

Measured on a crate whose only function body is `todo!()`:

- `cargo check --all-targets` → **no diagnostic at all**.
- `cargo clippy --all-targets` → **no diagnostic**. `cargo clippy -- -W help`
  lists `clippy::todo` at default level **allow**, inside the
  `clippy::restriction` group.
- `cargo clippy --all-targets -- -W clippy::todo -D warnings` →
  `error: todo should not be present in production code`, exit **101**.

Rust's `todo!()` is a **panic**, the opposite of Gleam's `todo`, which
compiles and warns. So Rust's "unimplemented list" is empty unless you ask
for it. **A Rust skeleton without `-W clippy::todo` has no honest report** —
it is the one flag that makes this method work at all.

### 2. `missing_docs` is a compiler gate, free

`#![warn(missing_docs)]` at the crate root reported, measured: the crate
itself, a `pub struct`, a `pub` field, and a `pub fn` — each as
`warning: missing documentation for a …`. With `-D warnings` they are errors.
(rustc's own default level for `missing-docs` is **allow**, so the crate
attribute is what turns the rule on.)

GDLTDD's "every type, field and function carries a `///`" rule is therefore
**enforced by the compiler**, not by a guard script — which is exactly the
shape owner R44 asked for.

### 3. `unused variable` is Gleam's *Unused function argument*

Rust's `unused_variables` lint is **warn** by default and fires on a
parameter the body never reads (`warning: unused variable: x`). This is the
one warning that exposed the AI-invented type in the GDLTDD story, so in
Rust it is a feature: **an unused parameter in a skeleton body means the
parameter is not yet owned by anything.**

Never silence it by renaming to `_x`, and never `#[allow(unused_variables)]`:
the rename removes the only signal — the identical trap GDLTDD recorded
(`_settings` would have silenced the warning that exposed the invented
type).

### 4. The `pub` hole — the same hole Gleam had

Measured: a `pub fn` that is never called produces **no diagnostic** — not in
a library crate, not in a binary crate. `dead_code` fires only for non-`pub`
items (`warning: function … is never used`; rustc's `dead-code` level is
**warn** by default).

Rust's compiler assumes an external reader, exactly as Gleam's assumed one
for a `pub` record field with zero readers. → The three questions replace
the compiler here. A green `cargo clippy … -D warnings` says nothing about
whether a `pub` item is wanted.

### 5. `Default` is silent fabrication

`#[derive(Default)]` gives every field a value nobody chose — the Rust
cousin of Gleam's "a `new` that fabricates an origin". If a type needs a
default, write it **by hand** and say so in the doc.

### 6. `Send` / `Sync` is a claim about the whole program

A `Send` bound is not a property of one struct; it is a statement that the
value may cross threads — an architecture decision. Decide the threading
model **in the module doc**, before a signature asks for it.

## The birth question, Rust form

Gleam banned `new`; Rust does not. The question survives in a different
shape:

- A Rust `new` is good when it can say **which birth** it is:
  `Config::new(path)` and `Config::from_defaults()` are two named births;
  one `new` plus four `with_*` builders is one birth wearing four hats.
- `Default::default()` is the one to distrust — it is a birth nobody named.
- The GDLTDD failure mode transfers without the ban: **a useless field needs
  a constructor to feed it, and the constructor makes the field look like it
  has an origin** (R49). In Rust that is a `Settings` struct with no
  consumer, plus `new(settings)`, plus the field. When no real consumer
  exists, delete the field and its constructor — do not rename it and do not
  leave an empty placeholder.
- The test is the three questions below, not a grep for `new`.

## The three questions (GDLTDD R47, carried over)

Ask these of **every type and function** in a skeleton:

1. **What does it do?** — one concrete sentence that translates into code.
2. **Who uses it?** — a real consumer, not a type annotation.
3. **Why does it exist?** — provenance pointing at the owner's verbatim
   words, not at your own prose.

**Trigger**: after writing each `//!` / `///`, translate it into *who reads
or writes which concrete value*. A sentence that cannot be translated is
fabrication. A review pass's conclusion is only about the items it actually
examined — never generalise it to the whole tree.

## Reviewing the skeleton (GDLTDD R43, carried over)

"Revise the skeleton repeatedly" means: go back to the design and check
whether the skeleton as built is correct — is the wording exact, is there
anything invented. It does **not** mean a process where one unit test pulls
in parts and a later test overturns them.

**Precondition, do not generalise**: this works because the design was
already mature and the work is a transcription of it. It is not a method for
inventing a design from scratch.

**Measured fact (carried):** wording/citation drift survives a green build
and green tests; only reading back against the design finds it. In the
plushie port, 47 `file:line` citations into the JavaScript being ported were
read back one by one — **22 had drifted**.

## Auditing a Rust project: `rust_dltdd` — not built yet

GDLTDD ships a checker (`gleam_dltdd`) that reads a target's git log and
reports per module `doc-led` / `CODE-FIRST` / `no-evidence`, judged at the
module's **first commit**. The Rust equivalent would read, at each module's
first commit: a `//!` module-doc block, `///` item docs, and bodies still
holding `todo!()`. It does not exist. Until it does, audit by hand.

## Measured in a Rust rewrite — plushie desktop pet, 2026-11-28

`tools_ai/yourPetLovesYourEyes`: an Electron app rewritten in Rust on the
plushie SDK. 100 tests green, `cargo clippy --all-targets -- -D warnings`
clean. **All file paths in this section are relative to that repository.**
What transfers:

### 1. The compiler catches more gaps, and still cannot see intent

The Rust port found gaps Gleam's compiler would not have: ownership
questions, and the rule that **a binary crate cannot be imported by
`tests/`** — a `src/lib.rs` plus a thin `src/main.rs` is required first.
But the compiler still could not tell whether a `pub` item was wanted, nor
whether a call into a third-party API did what its docs said.

### 2. "The API exists" is not "the API works"

`Command::drag_window` compiles, is documented, and does **nothing** on
macOS: the native drag needs `NSWindow.performWindowDragWithEvent(currentEvent)`,
and iced defers every window action until the causing event has finished — at
which point `currentEvent` is `nil`, so winit returns `Err(Ignored)` and
nothing appears on screen. No warning, no failing test. The hand-written drag
was later removed: the pet is now a normal window with a title bar, so macOS
does the dragging. The reason is written **in the module doc** of
`src/app/window.rs` so the next reader does not "fix" it back.

→ For every external-API call in a skeleton, the design must name the
**evidence** that it behaves as documented. A compile error is not evidence
of behaviour.

### 3. The threading model is a design decision

`tray::TrayIcon` is **not** `Send`/`Sync` on macOS — it holds a
`MainThreadMarker`, and the crate's docs claim thread safety and are wrong.
The resolution (the whole app runs on the main thread, so the icon lives in
`thread_local!` storage) is recorded in the README as a **pending-review
temporary decision**, not buried in the code.

→ A trait bound that fights the compiler is a question about the program, not
about the type. Answer it in the doc, write it down as a decision, and get it
reviewed.

### 4. Name the coordinate space; convert in exactly one place

The tray menu landed at the bottom of the screen: three coordinate spaces
overlapped — AppKit's bottom-left origin, `tray-menu`'s
`CGDisplayPixelsHigh - y` flip computed against a **logical** height while
`tray` reports **physical** pixels, and Retina scaling on top. The fix was
one conversion function that reads the cursor with
`NSEvent::mouseLocation()` and flips with the **same** `CGDisplayPixelsHigh`
the menu library uses.

→ A coordinate is a **type**, not a pair of `i32`. Name the space in the
doc, convert in one function, and test the conversion.

### 5. Pure logic first, so the window server is not in the test loop

Everything that could be pure was made pure — drag-offset arithmetic, config
round-trip, tray coordinate conversion, countdown formatting — and tested
headlessly in `#[test]`. What could not be pure (window layering, mouse
tracking) was verified against the live window server instead.

→ **A design that can only be tested by looking at a screen is a design that
has not been settled.** Extract the logic; the GUI is the adapter.

### 6. The skeleton's test is the signature

`tests/domain_shape.rs` contains no assertion and calls no `todo!` body.
Each test binds a function to an explicitly annotated type:

```rust
let _: fn(&mut Cycle, i64) -> Vec<CycleEffect> = Cycle::start_sleeping;
let _: fn(&Cycle, i64) -> Option<i64> = Cycle::remaining_millis;
```

If a signature drifts from the design, **the file stops compiling** — that is
the test at this stage. A test that called a `todo!` body would go red for
the wrong reason: red must mean *the design was violated*, never *the body is
unwritten*.

→ This is the Rust form of GDLTDD's empty shape tests, and it is worth more
here because the borrow checker makes signatures hard to change by accident.

## To be filled in as development reaches them

- A Rust round where a real consumer forces a new field into a type, after
  the skeleton is settled.
- A round where the three-question trigger fires **without an owner prompt**.
- `rust_dltdd`, the auditor, with its own measured verdict counts.
- The Rust analogue of the compound todo: Rust has no labelled todo, but a
  `match` whose arms each end in `todo!()` (design note in the arm's
  comment) imports the constructors so the compiler checks the shape — worth
  measuring before recommending it.
- A round where the review finds a **false `///` citation** in Rust, and the
  Rust wording of "check that every *verbatim* quote really is verbatim".

Leave these empty until measured. A section describing a round that has not
happened is prose pretending to be a measurement.
