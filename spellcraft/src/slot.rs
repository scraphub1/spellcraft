//! Item stacks (the Slot type) for 1.21.1.
//!
//! The item format is described by `slot_schema.json`, exported from
//! minecraft-data's 1.21.1 protocol. This module walks that schema to find
//! where a stack ends. The server keeps stacks as raw bytes and only needs
//! their lengths, so it never has to understand item components.

use incantation::Reader;
use serde_json::Value;
use std::io;
use std::sync::OnceLock;

static SCHEMA_JSON: &str = include_str!("slot_schema.json");

/// Deepest nesting of NBT tags accepted, so a hostile stack can't recurse forever.
const MAX_NBT_DEPTH: usize = 512;

fn schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| serde_json::from_str(SCHEMA_JSON).expect("slot_schema.json is valid JSON"))
}

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Bytes taken by the Slot at the start of `data`.
pub fn slot_len(data: &[u8]) -> io::Result<usize> {
    let mut rd = Reader::new(data);
    skip_slot(&mut rd)?;
    Ok(rd.position())
}

/// Reads one Slot and returns its raw bytes, exactly as sent.
pub fn read_slot(rd: &mut Reader) -> io::Result<Vec<u8>> {
    let raw = {
        let rest = rd.rest();
        rest[..slot_len(rest)?].to_vec()
    };
    rd.skip(raw.len())?;
    Ok(raw)
}

fn skip_slot(rd: &mut Reader) -> io::Result<()> {
    decode_type(&Value::String("Slot".into()), rd, &mut Vec::new()).map(|_| ())
}

/// An integer field of an enclosing container. `name` is set when the field is
/// a mapper, so switches can select by the mapped name (component names, for example).
struct Field {
    name: String,
    value: i64,
    mapped: Option<String>,
}

type Scope = Vec<Field>;

/// Reads one value of a schema type. Returns the value for integers, since
/// later fields can depend on it, and `None` for everything else.
fn decode_type(ty: &Value, rd: &mut Reader, scope: &mut Scope) -> io::Result<Option<i64>> {
    match ty {
        Value::String(name) => decode_named(name, rd, scope),
        Value::Array(parts) if parts.len() == 2 => {
            let kind = parts[0].as_str().ok_or_else(|| invalid("schema kind"))?;
            let args = &parts[1];
            match kind {
                "container" => decode_container(args, rd, scope),
                "switch" => decode_switch(args, rd, scope),
                "array" => decode_array(args, rd, scope),
                "option" => {
                    if rd.bool()? {
                        decode_type(args, rd, scope)?;
                    }
                    Ok(None)
                }
                "mapper" => decode_type(&args["type"], rd, scope),
                "registryEntryHolder" => {
                    // Id 0 means an inline value follows; otherwise it's a registry reference.
                    if decode_named("varint", rd, scope)?.unwrap_or(0) == 0 {
                        decode_type(&args["otherwise"]["type"], rd, scope)?;
                    }
                    Ok(None)
                }
                "registryEntryHolderSet" => {
                    // Zero means a tag name follows; otherwise the count is one more than the ids.
                    let n = decode_named("varint", rd, scope)?.unwrap_or(0);
                    if n == 0 {
                        decode_type(&args["base"]["type"], rd, scope)?;
                    } else {
                        for _ in 1..n {
                            decode_type(&args["otherwise"]["type"], rd, scope)?;
                        }
                    }
                    Ok(None)
                }
                _ => Err(invalid("unknown schema kind")),
            }
        }
        _ => Err(invalid("bad schema type")),
    }
}

fn decode_container(fields: &Value, rd: &mut Reader, scope: &mut Scope) -> io::Result<Option<i64>> {
    let mark = scope.len();
    for field in fields.as_array().ok_or_else(|| invalid("container fields"))? {
        let value = decode_type(&field["type"], rd, scope)?;
        if let (Some(n), Some(name)) = (value, field["name"].as_str()) {
            let mapped = mapping_name(&field["type"], n);
            scope.push(Field { name: name.to_string(), value: n, mapped });
        }
    }
    scope.truncate(mark);
    Ok(None)
}

/// The name a mapper value stands for, or `None` if the type isn't a mapper.
fn mapping_name(ty: &Value, n: i64) -> Option<String> {
    let mappings = match ty {
        Value::Array(parts) if parts.len() == 2 && parts[0] == "mapper" => &parts[1]["mappings"],
        Value::String(name) => &schema().get(name.as_str())?.get(1)?.get("mappings")?,
        _ => return None,
    };
    mappings.get(n.to_string()).and_then(Value::as_str).map(str::to_string)
}

fn decode_switch(args: &Value, rd: &mut Reader, scope: &mut Scope) -> io::Result<Option<i64>> {
    let field = lookup(scope, args["compareTo"].as_str().unwrap_or_default())?;
    let key = field.mapped.clone().unwrap_or_else(|| field.value.to_string());
    let chosen = args["fields"].get(key).or_else(|| args.get("default"));
    match chosen {
        Some(ty) => decode_type(ty, rd, scope),
        None => Ok(None), // void
    }
}

fn decode_array(args: &Value, rd: &mut Reader, scope: &mut Scope) -> io::Result<Option<i64>> {
    let n = match args.get("count").and_then(Value::as_str) {
        Some(name) => lookup(scope, name)?.value,
        None => decode_type(&args["countType"], rd, scope)?.ok_or_else(|| invalid("array count"))?,
    };
    let n = usize::try_from(n).map_err(|_| invalid("negative array length"))?;
    for _ in 0..n {
        decode_type(&args["type"], rd, scope)?;
    }
    Ok(None)
}

fn lookup<'a>(scope: &'a [Field], name: &str) -> io::Result<&'a Field> {
    scope
        .iter()
        .rev()
        .find(|f| f.name == name)
        .ok_or_else(|| invalid("unknown field in schema"))
}

/// Reads a primitive, or a named type from the schema.
fn decode_named(name: &str, rd: &mut Reader, scope: &mut Scope) -> io::Result<Option<i64>> {
    match name {
        "varint" => Ok(Some(rd.varint()? as i64)),
        "varlong" => {
            for _ in 0..10 {
                if rd.u8()? & 0x80 == 0 {
                    return Ok(None);
                }
            }
            Err(invalid("VarLong too big"))
        }
        "bool" => Ok(Some(rd.u8()? as i64)),
        "i8" | "u8" => Ok(Some(rd.u8()? as i64)),
        "i16" | "u16" => Ok(Some(rd.u16()? as i64)),
        "i32" => Ok(Some(rd.i32()? as i64)),
        "i64" => rd.skip(8).map(|_| None),
        "f32" => rd.skip(4).map(|_| None),
        "f64" => rd.skip(8).map(|_| None),
        "UUID" => rd.skip(16).map(|_| None),
        "position" => rd.skip(8).map(|_| None),
        "vec3f" => rd.skip(12).map(|_| None),
        "vec3i16" => rd.skip(6).map(|_| None),
        "void" => Ok(None),
        "string" | "ByteArray" => {
            let n = rd.varint()?;
            rd.skip(usize::try_from(n).map_err(|_| invalid("negative length"))?).map(|_| None)
        }
        "anonymousNbt" => skip_nbt_root(rd, false).map(|_| None),
        "anonOptionalNbt" => skip_nbt_root(rd, true).map(|_| None),
        other => {
            let ty = schema().get(other).ok_or_else(|| invalid("unknown schema type"))?;
            decode_type(ty, rd, scope)
        }
    }
}

/// Network NBT has no root name. An optional root starts with a type byte of
/// 0 when absent.
fn skip_nbt_root(rd: &mut Reader, optional: bool) -> io::Result<()> {
    let tag = rd.u8()?;
    if tag == 0 {
        return if optional { Ok(()) } else { Err(invalid("missing NBT")) };
    }
    skip_nbt_payload(rd, tag, 0)
}

fn skip_nbt_payload(rd: &mut Reader, tag: u8, depth: usize) -> io::Result<()> {
    if depth > MAX_NBT_DEPTH {
        return Err(invalid("NBT nested too deeply"));
    }
    let len = |n: i32| usize::try_from(n).map_err(|_| invalid("negative NBT length"));
    match tag {
        1 => rd.skip(1),
        2 => rd.skip(2),
        3 | 5 => rd.skip(4),
        4 | 6 => rd.skip(8),
        7 => {
            let n = rd.i32()?;
            rd.skip(len(n)?)
        }
        8 => {
            let n = rd.u16()?;
            rd.skip(n as usize)
        }
        9 => {
            let element = rd.u8()?;
            let n = rd.i32()?;
            for _ in 0..len(n)? {
                skip_nbt_payload(rd, element, depth + 1)?;
            }
            Ok(())
        }
        10 => loop {
            let child = rd.u8()?;
            if child == 0 {
                return Ok(());
            }
            let name = rd.u16()?;
            rd.skip(name as usize)?;
            skip_nbt_payload(rd, child, depth + 1)?;
        },
        11 => {
            let n = rd.i32()?;
            rd.skip(len(n)? * 4)
        }
        12 => {
            let n = rd.i32()?;
            rd.skip(len(n)? * 8)
        }
        _ => Err(invalid("unknown NBT tag")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slot_is_one_byte() {
        assert_eq!(slot_len(&[0x00]).unwrap(), 1);
    }

    #[test]
    fn plain_item_has_no_components() {
        assert_eq!(slot_len(&[0x01, 0x05, 0x00, 0x00]).unwrap(), 4);
    }

    #[test]
    fn enchantments_are_skipped() {
        // count 1, item 1, 1 added component, 0 removed.
        // Component 9 (enchantments): array of 1 (id 1, level 2), then showTooltip true.
        let data = [0x01, 0x01, 0x01, 0x00, 0x09, 0x01, 0x01, 0x02, 0x01];
        assert_eq!(slot_len(&data).unwrap(), data.len());
    }

    #[test]
    fn custom_name_nbt_is_skipped() {
        // count 1, item 1, 1 added, 0 removed. Component 5 (custom_name): a string tag "hi".
        let data = [0x01, 0x01, 0x01, 0x00, 0x05, 0x08, 0x00, 0x02, b'h', b'i'];
        assert_eq!(slot_len(&data).unwrap(), data.len());
    }

    #[test]
    fn potion_contents_as_the_client_sends_them() {
        // Bytes from a real client's set_creative_slot: a potion (998) with a
        // potion id (19) and no custom color, custom name, or effects. The
        // packet ends after the effect count, with no custom-name marker.
        let data = [0x01, 0xE6, 0x07, 0x01, 0x00, 0x1F, 0x01, 0x13, 0x00, 0x00];
        assert_eq!(slot_len(&data).unwrap(), data.len());
    }

    #[test]
    fn read_slot_returns_the_stack_and_advances() {
        let data = [0x01, 0x05, 0x00, 0x00, 0x00];
        let mut rd = Reader::new(&data);
        assert_eq!(read_slot(&mut rd).unwrap(), vec![0x01, 0x05, 0x00, 0x00]);
        assert_eq!(rd.position(), 4);
    }

    #[test]
    fn truncated_stack_is_an_error() {
        assert!(slot_len(&[0x01, 0x05]).is_err());
    }
}
