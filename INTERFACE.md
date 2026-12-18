# The fastsearch interface is locked

**The interface below cannot be changed.** Apps on several platforms are built against it, and they must keep working with every later release of the engine.

## The rule

- **Never** remove, rename or reorder a call, type, field, enum case, error code, parameter or default value.
- **Never** change what a call accepts, what it returns, or what an existing value means.
- **Allowed:** adding new calls, new types, new optional fields and settings (with defaults that keep today's behavior), new enum cases and new error codes.
- The engine's later steps (indexing, saving, typo tolerance, phrases, highlights) are built **behind** this interface. Each call that answers `not_available` today starts working without changing its signature.
- The same interface exists in Rust, JavaScript/TypeScript and Swift. All three stay in step: an addition is made in all three at once, and the shared test cases in `tests/cases` cover it.
- `INTERFACE_VERSION` is `1`. It only increases if an addition changes what apps can rely on; existing behavior never changes.

## Locked interface (version 1)

### Text

| Call | Rust | JavaScript | Swift |
|---|---|---|---|
| Split text into normalized terms | `analyze(&str) -> Vec<Token>` | `analyze(text): Token[]` | `analyze(text:) -> [Token]` |
| Normalize one piece of text | `normalize(&str) -> String` | `normalize(text): string` | `normalize(text:) -> String` |
| Interface version | `INTERFACE_VERSION` | `interfaceVersion(): number` | `interfaceVersion() -> UInt32` |

### Engine

| Call | Rust | JavaScript | Swift |
|---|---|---|---|
| Open | `Engine::open(Config, Vec<StoredBlob>) -> Result<Engine>` | `Engine.open(config, stored): Engine` | `Engine.open(config:stored:) throws -> Engine` |
| Open status | `status() -> OpenStatus` | `status: OpenStatus` | `status() -> OpenStatus` |
| Add or update | `put(Document)` | `put(document)` | `put(document:)` |
| Delete | `delete(&str)` | `delete(id)` | `delete(id:)` |
| Batch | `batch(Vec<BatchOperation>)` | `batch(operations)` | `batch(operations:)` |
| Clear | `clear()` | `clear()` | `clear()` |
| Save | `commit() -> Commit` | `commit(): Commit` | `commit() -> Commit` |
| Search | `search(&str, &SearchOptions) -> SearchResults` | `search(query, options?): SearchResults` | `search(query:options:) -> SearchResults` |
| Highlight | `highlight(&str, &BTreeMap<String, String>, &HighlightOptions) -> Vec<FieldHighlight>` | `highlight(query, fields, options?): FieldHighlight[]` | `highlight(query:fields:options:) -> [FieldHighlight]` |
| Stored versions | `versions() -> Vec<DocumentVersion>` | `versions(): DocumentVersion[]` | `versions() -> [DocumentVersion]` |

Every engine call except `status` can fail with an error (Rust `fastsearch::Error`, JavaScript `FastSearchError`, Swift `FastSearchError`).

### Types

| Type | Fields or cases |
|---|---|
| `Token` | `term`, `start`, `end`, `position` |
| `Field` | `name`, `weight` |
| `TypoTolerance` | `off`, `standard` (default) |
| `Config` | `fields`, `typo_tolerance` / `typoTolerance` (optional) |
| `Document` | `id`, `version`, `fields` (field name to text) |
| `BatchOperation` | `put(document)`, `delete(id)` |
| `StoredBlob` | `name`, `bytes` |
| `Commit` | `writes` (blobs to store), `deletes` (blob names to remove) |
| `OpenStatus` | `ready`, `rebuild_needed` |
| `SearchOptions` | `limit` (default 20), `offset` (default 0) |
| `SearchResults` | `hits`, `total` |
| `Hit` | `id`, `score` |
| `HighlightOptions` | `snippet_length` / `snippetLength` (default 160) |
| `TextRange` | `start`, `end` |
| `FieldHighlight` | `field`, `snippet`, `matches` |
| `DocumentVersion` | `id`, `version` |

### Errors

| Code | Meaning |
|---|---|
| `invalid_config` | The config has no fields, an empty or repeated field name, or a weight that isn't above zero |
| `invalid_document` | A document has an empty id or a field the config doesn't list |
| `not_available` | The call is part of the interface but not built yet |

### Fixed behavior

- **Positions** are Unicode scalar (code point) offsets in Rust and Swift, and UTF-16 offsets in JavaScript, so each platform can slice its own strings directly. `start` is inclusive, `end` exclusive.
- **The app does all saving.** The engine never touches files, databases or keys: `commit` hands back what to write and remove, and `open` takes back what was stored. Apps may encrypt the blobs.
- **The engine keeps no copy of document text.** `highlight` is given the text of the result on screen.
- **Malformed JavaScript input** (a wrong type, a missing property) throws a `TypeError`, not a `FastSearchError`.
