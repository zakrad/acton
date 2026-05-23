use crate::context::Context;
use num_bigint::BigInt;
use num_traits::ToPrimitive;
use serde_json::Value;
use std::str::FromStr;
use ton_emulator::{extension, register_ext_methods};
use ton_executor::BaseExecutor;
use tvm_ffi::stack::{Tuple, TupleItem};

/// Parses `src` as a JSON document and returns the value at the given
/// JSON Pointer (RFC 6901, e.g. `/token/decimals` or `/items/0`).
///
/// Returns `None` when `src` is not valid JSON or when the pointer does not
/// resolve to a value. An empty pointer (`""`) selects the whole document.
fn lookup(src: &str, pointer: &str) -> Option<Value> {
    let root: Value = serde_json::from_str(src).ok()?;
    root.pointer(pointer).cloned()
}

/// Parses an integer from a JSON string value: decimal, or hexadecimal when
/// prefixed with `0x`/`0X`. Mirrors the parsing accepted by `env<int>`.
fn parse_int_str(raw: &str) -> Option<BigInt> {
    let raw = raw.trim();
    if let Ok(value) = BigInt::from_str(raw) {
        return Some(value);
    }
    let hex = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X"))?;
    BigInt::parse_bytes(hex.as_bytes(), 16)
}

extension!(json_get_int in (Context) with (pointer: String, src: String) using json_get_int_impl);
fn json_get_int_impl(
    _ctx: &mut Context,
    stack: &mut Tuple,
    pointer: String,
    src: String,
) -> anyhow::Result<()> {
    // NOTE: stack is LIFO, so the host receives the Tolk arguments reversed:
    // Tolk `json.getInt(src, pointer)` -> Rust `(pointer, src)`.
    let parsed = lookup(&src, &pointer).and_then(|value| match value {
        // Bare JSON integers. Floats fail `BigInt::from_str` and yield `null`.
        // Values beyond 64-bit should be encoded as JSON strings (see below),
        // since serde_json parses oversized bare numbers as lossy floats.
        Value::Number(number) => BigInt::from_str(&number.to_string()).ok(),
        // Quoted numbers (decimal or 0x-hex). This is the lossless way to carry
        // full 257-bit TON integers through JSON.
        Value::String(text) => parse_int_str(&text),
        _ => None,
    });
    match parsed {
        Some(value) => stack.push(TupleItem::Int(value)),
        None => stack.push(TupleItem::Null),
    }
    Ok(())
}

extension!(json_get_string in (Context) with (pointer: String, src: String) using json_get_string_impl);
fn json_get_string_impl(
    _ctx: &mut Context,
    stack: &mut Tuple,
    pointer: String,
    src: String,
) -> anyhow::Result<()> {
    match lookup(&src, &pointer) {
        Some(Value::String(text)) => stack.push_string(&text),
        _ => stack.push(TupleItem::Null),
    }
    Ok(())
}

extension!(json_get_bool in (Context) with (pointer: String, src: String) using json_get_bool_impl);
fn json_get_bool_impl(
    _ctx: &mut Context,
    stack: &mut Tuple,
    pointer: String,
    src: String,
) -> anyhow::Result<()> {
    match lookup(&src, &pointer) {
        Some(Value::Bool(flag)) => stack.push_bool(flag),
        _ => stack.push(TupleItem::Null),
    }
    Ok(())
}

extension!(json_exists in (Context) with (pointer: String, src: String) using json_exists_impl);
fn json_exists_impl(
    _ctx: &mut Context,
    stack: &mut Tuple,
    pointer: String,
    src: String,
) -> anyhow::Result<()> {
    stack.push_bool(lookup(&src, &pointer).is_some());
    Ok(())
}

// ---- Writing ------------------------------------------------------------
//
// JSON documents are assembled via a builder handle held in `Context`
// (mirroring the message-iterator handles): `begin_object` mints a handle, the
// `set_*` mutators populate it, and `build` serializes and frees it.

/// Converts a `BigInt` to a JSON number when it fits in 64 bits, otherwise to a
/// quoted decimal string to preserve full 257-bit precision (the same
/// convention `json.getInt` reads back).
fn bigint_to_json(value: &BigInt) -> Value {
    if let Some(int) = value.to_i64() {
        Value::Number(int.into())
    } else if let Some(uint) = value.to_u64() {
        Value::Number(uint.into())
    } else {
        Value::String(value.to_string())
    }
}

extension!(json_begin_object in (Context) using json_begin_object_impl);
fn json_begin_object_impl(ctx: &mut Context, stack: &mut Tuple) -> anyhow::Result<()> {
    let handle = ctx.json_builders.begin_object();
    stack.push(TupleItem::Int(BigInt::from(handle)));
    Ok(())
}

// NOTE: stack is LIFO, so Tolk `json.setInt(handle, key, value)` reaches the
// host as `(value, key, handle)`. The same reversal applies to the setters below.
extension!(json_set_int in (Context) with (value: BigInt, key: String, handle: BigInt) using json_set_int_impl);
fn json_set_int_impl(
    ctx: &mut Context,
    _: &mut Tuple,
    value: BigInt,
    key: String,
    handle: BigInt,
) -> anyhow::Result<()> {
    if let Some(handle) = handle.to_u64() {
        ctx.json_builders
            .set_field(handle, key, bigint_to_json(&value));
    }
    Ok(())
}

extension!(json_set_string in (Context) with (value: String, key: String, handle: BigInt) using json_set_string_impl);
fn json_set_string_impl(
    ctx: &mut Context,
    _: &mut Tuple,
    value: String,
    key: String,
    handle: BigInt,
) -> anyhow::Result<()> {
    if let Some(handle) = handle.to_u64() {
        ctx.json_builders
            .set_field(handle, key, Value::String(value));
    }
    Ok(())
}

extension!(json_set_bool in (Context) with (value: bool, key: String, handle: BigInt) using json_set_bool_impl);
fn json_set_bool_impl(
    ctx: &mut Context,
    _: &mut Tuple,
    value: bool,
    key: String,
    handle: BigInt,
) -> anyhow::Result<()> {
    if let Some(handle) = handle.to_u64() {
        ctx.json_builders.set_field(handle, key, Value::Bool(value));
    }
    Ok(())
}

// Parses `raw` as a JSON value and sets it under `key`, enabling nested objects,
// arrays, and `null`. Returns `false` on invalid JSON or an unknown handle,
// leaving the document unchanged.
extension!(json_set_raw in (Context) with (raw: String, key: String, handle: BigInt) using json_set_raw_impl);
fn json_set_raw_impl(
    ctx: &mut Context,
    stack: &mut Tuple,
    raw: String,
    key: String,
    handle: BigInt,
) -> anyhow::Result<()> {
    let ok = match (handle.to_u64(), serde_json::from_str::<Value>(&raw)) {
        (Some(handle), Ok(parsed)) => ctx.json_builders.set_field(handle, key, parsed),
        _ => false,
    };
    stack.push_bool(ok);
    Ok(())
}

extension!(json_build in (Context) with (handle: BigInt) using json_build_impl);
fn json_build_impl(ctx: &mut Context, stack: &mut Tuple, handle: BigInt) -> anyhow::Result<()> {
    let built = handle
        .to_u64()
        .and_then(|handle| ctx.json_builders.take(handle))
        .map(|value| value.to_string());
    match built {
        Some(text) => stack.push_string(&text),
        None => stack.push(TupleItem::Null),
    }
    Ok(())
}

pub fn register_extensions<T: BaseExecutor>(executor: &mut T, ctx: &mut Context) {
    register_ext_methods!(executor, ctx, {
        300 => json_get_int : 2,
        301 => json_get_string : 2,
        302 => json_get_bool : 2,
        303 => json_exists : 2,
        304 => json_begin_object : 0,
        305 => json_set_int : 3,
        306 => json_set_string : 3,
        307 => json_set_bool : 3,
        308 => json_set_raw : 3,
        309 => json_build : 1,
    });
}
