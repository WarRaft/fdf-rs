# fdf-rs

Parser and highlighter for FDF (`UI\FrameDef\*.fdf`), the game's interface
layouts: frames, textures, strings, anchors, `StringList`s. Also `.toc`
lists. Structured like the other language crates; everything not
FDF-specific is [parser-rs](../parser-rs/README.md)'s. The wc3-rs editor
builds go to definition, references, hover, outline, rename, completion,
links and `unknown-name` on `names.rs`.

## At a glance

- **Code:** `src/lexer.rs` (`SPEC`: no keywords, `raw_strings`,
  `float_suffix`, puncts `, { } - +`), `parser.rs`, `ast.rs`
  (`strings()`, `children()`), `names.rs` (`symbols`, `paths`),
  `semantic.rs`, `toc.rs` (`toc::lint`), `html.rs`, `printer.rs`,
  `main.rs`.
- **Build / test:** `cargo test`; `tests/game.rs` reads the game's files
  from `../War3.mpq/extract/UI/FrameDef` or `FDF_GAME_DIR` (skipped
  without): 84 files, 10565 statements, no errors; 3200 names; all 1564
  `INHERITS` resolve; all 73 `FrameDef.toc` lines name a file. With
  `FDF_GAME_DUMP` (wc3-run's `fdf` dump of what Game.dll 1.26a reads),
  the game's reading and ours are the same in all 76 files it reads. Diablo 3
  Reforged's `.toc`s and `.fdf`s parse alike.
- **CLI:** `fdf-rs <file.fdf>...` (problems); `--ast`, `--dot`, `--html`
  (a viewer page).

## Rules

- **One grammar, no names in it.** Nothing knows `Frame` from `Width`, a
  frame type from a point, or how many values a statement takes; every
  statement has one shape, so any game version's, a mod's, or later
  statements parse the same. What a name means is the reader's (the
  editor's `constants::string_list` takes the `StringList`s).
- **Names come from shape too** (`names.rs`), never from statement names.
- **Tolerant:** never fails as a whole; problems go to `Document::errors`
  and parsing goes on — a statement without its `,` (`expected ',' at the
  end of 'Width'`, on its last value), `{` not closed, `}` without `{`, a
  non-name where a statement starts, a stray sign.
- Code's strings naming frames (`BlzCreateFrame("Name", ...)`, any
  language) are linked softly by text (wc3-rs).

## Reference: grammar

```text
statement = name value* ( "," | block ","? )
value     = string | number | name       separated by spaces or ","
block     = "{" statement* "}"
```

- A statement's values are on its name's line. A `,` separates values and
  ends the statement when nothing follows on the line (line end or `}`):
  `SetPoint TOPLEFT, "Parent", TOPLEFT, 0.0, -0.03,` is one statement of
  five values; `A, B,` is `A` with value `B`. `{` may be on the next line;
  `,` after `}` is fine. Every line of the game's files ends with `,`,
  `{` or `}`.
- Names: letters, digits, `_`.
- Strings `"..."`: no escapes (backslash is itself: paths), end on their
  line.
- Numbers: `0.005`, `.5`, `1.`, `8`, float suffix (`0.002f`), sign right
  before (part of the value).
- Comments `// ...`, `/* ... */`.

## Reference: names

- **A block declares a frame:** the last string of its header before the
  first bare word. `Frame "BACKDROP" "Name" INHERITS "Template" {`
  declares `Name`; `Texture "Icon" {` declares `Icon`; `Texture {`
  nothing.
- **A table declares keys:** a top-level block with no values
  (`StringList {`) declares its entries' names (`ACCEPT "Accept",`
  declares `ACCEPT`); their strings are text.
- **Every other string refers** by its text: after a bare word in a block
  header it must (`INHERITS "Template"`: `required`); elsewhere it may
  (`SetPoint TOPLEFT, "Parent"`, `ControlBackdrop "Name"`, `Text
  "ACCEPT"`), naming nothing is fine.
- **A string with a file extension is a path** (`paths`).
- `symbols`: `parser_rs::Occurrence`s in `Scope::Data` (a string's
  occurrence is its text inside the quotes; a declaration's `namespace` is
  its enclosing frame, for the outline).

## Reference: highlighting and .toc

- Highlighting by shape: a name with a block `keyword`, without
  `property`; strings `string`, numbers `number`, names among values
  `enumMember`, braces `operator`, comments `comment`.
- `.toc`: a path a line, blank lines skipped, coloured as strings;
  `toc-last-line` warns of a last line with no line break (the game
  doesn't read it; the game's and maps' end with one).
