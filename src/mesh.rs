//! 메시 데이터 구조 — QRLib 입력/출력 슬롯 레이아웃 반영.
//!
//! xremeshlib2.dll의 XRemesher 인스턴스는 +0x240 부터 (ptr, count) 쌍의
//! 입력 메시 슬롯을 가진다 (QRLib_setPoints/+0x240, QRLib_setFaces/+0x250·+0x260,
//! QRLib_setRemeshSettings/+0x410 등 — 분해 코드 기준).

/// 점 하나 (x, y, z).
pub type Point = [f32; 3];
/// 법선 하나.
pub type Normal = [f32; 3];
/// UV 하나 (u, v).
pub type Uv = [f32; 2];
/// 점 색상 (RGB 8bit).
pub type RgbColor = [u8; 3];
/// 삼각형 인덱스 (점 인덱스 3개).
pub type Triangle = [i32; 3];

/// 손실 없는 원시 그룹 (매핑이 확인되지 않은 exomesh 그룹 보관용).
#[derive(Debug, Clone)]
pub struct RawGroup {
    pub group_type: i32,
    pub count: i32,
    pub data: Vec<u8>,
}

/// 리토폴로지 메시 — ZRemesher 입력/출력 표현.
#[derive(Debug, Clone, Default)]
pub struct TopoMesh {
    /// 꼭짓점 (필수).
    pub points: Vec<Point>,
    /// 삼각형face 인덱스 (필수).
    pub faces: Vec<Triangle>,
    /// 꼭짓점 법선 (선택).
    pub normals: Option<Vec<Normal>>,
    /// UV (선택).
    pub uvs: Option<Vec<Uv>>,
    /// 꼭짓점 색상 (선택).
    pub point_colors: Option<Vec<RgbColor>>,
    /// 재질 ID (선택).
    pub material_ids: Option<Vec<i32>>,
    /// 폴리곤 그룹 (선택).
    pub polygon_groups: Option<Vec<i32>>,
    /// 스무딩 그룹 (선택).
    pub smoothing_groups: Option<Vec<i32>>,
    /// 하드 에지 플래그 (선택).
    pub hard_edges: Option<Vec<i32>>,
    /// 매핑 미확인 그룹 — 직렬화 시 그대로 보존.
    pub extra_groups: Vec<RawGroup>,
}

impl TopoMesh {
    pub fn new(points: Vec<Point>, faces: Vec<Triangle>) -> Self {
        Self {
            points,
            faces,
            ..Default::default()
        }
    }

    pub fn point_count(&self) -> usize {
        self.points.len()
    }

    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty() && self.faces.is_empty()
    }
}