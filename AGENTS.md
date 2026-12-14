# AGENTS.md

Instructions for AI coding agents working in this repository. Humans should follow them too.

The book must stay **readable and correct for people writing their first X-Plane plugin in Rust**, even though agents write much of it.

## Project

The XPLM Oxide Book is the guide to [xplm-oxide](https://github.com/inner-marker/xplm-oxide), safe Rust wrappers for the X-Plane 12 plugin SDK (XPLM 4.4.0). It's an [mdBook](https://rust-lang.github.io/mdBook/): the chapters are in `src/`, listed in `src/SUMMARY.md`. `book/` is the build output (ignored by git).

It's published at <https://inner-marker.github.io/xplm-oxide-book/> by `.github/workflows/mdbook.yml`, **on every push to `main`**. So a push to `main` publishes straight away.

## The library is the source of truth

The xplm-oxide workspace is next to this one, at `../xplm-oxide`. **It's read-only from here:** never edit, build into, or run git commands that change anything in it.

Read it to write the book; don't write about the API from memory. Your training data may describe older versions of xplm-oxide, which had other names and signatures.

- **The API:** the source in `../xplm-oxide/src/` (one module per SDK header, `src/wrappers/xplmwrap_<header>.rs`) and its doc comments. A name, signature or behaviour in the book must match the source as it is now.
- **What's wrapped:** `../xplm-oxide/PROGRESS.md`.
- **What changed and why:** `../xplm-oxide/docs/sub-plans/archive/` (one plan per piece of work, with what was built and what was found in-sim), `../xplm-oxide/docs/TODO.md`, and `git log` in `../xplm-oxide` (read-only).
- **Known X-Plane behaviour the SDK headers get wrong:** `../xplm-oxide/docs/sdk-discrepancies.md`. Where the book relies on one, say so and link it.
- **Working code to learn from:** `../xplm-oxide/examples/` (`ex1_bare_bones` … `ex22_avionics`, and the test bench `ex0_testbench`).
- **The X-Plane SDK itself:** the headers in `../xplm-oxide/crates/xplm-oxide-sys/SDK/CHeaders/` (XPLM 4.4.0), not memory or the developer website, which may describe other versions.
- **SDK levels:** anything newer than XPLM 4.0 needs a Cargo feature (`xplm410` … `xplm440`, all on by default). When the book shows such an item, say which X-Plane version it needs (see "X-Plane versions and Cargo features" in `../xplm-oxide/README.md`).

**If writing the book turns up a bug or a wrong doc comment in the library,** don't work around it in the book. Note it in your summary to the user (what, where, and how you found it); it's fixed in the xplm-oxide workspace, as its own task.

## Planning: read first

- For any task larger than a small fix (a new chapter, a rewrite, a restructure), **write a short plan and wait for approval** before writing. Put plans in `plans/`, named `NN-topic.md` with the next two-digit number (`01-update-to-current-api.md`, …). A number is never reused or changed.
- **Don't answer open questions by picking a default.** If a decision is the user's (the book's structure, what to cover, what to leave out, a chapter's audience), ask. If it blocks only part of a task, say which part and continue with the rest.
- **Ask decisions as multiple choice** (the question tool), with the recommended option first, not as a list in prose.
- Keep plan status current when work lands. Finished plans move to `plans/archive/`, keeping their number; update every link to them.

## Git: the user runs it

- You may run `git status`, `git diff`, `git log` and `git show`, here and (read-only) in `../xplm-oxide`.
- You may run **read-only `gh` commands**, e.g. `gh run list`, `gh run view` (including `--log-failed`), `gh pr view`, and `gh api` GET requests.
- Never run git commands that change anything: `add`, `commit`, `push`, `pull`, `fetch`, `checkout`, `switch`, `restore`, `reset`, `stash`, `merge`, `rebase`, `cherry-pick`, `tag`, `branch` (create or delete), `rm`, `mv`, `clean`. Never run `gh` commands that change anything (PRs, issues, workflow runs, releases, settings, `gh api` with any method but GET).
- When one is needed, give the exact command in a code block and explain in plain words:
  - what it does;
  - what it changes (files, history, remote);
  - whether it can be undone, and how.
- **End every commit block with `git push`** for the current branch, so the commit reaches GitHub in the same step. Say in the explanation that the push uploads the commit (and, on `main`, publishes the book), and that undoing a pushed commit means a new commit (`git revert`), not `git reset`.

## Commands

Use `rg`, not `grep`, for searching.

- `mdbook build`: build the book into `book/`. It must build without warnings.
- `mdbook serve`: build and serve it locally, rebuilding on changes (for the user to look at).
- **mdBook version:** the workflow pins `MDBOOK_VERSION` (0.4.36 when this file was written). A locally installed mdBook may be newer (0.5.x was seen) and accept or render things differently. Check what the workflow uses before relying on a feature, and don't change the pin without asking.
- **Code samples:** see [Code samples](#code-samples) for how they're checked against the library.

## Writing

- **Plain words, short sentences.** Explain the why, not only the what. The reader may know Rust but not X-Plane, or X-Plane but not Rust; say which one a passage assumes.
- One idea per paragraph. Lists for steps and options, tables for comparisons.
- **Explain jargon in the glossary** (`src/Glossary.md`): a term the reader may not know (handle, callback, plugin struct, re-entrant call, …) gets its own heading there (alphabetical within its section), and each chapter links it the first time the chapter uses it. Add new terms as chapters need them.
- Name things exactly as the code does, in backticks: `PublishedDataRef::builder`, `ex22_avionics`, `xplm440`.
- Link to the library's docs, examples and SDK discrepancies rather than repeating them at length.
- **Say what doesn't work.** Where X-Plane behaves differently from its headers, or a feature has a known limit, the book says so plainly (e.g. no horizontal wheel scrolling in plugin windows on macOS, SDK discrepancy 12).
- **Keep chapters consistent:** the same terms for the same things (plugin struct, callback, handle, in-sim), the same heading style, the same structure for similar chapters. File names follow the existing pattern (`N_Title.md`); a link in `SUMMARY.md` must match the file name's case exactly (GitHub's Linux runner is case-sensitive, macOS isn't).

## Code samples

Samples are teaching code, held to the same rules as xplm-oxide's examples:

- Import with `use xplm_oxide::prelude::*;`.
- No panics: no `unwrap`, `expect`, `panic!`, unchecked indexing or `as` conversions. Handle errors (return a `Result`, or log and carry on). A panic that unwinds across the FFI boundary crashes X-Plane.
- Every `unsafe` block gets a `// SAFETY:` comment (samples should rarely need one).
- Log with the crate's `log!`, never `println!`, `eprintln!` or `dbg!`: X-Plane doesn't show standard output.
- Callbacks reach the plugin struct with `MyPlugin::with_state` (or the `*_plugin_*` helpers), and must handle the plugin being busy (re-entrant calls). Follow the examples.
- Comments explain intent; magic numbers are named or explained.
- **Every sample must compile against the library as it is now.** Prefer whole, small programs that match an example in `../xplm-oxide/examples/`, and say which example to look at. Mark fragments that can't compile alone `ignore`, and keep them short; mark samples that compile but can't run outside X-Plane `no_run`. Before saying a chapter is done, check its samples against the current API (build them against `../xplm-oxide` without changing that workspace, e.g. a scratch crate outside both repositories with a path dependency, or a plan-approved check crate in this repo).
- Show the user's side, not the library's internals.

## Personal information

**No personal information in tracked files:** not the user's name, username, email, home directory, machine names, or any real person's details. This covers chapters, samples, comments and plans.

- Use made-up values instead: e.g. `Macintosh HD:Users:pilot:X-Plane 12:` or `/home/pilot/X-Plane 12/`.
- The only exception is git's own commit metadata (author name and email), which git needs to work.

## Scope

- **One focused task per change.** Don't rewrite or restructure chapters a task doesn't touch.
- Don't commit `book/` (the build output).

## Don't change without asking

- `book.toml` and the publishing workflow (`.github/workflows/`), including the mdBook version.
- The book's structure: adding, removing, renaming or reordering chapters (`src/SUMMARY.md`).
- Anything in `../xplm-oxide` (read-only from here).
- Files outside this repository.

## Before saying a task is done

- [ ] `mdbook build` succeeds without warnings.
- [ ] Every chapter in `src/SUMMARY.md` exists, with the link's case matching the file name.
- [ ] Every API name, signature and behaviour the change mentions matches `../xplm-oxide` as it is now; samples are checked against it (or marked `ignore`, with a reason).
- [ ] Samples follow the code sample rules above.
- [ ] Items newer than XPLM 4.0 say which X-Plane version they need.
- [ ] Known limits and SDK discrepancies the change touches are stated and linked.
- [ ] No personal information in tracked files.
- [ ] No unrelated changes.
- [ ] Library bugs or doc problems found on the way are listed in the summary for the user.
- [ ] I've reported what I couldn't verify.
