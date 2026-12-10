# Reporte Tecnico: Compilador Para Tool-Assisted Speedruns (TAS)

**Lenguaje:** Rust (Edition 2021)

---

## 1. Descripcion

Para crear un Tool-Assisted Speedrun (TAS) se requiere especificar inputs por cada fotograma (es decir 60 fps para consola o 35 fps para Doom), en TAS'es mas largos esto puede volverse muy engorroso. Por lo cual un lenguaje de scripts puede aliviar esa carga, para este objetivo un transpilador en Rust fue diseñado, que traduce de un lenguaje simple a un formato binario o movie para distintas plataformas segun la necesidad del usuario.

- **Emuladores:** BizHawk (`.bk2`), Dolphin (`.dtm`), FCEUX (`.fm2`), y Mupen64 (`.m64`).
- **PC:** Vanilla Doom / PrBoom+ / DSDA-Doom (`.lmp`) y libTAS (`.ltm`).

El compilador se divide en 3 fases

1. **Frontend (`src/grammar.pest`, `src/ast.rs`, `src/parser.rs`):** 
2. **Middle-End (`src/middle_end.rs`, `src/ir.rs`):** 
3. **Backend (`src/backends/`):**

---

## 2. Architectura

Utilize una arquitectura modular, lo que facilito que distintos formatos fueran implementados, sin cambiar la estructura base del compilador en el frontend y la representacion intermedia.
```text
[(.tas)]
        │
        ▼  Frontend: Pest PEG Parser (src/grammar.pest, src/parser.rs, src/ast.rs)
[Abstract Syntax Tree (Vec<Stmt>)]
        │
        ▼  Middle-End: Validacion Semantica (src/middle_end.rs)
[Representacion Intermedia (Vec<FrameState> in src/ir.rs)]
        │
        ├──► BizHawk (.bk2)   — ZIP (src/backends/bk2.rs)
        ├──► Dolphin (.dtm)   — 256 B Header + 8 B/frame (src/backends/dtm.rs)
        ├──► FCEUX (.fm2)     — Log de Texto (src/backends/fm2.rs)
        ├──► Mupen64 (.m64)   — 1024 B Header + 4 B/frame (src/backends/m64.rs)
        ├──► Doom (.lmp)      — 13 B Header + 4 B/tic + 0x80 EOF (src/backends/lmp.rs)
        └──► libTAS (.ltm)    — Gzipped Tarball (src/backends/ltm.rs)
```

### Decisiones Clave

- **Lenguaje de Implementacion (Rust):** A diferencia de Python, permite añadir mas complejidad y soporte a la hora de realizar un programa de compilacion relativamente rapida.
- **Generador Parser (`pest`):** La gramatica del lenguaje fue definida con un Parsing Expression Grammar (PEG) ubicada en `src/grammar.pest`. Para emular la estructura de cool y asi poder realizar el AST con relativa sencillez (`src/ast.rs`, `src/parser.rs`)
- **Bitflags :** Se utiliza `u16` bitmasks para los inputs en vez de valores bool (`src/ir.rs`). Simplifica la complejidad de traduccion y emula la capacidad de controles reales.
- **Representacion Intermedia (`Vec<FrameState>`):** Al ser un playback deterministico, el middle-end (`src/middle_end.rs`) evalua todos los loops en tiempo de compilacion a un vector de `FrameState`.
- **(`TasBackend`):** Un razgo en comun `TasBackend` y `create_backend` en `src/backends/mod.rs` que permite la abstraccion a distintos lenguajes y facilitar la modulacion
- **Visualizacion (`src/visualizer.rs`, `src/cli.rs`):** Una flag `--dump-phases` opcional que imprime el parse tree en PEST, el AST, la RI, y el output preliminar para objetivos de debugging.
---

## 3. Extensiones


1. **Control de flujo (`repeat`):** Loops `repeat(n) { ... }`.
2. **Validacion de Hardware de manera Semantica (SOCD Detection):** Before emitting files, the middle-end enforces hardware constraints—specifically rejecting Simultaneous Opposite Cardinal Directions (`LEFT + RIGHT` and `UP + DOWN`) on digital D-pads and enforcing valid signed 8-bit analog bounds (`-128..127`).
3. **Paradigma multiple en RI (Console Hardware vs. PC Physics Engines):**
   - **Back ends de consola (`.bk2`, `.dtm`, `.m64`, `.fm2`):** Menor `FrameState` a estados de hardware y objetos especificos como la flag de Control conectado de Dolphin (`1 << 6`), traslacion de ejes analogos signed (`-128..127` to `0..255`), y el alinemiento de columnas de BizHawk `LogKey`.
   - **Doom Engine Backend (`.lmp`) y Extenciones de Feedback:** Se añadieron constructos especificos para DOOM (`sr50` y `turn`) que se traducen al `FrameState`. El backend `.lmp` escala esos ejes abstractos con los movimientos del motor (`forward_move`, `side_move`, `angle_turn`, y bitmasks para uso/fuego), con un v1.9 header de 13 bytes terminado con `0x80`.

| Objetivo | Extension | Formato | Librerias Clave |
| :--- | :--- | :--- | :--- |
| FCEUX (NES) | `.fm2` | Log de Texto | `std::fs`, `std::fmt` |
| BizHawk (Multi) | `.bk2` | Archivo ZIP (`Header.txt`, `Input Log.txt`, `SyncSettings.json`) | `zip` |
| libTAS (Linux PC) | `.ltm` | Gzipped Tarball (`.tar.gz`) | `tar`, `flate2` |
| Dolphin (GC/Wii) | `.dtm` | Little-Endian Binary (256 B Header + 8 B/frame) | `byteorder` |
| Mupen64 (N64) | `.m64` | Little-Endian Binary (1024 B Header + 4 B/frame) | `byteorder` |
| Doom / DSDA-Doom | `.lmp` | Binary Demo (13 B Header + 4 B/tic + `0x80` EOF) | `byteorder` |

---

## 4. Testeo

El compilador es validado en cada uno de los stages:

- **Frontend, Visualizador y otros tests:** Se verifico la gramatica en Pest con bloques `repeat`, parse-trees y formatos de tabla RI, representacion numerica signed, y manejo de errores.
- **Verificacion Estructural y Binaria:** Se extrajeron archivos `.bk2` and `.ltm` para confirmar la estructura interna (`Header.txt`, `Input Log.txt`, `inputs`, `config.ini`), ver archivos compilados `.dtm`, `.m64`, y`.lmp`, especialmente sus byte streams para verificar offsets, endianness, traslaciones en ejes analogos, y el `0x80` end of stream.
- **Playback:** Se ejecutaron directamente los outputs en BizHawk, Dolphin, y DSDA-Doom para confirmar playback sin desyncs o header rejection. Por el lado de la optimizacion, es posible tener 100000 fotogramas y escrituras en disco en menos 15 ms utilizando menos de 1 MB de RAM.

---

## 5. Limitaciones

### Limitaciones Actuales
- **Estatico:** Al ser compilado estaticamente, no se puede predecir el RNG o de manera mas general, ver la RAM de la maquina.
- **No hay variables o aritmetica:** Los angulos de giro y los conteos de fotogramas son constantes, mas no variables.
- **Quirks Especificos de Motor (como Quake `.dem`):** A diferencia de DOOM con un log de entradas `.lmp`, formats como el de Quake `.dem` graban paquetes cliente-servidor, que no pueden ser observados con una compilacion estatica.

### Trabajo Futuro
- **Variables, Expresiones, y Macros:** Adiccionar la gramatica con variables `let`, aritmetica de enteros (`wait(offset + 2)`), y macros o funciones reusables (`fn door_skip() { ... }`).
- **Configuracion externa (`tas.toml`):** Utilizar `serde` y `toml` para que Game IDs, ROM hashes, la dificultad o mapa, y el backend objetivo se definan en un manifest file.
- **Lua / Quake `.cfg` Backends:** Añadir generadores de codigo para scripts en LUA (para TASes con RNG) y Quake `.cfg` scripts ( TASQuake/JoeQuake).
- **Debugging:** Emitir las lineas del codigo fuente como comentarios dentro de logs de texto (`Input Log.txt` and `.fm2`) para ver desyncs y otros posibles errores de ejecucion.

---

## 6. Miembros del equipo y contribuciones

Daniel Angel Mendoza Rojas.

---

## 7. Referencias

### Formatos
- TASVideos. *BizHawk BK2 Movie Format*. https://tasvideos.org/Bizhawk/BK2Format
- TASVideos. *Dolphin DTM Movie Format*. https://tasvideos.org/EmulatorResources/Dolphin/DTM
- FCEUX Documentation. *FM2 Movie File Format*. https://fceux.com/web/FM2.html
- TASVideos. *Mupen64 M64 Movie Format*. https://tasvideos.org/EmulatorResources/Mupen/M64
- Doom Wiki. *Demo (`.lmp`) Technical Specification*. https://doomwiki.org/wiki/Demo
- Gallet, C. *libTAS Documentation*. https://clementgallet.github.io/libTAS/

### Librerias Usadas
- `pest` & `pest_derive` (v2.7): https://docs.rs/pest
- `bitflags` (v2.5): https://docs.rs/bitflags
- `byteorder` (v1.5): https://docs.rs/byteorder
- `clap` (v4.5): https://docs.rs/clap
- `anyhow` (v1.0): https://docs.rs/anyhow
- `zip` (v2.2): https://docs.rs/zip
- `tar` (v0.4) & `flate2` (v1.0): https://docs.rs/tar, https://docs.rs/flate2

- Gemini por los archivos .tas de ejemplo.
