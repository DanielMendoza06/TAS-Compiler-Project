# TAS Compiler (`tas-compiler`)

Un compilador DSL multi-target escrito en Rust, compila scripts en formato .tas a formatos para emuladores y algunos motors de PC 


## Formatos Compatibles

.bk2 (BizHawk), .dtm (Dolphin), fm2 (NES), m64 (Nintendo 64), lmp (DOOM), ltm (libTAS)


## Prerequisitos

- [Rust toolchain](https://www.rust-lang.org/tools/install) (`rustc` y `cargo`, edition 2021 o mejor)

## Build

```bash
cargo build --release
```

## Testeo

(22 tests de parsing, visualization, errores y ejemplos validos, y los backends):

```bash
cargo test
```

## Como usar

Utiliza la consola para pasar el formato .tas al formato deseado:

```bash
cargo run -- examples/example_run.tas --target bk2 --output run.bk2
cargo run -- examples/example_run.tas --target dtm --output run.dtm
cargo run -- examples/example_run.tas --target lmp --output run.lmp
cargo run -- examples/nes_platformer.tas --target fm2 --output nes.fm2 --dump-phases
cargo run -- examples/console_3d_analog.tas --target dtm --output gc.dtm --dump-phases
cargo run -- examples/console_3d_analog.tas --target m64 --output n64.m64
cargo run -- examples/doom_e1m1.tas --target lmp --output e1m1.lmp --dump-phases
cargo run -- examples/edge_cases.tas --target ltm --output edge.ltm --dump-phases
```

### Demo y Debugging

Utiliza el parametro `--dump-phases` para ver el parse tree generado por Pest, el AST, tabla de representación intermedia, y preview de salida.

```bash
cargo run -- examples/example_run.tas --target lmp --output run.lmp --dump-phases
```

Añade `--full-ir` junto con `--dump-phases` para imprimir cada fotograma en la tabla de representación intermedia.

### Demostración de Errores

**Error Semantico**
```bash
cargo run -- examples/error_socd.tas --target bk2 --output bad.bk2
cargo run -- examples/error_socd_vertical.tas --target bk2 --output err.bk2
cargo run -- examples/error_socd_nested.tas --target bk2 --output err.bk2
```
**Error Hardware**
```bash
cargo run -- examples/error_stick_bounds.tas --target dtm --output err.dtm
cargo run -- examples/error_turn_bounds.tas --target lmp --output err.lmp
```

**Error de Sintaxis**
```bash
cargo run -- examples/error_syntax.tas --target bk2 --output err.bk2
cargo run -- examples/error_unknown_button.tas --target fm2 --output err.fm2
cargo run -- examples/error_sr50_direction.tas --target lmp --output err.lmp
cargo run -- examples/error_unclosed_block.tas --target bk2 --output err.bk2
```


## Sintaxis del Lenguaje 

```rust
// Mantener botones presionados por N fotogramas
hold(START, 2);
hold(RIGHT, A, 10);

// Neutro por N fotogramas
wait(15);

// loops
repeat(3) {
    hold(RIGHT, A, 10);
    hold(RIGHT, 5);
}

// Vector del Stick Analogico (x, y in -128..127) por N fotogramas
stick(127, 0, 20);

// Detalles para Doom
sr50(RIGHT, 35);
turn(-32, 4);
hold(USE, 2);
hold(FIRE, 5);
```

## Referencias

- Pest PEG Parser Generator: https://pest.rs
- TASVideos Format Specifications (`.bk2`, `.dtm`, `.m64`): https://tasvideos.org
- FCEUX `.fm2` Specification: https://fceux.com/web/FM2.html
- Doom Wiki `.lmp` Demo Format: https://doomwiki.org/wiki/Demo
- libTAS Documentation: https://clementgallet.github.io/libTAS/
