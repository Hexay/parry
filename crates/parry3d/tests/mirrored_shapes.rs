use parry3d::math::Vector;
use parry3d::shape::{Cone, Cuboid, Cylinder};

#[test]
fn mirrored_primitives() {
    let cuboid = Cuboid::new(Vector::new(1.0, 2.0, 3.0));
    let cylinder = Cylinder::new(1.0, 2.0);
    let cone = Cone::new(1.0, 2.0);

    for scale in [
        Vector::new(-3.0, 2.0, 3.0),
        Vector::new(-3.0, 2.0, -3.0),
        Vector::new(3.0, 2.0, -3.0),
    ] {
        let abs = scale.abs();
        assert_eq!(cuboid.scaled(scale), cuboid.scaled(abs));

        let mirrored = cone.scaled(scale, 8).unwrap().left().unwrap();
        assert_eq!(mirrored, Cone::new(2.0, 6.0));

        for scale in [scale, Vector::new(scale.x, -scale.y, scale.z)] {
            let mirrored = cylinder.scaled(scale, 8).unwrap().left().unwrap();
            assert_eq!(mirrored, Cylinder::new(2.0, 6.0));
        }
    }
}
