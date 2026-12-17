# The XPLM Oxide Book

A guide to writing X-Plane 12 plugins in Rust with [xplm-oxide](https://github.com/inner-marker/xplm-oxide), safe Rust wrappers for the X-Plane plugin SDK (XPLM 4.4.0).

**Read it at <https://inner-marker.github.io/xplm-oxide-book/>.**

It's for people writing their first X-Plane plugin in Rust. It starts with a plugin that only logs, then works through flight loops, datarefs, commands, menus, windows, Dear ImGui, Panel Graphics, widgets, cockpit avionics, the camera, navigation, aircraft, weather, sound, the map, 3D objects and background threads. Each chapter has a whole plugin you can build, and names the matching example in the library.

The API reference is on [docs.rs](https://docs.rs/xplm-oxide), and the library's changes are in its [CHANGELOG](https://github.com/inner-marker/xplm-oxide/blob/master/CHANGELOG.md).

## Building the Book

The book is an [mdBook](https://rust-lang.github.io/mdBook/). The chapters are in `src/`, listed in `src/SUMMARY.md`.

```sh
cargo install mdbook --version 0.4.36
mdbook serve --open
```

`mdbook serve` builds the book into `book/` and rebuilds it as you edit. `mdbook build` builds it once. It must build without warnings.

The published book is built with the mdBook version pinned in [`.github/workflows/mdbook.yml`](.github/workflows/mdbook.yml) (0.4.36 at the time of writing). A newer mdBook may render some things differently.

## Checking the Code Samples

Every code sample in the book is also in the `checks/` crate, which compiles them against xplm-oxide with strict lints (no panics, no `as` conversions, no standard output). It expects the xplm-oxide repository next to this one, at `../xplm-oxide`:

```sh
cd checks
cargo clippy --examples --all-features -- -D warnings
```

`--all-features` includes the Dear ImGui samples, which need a C++ compiler, and the MP3, Ogg and FLAC sample.

## Branches and Publishing

Work happens on `dev`. **Every push to `main` publishes the book** to GitHub Pages, through [`.github/workflows/mdbook.yml`](.github/workflows/mdbook.yml). So `main` only gets what readers can use with the released xplm-oxide.

## Contributing

- [`STYLE.md`](STYLE.md): how the book reads (voice, headings, chapter structure, code samples).
- [`AGENTS.md`](AGENTS.md): how changes are made (plans, sources, checks, git). It's written for AI coding agents, but people follow it too.
- [`plans/`](plans/): the plan for each piece of work, finished ones in `plans/archive/`.

The library is the source of truth. Every name, signature and behaviour in the book must match xplm-oxide's source as it is now. If you find a bug or a wrong doc comment in the library, report it [there](https://github.com/inner-marker/xplm-oxide/issues) rather than working around it in the book.
