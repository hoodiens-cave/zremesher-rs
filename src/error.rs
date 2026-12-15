//! 엔진 반환 코드 — xremeshlib2.dll 분해 코드에서 확인된 규약.
//!
//! 이 포팅은 라이선스·인터넷 연결 관련 기능을 제거하고 핵심 리토폴로지
//! 경로만 다룬다. 원본 엔진이 반환하던 라이선스/네트워크 코드
//! (0x12e=trial 만료, 0x130=인터넷 없음, 0x131/0x132=라이선스 오류)는
//! 별도 변형 없이 `Other`로 흡수된다.
//!
//! 출처: `FUN_18014e500`(리메싱 본체) 및 관련 문자열
//! (`xremeshlib2_strings.txt`: "Error while reading exomesh file!" 등).

/// 엔진 호출 결과 코드.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ResultCode {
    /// 성공.
    Ok = 0,
    /// 입력 오류 (잘못된 파일/인자). 원본: 0x65.
    BadInput = 0x65,
    /// 메모리 부족. 원본: 0x6a.
    OutOfMemory = 0x6a,
    /// 기타/미등록 코드 (엔진의 라이선스·네트워크 코드 0x12e~0x132 포함).
    Other(i32),
}

impl ResultCode {
    /// 원본 정수 코드에서 변환.
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Self::Ok,
            0x65 => Self::BadInput,
            0x6a => Self::OutOfMemory,
            other => Self::Other(other),
        }
    }

    /// 성공 여부.
    pub fn is_ok(self) -> bool {
        matches!(self, Self::Ok)
    }

    /// 사용자에게 보이는 메시지 (엔진 문자열 참고).
    pub fn message(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::BadInput => "bad input (file or argument error)",
            Self::OutOfMemory => "out of memory",
            Self::Other(_) => "engine error (see raw code)",
        }
    }

    /// 원본 정수 값.
    pub fn raw(self) -> i32 {
        match self {
            Self::Ok => 0,
            Self::BadInput => 0x65,
            Self::OutOfMemory => 0x6a,
            Self::Other(v) => v,
        }
    }
}

/// `ResultCode` 기반 에러 타입.
#[derive(Debug)]
pub struct Error {
    pub code: ResultCode,
    /// 부가 진단 문구 (DLL 경로, 로더 오류 등).
    pub context: Option<String>,
}

impl Error {
    pub fn new(code: ResultCode) -> Self {
        Self {
            code,
            context: None,
        }
    }

    /// 진단 문구를 덧붙인 에러.
    pub fn with_context(code: ResultCode, context: impl Into<String>) -> Self {
        Self {
            code,
            context: Some(context.into()),
        }
    }

    /// 원본 정수 코드.
    pub fn raw(&self) -> i32 {
        self.code.raw()
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "zremesher error: {:?} (0x{:x})",
            self.code,
            self.code.raw()
        )?;
        if let Some(c) = &self.context {
            write!(f, ": {c}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// exomesh 파일 접근/내용 오류 문자열 상수 (엔진에서 그대로 사용).
pub const MSG_EXOMESH_READ_ERROR: &str = "Error while reading exomesh file!";
pub const MSG_SETTINGS_NOT_SET: &str = "ERROR: Settings files not set in command line!\n";
pub const MSG_SETTINGS_NOT_DEFINED: &str = "Settings file not defined!";
pub const MSG_SETTINGS_NOT_FOUND: &str = "ERROR: Settings files not found on the disk!";
pub const MSG_CANNOT_LOAD_SETTINGS: &str = "Cannot load settings...";
pub const MSG_BAD_UTF8_FILEIN: &str = "Bad Utf8 encoding for 'FileIn'";
pub const MSG_BAD_UTF8_FILEOUT: &str = "Bad Utf8 encoding for 'FileOut'";
pub const MSG_BAD_SETTINGS_PATH: &str = "bad settings path";