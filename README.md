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

## Como usar

Utiliza la consola para pasar el formato .tas al formato deseado:

```bash
cargo run -- examples/example_run.tas --target bk2 --output run.bk2
cargo run -- examples/example_run.tas --target dtm --output run.dtm
cargo run -- examples/example_run.tas --target lmp --output run.lmp
```

### Demo y Debugging

Utiliza el parametro `--dump-phases` para ver el parse tree generado por Pest, el AST, tabla de representación intermedia, y preview de salida.

```bash
cargo run -- examples/example_run.tas --target lmp --output run.lmp --dump-phases
```

Añade `--full-ir` junto con `--dump-phases` to print every frame para imprimir cada fotograma en la tabla de representación intermedia.

### Demostración de Errores

**Error Semantico (SOCD hardware constraint violation):**
```bash
cargo run -- examples/error_socd.tas --target bk2 --output bad.bk2
```

**Error de Sintaxis (fotogramas negativos):**
```bash
cargo run -- examples/error_syntax.tas --target bk2 --output bad.bk2
```

## Testeo

```bash
cargo test
```

## Sintaxis del Lenguaje 

```rust
// Mantener botones presionados por N fotogramas
hold(START, 2);
hold(RIGHT, A, 10);

// Neutro por N fotogramas
wait(15);

// Compile-time nested loop unrolling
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
