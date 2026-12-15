//! 실제 xremeshlib2.dll과의 FFI 스모크 테스트.
//! DLL이 없으면 자동 skip (ZBrush 미설치 환경 대비).
//!
//! 엔진 전역 상태(임계 영역으로 보호되는 싱글턴)를 사용하므로
//! 테스트는 하나의 순차 함수로 합쳐 경쟁 상태를 피한다.

use zremesher::Engine;

fn dll_available() -> bool {
    zremesher::sys::default_dll_candidates()
        .iter()
        .any(|p| p.exists())
}

#[test]
fn engine_load_lifecycle() {
    if !dll_available() {
        eprintln!("skip: xremeshlib2.dll not found");
        return;
    }

    // 1) DLL 로드 (의존체 ChSolver.dll 검색 포함)
    let engine = Engine::open_default().expect("open engine");
    assert!(engine.dll_path().exists());

    // 2) 라이프사이클: 시작 → 확인 → 재시작(거부) → 종료
    let started = engine.start(Some("zremesher-rs-test"));
    assert!(started, "QRLib_start should return 1");
    assert!(engine.is_started());

    let started2 = engine.start(None);
    assert!(!started2, "second QRLib_start should return 0");

    let ended = engine.end();
    assert!(ended, "QRLib_end should return 1");
    assert!(!engine.is_started());

    // 참고: 엔진의 -version/-zversion 스위치는 extractCmdLineInfo
    // (0x180145FC0, exit(0) 호출 2곳)에서 프로세스 전체를 종료시킨다.
    // 따라서 프로세스 내 테스트에서 반환 코드를 관측할 수 없고,
    // 일반 리메시 경로(DoRetopoFromCmdLine)는 정상 반환한다.
}