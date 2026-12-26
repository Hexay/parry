use parry3d::math::Vector;
use parry3d::shape::ConvexPolyhedron;

#[test]
fn normals_are_orthogonal_to_the_scaled_faces() {
    let points = [
        Vector::ZERO,
        Vector::new(1.0, 0.0, 0.0),
        Vector::new(0.0, 1.0, 0.0),
        Vector::new(0.0, 0.0, 1.0),
    ];
    let hull = ConvexPolyhedron::from_convex_hull(&points).unwrap();
    let scaled = hull.scaled(Vector::new(4.0, 1.0, 0.5)).unwrap();
    let points = scaled.points();
    let vertex_ids = scaled.vertices_adj_to_face();

    for face in scaled.faces() {
        let first = face.first_vertex_or_edge as usize;
        let ids = &vertex_ids[first..first + face.num_vertices_or_edges as usize];
        for id in ids {
            let edge = points[*id as usize] - points[ids[0] as usize];
            assert!(edge.dot(face.normal).abs() < 1.0e-5, "{:?}", face.normal);
        }
    }
}
