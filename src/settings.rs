//! 리메시 설정 — xremeshsettings.txt (key=value) 파싱과 키 테이블.
//!
//! 근거:
//! - 키 이름: xremeshlib2.dll 문자열 블록 (0x34DC08~0x34E15C)
//! - 파서: `FUN_180198540` (0x180198540) — UTF-8 변환 후 `FUN_1800846D0` 라인 파서 호출
//! - 기본 경로: `XRemData/Temp/xremeshsettings.txt`
//!   (`XRemesher::extractCmdLineInfo` 0x180145FC0 — argc<2일 때 사용)
//! - 포맷: `key=value` 라인, `#` 주석 (이전 리버스 세션 확인 사항)

use std::collections::BTreeMap;

use crate::error::{Error, Result, ResultCode};

/// 설정 파일 기본 경로 (엔진 기준 CWD 상대).
pub const DEFAULT_SETTINGS_PATH: &str = "XRemData/Temp/xremeshsettings.txt";
/// 디버그 설정 파일 (엔진이 추가로 시도).
pub const DEBUG_SETTINGS_PATH: &str = "C:/Dev/_AlgoDebug";

/// 엔진이 인식하는 설정 키 전체 (문자열 블록에서 채집).
pub mod keys {
    // 호스트/세션
    pub const HOST_APP_PATH: &str = "HostAppPath";
    pub const HOST_APP: &str = "HostApp";
    pub const SYM_MODE: &str = "SymMode";
    pub const LOCAL_SYM: &str = "LocalSym";
    // 메시 속성 보존
    pub const KEEP_GROUPS: &str = "KeepGroups";
    pub const KEEP_HARD_EDGES: &str = "KeepHardEdges";
    pub const USE_POLY_PAINTING: &str = "UsePolyPainting";
    pub const KEEP_POLY_PAINTING: &str = "KeepPolyPainting";
    pub const CURVES_STRENGTH: &str = "CurvesStrength";
    pub const USER_LOG_FLAGS: &str = "UserLogFlags";
    // 파일 입출력
    pub const FILE_OUT: &str = "FileOut";
    pub const FILE_IN: &str = "FileIn";
    pub const PROGRESS_FILE: &str = "ProgressFile";
    pub const FILE_CURVES: &str = "FileCurves";
    pub const RETOPO_NODE_NAME: &str = "RetopoNodeName";
    // 목표 밀도
    pub const TARGET_QUAD_COUNT: &str = "TargetQuadCount";
    pub const TARGET_QUAD_COUNT_AS_INPUT_PERCENTAGE: &str = "TargetQuadCountAsInputPercentage";
    pub const TARGET_EDGE_LENGTH: &str = "TargetEdgeLength";
    // 대칭
    pub const SYM_AXIS: &str = "SymAxis";
    pub const SYM_LOCAL: &str = "SymLocal";
    pub const SYM_TOPO: &str = "SymTopo";
    pub const FOLLOW_BORDERS: &str = "FollowBorders";
    // 입력 속성 사용 여부
    pub const USE_MATERIAL_IDS: &str = "UseMaterialIds";
    pub const USE_POLYGON_GROUPS: &str = "UsePolygonGroups";
    pub const USE_SMOOTHING_GROUPS: &str = "UseSmoothingGroups";
    pub const USE_HARD_EDGE_FLAGS: &str = "UseHardEdgeFlags";
    pub const USE_INDEXED_NORMALS: &str = "UseIndexedNormals";
    pub const USE_FACES_SELECTIONS: &str = "UseFacesSelections";
    pub const USE_EDGES_SELECTIONS: &str = "UseEdgesSelections";
    pub const USE_CURVES: &str = "UseCurves";
    pub const USE_VERTEX_COLOR_MAP: &str = "UseVertexColorMap";
    pub const KEEP_VERTEX_COLORS: &str = "KeepVertexColors";
    // 하드에지 자동 검출
    pub const AUTO_DETECT_HARD_EDGES: &str = "AutoDetectHardEdges";
    pub const AUTO_DETECT_HARD_EDGES_ANGLE: &str = "AutoDetectHardEdges_Angle";
    // 노이즈/스밍
    pub const DENOISE_STRENGTH: &str = "DenoiseStrength";
    pub const GLOBAL_CURVES_TYPE: &str = "GlobalCurvesType";
    pub const GLOBAL_CURVES_STRENGTH: &str = "GlobalCurvesStrength";
    pub const SMART_MERGE_CAD_FACES_GROUPS: &str = "SmartMergeCADFacesGroups";
    // 전/후 처리
    pub const PRE_PROCESS_WELD_POINTS: &str = "PreProcess_WeldPoints";
    pub const PRE_PROCESS_WELD_POINTS_CREASE_WELDED_EDGES: &str =
        "PreProcess_WeldPoints_CreaseWeldedEdges";
    pub const POST_PROCESS_SPLIT_POINTS_ON_CREASED_NORMALS: &str =
        "PostProcess_SplitPointsOnCreasedNormals";
    pub const POST_PROCESS_EDGE_CREASING_FILE_OUT: &str = "PostProcess_EdgeCreasingFileOut";
    // 테터리/스레딩
    pub const FREEZE_BORDERS: &str = "FreezeBorders";
    pub const FREEZE_BORDERS_COEF: &str = "FreezeBordersCoef";
    pub const MAX_THREAD_COUNT: &str = "MaxThreadCount";
    pub const MAX_NUM_THREAD: &str = "MaxNumThread";
    pub const EXACT_QUAD_COUNT: &str = "ExactQuadCount";
    pub const CURVATURE_ADAPTIVNESS: &str = "CurvatureAdaptivness";
    pub const VAR_DENSITY_RATIO: &str = "VarDensityRatio";
    pub const NUM_POINT_CIRC: &str = "NumPointCirc";
    pub const MAX_QUAD_RATIO: &str = "MaxQuadRatio";
    // 기타
    pub const IS_PROCEDURAL_REMESHING: &str = "IsProceduralRemeshing";
    pub const FUSION360_FINAL_OUTPUT_TYPE: &str = "Fusion360_FinalOutputType";
    pub const MEMORY_USAGE_POLICY: &str = "MemoryUsagePolicy";
    pub const DO_QA_TESTING: &str = "DoQATesting";
    pub const NUM_QUAD: &str = "NumQuad";
    pub const TESTING_ZBRUSH_FROM_ELMER: &str = "TestingZBrushFromElmer";
    pub const CACHING_ID: &str = "Caching_Id";
    pub const CACHING_AUTO_DETECT_USE_CACHE_MODE: &str = "Caching_AutoDetectUseCacheMode";
    pub const CACHING_USE_CACHE: &str = "Caching_UseCache";
    pub const CACHING_CACHE_PATH: &str = "Caching_CachePath";
}

/// 파싱된 설정.
#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub values: BTreeMap<String, String>,
}

impl Settings {
    pub fn new() -> Self {
        Self::default()
    }

    /// key=value 텍스트 파싱. `#`으로 시작하는 라인은 주석.
    ///
    /// 원본 파서(`FUN_180198540` → `FUN_1800846D0`)는 UTF-8 문자열을 받아
    /// 라인 단위로 key/value를 분리한다. 여기서는 동일한 동작을 Rust로
    /// 재현한다: 양쪽 공백 제거, 첫 `=` 기준 분리, 빈 키/값 무시.
    pub fn parse(text: &str) -> Self {
        let mut values = BTreeMap::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim();
                let val = v.trim();
                if !key.is_empty() {
                    values.insert(key.to_string(), val.to_string());
                }
            }
        }
        Self { values }
    }

    /// 파일에서 파싱.
    pub fn read_from(path: &std::path::Path) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|_| Error::new(ResultCode::BadInput))?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Ok(Self::parse(&text))
    }

    /// 기본 경로에서 파싱 (없으면 빈 설정).
    pub fn load_default() -> Self {
        match Self::read_from(std::path::Path::new(DEFAULT_SETTINGS_PATH)) {
            Ok(s) => s,
            Err(_) => Self::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }

    pub fn get_i32(&self, key: &str) -> Option<i32> {
        self.get(key)?.trim().parse().ok()
    }

    pub fn get_f32(&self, key: &str) -> Option<f32> {
        self.get(key)?.trim().parse().ok()
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        match self.get(key)?.trim() {
            "0" | "false" | "False" => Some(false),
            "1" | "true" | "True" => Some(true),
            _ => None,
        }
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }

    /// fileIn/fileOut 확인 (엔진 오류 메시지에 해당).
    pub fn file_in(&self) -> Option<&str> {
        self.get(keys::FILE_IN)
    }

    pub fn file_out(&self) -> Option<&str> {
        self.get(keys::FILE_OUT)
    }
}

/// CLI에서 사용되는 스위치 플래그 (extractCmdLineInfo에서 확인).
pub mod switches {
    pub const VERSION: &str = "-version";
    pub const ZVERSION: &str = "-zversion";
    pub const QSR_S: &str = "-qsrs";
    pub const QSR_AC: &str = "-qsac";
    pub const TEST_QRLIB_API: &str = "-testQRLibAPI";
    pub const TEST_QRLIB_SL_API: &str = "-testQRLibSLAPI";
    pub const PREV: &str = "-prev";
    pub const CACHE: &str = "-Cache";
}

/// 엔진 버전 문자열 (문자열 0x34E820).
pub const ENGINE_VERSION: &str = "ZRemesher version = 3.1";