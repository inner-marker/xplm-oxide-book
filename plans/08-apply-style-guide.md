# 08: Apply the style guide to every chapter

**Status:** in progress (decisions 2026-12-15). Groups 1 (Getting Started) and 2 (Core) done; group 2 waiting for review.

Bring chapters 2 to 24, the Glossary and the Building and Shipping appendix in line with [`STYLE.md`](../STYLE.md), as the Introduction already is. This is a style pass. It doesn't change what the book covers, its chapter list, or what the samples do.

## What a Survey Found

- **Headings** are in sentence case ("The code", "What hasn't been tried"). About 330 headings, in every chapter. STYLE.md wants title case.
- **Colons and semicolons inside sentences.** Roughly 10 to 20 prose colons and up to 10 semicolons per chapter (most in chapters 12 to 23 and the Glossary).
- **`xplm-oxide` without backticks**, about 50 places, most in chapters 2, 3, 10, the Glossary and the appendix.
- **British spelling** in about 20 places ("colour", "centre", "behaviour", "initialising", "metres", "favour"), some in code comments.
- **"just"** in about 14 places, to check for the "only" sense.
- **Long sentences** (over about 25 words), not counted yet. They're checked chapter by chapter.
- **No warning blocks yet.** Crash-level points (panics, unsafe, data loss) are written as bold lead-ins.
- **Samples are pasted copies** of `checks/examples/chN_*.rs`. STYLE.md prefers `{{#rustdoc_include}}`.
- **Chapter structure** is mostly a whole plugin, then a section per part, then limits ("What hasn't been tried"). Most chapters don't have a concept section before the code.

## What Each Chapter Gets

For each file, in book order:

1. Headings in title case. Update every link to a changed anchor, in all files.
2. Prose: split sentences over about 25 words, remove colons (except before lists) and semicolons inside sentences, conditions before instructions, American spelling, the filler words STYLE.md lists. No content is added or dropped, except where a fact turns out wrong.
3. Terms: glossary terms exactly as written, linked at first use in the chapter and not again. Code names and crate names in backticks.
4. Versions: the one STYLE.md phrasing for anything newer than XPLM 4.0, checked against the appendix's feature table.
5. Code comments: American spelling and the comment rules. Every change is made in both the book and `checks/examples/`, and `cargo clippy --examples --all-features -- -D warnings` runs after each chapter.
6. Accuracy: any API name the edited text mentions is checked against `../xplm-oxide`. Anything I can't verify gets a `TODO(verify)` comment and goes in the summary.

The decisions below set how far the pass goes on structure, includes and warnings.

## Order and Review

Grouped by the book's parts, each group reviewed and committed on its own:

1. Getting Started: chapters 2 to 6.
2. Core: chapters 7 to 10.
3. Drawing and UI: chapters 11 to 13.
4. Between Plugins: chapters 14 to 16.
5. The Simulation: chapters 17 to 23.
6. Background Threads (24), the Glossary and the appendix.

The uncommitted STYLE.md and Introduction changes should be committed first, so each group's diff shows only its own changes.

## Decisions (2026-12-15)

1. **Samples stay pasted copies.** Comment fixes go in both the book and `checks/examples/`. Switching to `{{#rustdoc_include}}` is left for its own plan.
2. **Light touch on structure.** Section order stays. Each opening says what the reader will be able to do. A concept section moves before the code only where one already exists later in the chapter.
3. **Warning blocks for crash-level points,** at most one per chapter, consequence first. Other bold lead-ins stay.
4. **Grouped by book part,** as in "Order and Review", each group reviewed and committed on its own.
