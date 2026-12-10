// Slice model of the same frame. u32 represents a bounded subset of Pie Nat.
fn add_marker(marker: u32, payload: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(payload.len() + 1);
    result.push(marker);
    result.extend_from_slice(payload);
    result
}

fn retag(marker: u32, frame: &[u32]) -> Option<Vec<u32>> {
    let (_, payload) = frame.split_first()?;
    Some(add_marker(marker, payload))
}

fn main() {
    let result = retag(7, &[2, 4, 9]).expect("nonempty example");
    println!("{}", result.iter().map(u32::to_string).collect::<Vec<_>>().join(" "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_fixed_cases() {
        assert_eq!(retag(7, &[]), None);
        assert_eq!(add_marker(7, &[]), [7]);
        assert_eq!(retag(7, &[2, 4, 9]), Some(vec![7, 4, 9]));
    }

    #[test]
    fn payload_preservation_for_binary_payloads() {
        for n in 0..=8 {
            for bits in 0..(1u32 << n) {
                let payload: Vec<_> = (0..n).map(|i| (bits >> i) & 1).collect();
                let frame = add_marker(9, &payload);
                for marker in [0, 7, u32::MAX] {
                    let changed = retag(marker, &frame).unwrap();
                    assert_eq!(changed.len(), n + 1);
                    assert_eq!(changed[0], marker);
                    assert_eq!(&changed[1..], payload.as_slice());
                    assert_eq!(frame[0], 9);
                }
            }
        }
    }
}
