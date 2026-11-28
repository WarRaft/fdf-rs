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

## Names

What a file declares and what its strings name come from the shape of
its statements too (`names.rs`), never from their names:

- **A block declares a frame**: the last string of its header before
  the first bare word. `Frame "BACKDROP" "Name" INHERITS "Template" {`
  declares `Name` (`"BACKDROP"` before it says what it is: no name);
  `Texture "Icon" {` declares `Icon`; `Texture {` nothing.
- **A table declares keys**: a block at the top of a file with no values
  of its own (`StringList {`) declares its entries' names (`ACCEPT
  "Accept",` declares `ACCEPT`); their strings are text.
- **Every other string refers** to what's declared by its text. After a
  bare word in a block's header it must (`INHERITS "Template"`:
  `required`); anywhere else it may (`SetPoint TOPLEFT, "Parent", ...`,
  `ControlBackdrop "Name"`, `Text "ACCEPT"`), and a string naming nothing
  is just a string.
- **A string with a file's extension is a path** (`paths`):
  `"UI\FrameDef\UI\EscMenuTemplates.fdf"`, `"Textures\Black32.blp"`.

`symbols` gives them as `parser_rs::Occurrence`s in `Scope::Data`
(a string's occurrence is its text, inside the quotes; a declaration's
`namespace` is the frame it's in, for the outline). On the game's files:
3200 names; every one of the 1564 `INHERITS` names a frame of the game's
files, and each of `FrameDef.toc`'s 73 lines one of its files
(`tests/game.rs`). A map's own (Diablo 3 Reforged's three `.toc`s and
their `.fdf`s) parse alike.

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
- **Names** (`names.rs`): see above. The editor (`wc3-rs`) builds go to
  definition, references, hover, the outline, rename, completion, links
  and `unknown-name` on them.
- Code's strings that name frames (`BlzCreateFrame("Name", ...)`, in any
  language): the editor links them softly, by their text (`wc3-rs`).
- **Lists** (`toc.rs`): a `.toc`, a path a line, blank lines skipped;
  `toc::lint` warns of a last line without a line break after it, which
  the game doesn't read (`toc-last-line`; the game's own `FrameDef.toc`,
  73 files, and the maps' end with one). Colored as strings.

## CLI

```text
fdf-rs <file.fdf>...         check the files and print their problems
fdf-rs --ast <file.fdf>      the statements as an indented tree
fdf-rs --dot <file.fdf>      as a Graphviz DOT graph
fdf-rs --html <file.fdf>     a self-contained viewer page (source + tree)
```
