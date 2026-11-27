# Cambios

Todos los cambios relevantes de `bridge-msc`. La versión del agente es
independiente de la del protocolo: ambas versiones implementan **meshchan v0.1**
y son compatibles en el cable entre sí.

## [0.2.0] — 2026-11-27

Revisión de mantenimiento: dependencias al día y parches de seguridad. Sin
cambios de configuración ni de protocolo; basta con recompilar y reemplazar el
binario.

### Agregado

- Puentear varios canales a la vez con `CHANNELS=Public:0,bots:1`, cada uno
  con su propio topic y su propio rate-limit (ya estaba en `main` desde el
  2026-09-29, pero no tenía versión propia).

### Seguridad

- `rustls` 0.23.43 → 0.23.46: corrige RUSTSEC-2026-0285, -0346, -0348 y -0349.
- `rustls-webpki` 0.103.15 → 0.103.17: corrige RUSTSEC-2026-0382.
- `webpki-roots` 1.0.9 → 1.0.12: quita la confianza en los intermedios emSign
  desconfiados (RUSTSEC-2026-0381).
- `tokio` 1.53.1 → 1.54.1: corrige RUSTSEC-2026-0386 (`AsyncFd`).
- `serialport` 4.10.0 (retirada de crates.io) → 4.10.1.

### Cambiado

- Se reemplaza `rustls-pemfile`, que ya no tiene mantenimiento
  (RUSTSEC-2025-0134), por el parser PEM de `rustls-pki-types`, que ya venía
  con `rustls`. Afecta solo a la carga de una CA propia (`CHAN_MQTT_CA_FILE`
  y `MAP_MQTT_CA_FILE`).
- `sha1` 0.10 → 0.11. El `id` canónico no cambia: el test
  `vector_de_referencia_del_preimage` ahora compara contra un valor literal
  calculado fuera del crate, así que un cambio de hash rompería el test.
- Versión mínima de Rust: **1.89** (antes el README decía 1.75, pero las
  dependencias ya no compilaban con esa). Queda declarada en `rust-version`.
- Resto de dependencias actualizadas a su última versión compatible.

### Pendiente conocido

`cargo audit` todavía informa 5 avisos de `rustls-webpki` 0.102.8 y uno de
`rustls-pemfile`, que trae `rumqttc` 0.25.1 (la última versión publicada).
**No afectan la verificación TLS del agente:** `src/mqtt.rs` le entrega a
rumqttc su propio `rustls::ClientConfig`, y la cadena se valida con
`rustls-webpki` 0.103.17. rumqttc solo usa la 0.102 como tipo de error y
`rustls-pemfile` en ramas de configuración que este agente no usa. Se van
cuando rumqttc actualice sus dependencias.

## [0.1.0] — 2026-09-02

- Implementación de referencia del protocolo meshchan v0.1.
