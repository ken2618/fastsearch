# fastsearch

A small, embeddable full-text search engine that gives **the same results on every platform**. One engine written in Rust, with thin wrappers for the web (WebAssembly) and Apple platforms (Swift).

It is built for apps that keep their content on the device, including end-to-end encrypted apps: the engine never reads or writes storage itself, so the app decides where the index lives and can encrypt it.

## Status

Version 0.1 is **step 1 of 5**.

| Step | Contents | Status |
|---|---|---|
| 1 | Text handling, the document model and the full interface | **Done** |
| 2 | In-memory index, add/update/delete, prefix matching, ranking with field weights | Planned |
| 3 | Versioned index format, saving and loading through the app, incremental saves | Planned |
| 4 | Typo tolerance, exact phrases, mid-word matching | Planned |
| 5 | Snippets and highlights, benchmarks, format freeze, 1.0 | Planned |

The whole interface exists today. Calls that belong to later steps return a `not_available` error. The interface is locked: see [INTERFACE.md](INTERFACE.md).

## Text handling

`analyze` turns text into terms. The same text gives the same terms, offsets and positions on every platform.

- **Words** are found with Unicode word boundaries (UAX #29), so it works for any language that separates words.
- **Case and accents are ignored:** full Unicode case folding (`Straße` → `strasse`), compatibility normalization (`ﬁ` → `fi`, `ＡＢＣ` → `abc`), and accent removal for Latin, Greek and Cyrillic (`Crème` → `creme`, `Ёлка` → `елка`). Marks are kept in other scripts, where they change meaning (Devanagari vowel signs, Japanese voiced marks).
- **A few letters without a decomposition are folded:** `ø`→`o`, `ł`→`l`, `đ`/`ð`→`d`, `ħ`→`h`, `ı`→`i`, `æ`→`ae`, `œ`→`oe`, `þ`→`th`.
- **Apostrophes, soft hyphens, zero-width characters and variation selectors are dropped**, so `don't` matches `dont`.
- **Chinese, Japanese and Korean** text is split into overlapping two-character pieces (`東京都` → `東京`, `京都`). A single character stays on its own.
- **Emoji and punctuation** are not indexed.

Each `Token` has its `term`, its `start` and `end` in the original text, and its `position` (word count) for phrase matching.

## Using it

### Rust

```rust
use fastsearch::{Config, Document, Engine, Field, analyze};

let tokens = analyze("Crème Brûlée");

let mut engine = Engine::open(
    Config::new(vec![Field::new("title", 2.0), Field::new("body", 1.0)]),
    Vec::new(),
)?;
engine.put(Document::new("note-1", "v1").with_field("title", "Groceries"))?;
```

### JavaScript and TypeScript (`@ken2618/fastsearch`)

```js
import init, { Engine, analyze } from '@ken2618/fastsearch';

await init();
const tokens = analyze('Crème Brûlée');
const engine = Engine.open({ fields: [{ name: 'title', weight: 2 }, { name: 'body', weight: 1 }] }, []);
engine.put({ id: 'note-1', version: 'v1', fields: { title: 'Groceries' } });
```

Errors are thrown as `FastSearchError` with a `code` and a `detail`. Offsets are UTF-16, so `text.slice(token.start, token.end)` works directly.

### Swift (`FastSearch`)

```swift
import FastSearch

let tokens = analyze(text: "Crème Brûlée")
let engine = try Engine.open(
    config: Config(fields: [Field(name: "title", weight: 2), Field(name: "body", weight: 1)]),
    stored: []
)
try engine.put(document: Document(id: "note-1", version: "v1", fields: ["title": "Groceries"]))
```

Offsets are Unicode scalar offsets, matching `String.unicodeScalars`.

### How an app uses the engine

1. **Open** with its field settings and the index data it saved earlier (already decrypted). The engine answers `ready` or `rebuild_needed`.
2. **Keep the index current** with `put`, `delete`, `batch` and `clear`. Changes apply in memory straight away.
3. **Save** by calling `commit`, then writing the returned blobs and removing the returned names, encrypted if needed.
4. **Search** with a query and a limit and offset. Results are ids with scores, best first.
5. **Highlight** the results on screen by passing their text back in.
6. **Catch up** after being offline by comparing `versions` with the app's own documents and re-adding only what changed.

## Repository layout

| Folder | Contents |
|---|---|
| `core` | The engine (`fastsearch` crate) |
| `wasm` | The WebAssembly wrapper (Rust) |
| `npm` | The `@ken2618/fastsearch` package: build script and tests |
| `ffi` | The Swift bridge (Rust, UniFFI) |
| `apple` | The Swift package sources, tests and build script; `Package.swift` is at the root |
| `tests/cases` | Shared test cases, run on every platform |

## Building and testing

| Platform | Needs | Command |
|---|---|---|
| Rust | Rust 1.100 or later | `cargo test` |
| Web | `wasm32-unknown-unknown` target, `wasm-bindgen-cli` 0.2.130, Node 22 or later | `cd npm && npm test` |
| Apple | Xcode and Rust | `apple/scripts/build.sh`, then `swift test` |

`apple/scripts/build.sh` builds the Rust bridge for macOS, iOS and the iOS Simulator into `apple/FastSearchFFI.xcframework` (not committed) and refreshes the generated `apple/Sources/FastSearch/FastSearch.swift`. Commit that file whenever it changes.

## Shared test cases

Every platform runs the JSON files in `tests/cases`, and all must pass.

- `analyze.json`: text and the exact tokens expected. Offsets are Unicode scalar offsets; the JavaScript runner converts them to UTF-16.
- `engine.json`: a config, stored blobs, the expected `open` result, and a list of calls with their expected result (`{"ok": true}` or `{"error": code}`).

Add a case for every behavior change, and run all three runners before a release.

## License

MIT. See [LICENSE](LICENSE).
