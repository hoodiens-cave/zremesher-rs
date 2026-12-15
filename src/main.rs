//! zremesher CLI — zremesh.exe의 Rust 재현.
//!
//! 사용법:
//! ```text
//! zremesher [옵션]
//!   -version              엔진 버전 출력
//!   -dll <경로>           xremeshlib2.dll 경로 (기본: ZBrush 2024 설치 위치)
//!   -settings <경로>      설정 파일 경로 (기본: XRemData/Temp/xremeshsettings.txt)
//!   -set key=value        설정 추가 (반복 가능)
//!   -run                  리토폴로지 실행
//! ```

use std::process::ExitCode;

use zremesher::settings::{keys, Settings, ENGINE_VERSION};
use zremesher::{Engine, ResultCode};

fn print_usage() {
    println!("zremesher — ZBrush ZRemesher (EXOSIDE Quad-Remesher v3.1) Rust port");
    println!();
    println!("사용법:");
    println!("  zremesher -version            엔진 버전 출력");
    println!("  zremesher -run [옵션]         리토폴로지 실행");
    println!();
    println!("옵션:");
    println!("  -dll <경로>        xremeshlib2.dll 경로");
    println!("  -settings <경로>   설정 파일 경로");
    println!("  -set key=value     설정 키/값 (반복 가능)");
    println!();
    println!("주요 설정 키:");
    println!("  {}   입력 메시", keys::FILE_IN);
    println!("  {}   출력 메시", keys::FILE_OUT);
    println!("  {}  목표 퀴 수", keys::TARGET_QUAD_COUNT);
    println!("  {}     목표 변 길이", keys::TARGET_EDGE_LENGTH);
    println!("  {}        경계 고정", keys::FREEZE_BORDERS);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // 스위치 처리
    let mut do_run = false;
    let mut dll: Option<String> = None;
    let mut settings_path: Option<String> = None;
    let mut extra_settings: Vec<(String, String)> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-version" | "-zversion" => {
                println!("{}", ENGINE_VERSION);
                return ExitCode::from(0);
            }
            "-run" => do_run = true,
            "-dll" => {
                i += 1;
                if i < args.len() {
                    dll = Some(args[i].clone());
                }
            }
            "-settings" => {
                i += 1;
                if i < args.len() {
                    settings_path = Some(args[i].clone());
                }
            }
            "-set" => {
                i += 1;
                if i < args.len() {
                    if let Some((k, v)) = args[i].split_once('=') {
                        extra_settings.push((k.to_string(), v.to_string()));
                    } else {
                        eprintln!("-set 형식 오류: key=value 필요 (받음: {})", args[i]);
                        return ExitCode::from(1);
                    }
                }
            }
            "-qsrs" | "-qsac" | "-testQRLibAPI" | "-testQRLibSLAPI" | "-prev" | "-Cache" => {
                // 엔진 내부 스위치 — CLI에서는 무시 (직접 엔진 호출 시 전달 가능).
            }
            other => {
                eprintln!("알 수 없는 인수: {other}");
                print_usage();
                return ExitCode::from(1);
            }
        }
        i += 1;
    }

    if !do_run {
        print_usage();
        return ExitCode::from(0);
    }

    // 엔진 로드
    let engine = match &dll {
        Some(p) => Engine::open_at(std::path::Path::new(p)),
        None => Engine::open_default(),
    };
    let engine = match engine {
        Ok(e) => e,
        Err(e) => {
            eprintln!("엔진 로드 실패: {e}");
            eprintln!(
                "경로: {}",
                dll.as_deref().unwrap_or("<기본 후보>")
            );
            return ExitCode::from(2);
        }
    };

    // 설정 구성
    let mut settings = match &settings_path {
        Some(p) => Settings::read_from(std::path::Path::new(p))
            .unwrap_or_else(|_| Settings::new()),
        None => Settings::load_default(),
    };
    for (k, v) in extra_settings {
        settings.set(k, v);
    }

    if settings.file_in().is_none() {
        eprintln!("경고: {} 키가 설정에 없습니다.", keys::FILE_IN);
    }

    // 실행
    let code = engine
        .remesh_with_settings(&settings, settings_path.as_deref().map(std::path::Path::new))
        .unwrap_or(ResultCode::BadInput);

    println!("결과: {} (0x{:x})", code.message(), code.raw());
    if code.is_ok() {
        ExitCode::from(0)
    } else {
        ExitCode::from(1)
    }
}