<!-- STYLE.md: rules for anyone, human or agent, editing xplm-oxide-book -->
# Book Style Guide

Base: the [Google developer documentation style guide](https://developers.google.com/style). This file wins on conflict.

This file owns how the book reads: voice, headings, chapters, terms, code samples and markup. `AGENTS.md` owns the process: plans, git, sources, verification and scope.

## Reader

<!-- The book's own section is the source of truth; don't restate it here -->
- Read "Who This Book Is For" in the Introduction before writing. Assume exactly that reader.
- Don't explain what it says the reader already knows. Link out instead.
- Don't repeat or paraphrase that section in other chapters.
- If a page needs knowledge it doesn't list, explain it briefly or link to it.
- The reader may know Rust but not X-Plane, or X-Plane but not Rust. Say which one a passage assumes.

## Accuracy

<!-- Most important section: prevents invented APIs and behavior -->
- Read the crate source before describing an API. Never document from memory.
- Check SDK behavior against the XPLM 4.4.0 headers in `../xplm-oxide/crates/xplm-oxide-sys/SDK/CHeaders/`, not the developer website.
- Link X-Plane's developer site for readers only where the page matches SDK 4.4.0.
- Where X-Plane differs from the SDK headers, link to the SDK discrepancies page.
- Separate what the SDK guarantees from what xplm-oxide adds.
- Name things exactly as the code does, in backticks: `PublishedDataRef::builder`, `ex22_avionics`, `xplm440`.
- Link to the library's docs, examples and SDK discrepancies rather than repeating them.
- If you can't verify a claim, write `<!-- TODO(verify): ... -->` and report it.

## Versions and Features

- Say which X-Plane version is needed for anything newer than XPLM 4.0 (X-Plane 12.04).
- Use one phrasing, with the feature linked to the glossary the first time: "needs X-Plane 12.4.4 (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default)".
- Take versions from the feature table in the Building and Shipping appendix.
- Name any other Cargo feature an API needs (for example `imgui`).

## Voice

<!-- A real sample guides agents better than adjectives do -->
- Match the voice of the Introduction: plain words, short sentences, contractions.
- Explain the why, not only the what.
- State limits openly: what isn't wrapped, tested or stable, and what doesn't work in X-Plane (for example, no horizontal wheel scrolling in plugin windows on macOS, SDK discrepancy 12).
- Use "you", active voice and present tense.
- Use American spelling ("organized", "color", "behavior"), except in quoted text and existing API names.
- Put conditions before instructions: "If the dataref is missing, ..."
- Keep one idea per sentence and one idea per paragraph. Split sentences over about 25 words.
- Use numbered lists only for sequences, bullet lists for options, and tables for comparisons.
- Cut "simply", "just" (meaning "only"), "easily", "powerful", "seamless", "robust", "it's important to note" and "let's dive in".
- Don't announce what's coming, recap what was said, or add a "Conclusion" section.
- Within sentences in a paragraph:
  - avoid colons unless for a list.
  - Avoid semicolons.

## Bold Lead-ins

- Start a paragraph with a bold sentence when it states a rule, a limit or a gotcha that the rest of the paragraph explains: "**X-Plane moves the local origin** from time to time as you fly, ..."
- The bold part must make sense read alone. Readers skim for it.
- Don't bold a whole paragraph, or more than one sentence in it.

## Headings

<!-- Applies to chapter titles and every section level -->
- Use title case: "Who This Book Is For", "What You Need".
- Capitalize the first and last words and all major words, including short verbs ("Is", "Are") and pronouns ("It", "You").
- Lowercase articles, "and", "or", "but", and short prepositions ("of", "to", "in", "for"), unless first or last.
- Keep code and crate names as written, even at the start: "xplm-oxide".
- If you reword a heading, update any links to its anchor.

## Chapters

- Chapters are read in order. Rely on earlier ones for understanding, never on later ones. A forward link saying "covered later" is fine.
- Give each chapter one main topic.
- Open with what the reader will be able to do, in one or two sentences.
- Then follow this order: a short concept section if the example needs one, minimal working example, explanation, pitfalls.
- Name the library example to look at.
- Use the same structure for similar chapters.
- Name chapter files `N_Title.md`, following the existing ones.
- Adding, removing, renaming or reordering chapters needs approval first (see `AGENTS.md`). Once approved, update `SUMMARY.md` and the chapter list in the Introduction. A link in `SUMMARY.md` must match the file name's case exactly: GitHub's Linux runner is case-sensitive, macOS isn't.

## Links

- Link to other pages with relative paths starting `./`: `[objects](./Glossary.md#object)`, `[Datarefs](./4_Datarefs.md)`.
- Link to the library's source, examples and docs on GitHub, not to the local `../xplm-oxide` path.

## Terms

<!-- The glossary owns definitions and spelling -->
- Use glossary terms exactly as written, including capitalization. No synonyms (plugin struct, callback, handle, in-sim, ...).
- Link a term to its glossary entry the first time a chapter uses it, and not again in that chapter.
- Add a short explanation beside the link only if the sentence is unclear without it. Exception: if explaining the term is on-topic for the chapter (example: explaining a dataref in the dataref chapter is OK).
- If a needed term is missing, add it to the glossary in the same change.
- Don't redefine a term in a chapter. If the glossary is wrong, fix it there.
- The name `xplm-oxide` andothe names of other crates should be surrounded by backticks.
- When a code symbol (function, struct, trait, enum, constant, macro, module, ...) is mentioned in text, surround it with backticks. Example: `XPlane::get_dataref`.

## Glossary Entries

- Give each term its own heading, so chapters can link to it.
- Start with a one-sentence definition that makes sense on its own.
- Then add, if useful, how xplm-oxide represents it and a link to the chapter.
- Keep entries alphabetical within their section (X-Plane terms, Rust terms) and under about 50 words.

## Units and Platforms

- Give units with every number that has one: "elevation, in meters".
- Use the units X-Plane uses for the value (the dataref's units, for example), and say so if the library converts.
- If something differs between macOS, Windows and Linux, name the platforms. Otherwise don't mention platforms.

## Example Values

- Use made-up paths and names in samples and output: `/Users/pilot/X-Plane 12/`, `/home/pilot/X-Plane 12/`, `Macintosh HD:Users:pilot:X-Plane 12:`.
- Never use real names, usernames, machine names or home directories (see "Personal information" in `AGENTS.md`).

## Code

<!-- Keeps the promises made in "About the Code Samples" -->
- Every whole plugin must build against the current xplm-oxide.
- Shorter snippets come from those plugins or are checked the same way (`AGENTS.md` says how).
- Prefer including code from a real source file with `{{#rustdoc_include}}` and anchors over pasting it into the page.
- Prefer whole, small plugins that match an example in `../xplm-oxide/examples/`.
- Use `no_run` for code that compiles but needs the simulator.
- Use `ignore` only with an HTML comment explaining why. Keep `ignore` fragments short.
- Import with `use xplm_oxide::prelude::*;`.
- No panics: no `unwrap`, `expect`, `panic!`, unchecked indexing or `as` conversions. Return a `Result`, or log the error and carry on. A panic that unwinds across the FFI boundary crashes X-Plane.
- Log with the crate's `log!`, never `println!`, `eprintln!` or `dbg!`: X-Plane doesn't show standard output.
- Callbacks reach the plugin struct with `MyPlugin::with_state` (or the `*_plugin_*` helpers), and handle the plugin being busy (a re-entrant call). Follow the examples.
- Name magic numbers, or explain them in a comment.
- Comment non-obvious lines. Explain why, not what the syntax does.
- Avoid `unsafe`. If a sample needs it, give every `unsafe` block a `// SAFETY:` comment and explain the safety requirements in the text.
- Show the user's side, not the library's internals.

## Warnings

<!-- Overuse trains readers to skip them -->
- Use warnings only for crashes, undefined behavior or data loss.
- Aim for no more than one per chapter. More are allowed for especially tricky topics, but ask first.
- Give the consequence first, then how to avoid it.
- Mark them up with mdBook's warning block, with blank lines around the text so the Markdown inside renders:

  ```html
  <div class="warning">

  A panic in a callback crashes X-Plane. Return a `Result` instead.

  </div>
  ```

- Don't use GitHub-style `> [!WARNING]` alerts. The publishing workflow pins mdBook 0.4.36, which doesn't render them, even if a newer local mdBook does.

## Before Finishing

- Run `mdbook build`, and build every plugin or snippet you changed.
- Check that links and anchors resolve, including glossary links.
- Check that every API you name exists in the crate.
- Check that new terms are in the glossary.
- Run `rg 'TODO\(verify'` and list what it finds. These comments don't show in the rendered book, and every push to `main` publishes it.
- Reread once, only to delete words.
- Report what you verified and what remains unverified.

## Examples

This section provides some examples, both bad and good.

Note: some code or API examples in this section may not match the current xplm-oxide API. They are only for style illustration.

### Overly Repetitive Sentences

**Bad example**
> This function should not be used in the `plugin_start()` callback. Also, it is not goot to use it in the `plugin_stop()` callback. It is not good to use it in the `plugin_enable()` callback either.

**Good example**
> Don't call this function in `plugin_start()`, `plugin_stop()` or `plugin_enable()`.

### Instruction Before Condition

**Bad example**
> Log an error and return early if the dataref is missing.

**Good example**
> If the dataref is missing, log an error and return early.

### Filler Words

**Bad example**
> It's important to note that you can simply and easily register a command with this powerful API.

**Good example**
> Register a command with `Command::new`.

### Long Sentences and Semicolons

**Bad example**
> When X-Plane loads your plugin it calls `plugin_start()`, which is where you should create your windows and register your callbacks; however, datarefs owned by other plugins may not exist yet, so you should look them up later, in `plugin_enable()`.

**Good example**
> Create windows and register callbacks in `plugin_start()`. Look up other plugins' datarefs later, in `plugin_enable()`. They may not exist yet when your plugin starts.

### Missing Units

**Bad example**
> The function returns the aircraft's elevation.

**Good example**
> The function returns the aircraft's elevation, in meters above mean sea level.

### Glossary Synonyms

**Bad example**
> Store the handle in your plugin's state object so the hook can use it later.

**Good example**
> Store the handle in your [plugin struct](./Glossary.md#plugin-struct) so the callback can use it later.

### Overusing Warnings

Save the warning block for crashes, undefined behavior or data loss.

**Bad example**
> ⚠️ Warning: this function returns `None` if the window is closed.

**Good example**
> If the window is closed, this function returns `None`.

### Bold Lead-ins That Don't Stand Alone

**Bad example**
> **Note that this** can change while you fly, so don't cache it.

**Good example**
> **X-Plane moves the local origin** from time to time as you fly. Don't cache local coordinates across frames.
