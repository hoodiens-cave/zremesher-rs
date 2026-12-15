//! # zremesher-rs
//!
//! ZBrush 2024의 ZRemesher 엔진(EXOSIDE Quad-Remesher v3.1, `xremeshlib2.dll`)을
//! REA/Ghidra로 분해하고 Rust로 포팅한 크레이트.
//!
//! ## 현재 포팅 상태 (Phase 1)
//!
//! | 모듈 | 상태 | 근거 |
//! |------|------|------|
//! | [`error`] | 포팅 완료 | 반환 코드 규약 (0/0x65/0x6a/0x12e/0x130/0x131/0x132) |
//! | [`settings`] | 포팅 완료 | key=value 파서 + 엔진 키 테이블 (~70키) |
//! | [`exomesh`] | 포팅 완료 | EXM0 포맷 리더/라이터 (헤더+그룹, 손실 보존) |
//! | [`mesh`] | 포팅 완료 | TopoMesh 데이터 구조 |
//! | [`sys`] | FFI 바인딩 | libloading 기반 동적 로딩 (90개 export 중 핵심) |
//! | [`engine`] | safe wrapper | 검증된 CLI 경로 (DoRetopoFromCmdLine) |
//! | 리메싱 코어 | 미포팅 (FFI 위임) | 18,279개 함수 — Phase 2 대상 |
//!
//! 상세 포팅 매핑은 저장소의 `PORTING.md` 참고.
//!
//! ## 사용
//!
//! ```no_run
//! use zremesher::{Engine, Settings, settings::keys};
//!
//! let engine = Engine::open_default().expect("xremeshlib2.dll not found");
//! let mut s = Settings::new();
//! s.set(keys::FILE_IN, "input.exomesh");
//! s.set(keys::FILE_OUT, "output.exomesh");
//! s.set(keys::TARGET_QUAD_COUNT, "50000");
//! let code = engine.remesh_with_settings(&s, None).unwrap();
//! assert!(code.is_ok());
//! ```

pub mod error;
pub mod engine;
pub mod exomesh;
pub mod mesh;
pub mod settings;
pub mod sys;

pub use engine::Engine;
pub use error::{Error, Result, ResultCode};
pub use exomesh::{ExoMeshFile, Group, Header, EXOMESH_MAGIC};
pub use mesh::{Point, RgbColor, TopoMesh, Triangle, Uv};
pub use settings::Settings;

/// 크레이트 버전.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 엔진 버전 문자열 (원본: "ZRemesher version = 3.1").
pub const ENGINE_VERSION: &str = crate::settings::ENGINE_VERSION;