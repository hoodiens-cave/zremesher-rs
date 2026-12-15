//! 안전한 엔진 래퍼 — 검증된 CLI 경로 우선.
//!
//! ZBrush가 엔진을 사용하는 방식과 동일하게:
//! 1. 설정을 `XRemData/Temp/xremeshsettings.txt`(key=value)에 기록
//! 2. `XRemesher::DoRetopoFromCmdLine(cmdline, 0, null)` 호출
//!    (argc=0 → 엔진이 와이드 커맨드라인/기본 설정 파일 사용 —
//!     `dll__WinMainW` 0x1801451D0과 동일한 경로)
//!
//! QRLib_* C API는 설정 파일에서 직접 호출하는 보조 경로로 제공한다.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result, ResultCode};
use crate::settings::Settings;
use crate::sys::{XRemesherLib, Wchar};

/// 로드된 ZRemesher 엔진.
pub struct Engine {
    lib: XRemesherLib,
    dll_path: PathBuf,
}

impl Engine {
    /// 지정 경로의 DLL을 로드.
    pub fn open_at(dll_path: &Path) -> Result<Self> {
        // SAFETY: 호출자가 경로를 검증한 뒤 로드.
        let lib = unsafe { XRemesherLib::open(dll_path) }?;
        Ok(Self {
            lib,
            dll_path: dll_path.to_path_buf(),
        })
    }

    /// 기본 후보 경로부터 로드 (ZBrush 2024 설치 위치 등).
    pub fn open_default() -> Result<Self> {
        let mut last_err = None;
        for cand in crate::sys::default_dll_candidates() {
            if !cand.exists() {
                continue;
            }
            match Self::open_at(&cand) {
                Ok(e) => return Ok(e),
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or_else(|| {
            Error::new(ResultCode::Other(-4)) // 후보 없음
        }))
    }

    pub fn dll_path(&self) -> &Path {
        &self.dll_path
    }

    // ------------------------------------------------------------------
    // 라이프사이클 (QRLib)
    // ------------------------------------------------------------------

    /// 엔진 시작. `host_app`은 호스트 프로그램 이름(예: "ZBrush", null=기본).
    pub fn start(&self, host_app: Option<&str>) -> bool {
        let c = match host_app {
            Some(s) => std::ffi::CString::new(s).ok(),
            None => None,
        };
        let ptr = match &c {
            Some(cs) => cs.as_ptr(),
            None => std::ptr::null(),
        };
        // SAFETY: 엔진은 스레드 안전(임계 영역 사용).
        let r = unsafe { (self.lib.qrlib_start)(ptr as *const std::ffi::c_char) };
        r == 1
    }

    /// 엔진 종료.
    pub fn end(&self) -> bool {
        // SAFETY: start와 쌍.
        let r = unsafe { (self.lib.qrlib_end)() };
        r == 1
    }

    /// 시작 여부.
    pub fn is_started(&self) -> bool {
        // SAFETY: 조회.
        let r = unsafe { (self.lib.qrlib_is_started)() };
        r == 1
    }

    // ------------------------------------------------------------------
    // CLI 경로 (검증됨 — zremesh.exe와 동일)
    // ------------------------------------------------------------------

    /// 와이드 커맨드라인으로 리토폴로지 실행.
    ///
    /// `cmdline`이 빈 문자열이면 엔진은 기본 설정 파일
    /// `XRemData/Temp/xremeshsettings.txt`를 사용한다.
    ///
    /// 주의: `cmdline`에 `-version`/`-zversion` 스위치가 있으면 엔진이
    /// 버전을 출력한 뒤 `exit(0)`으로 프로세스 전체를 종료시킨다
    /// (`extractCmdLineInfo` 0x180145FC0). 일반적인 리메시 실행은
    /// 반환 코드를 정상적으로 돌려준다.
    pub fn retopo_from_cmdline(&self, cmdline: &str) -> ResultCode {
        let wide = XRemesherLib::to_wide(cmdline);
        // SAFETY: wide는 호출 동안 유효, outbuf는 null 허용 (dll__WinMainW 동일 패턴).
        let r = unsafe {
            (self.lib.do_retopo_from_cmd_line)(wide.as_ptr(), 0, std::ptr::null_mut())
        };
        ResultCode::from_i32(r)
    }

    /// 설정을 기본 경로에 기록하고 CLI 경로로 실행.
    ///
    /// ZBrush 통합 방식 재현: 설정 파일 생성 → 엔진 호출.
    /// `settings_path`를 지정하면 그 경로에 쓰고, 엔진이 찾을 수 있도록
    /// 기본 경로(`XRemData/Temp/xremeshsettings.txt`, CWD 기준)에도 사본을
    /// 기록한다.
    pub fn remesh_with_settings(
        &self,
        settings: &Settings,
        settings_path: Option<&Path>,
    ) -> Result<ResultCode> {
        let text = settings_to_text(settings);
        let primary = settings_path
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from(crate::settings::DEFAULT_SETTINGS_PATH));
        if let Some(parent) = primary.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        std::fs::write(&primary, text.as_bytes())
            .map_err(|_| Error::new(ResultCode::BadInput))?;

        // 엔진 기본 경로에도 사본 (CWD 기준 XRemData/Temp).
        let default_path = PathBuf::from(crate::settings::DEFAULT_SETTINGS_PATH);
        if Some(default_path.as_path()) != Some(primary.as_path()) {
            if let Some(parent) = default_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&default_path, text.as_bytes());
        }

        // SAFETY: 내부적으로 retopo_from_cmdline 호출.
        Ok(self.retopo_from_cmdline(""))
    }

    /// 설정 파일에서 직접 호출 (QRLib_callQRLibAPI_fromSettingsFile 경로).
    ///
    /// 주의: 이 경로는 mesh 인스턴스 할당 규약이 완전히 확인되지 않아
    /// 실험적 단계다 (PORTING.md 참고). `mesh`는 호출자가 준비한
    /// 0x818바이트 XRemesher 인스턴스(또는 null — 내부 처리 여부 미확인).
    pub fn call_api_from_settings_text(
        &self,
        settings_text: &str,
        mesh: *mut std::ffi::c_void,
    ) -> ResultCode {
        let c = std::ffi::CString::new(settings_text.to_string()).ok();
        let ptr = match &c {
            Some(cs) => cs.as_ptr(),
            None => std::ptr::null(),
        };
        // SAFETY: c가 호출 동안 유효, ptr는 null 허용.
        let r = unsafe { (self.lib.qrlib_call_api_from_settings)(ptr, 0, mesh) };
        ResultCode::from_i32(r as i32)
    }
}

/// Settings → key=value 텍스트.
pub fn settings_to_text(settings: &Settings) -> String {
    let mut out = String::new();
    out.push_str("# zremesher-rs generated settings\n");
    for (k, v) in &settings.values {
        out.push_str(k);
        out.push('=');
        out.push_str(v);
        out.push('\n');
    }
    out
}

#[allow(dead_code)]
fn _wide_marker(_: *const Wchar) {}