//! Vectores de conformidad del protocolo meshchan, calculados con ESTA
//! implementacion (la de referencia).
//!
//! Los consume cualquier otra implementacion (p.ej. el modulo C++ del firmware
//! repetidor+observer+bridge) para comprobar que calcula exactamente lo mismo:
//! id canonico, separacion del nick, recorte UTF-8, texto inyectado y
//! presupuesto de largo.
//!
//!     cargo run --example vectores > vectores.json
//!
//! Si un vector cambia, se rompio la compatibilidad de cable: no "arreglar" el
//! JSON a mano.

use bridge_msc::bridge::{
    format_injection, message_id, message_id_previo, presupuesto_texto, split_sender,
    truncate_bytes, FIRMWARE_MAX_TEXT_LEN, ID_BUCKET_SECS, PROTOCOL_VERSION,
};
use serde_json::{json, Value};

fn main() {
    // (channel, sender_id, text, ts)
    let ids: &[(&str, &str, &str, u64)] = &[
        ("publica", "fac180abf4d2", "hola", 1_756_742_400),
        ("Public", "n3v-mscmov01", "@[cl-bridge] recibido ", 1_788_325_073),
        ("Public", "n3v-mscmov01", "@[cl-bridge] recibido", 1_788_325_073),
        ("a:b", "c", "d", 0),
        ("a", "b:c", "d", 0),
        ("c", "s", "t", 1_755_999_990 + 29),
        ("c", "s", "t", 1_755_999_990 + 30),
        ("c", "s", "t", 0),
        ("bots", "", "", 1_800_000_000),
        ("emergencias", "Ñandú", "sismo 5,2 — ¿alguien sintió? 🌋", 1_800_000_017),
    ];
    let ids: Vec<Value> = ids
        .iter()
        .map(|(c, s, t, ts)| {
            json!({
                "channel": c, "sender_id": s, "text": t, "ts": ts,
                "id": message_id(c, s, t, *ts),
                "id_previo": message_id_previo(c, s, t, *ts),
            })
        })
        .collect();

    let splits: Vec<Value> = [
        "n3v1l: hola",
        "n3v1l: ojo: esto es una prueba",
        "hola a todos",
        "n3v-mscmov01: @[cl-bridge] recibido ",
        "juan:   hola",
        "juan:hola",
        "  hola  ",
        "esta es una frase bastante larga que igual trae: dos puntos al medio",
        "un nick con espacios: hola",
        ": sin nick",
        "Ñandú 🌋: texto",
        "",
    ]
    .iter()
    .map(|raw| {
        let (nick, text) = split_sender(raw);
        json!({ "raw": raw, "nick": nick, "text": text })
    })
    .collect();

    let truncs: Vec<Value> = [
        ("ñññññ", 5usize),
        ("ñññññ", 4),
        ("hola", 10),
        ("hola", 0),
        ("🌋🌋", 5),
        ("abc🌋", 6),
    ]
    .iter()
    .map(|(s, max)| json!({ "s": s, "max": max, "out": truncate_bytes(s, *max) }))
    .collect();

    let largo = "x".repeat(500);
    let injections: Vec<Value> = [
        ("CCP", "juan", "fac180abf4d2", "alguien copia en la zona sur?", 178usize),
        ("SCL", "juan", "id", largo.as_str(), 178),
        ("SCL", "", "fac180abf4d2ffff", "hola", 178),
        ("SCL", "", "", "hola", 178),
        ("SCL", "  juan  ", "x", "hola", 178),
        ("CJC", "Ñandú", "x", "ñññññññññññññññññññññññññññññññññññññññññññ", 40),
        ("CCP", "juan", "fac1", largo.as_str(), presupuesto_texto(178, "n3v-msc-tlora")),
    ]
    .iter()
    .map(|(island, sender, sender_id, text, max)| {
        json!({
            "island": island, "sender": sender, "sender_id": sender_id,
            "text": text, "max": max,
            "out": format_injection(island, sender, sender_id, text, *max),
        })
    })
    .collect();

    let budgets: Vec<Value> = [
        (178usize, "n3v-msc-tlora".to_string()),
        (80, "n3v-msc-tlora".to_string()),
        (178, "x".repeat(300)),
        (178, "cl-bridge".to_string()),
        (178, String::new()),
    ]
    .iter()
    .map(|(cfg, nodo)| json!({ "configured": cfg, "node_name": nodo, "out": presupuesto_texto(*cfg, nodo) }))
    .collect();

    let doc = json!({
        "generator": "bridge-msc examples/vectores.rs",
        "protocol_version": PROTOCOL_VERSION,
        "id_bucket_secs": ID_BUCKET_SECS,
        "firmware_max_text_len": FIRMWARE_MAX_TEXT_LEN,
        "message_id": ids,
        "split_sender": splits,
        "truncate_bytes": truncs,
        "format_injection": injections,
        "presupuesto_texto": budgets,
    });
    println!("{}", serde_json::to_string_pretty(&doc).unwrap());
}
