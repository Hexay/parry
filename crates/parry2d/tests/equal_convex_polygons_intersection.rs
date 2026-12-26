use parry2d::math::Vector;
use parry2d::transformation;

#[test]
fn equal_polygons() {
    let mut res = Vec::new();
    let poly = [
        Vector::ZERO,
        Vector::new(0.1, 0.0),
        Vector::new(0.1, 0.1),
        Vector::new(0.0, 0.1),
    ];

    transformation::convex_polygons_intersection_points(&poly, &poly, &mut res);

    assert_eq!(res, poly);
}
