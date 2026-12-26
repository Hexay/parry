use parry3d::math::Vector;
use parry3d::shape::{TriMesh, TriMeshFlags};

#[test]
fn reversed_mesh_has_the_same_edge_normals_as_a_new_one() {
    let vertices = vec![Vector::ZERO, Vector::X, Vector::Y, Vector::Z];
    let inward = vec![[2, 0, 1], [1, 0, 3], [3, 0, 2], [2, 1, 3]];

    let mut mesh = TriMesh::with_flags(vertices, inward, TriMeshFlags::ORIENTED).unwrap();
    mesh.reverse();
    let rebuilt = TriMesh::with_flags(
        mesh.vertices().to_vec(),
        mesh.indices().to_vec(),
        TriMeshFlags::ORIENTED,
    )
    .unwrap();

    let normals = &mesh.pseudo_normals().unwrap().edges_pseudo_normal;
    let expected = &rebuilt.pseudo_normals().unwrap().edges_pseudo_normal;
    for (n1, n2) in normals.iter().flatten().zip(expected.iter().flatten()) {
        assert!((*n1 - *n2).length() < 1.0e-5, "{n1:?}, expected {n2:?}");
    }
}
