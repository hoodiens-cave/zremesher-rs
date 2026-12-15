//! 설정 파서 테스트.

use zremesher::settings::{keys, Settings};

#[test]
fn parse_basic_key_value() {
    let text = "\
# 주석 라인
FileIn=input.exomesh
FileOut=output.exomesh
TargetQuadCount=50000
FreezeBorders=1
";
    let s = Settings::parse(text);
    assert_eq!(s.file_in(), Some("input.exomesh"));
    assert_eq!(s.file_out(), Some("output.exomesh"));
    assert_eq!(s.get_i32(keys::TARGET_QUAD_COUNT), Some(50000));
    assert_eq!(s.get_bool(keys::FREEZE_BORDERS), Some(true));
}

#[test]
fn parse_trims_whitespace() {
    let s = Settings::parse("  TargetEdgeLength = 0.25  \n");
    assert_eq!(s.get_f32(keys::TARGET_EDGE_LENGTH), Some(0.25));
}

#[test]
fn parse_ignores_comments_and_blank() {
    let s = Settings::parse("\n\n# comment\n   # indented comment\nKey=Value\n");
    assert_eq!(s.values.len(), 1);
    assert_eq!(s.get("Key"), Some("Value"));
}

#[test]
fn parse_ignores_malformed() {
    let s = Settings::parse("no_equals_line\n=onlyvalue\nkey=\n");
    // "key=" → 빈 값은 허용 (키만 유지), "=" 없음은 무시
    assert_eq!(s.get("key"), Some(""));
    assert_eq!(s.values.len(), 1);
}

#[test]
fn parse_empty_value_allowed() {
    let s = Settings::parse("ProgressFile=\n");
    assert_eq!(s.get(keys::PROGRESS_FILE), Some(""));
}

#[test]
fn roundtrip_text() {
    let mut s = Settings::new();
    s.set(keys::FILE_IN, "a.exomesh");
    s.set(keys::FILE_OUT, "b.exomesh");
    s.set(keys::TARGET_QUAD_COUNT, "1234");
    let text = zremesher::engine::settings_to_text(&s);
    let s2 = Settings::parse(&text);
    assert_eq!(s2.file_in(), Some("a.exomesh"));
    assert_eq!(s2.file_out(), Some("b.exomesh"));
    assert_eq!(s2.get_i32(keys::TARGET_QUAD_COUNT), Some(1234));
}

#[test]
fn engine_version_string() {
    assert_eq!(zremesher::settings::ENGINE_VERSION, "ZRemesher version = 3.1");
}