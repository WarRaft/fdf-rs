# fdf-rs

A parser and semantic highlighter for **FDF** (Frame Definition Files,
`UI\FrameDef\*.fdf`), the layouts of Warcraft III's interface: frames,
their textures, strings, anchors, and the `StringList`s of the game's
UI strings. Structured like the other language crates; everything not
FDF-specific comes from [`parser-rs`](../parser-rs/README.md).

```rust
let doc = fdf_rs::parse("Frame \"TEXT\" \"Title\" {\n    Width 0.1,\n}\n");
assert!(doc.errors.is_empty());
let frame = &doc.items[0];
assert_eq!(frame.strings().collect::<Vec<_>>(), ["TEXT", "Title"]);
assert_eq!(frame.children()[0].name, "Width");
```

## One grammar, no names in it

Nothing in the grammar knows `Frame` from `Width`, a frame type from a
point name, or how many values a statement takes. Every statement has
the same shape, so the game's files of any version, a modded game's,
and statements added later all parse the same; what a name means is up
to the program that reads the document (the editor's
`constants::string_list` takes the `StringList`s, for one).

```text
statement = name value* ( "," | block ","? )
value     = string | number | name       separated by spaces or ","
block     = "{" statement* "}"
```

- **Lines.** A statement's values are on its name's line. A `,` there
  separates two values, and ends the statement when nothing of it
  follows on the line (the line ends, or `}` comes). So
  `SetPoint TOPLEFT, "Parent", TOPLEFT, 0.0, -0.03,` is one statement
  with five values, and `A, B,` on one line is `A` with the value `B`.
  A block's `{` may stand on the next line; a `,` after its `}` is fine.
  Every line of the game's 84 files ends with `,`, `{` or `}`.
- **Names** are words: letters, digits, `_` (`IncludeFile`, `INHERITS`,
  `WITHCHILDREN`, `TOPLEFT`, a `StringList`'s keys).
- **Strings** `"..."` have no escapes: a backslash is itself (they are
  paths: `"UI\FrameDef\UI\EscMenuTemplates.fdf"`), and a string ends on
  its line.
- **Numbers**: `0.005`, `.5`, `1.`, `8`, with a float suffix (`0.002f`)
  and a sign right before them (`-0.002f`, the sign part of the value).
- **Comments**: `// ...` and `/* ... */`.

The game's own files (`War3.mpq`'s `UI\FrameDef`, listed in
`UI\FrameDef\FrameDef.toc`) parse without an error: 84 files, 10565
statements (`tests/game.rs`, which reads them from
`../War3.mpq/extract/UI/FrameDef` or `FDF_GAME_DIR`, and is skipped
without them).

## Parser status

- **Lexer:** the shared one (`lexer::SPEC`: no keywords, `raw_strings`,
  `float_suffix`, puncts `, { } - +`).
- **Parser** (`parser.rs`): tolerant, never fails as a whole; every
  problem is an error in `Document::errors` and parsing goes on:
  a statement without its `,` (`expected ',' at the end of 'Width'`,
  on the statement's last value), `{` not closed, `}` without `{`,
  something that isn't a name where a statement starts, a stray sign.
- **Highlighting** (`semantic.rs`), by a statement's shape: a name with
  a block `keyword`, without one `property`; strings `string`, numbers
  `number`, names among the values `enumMember`, braces `operator`,
  comments `comment`.
- Not yet: lint (an unknown frame type, an `INHERITS` of a frame not
  defined), `IncludeFile` and `INHERITS` as links, an outline.

## CLI

```text
fdf-rs <file.fdf>...         check the files and print their problems
fdf-rs --ast <file.fdf>      the statements as an indented tree
fdf-rs --dot <file.fdf>      as a Graphviz DOT graph
fdf-rs --html <file.fdf>     a self-contained viewer page (source + tree)
```
