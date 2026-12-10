//! Testeo de Frontend, Middle-End, Visualizer, y 6 Backends,
//! ademas de los ejemplos en `examples/`.

use flate2::read::GzDecoder;
use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;
use tar::Archive;
use tas_compiler::backends::create_backend;
use tas_compiler::cli::TargetFormat;
use tas_compiler::ir::Buttons;
use tas_compiler::middle_end::unroll;
use tas_compiler::parser::{parse_script, parse_script_with_tree};
use tas_compiler::visualizer::format_ir_table;
use zip::ZipArchive;

fn temp_output(name: &str) -> PathBuf {
    env::temp_dir().join(format!("tas_compiler_test_{name}"))
}

fn read_example(filename: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(filename);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read example {}: {e}", path.display()))
}

// ============================================================================
// CORE FRONTEND, MIDDLE-END & VISUALIZER TESTS
// ============================================================================

#[test]
fn test_nested_repeat_unrolling() {
    let src = r#"
        repeat(2) {
            hold(START, 1);
            repeat(3) {
                hold(RIGHT, A, 2);
            }
        }
    "#;
    let ast = parse_script(src).expect("valid script should parse");
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).expect("valid AST should unroll");

    // 2 * (1 + 3 * 2) = 14 frames
    assert_eq!(timeline.len(), 14);
    assert_eq!(timeline[0].buttons, Buttons::START);
    assert_eq!(timeline[1].buttons, Buttons::RIGHT | Buttons::A);
    assert_eq!(timeline[7].buttons, Buttons::START);
}

#[test]
fn test_parse_tree_and_ir_visualizer() {
    let parsed = parse_script_with_tree("hold(A, 2); wait(1);").expect("should parse");
    assert!(parsed.parse_tree.contains("hold_stmt"));
    assert!(parsed.parse_tree.contains("wait_stmt"));

    let mut timeline = Vec::new();
    unroll(&parsed.ast, &mut timeline).expect("should unroll");
    let table = format_ir_table(&timeline, true);
    assert!(table.contains("Frame"));
    assert!(table.contains("NONE"));
}

// ============================================================================
// VALID EXAMPLE SCRIPTS
// ============================================================================

#[test]
fn test_example_run_script_frame_count() {
    let src = read_example("example_run.tas");
    let ast = parse_script(&src).expect("example_run.tas should parse");
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).expect("example_run.tas should unroll");

    // 2 + 15 + 3*(10 + 5) + 20 + 35 + 4 + 2 + 5 = 128 frames
    assert_eq!(timeline.len(), 128);
}

#[test]
fn test_example_nes_platformer() {
    let src = read_example("nes_platformer.tas");
    let ast = parse_script(&src).expect("nes_platformer.tas should parse");
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).expect("nes_platformer.tas should unroll");

    // 30 + 2 + 20 + 15 + 4*(12 + 8) + 2*(3*(4 + 2) + 5) = 193 frames
    assert_eq!(timeline.len(), 193);
    assert_eq!(timeline[30].buttons, Buttons::START);
    assert_eq!(
        timeline[67].buttons,
        Buttons::RIGHT | Buttons::B | Buttons::A
    );
}

#[test]
fn test_example_console_3d_analog() {
    let src = read_example("console_3d_analog.tas");
    let ast = parse_script(&src).expect("console_3d_analog.tas should parse");
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).expect("console_3d_analog.tas should unroll");

    // 3 + 10 + 5*(6 + 6) + 20 + 4 + 5 + 15 = 117 frames
    assert_eq!(timeline.len(), 117);
    assert_eq!(timeline[13].main_stick, (-128, 0));
    assert_eq!(timeline[19].main_stick, (127, 0));
    assert_eq!(timeline[73].main_stick, (90, 90));
    assert_eq!(timeline[93].buttons, Buttons::Z | Buttons::A);
    assert_eq!(timeline[97].buttons, Buttons::L | Buttons::R);
    assert_eq!(timeline[116].main_stick, (0, -128));
}

#[test]
fn test_example_doom_e1m1() {
    let src = read_example("doom_e1m1.tas");
    let ast = parse_script(&src).expect("doom_e1m1.tas should parse");
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).expect("doom_e1m1.tas should unroll");

    // 25 + 4 + 35 + 2 + 8 + 3*(4 + 6) + 3 + 40 + 2 = 149 tics
    assert_eq!(timeline.len(), 149);
    assert_eq!(timeline[0].main_stick, (-127, 127)); // sr50(LEFT)
    assert_eq!(timeline[25].c_stick, (16, 0)); // turn(16)
    assert_eq!(timeline[29].main_stick, (127, 127)); // sr50(RIGHT)
    assert_eq!(timeline[64].buttons, Buttons::B); // USE -> B
    assert_eq!(timeline[74].buttons, Buttons::A); // FIRE -> A
    assert_eq!(timeline[104].c_stick, (-48, 0)); // turn(-48)
}

#[test]
fn test_example_edge_cases() {
    let src = read_example("edge_cases.tas");
    let ast = parse_script(&src).expect("edge_cases.tas should parse");
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).expect("edge_cases.tas should unroll");

    // 5 + 5 + 0 + 0 + 3 + 3 = 16 frames
    assert_eq!(timeline.len(), 16);
    assert_eq!(
        timeline[0].buttons,
        Buttons::UP | Buttons::RIGHT | Buttons::A | Buttons::B
    );
    assert_eq!(
        timeline[5].buttons,
        Buttons::DOWN | Buttons::LEFT | Buttons::X | Buttons::Y
    );
    assert_eq!(timeline[10].main_stick, (-128, 127));
    assert_eq!(timeline[13].main_stick, (127, -128));
}

// ============================================================================
// ERROR EXAMPLE SCRIPTS (SEMANTIC, BOUNDS & SYNTAX)
// ============================================================================

#[test]
fn test_error_socd_left_right() {
    let src = read_example("error_socd.tas");
    let ast = parse_script(&src).expect("syntax is valid");
    let mut timeline = Vec::new();
    let err = unroll(&ast, &mut timeline).expect_err("SOCD LEFT+RIGHT must be rejected");
    assert!(err.to_string().contains("LEFT + RIGHT"));
}

#[test]
fn test_error_socd_vertical() {
    let src = read_example("error_socd_vertical.tas");
    let ast = parse_script(&src).expect("syntax is valid");
    let mut timeline = Vec::new();
    let err = unroll(&ast, &mut timeline).expect_err("SOCD UP+DOWN must be rejected");
    assert!(err.to_string().contains("UP + DOWN"));
}

#[test]
fn test_error_socd_nested() {
    let src = read_example("error_socd_nested.tas");
    let ast = parse_script(&src).expect("syntax is valid");
    let mut timeline = Vec::new();
    let err = unroll(&ast, &mut timeline).expect_err("nested SOCD violation must be rejected");
    assert!(err.to_string().contains("LEFT + RIGHT"));
}

#[test]
fn test_error_stick_bounds() {
    let src = read_example("error_stick_bounds.tas");
    let err = parse_script(&src).expect_err("stick coordinate 200 exceeds i8 range");
    assert!(err.to_string().contains("too large"));
}

#[test]
fn test_error_turn_bounds() {
    let src = read_example("error_turn_bounds.tas");
    let err = parse_script(&src).expect_err("turn delta -150 is below i8 range");
    assert!(err.to_string().contains("too small"));
}

#[test]
fn test_error_syntax_negative_frame_count() {
    let src = read_example("error_syntax.tas");
    assert!(
        parse_script(&src).is_err(),
        "negative frame count must fail parsing"
    );
}

#[test]
fn test_error_unknown_button() {
    let src = read_example("error_unknown_button.tas");
    assert!(
        parse_script(&src).is_err(),
        "unknown button identifier must fail parsing"
    );
}

#[test]
fn test_error_sr50_direction() {
    let src = read_example("error_sr50_direction.tas");
    assert!(
        parse_script(&src).is_err(),
        "invalid sr50 direction must fail parsing"
    );
}

#[test]
fn test_error_unclosed_block() {
    let src = read_example("error_unclosed_block.tas");
    assert!(
        parse_script(&src).is_err(),
        "unclosed repeat block must fail parsing"
    );
}

// ============================================================================
// MULTI-TARGET BACKEND STRUCTURAL & BINARY VERIFICATION TESTS
// ============================================================================

#[test]
fn test_bk2_archive_structure() {
    let ast = parse_script("hold(RIGHT, A, 4); wait(2);").unwrap();
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).unwrap();

    let path = temp_output("out.bk2");
    create_backend(TargetFormat::Bk2)
        .export(&timeline, &path)
        .unwrap();

    let file = File::open(&path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();

    let mut header = String::new();
    archive
        .by_name("Header.txt")
        .unwrap()
        .read_to_string(&mut header)
        .unwrap();
    assert!(header.contains("Frames 6"));

    let mut input_log = String::new();
    archive
        .by_name("Input Log.txt")
        .unwrap()
        .read_to_string(&mut input_log)
        .unwrap();
    assert!(input_log.contains("LogKey:#Reset|Power|"));
    assert!(input_log.contains("|..|...R...A|"));

    let _ = fs::remove_file(&path);
}

#[test]
fn test_dtm_binary_header_and_payload() {
    let ast = parse_script("stick(0, 0, 2); hold(A, 1);").unwrap();
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).unwrap();

    let path = temp_output("out.dtm");
    create_backend(TargetFormat::Dtm)
        .export(&timeline, &path)
        .unwrap();

    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes.len(), 256 + 3 * 8);
    assert_eq!(&bytes[0..4], b"DTM\x1A");
    assert_eq!(&bytes[4..10], b"GALE01");

    // Frame 0: controller-connected bit set (1 << 6) and neutral sticks = 128
    assert_eq!(bytes[256 + 1] & (1 << 6), 1 << 6);
    assert_eq!(bytes[256 + 4], 128);
    assert_eq!(bytes[256 + 5], 128);

    // Frame 2: Button A is bit 1 of byte 0
    assert_eq!(bytes[256 + 16] & (1 << 1), 1 << 1);

    let _ = fs::remove_file(&path);
}

#[test]
fn test_fm2_plain_text_log() {
    let ast = parse_script("hold(RIGHT, A, 2);").unwrap();
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).unwrap();

    let path = temp_output("out.fm2");
    create_backend(TargetFormat::Fm2)
        .export(&timeline, &path)
        .unwrap();

    let content = fs::read_to_string(&path).unwrap();
    assert!(content.starts_with("version 3"));
    assert_eq!(content.matches("|0|R......A|||").count(), 2);

    let _ = fs::remove_file(&path);
}

#[test]
fn test_m64_binary_header_and_payload() {
    let ast = parse_script("hold(Z, A, 2); stick(-64, 64, 1);").unwrap();
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).unwrap();

    let path = temp_output("out.m64");
    create_backend(TargetFormat::M64)
        .export(&timeline, &path)
        .unwrap();

    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes.len(), 1024 + 3 * 4);
    assert_eq!(&bytes[0..4], b"M64\x1A");
    // Frame 2 stick x = -64 (i8), y = 64 (i8)
    assert_eq!(bytes[1024 + 8 + 2] as i8, -64);
    assert_eq!(bytes[1024 + 8 + 3] as i8, 64);

    let _ = fs::remove_file(&path);
}

#[test]
fn test_doom_lmp_lowering_and_eof() {
    let ast = parse_script("sr50(RIGHT, 2); turn(-32, 1); hold(FIRE, USE, 1);").unwrap();
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).unwrap();

    let path = temp_output("out.lmp");
    create_backend(TargetFormat::Lmp)
        .export(&timeline, &path)
        .unwrap();

    let bytes = fs::read(&path).unwrap();
    // 13-byte header + 4 tics * 4 bytes + 1 EOF byte (0x80) = 30 bytes
    assert_eq!(bytes.len(), 30);
    assert_eq!(bytes[0], 109); // Doom v1.9
    // Tic 0: sr50 RIGHT => forward=50, side=50, turn=0, btns=0
    assert_eq!(bytes[13] as i8, 50);
    assert_eq!(bytes[14] as i8, 50);
    // Tic 2: turn -32
    assert_eq!(bytes[13 + 8 + 2] as i8, -32);
    // Tic 3: FIRE (bit 0) | USE (bit 1) = 0b11 = 3
    assert_eq!(bytes[13 + 12 + 3], 0b11);
    // EOF marker
    assert_eq!(*bytes.last().unwrap(), 0x80);

    let _ = fs::remove_file(&path);
}

#[test]
fn test_ltm_tar_gz_archive() {
    let ast = parse_script("hold(A, 3);").unwrap();
    let mut timeline = Vec::new();
    unroll(&ast, &mut timeline).unwrap();

    let path = temp_output("out.ltm");
    create_backend(TargetFormat::Ltm)
        .export(&timeline, &path)
        .unwrap();

    let file = File::open(&path).unwrap();
    let gz = GzDecoder::new(file);
    let mut archive = Archive::new(gz);

    let mut names = Vec::new();
    for entry in archive.entries().unwrap() {
        let entry = entry.unwrap();
        names.push(entry.path().unwrap().to_string_lossy().to_string());
    }
    assert!(names.contains(&"inputs".to_string()));
    assert!(names.contains(&"config.ini".to_string()));

    let _ = fs::remove_file(&path);
}
