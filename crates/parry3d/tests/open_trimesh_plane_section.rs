use parry3d::math::{Real, Vector};
use parry3d::query::IntersectResult;
use parry3d::shape::TriMesh;

#[test]
fn section_of_open_mesh_is_complete() {
    let n = 6;
    let vertices: Vec<_> = (0..=n)
        .flat_map(|i| (0..=n).map(move |j| Vector::new(i as Real, 0.0, j as Real)))
        .collect();
    let mut indices = vec![];
    for i in 0..n {
        for j in 0..n {
            let a = i * (n + 1) + j;
            indices.push([a, a + 1, a + n + 2]);
            indices.push([a, a + n + 2, a + n + 1]);
        }
    }

    // The section must not depend on the order of the triangles.
    for step in [1, 5, 7, 11, 13, 17, 19, 23, 25, 29, 31, 35] {
        for start in 0..indices.len() {
            let shuffled = (0..indices.len())
                .map(|i| indices[(start + i * step) % indices.len()])
                .collect();
            let mesh = TriMesh::new(vertices.clone(), shuffled).unwrap();
            let IntersectResult::Intersect(section) =
                mesh.canonical_intersection_with_plane(0, 2.5, 1.0e-5)
            else {
                panic!("the plane intersects the mesh");
            };
            let length: Real = section.segments().map(|s| s.length()).sum();
            assert_eq!(section.num_segments(), 12);
            assert!((length - n as Real).abs() < 1.0e-4);
        }
    }
}
