/// Module for reading and writing JSON documents.
///
/// This module provides a small JSON decoder and object builder for use during
/// contract testing or script execution. It is the natural companion to
/// `fs.readFile`/`fs.writeString`, which move JSON to and from disk as a
/// `string` but do not parse or assemble it.
///
/// Values are addressed with a JSON Pointer (RFC 6901): a `/`-separated path
/// such as `/token/decimals` or `/items/0`. An empty pointer (`""`) selects the
/// whole document.
///
/// Lookup semantics (consistent with `@acton/env`):
/// - Invalid JSON, a missing path, or a type mismatch all return `null`, so `??`
///   can supply a default.
/// - `getInt` accepts a JSON integer, or a JSON string holding a decimal or
///   `0x`-hex integer. Non-integers (floats) return `null`. To carry full
///   257-bit values losslessly, encode the number as a JSON string.
///
/// Examples:
/// ```tolk
/// val src = fs.readFile("fixtures/jetton-metadata.json");
/// if (src != null) {
///     val decimals = json.getInt(src!, "/decimals") ?? 9;
///     val name = json.getString(src!, "/name") ?? "unknown";
///     val mintable = json.getBool(src!, "/mintable") ?? false;
///     if (json.exists(src!, "/admin")) {
///         println("metadata declares an admin");
///     }
/// }
/// ```

/// Namespace for JSON decoding operations.
struct json

/// Reads an integer at the given JSON Pointer.
///
/// Returns:
/// - the value when it is a JSON integer, or a JSON string containing a decimal
///   or `0x`-hex integer.
/// - `null` when the source is invalid JSON, the pointer is absent, or the value
///   is not an integer (for example a float, boolean, object, or array).
///
/// Bare JSON numbers larger than 64 bits are not reliably representable; pass
/// such values as JSON strings to preserve full precision.
fun json.getInt(src: string, path: string): int?
    asm "300 EXTCALL"

/// Reads a string at the given JSON Pointer.
///
/// Returns the value when it is a JSON string, otherwise `null` (invalid JSON,
/// missing pointer, or a non-string value).
fun json.getString(src: string, path: string): string?
    asm "301 EXTCALL"

/// Reads a boolean at the given JSON Pointer.
///
/// Returns the value when it is a JSON boolean, otherwise `null` (invalid JSON,
/// missing pointer, or a non-boolean value). A present `false` is returned as
/// `false`, not `null`.
fun json.getBool(src: string, path: string): bool?
    asm "302 EXTCALL"

/// Checks whether the given JSON Pointer resolves to a value.
///
/// Returns:
/// - `true` when the pointer resolves to any JSON value (including `null`).
/// - `false` when the source is invalid JSON or the pointer is absent.
fun json.exists(src: string, path: string): bool
    asm "303 EXTCALL"

/// Begins building a JSON object and returns a builder handle.
///
/// Populate the object with `json.setInt`/`setString`/`setBool`/`setRaw`, then
/// call `json.build` to serialize it to a `string` (which also frees the
/// handle). The top-level value is always an object; nest arrays or other
/// objects with `json.setRaw`.
///
/// Example:
/// ```tolk
/// val doc = json.beginObject();
/// json.setString(doc, "name", "Demo");
/// json.setInt(doc, "decimals", 9);
/// json.setBool(doc, "mintable", true);
/// json.setRaw(doc, "tags", "[\"a\", \"b\"]");
/// val out = json.build(doc); // {"name":"Demo","decimals":9,"mintable":true,"tags":["a","b"]}
/// fs.writeString("out/metadata.json", out);
/// ```
fun json.beginObject(): int
    asm "304 EXTCALL"

/// Sets `key` to an integer value on the object behind `handle`.
///
/// Integers beyond 64 bits are written as a JSON string to preserve full
/// precision (round-trips with `json.getInt`). No-op if `handle` is unknown.
fun json.setInt(handle: int, key: string, value: int): void
    asm "305 EXTCALL"

/// Sets `key` to a string value on the object behind `handle`. The value is
/// JSON-escaped automatically. No-op if `handle` is unknown.
fun json.setString(handle: int, key: string, value: string): void
    asm "306 EXTCALL"

/// Sets `key` to a boolean value on the object behind `handle`.
/// No-op if `handle` is unknown.
fun json.setBool(handle: int, key: string, value: bool): void
    asm "307 EXTCALL"

/// Sets `key` to a raw JSON fragment on the object behind `handle`, parsing
/// `raw` as a JSON value. Use this to nest arrays, objects, or `null` — for
/// example a nested object via `json.setRaw(outer, "inner", json.build(inner))`.
///
/// Returns:
/// - `true` when `raw` is valid JSON and was set.
/// - `false` on invalid JSON or an unknown handle (the document is unchanged).
fun json.setRaw(handle: int, key: string, raw: string): bool
    asm "308 EXTCALL"

/// Serializes the object behind `handle` to a JSON `string` and frees the
/// handle. Returns `null` if the handle is unknown (e.g. already built).
fun json.build(handle: int): string?
    asm "309 EXTCALL"
