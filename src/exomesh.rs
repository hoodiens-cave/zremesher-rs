//! ExoMesh(EXM0) 파일 포맷 — xremeshlib2.dll 분해 코드에서 역설계.
//!
//! 포맷 근거:
//! - 리더: `FUN_1801b8d10` (0x1801B8D10) — 36바이트 헤더(9×i32) 후 그룹 반복 읽기
//! - 라이터: `FUN_1801BA390` (0x1801BA390) — magic 0x45584D30 기록
//!
//! 레이아웃 (모두 리틀엔디안):
//! ```text
//! 헤더(36B):
//!   h[0] magic = 0x45584D30 ("EXM0")
//!   h[1] 0 (reserved)
//!   h[2] face count indicator (리더는 >0 이면 그룹 루프 진입)
//!   h[3] point count
//!   h[4] face count
//!   h[5] face index count
//!   h[6..8] 0
//! 그룹(반복):
//!   [type:i32][byte_size:i32][count:i32][flags:i32]  (16B)
//!   [data: byte_size B]
//! ```
//!
//! 확인된 그룹 타입 (리더의 switch문 기준):
//! | type | 요소 크기 | 추정 의미 |
//! |------|-----------|-----------|
//! | 100  | 12B (3×f32) | points |
//! | 0x69 | 12B (3×i32) | faces (flags≠0이면 인덱스 변환 수행) |
//! | 0x6a | 4B (i32)    | 미확인 int 배열 |
//! | 0x96 | 4B (i32)    | 미확인 int 배열 |
//! | 0x97 | 8B (2×f32) 또는 12B (3×f32) | uv / normals 추정 |
//! | 0x98 | 4B (i32)    | 미확인 int 배열 |
//! | 0x99 | 12B (3×f32) | 미확인 float 배열 |
//! | 0x9c | 3B(u8×3) / 4B / 12B(3×f32) | 색상 추정 (3B=RGB) |
//! | 200  | 2B (i16)    | 미확인 |

use crate::error::{Error, Result, ResultCode};
use crate::mesh::{Point, RgbColor, TopoMesh, Triangle, Uv, RawGroup};

/// EXM0 매직.
pub const EXOMESH_MAGIC: u32 = 0x4558_4D30;

/// 헤더 크기 (바이트).
pub const HEADER_SIZE: usize = 36;
/// 그룹 헤더 크기 (바이트).
pub const GROUP_HEADER_SIZE: usize = 16;

/// 확인된 그룹 타입 상수.
pub mod group_type {
    pub const POINTS: i32 = 100;
    pub const FACES: i32 = 0x69;
    pub const T_0X6A: i32 = 0x6A;
    pub const T_0X96: i32 = 0x96;
    pub const T_0X97: i32 = 0x97;
    pub const T_0X98: i32 = 0x98;
    pub const T_0X99: i32 = 0x99;
    pub const T_0X9C: i32 = 0x9C;
    pub const T_200: i32 = 200;
}

/// EXM0 파일 헤더 (9 × i32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub magic: u32,
    pub reserved: i32,
    /// face count indicator — h[2]. 원본 라이터는 faceCount(+1)을 기록.
    pub face_count_indicator: i32,
    pub point_count: i32,
    pub face_count: i32,
    pub face_index_count: i32,
    pub reserved2: i32,
    pub reserved3: i32,
    pub reserved4: i32,
}

impl Default for Header {
    fn default() -> Self {
        Self {
            magic: EXOMESH_MAGIC,
            reserved: 0,
            face_count_indicator: 0,
            point_count: 0,
            face_count: 0,
            face_index_count: 0,
            reserved2: 0,
            reserved3: 0,
            reserved4: 0,
        }
    }
}

/// 원시 그룹 (타입 + 데이터).
#[derive(Debug, Clone)]
pub struct Group {
    pub group_type: i32,
    pub count: i32,
    pub flags: i32,
    pub data: Vec<u8>,
}

impl Group {
    pub fn byte_size(&self) -> usize {
        self.data.len()
    }
}

/// 파싱된 ExoMesh 파일.
#[derive(Debug, Clone)]
pub struct ExoMeshFile {
    pub header: Header,
    pub groups: Vec<Group>,
}

fn read_i32(buf: &[u8], off: usize) -> Result<i32> {
    if off + 4 > buf.len() {
        return Err(Error::new(ResultCode::BadInput));
    }
    let mut a = [0u8; 4];
    a.copy_from_slice(&buf[off..off + 4]);
    Ok(i32::from_le_bytes(a))
}

fn read_u32(buf: &[u8], off: usize) -> Result<u32> {
    Ok(read_i32(buf, off)? as u32)
}

impl ExoMeshFile {
    /// 파일에서 파싱.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_SIZE {
            return Err(Error::new(ResultCode::BadInput));
        }
        let magic = read_u32(bytes, 0)?;
        if magic != EXOMESH_MAGIC {
            return Err(Error::new(ResultCode::BadInput));
        }
        let header = Header {
            magic,
            reserved: read_i32(bytes, 4)?,
            face_count_indicator: read_i32(bytes, 8)?,
            point_count: read_i32(bytes, 12)?,
            face_count: read_i32(bytes, 16)?,
            face_index_count: read_i32(bytes, 20)?,
            reserved2: read_i32(bytes, 24)?,
            reserved3: read_i32(bytes, 28)?,
            reserved4: read_i32(bytes, 32)?,
        };
        let mut groups = Vec::new();
        let mut off = HEADER_SIZE;
        while off + GROUP_HEADER_SIZE <= bytes.len() {
            let group_type = read_i32(bytes, off)?;
            let byte_size = read_i32(bytes, off + 4)?;
            let count = read_i32(bytes, off + 8)?;
            let flags = read_i32(bytes, off + 12)?;
            off += GROUP_HEADER_SIZE;
            if byte_size < 0 {
                return Err(Error::new(ResultCode::BadInput));
            }
            let bs = byte_size as usize;
            if off + bs > bytes.len() {
                return Err(Error::new(ResultCode::BadInput));
            }
            let data = bytes[off..off + bs].to_vec();
            off += bs;
            groups.push(Group {
                group_type,
                count,
                flags,
                data,
            });
        }
        Ok(Self { header, groups })
    }

    /// 파일에서 직접 읽어 파싱.
    pub fn read_from(path: &std::path::Path) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|_| Error::new(ResultCode::BadInput))?;
        Self::parse(&bytes)
    }

    /// 바이트로 직렬화.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            HEADER_SIZE
                + self.groups.iter().map(|g| GROUP_HEADER_SIZE + g.data.len()).sum::<usize>(),
        );
        out.extend_from_slice(&self.header.magic.to_le_bytes());
        out.extend_from_slice(&self.header.reserved.to_le_bytes());
        out.extend_from_slice(&self.header.face_count_indicator.to_le_bytes());
        out.extend_from_slice(&self.header.point_count.to_le_bytes());
        out.extend_from_slice(&self.header.face_count.to_le_bytes());
        out.extend_from_slice(&self.header.face_index_count.to_le_bytes());
        out.extend_from_slice(&self.header.reserved2.to_le_bytes());
        out.extend_from_slice(&self.header.reserved3.to_le_bytes());
        out.extend_from_slice(&self.header.reserved4.to_le_bytes());
        for g in &self.groups {
            out.extend_from_slice(&g.group_type.to_le_bytes());
            out.extend_from_slice(&(g.data.len() as i32).to_le_bytes());
            out.extend_from_slice(&g.count.to_le_bytes());
            out.extend_from_slice(&g.flags.to_le_bytes());
            out.extend_from_slice(&g.data);
        }
        out
    }

    /// 파일에 쓰기.
    pub fn write_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(path, self.to_bytes())
    }

    /// 타입별 그룹 접근.
    pub fn group(&self, t: i32) -> Option<&Group> {
        self.groups.iter().find(|g| g.group_type == t)
    }
}

// ---------------------------------------------------------------------------
// TopoMesh <-> ExoMeshFile 변환
// ---------------------------------------------------------------------------

fn f32_slice(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn i32_slice(bytes: &[u8]) -> Vec<i32> {
    bytes
        .chunks_exact(4)
        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

impl TopoMesh {
    /// ExoMeshFile에서 타입 추출 (points/faces/uv/normals/colors).
    /// 매핑되지 않은 그룹은 `extra_groups`로 보존.
    pub fn from_exo_mesh(file: &ExoMeshFile) -> Self {
        let mut mesh = TopoMesh::default();
        for g in &file.groups {
            match g.group_type {
                group_type::POINTS => {
                    let flat = f32_slice(&g.data);
                    mesh.points = flat
                        .chunks_exact(3)
                        .map(|c| [c[0], c[1], c[2]])
                        .collect();
                }
                group_type::FACES => {
                    let flat = i32_slice(&g.data);
                    mesh.faces = flat
                        .chunks_exact(3)
                        .map(|c| [c[0], c[1], c[2]])
                        .collect();
                }
                group_type::T_0X97 => {
                    let elem = if g.count > 0 {
                        (g.data.len() as i32) / g.count
                    } else {
                        0
                    };
                    if elem == 8 {
                        let flat = f32_slice(&g.data);
                        mesh.uvs = Some(
                            flat.chunks_exact(2)
                                .map(|c| [c[0], c[1]])
                                .collect(),
                        );
                    } else if elem == 12 {
                        let flat = f32_slice(&g.data);
                        mesh.normals = Some(
                            flat.chunks_exact(3)
                                .map(|c| [c[0], c[1], c[2]])
                                .collect(),
                        );
                    }
                    mesh.extra_groups.push(RawGroup {
                        group_type: g.group_type,
                        count: g.count,
                        data: g.data.clone(),
                    });
                }
                group_type::T_0X9C => {
                    let elem = if g.count > 0 {
                        (g.data.len() as i32) / g.count
                    } else {
                        0
                    };
                    if elem == 3 {
                        mesh.point_colors = Some(
                            g.data
                                .chunks_exact(3)
                                .map(|c| [c[0], c[1], c[2]])
                                .collect(),
                        );
                    }
                    mesh.extra_groups.push(RawGroup {
                        group_type: g.group_type,
                        count: g.count,
                        data: g.data.clone(),
                    });
                }
                _ => {
                    mesh.extra_groups.push(RawGroup {
                        group_type: g.group_type,
                        count: g.count,
                        data: g.data.clone(),
                    });
                }
            }
        }
        mesh
    }

    /// TopoMesh를 ExoMeshFile로 직렬화 가능한 그룹으로 변환.
    ///
    /// `preserve`에 원본 extra_groups를 넘기면 손실 없이 직렬화된다.
    pub fn to_exo_mesh_groups(&self, preserve: &[RawGroup]) -> Vec<Group> {
        let mut groups = Vec::new();
        // points
        if !self.points.is_empty() {
            let mut data = Vec::with_capacity(self.points.len() * 12);
            for p in &self.points {
                data.extend_from_slice(&p[0].to_le_bytes());
                data.extend_from_slice(&p[1].to_le_bytes());
                data.extend_from_slice(&p[2].to_le_bytes());
            }
            groups.push(Group {
                group_type: group_type::POINTS,
                count: self.points.len() as i32,
                flags: 0,
                data,
            });
        }
        // faces
        if !self.faces.is_empty() {
            let mut data = Vec::with_capacity(self.faces.len() * 12);
            for t in &self.faces {
                data.extend_from_slice(&t[0].to_le_bytes());
                data.extend_from_slice(&t[1].to_le_bytes());
                data.extend_from_slice(&t[2].to_le_bytes());
            }
            groups.push(Group {
                group_type: group_type::FACES,
                count: self.faces.len() as i32,
                flags: 0,
                data,
            });
        }
        // uv (0x97, 8B)
        if let Some(uvs) = &self.uvs {
            let mut data = Vec::with_capacity(uvs.len() * 8);
            for uv in uvs {
                data.extend_from_slice(&uv[0].to_le_bytes());
                data.extend_from_slice(&uv[1].to_le_bytes());
            }
            groups.push(Group {
                group_type: group_type::T_0X97,
                count: uvs.len() as i32,
                flags: 0,
                data,
            });
        }
        // point colors (0x9c, 3B)
        if let Some(colors) = &self.point_colors {
            let mut data = Vec::with_capacity(colors.len() * 3);
            for c in colors {
                data.extend_from_slice(c);
            }
            groups.push(Group {
                group_type: group_type::T_0X9C,
                count: colors.len() as i32,
                flags: 0,
                data,
            });
        }
        // 보존 그룹 (원본 파일에서 온 미매핑 데이터)
        for rg in preserve {
            groups.push(Group {
                group_type: rg.group_type,
                count: rg.count,
                flags: 0,
                data: rg.data.clone(),
            });
        }
        groups
    }

    /// 헤더 채우기 (point/face/index 카운트).
    pub fn fill_header(&self, header: &mut Header) {
        header.point_count = self.points.len() as i32;
        header.face_count = self.faces.len() as i32;
        header.face_index_count = (self.faces.len() * 3) as i32;
        header.face_count_indicator = self.faces.len() as i32;
    }
}

/// 편의: 파일 → TopoMesh.
pub fn read_mesh(path: &std::path::Path) -> Result<TopoMesh> {
    let file = ExoMeshFile::read_from(path)?;
    Ok(TopoMesh::from_exo_mesh(&file))
}

/// 편의: TopoMesh → 파일 (extra groups 보존 목록은 호출자가 제공).
pub fn write_mesh(path: &std::path::Path, mesh: &TopoMesh, preserve: &[RawGroup]) -> Result<()> {
    let mut header = Header::default();
    mesh.fill_header(&mut header);
    let groups = mesh.to_exo_mesh_groups(preserve);
    let file = ExoMeshFile { header, groups };
    file.write_to(path).map_err(|_| Error::new(ResultCode::Other(-1)))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// 타입 별명 (가독성)
// ---------------------------------------------------------------------------
#[allow(dead_code)]
type _Aliases = (Point, NormalAlias, RgbColor, Triangle, Uv);
type NormalAlias = [f32; 3];