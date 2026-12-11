//! A measurement result requires both initialized keys and a complete image.

#[path = "../../src/kernel_verify/size.rs"]
mod size;

use size::{measurement_ready, MIN_KERNEL_SIZE};

#[test]
fn the_measurement_requires_both_inputs() {
    assert_eq!(measurement_ready(true, MIN_KERNEL_SIZE), Ok(()));
    assert_eq!(measurement_ready(true, MIN_KERNEL_SIZE + 1), Ok(()));
    assert_eq!(
        measurement_ready(true, MIN_KERNEL_SIZE - 1),
        Err("kernel too small for measurement")
    );
    for bytes in [0, MIN_KERNEL_SIZE, usize::MAX] {
        assert_eq!(
            measurement_ready(false, bytes),
            Err("kernel measurement initialization failed")
        );
    }
}
