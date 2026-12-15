//! FFI 바인딩 — xremeshlib2.dll (libloading 기반 동적 로딩).
//!
//! 근거: `exports_xremeshlib2.txt` (90개 export) 및 각 함수의 분해 코드.
//! .lib이 없으므로 `#[link]` 정적 바인딩 대신 런타임 `LoadLibrary`+`GetProcAddress`를
//! 사용한다 (libloading).
//!
//! 시그니처는 분해 코드에서 역설계한 것이다. 확신도가 낮은 항목은
//! 문서화한 대로 best-effort이며, 검증된 경로는 CLI 경로
//! (`XRemesher::DoRetopoFromCmdLine`)다.

use std::ffi::{c_char, c_void, CString, OsStr};
use std::os::windows::ffi::OsStrExt;

use libloading::Library;

use crate::error::{Error, Result, ResultCode};

/// Windows wchar_t (UTF-16).
pub type Wchar = u16;

// DLL 의존체 검색 경로 제어 (Win32).
//
// `LoadLibraryExW`의 기본 검색에는 로드 대상 DLL 자체의 디렉토리가
// 포함되지 않는다. xremeshlib2.dll의 의존체(ChSolver.dll)가 같은 폴더에
// 있으므로 로드 직전에 해당 디렉토리를 검색 경로에 추가하고, 로드 성공
// 후 기본 검색으로 되돌린다 (의존체는 이미 바인딩되어 참조 카운트로 유지됨).
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetDllDirectoryW(lpPathName: *const u16) -> i32;
}

/// 로드된 xremeshlib2.dll 핸들 + 해석된 심볼.
pub struct XRemesherLib {
    // 라이브러리 수명 유지 (심볼 포인터보다 오래 살아야 함).
    _lib: Library,
    pub do_retopo_from_cmd_line:
        unsafe extern "system" fn(*const Wchar, i32, *mut *mut c_char) -> i32,
    pub dll_win_main_w: unsafe extern "system" fn(*mut c_void, *mut c_void, *const Wchar) -> i32,
    pub qrlib_start: unsafe extern "system" fn(*const c_char) -> i64,
    pub qrlib_end: unsafe extern "system" fn() -> i64,
    pub qrlib_is_started: unsafe extern "system" fn() -> i64,
    pub qrlib_do_quad_remeshing: unsafe extern "system" fn(*mut c_void) -> i64,
    pub qrlib_set_points: unsafe extern "system" fn(*const f32, i32, *mut c_void) -> i32,
    pub qrlib_get_points: unsafe extern "system" fn(*mut *mut c_void, *mut i32, *const c_void),
    pub qrlib_set_faces:
        unsafe extern "system" fn(*const c_void, i32, *const c_void, i32, *mut c_void) -> i32,
    pub qrlib_get_faces:
        unsafe extern "system" fn(*mut *mut c_void, *mut i32, *mut *mut c_void, *mut i32, *const c_void),
    pub qrlib_set_remesh_settings: unsafe extern "system" fn(*const c_void, *mut c_void) -> i32,
    pub qrlib_read_settings: unsafe extern "system" fn(
        *const c_char,
        *mut c_void,
        *mut *mut c_void,
        *mut *mut c_void,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i64,
    pub qrlib_call_api_from_settings: unsafe extern "system" fn(
        *const c_char,
        u8,
        *mut c_void,
    ) -> i64,
}

unsafe impl Send for XRemesherLib {}
unsafe impl Sync for XRemesherLib {}

fn bind_sym<T: Copy>(lib: &Library, name: &str) -> Result<T> {
    // SAFETY: lib가 살아있는 동안 Symbol에서 fn 포인터 복사.
    let s: libloading::Symbol<'_, T> = unsafe { lib.get::<T>(name.as_bytes()) }
        .map_err(|e| {
            Error::with_context(
                ResultCode::Other(-2),
                format!("심볼 '{name}' 해석 실패: {e}"),
            )
        })?;
    Ok(*s)
}

impl XRemesherLib {
    /// DLL을 로드하고 핵심 심볼을 해석한다.
    ///
    /// # Safety
    /// DLL과 의존체(ChSolver.dll 등)가 같은 디렉토리에 있어야 한다 —
    /// 해당 디렉토리를 로드 중 일시적으로 검색 경로에 추가한다.
    pub unsafe fn open(dll_path: &std::path::Path) -> Result<Self> {
        let parent = dll_path.parent();
        let added_dir = match parent {
            Some(p) if !p.as_os_str().is_empty() => {
                let wide = XRemesherLib::to_wide(&p.to_string_lossy());
                SetDllDirectoryW(wide.as_ptr()) != 0
            }
            _ => false,
        };
        let load_result = Library::new(dll_path);
        if added_dir {
            // 기본 검색으로 복원 (의존체는 이미 바인딩됨).
            let empty = [0u16; 1];
            SetDllDirectoryW(empty.as_ptr());
        }
        let lib = load_result.map_err(|e| {
            Error::with_context(
                ResultCode::Other(-3),
                format!("DLL 로드 실패 [{}]: {e}", dll_path.display()),
            )
        })?;

        macro_rules! bind {
            ($name:expr, $ty:ty) => {{
                bind_sym::<$ty>(&lib, $name)?
            }};
        }

        let do_retopo = bind!(
            "?DoRetopoFromCmdLine@XRemesher@@SAHPEBGHQEAPEAD@Z",
            unsafe extern "system" fn(*const Wchar, i32, *mut *mut c_char) -> i32
        );
        let win_main = bind!(
            "dll__WinMainW",
            unsafe extern "system" fn(*mut c_void, *mut c_void, *const Wchar) -> i32
        );
        let start = bind!("QRLib_start", unsafe extern "system" fn(*const c_char) -> i64);
        let end = bind!("QRLib_end", unsafe extern "system" fn() -> i64);
        let is_started = bind!("QRLib_isStarted", unsafe extern "system" fn() -> i64);
        let do_quad = bind!(
            "QRLib_doQuadRemeshing",
            unsafe extern "system" fn(*mut c_void) -> i64
        );
        let set_points = bind!(
            "QRLib_setPoints",
            unsafe extern "system" fn(*const f32, i32, *mut c_void) -> i32
        );
        let get_points = bind!(
            "QRLib_getPoints",
            unsafe extern "system" fn(*mut *mut c_void, *mut i32, *const c_void)
        );
        let set_faces = bind!(
            "QRLib_setFaces",
            unsafe extern "system" fn(*const c_void, i32, *const c_void, i32, *mut c_void) -> i32
        );
        let get_faces = bind!(
            "QRLib_getFaces",
            unsafe extern "system" fn(*mut *mut c_void, *mut i32, *mut *mut c_void, *mut i32, *const c_void)
        );
        let set_settings = bind!(
            "QRLib_setRemeshSettings",
            unsafe extern "system" fn(*const c_void, *mut c_void) -> i32
        );
        let read_settings = bind!(
            "QRLib_readSettings",
            unsafe extern "system" fn(
                *const c_char,
                *mut c_void,
                *mut *mut c_void,
                *mut *mut c_void,
                *mut *mut c_void,
                *mut *mut c_void,
            ) -> i64
        );
        let call_api = bind!(
            "QRLib_callQRLibAPI_fromSettingsFile",
            unsafe extern "system" fn(*const c_char, u8, *mut c_void) -> i64
        );

        Ok(Self {
            _lib: lib,
            do_retopo_from_cmd_line: do_retopo,
            dll_win_main_w: win_main,
            qrlib_start: start,
            qrlib_end: end,
            qrlib_is_started: is_started,
            qrlib_do_quad_remeshing: do_quad,
            qrlib_set_points: set_points,
            qrlib_get_points: get_points,
            qrlib_set_faces: set_faces,
            qrlib_get_faces: get_faces,
            qrlib_set_remesh_settings: set_settings,
            qrlib_read_settings: read_settings,
            qrlib_call_api_from_settings: call_api,
        })
    }

    /// 문자열 → UTF-16 와이드 문자열 (C 스타일, null 종료).
    pub fn to_wide(s: &str) -> Vec<Wchar> {
        let mut v: Vec<Wchar> = s.encode_utf16().collect();
        v.push(0);
        v
    }

    /// 와이드 문자열을 Rust String으로 변환 (오류 메시지 용).
    pub unsafe fn wide_to_string(p: *const Wchar) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while *p.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(p, len);
        String::from_utf16_lossy(slice)
    }
}

impl Drop for XRemesherLib {
    fn drop(&mut self) {
        // Library가 FreeLibrary를 자동 수행한다.
    }
}

/// 기본 DLL 경로 후보 (ZBrush 설치 위치).
pub fn default_dll_candidates() -> Vec<std::path::PathBuf> {
    vec![
        std::path::PathBuf::from(
            r"C:\Program Files\Pixologic\ZBrush 2024\ZData\ZPlugs64\zrem\xremeshlib2.dll",
        ),
        std::path::PathBuf::from(r"ZData\ZPlugs64\zrem\xremeshlib2.dll"),
        std::path::PathBuf::from("xremeshlib2.dll"),
    ]
}

#[allow(dead_code)]
fn _unused(o: &OsStr) -> Vec<Wchar> {
    o.encode_wide().collect()
}

#[allow(dead_code)]
fn _unused_cstring(s: &str) -> CString {
    CString::new(s).unwrap()
}