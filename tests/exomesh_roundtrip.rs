//! ExoMesh 포맷 라운드트립 테스트.

use zremesher::exomesh::{group_type, ExoMeshFile, Header, EXOMESH_MAGIC};
use zremesher::mesh::{TopoMesh, RawGroup};

#[test]
fn parse_minimal_valid() {
    // 헤더(36B) + points 그룹(1개) + faces 그룹(1개)
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&EXOMESH_MAGIC.to_le_bytes()); // h[0]
    bytes.extend_from_slice(&0i32.to_le_bytes()); // h[1]
    bytes.extend_from_slice(&1i32.to_le_bytes()); // h[2] face indicator
    bytes.extend_from_slice(&1i32.to_le_bytes()); // h[3] point count
    bytes.extend_from_slice(&1i32.to_le_bytes()); // h[4] face count
    bytes.extend_from_slice(&3i32.to_le_bytes()); // h[5] index count
    for _ in 0..3 {
        bytes.extend_from_slice(&0i32.to_le_bytes()); // h[6..8]
    }
    // points 그룹
    bytes.extend_from_slice(&(group_type::POINTS).to_le_bytes());
    bytes.extend_from_slice(&12i32.to_le_bytes()); // byte size
    bytes.extend_from_slice(&1i32.to_le_bytes()); // count
    bytes.extend_from_slice(&0i32.to_le_bytes()); // flags
    bytes.extend_from_slice(&1.0f32.to_le_bytes());
    bytes.extend_from_slice(&2.0f32.to_le_bytes());
    bytes.extend_from_slice(&3.0f32.to_le_bytes());
    // faces 그룹
    bytes.extend_from_slice(&group_type::FACES.to_le_bytes());
    bytes.extend_from_slice(&12i32.to_le_bytes());
    bytes.extend_from_slice(&1i32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes());
    bytes.extend_from_slice(&1i32.to_le_bytes());
    bytes.extend_from_slice(&2i32.to_le_bytes());

    let file = ExoMeshFile::parse(&bytes).expect("parse");
    assert_eq!(file.header.magic, EXOMESH_MAGIC);
    assert_eq!(file.header.point_count, 1);
    assert_eq!(file.header.face_count, 1);
    assert_eq!(file.groups.len(), 2);

    let mesh = TopoMesh::from_exo_mesh(&file);
    assert_eq!(mesh.points, vec![[1.0, 2.0, 3.0]]);
    assert_eq!(mesh.faces, vec![[0, 1, 2]]);
}

#[test]
fn roundtrip_bytes_identical() {
    // 기존 파일 바이트 → 파싱 → 직렬화 → 동일 바이트여야 함
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&EXOMESH_MAGIC.to_le_bytes());
    for v in [0i32, 2, 3, 2, 6, 0, 0, 0] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    // points 그룹 (3점)
    bytes.extend_from_slice(&group_type::POINTS.to_le_bytes());
    bytes.extend_from_slice(&36i32.to_le_bytes());
    bytes.extend_from_slice(&3i32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes());
    for i in 0..9 {
        bytes.extend_from_slice(&(i as f32).to_le_bytes());
    }
    // faces 그룹 (2삼각형)
    bytes.extend_from_slice(&group_type::FACES.to_le_bytes());
    bytes.extend_from_slice(&24i32.to_le_bytes());
    bytes.extend_from_slice(&2i32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes());
    for v in [0i32, 1, 2, 0, 2, 3] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    // 미확인 그룹 (0x96, i32 배열)
    bytes.extend_from_slice(&group_type::T_0X96.to_le_bytes());
    bytes.extend_from_slice(&8i32.to_le_bytes());
    bytes.extend_from_slice(&2i32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes());
    bytes.extend_from_slice(&7i32.to_le_bytes());
    bytes.extend_from_slice(&9i32.to_le_bytes());

    let file = ExoMeshFile::parse(&bytes).expect("parse");
    let out = file.to_bytes();
    assert_eq!(bytes, out, "라운드트립 바이트 불일치");

    // 타입 추출 검증
    let mesh = TopoMesh::from_exo_mesh(&file);
    assert_eq!(mesh.points.len(), 3);
    assert_eq!(mesh.faces.len(), 2);
    assert_eq!(mesh.extra_groups.len(), 1);
    assert_eq!(mesh.extra_groups[0].group_type, group_type::T_0X96);
}

#[test]
fn write_mesh_preserves_extra_groups() {
    let mesh = TopoMesh::new(
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[0, 1, 2]],
    );
    let preserve = vec![RawGroup {
        group_type: 0x99,
        count: 3,
        data: vec![0xAA; 36],
    }];
    let path = std::env::temp_dir().join("zremesher_rs_test_roundtrip.exomesh");
    zremesher::exomesh::write_mesh(&path, &mesh, &preserve).expect("write");
    let file = ExoMeshFile::read_from(&path).expect("read");
    assert_eq!(file.header.point_count, 3);
    assert_eq!(file.header.face_count, 1);
    let mesh2 = TopoMesh::from_exo_mesh(&file);
    assert_eq!(mesh2.points, mesh.points);
    assert_eq!(mesh2.faces, mesh.faces);
    assert_eq!(mesh2.extra_groups.len(), 1);
    assert_eq!(mesh2.extra_groups[0].data, vec![0xAA; 36]);
    std::fs::remove_file(&path).ok();
}

#[test]
fn bad_magic_rejected() {
    let mut bytes = vec![0u8; 64];
    bytes[0..4].copy_from_slice(&0x1234_5678u32.to_le_bytes());
    assert!(ExoMeshFile::parse(&bytes).is_err());
}

#[test]
fn truncated_header_rejected() {
    let bytes = vec![0u8; 10];
    assert!(ExoMeshFile::parse(&bytes).is_err());
}

#[test]
fn header_default_magic() {
    let h = Header::default();
    assert_eq!(h.magic, EXOMESH_MAGIC);
}