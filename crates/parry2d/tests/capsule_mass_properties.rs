use parry2d::math::{Real, Vector};
use parry2d::shape::{Capsule, Shape};

#[test]
fn capsule_inertia_matches_numeric_integration() {
    let (half_height, radius) = (1.0f64, 1.0f64);
    let capsule = Capsule::new(
        Vector::new(0.0, -half_height as Real),
        Vector::new(0.0, half_height as Real),
        radius as Real,
    );

    let steps = 1000;
    let (width, height) = (radius, half_height + radius);
    let cell_area = (2.0 * width / steps as f64) * (2.0 * height / steps as f64);
    let mut expected = 0.0;
    for i in 0..steps {
        for j in 0..steps {
            let x = ((i as f64 + 0.5) / steps as f64 * 2.0 - 1.0) * width;
            let y = ((j as f64 + 0.5) / steps as f64 * 2.0 - 1.0) * height;
            let past_end = (y.abs() - half_height).max(0.0);
            if x * x + past_end * past_end <= radius * radius {
                expected += (x * x + y * y) * cell_area;
            }
        }
    }

    let inertia = capsule.mass_properties(1.0).principal_inertia() as f64;
    assert!(
        (inertia - expected).abs() < 0.01,
        "{inertia}, expected {expected}"
    );
}
