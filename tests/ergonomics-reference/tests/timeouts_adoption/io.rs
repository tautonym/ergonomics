use super::*;

fn compare(inputs: [Duration; 4]) -> Result<Values, Failure> {
    let before = original::TransportIoTimeouts::new(inputs[0], inputs[1], inputs[2], inputs[3])
        .map(original_io)
        .map_err(original_failure);
    let direct = adapted::TransportIoTimeouts::new(inputs[0], inputs[1], inputs[2], inputs[3])
        .map(adapted_io)
        .map_err(adapted_failure);
    let named = adapted::TransportIoTimeouts::builder()
        .write(inputs[3])
        .read(inputs[2])
        .handshake(inputs[1])
        .connect(inputs[0])
        .build()
        .map(adapted_io)
        .map_err(adapted_failure);
    assert_eq!(before, direct, "direct inputs: {inputs:?}");
    assert_eq!(before, named, "named inputs: {inputs:?}");
    before
}

#[test]
fn every_io_zero_mask_preserves_the_first_invalid_input() {
    let kinds = [Kind::Connect, Kind::Handshake, Kind::Read, Kind::Write];
    for mask in 0u8..16 {
        let mut inputs = [
            Duration::from_nanos(1),
            Duration::from_nanos(2),
            Duration::from_nanos(3),
            Duration::from_nanos(4),
        ];
        for (index, input) in inputs.iter_mut().enumerate() {
            if mask & (1 << index) != 0 {
                *input = Duration::ZERO;
            }
        }
        let result = compare(inputs);
        if let Some(first_zero) = inputs.iter().position(Duration::is_zero) {
            let error = result.unwrap_err();
            assert_eq!(error.kind, kinds[first_zero], "mask {mask}");
            assert_eq!(error.constraint, Constraint::NonZero);
        } else {
            assert_eq!(result.unwrap()[..4], inputs);
        }
    }
}

#[test]
fn io_accepts_one_nanosecond_and_the_full_duration_range() {
    let minimum = Duration::from_nanos(1);
    let mut cases = vec![[minimum; 4], [Duration::MAX; 4]];
    for index in 0..4 {
        let mut inputs = [minimum; 4];
        inputs[index] = Duration::MAX;
        cases.push(inputs);
    }
    for inputs in cases {
        assert_eq!(compare(inputs).unwrap()[..4], inputs);
    }
}
