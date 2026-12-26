use parry3d::math::{Real, Vector};
use parry3d::query::PointQuery;
use parry3d::shape::Ball;

#[test]
fn center_is_projected_on_the_surface() {
    let ball = Ball::new(2.0);
    let projection = ball.project_local_point(Vector::ZERO, false);
    assert!(projection.is_inside);
    assert_eq!(projection.point.length(), 2.0 as Real);

    let projection = ball.project_local_point(Vector::ZERO, true);
    assert_eq!(projection.point, Vector::ZERO);
}
