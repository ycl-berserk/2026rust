use task::{chunks3, rchunks3};

#[test]
fn empty_and_short() {
    let empty: [i32; 0] = [];
    assert_eq!(chunks3(&empty), (&[][..], &[][..]));
    assert_eq!(rchunks3(&empty), (&[][..], &[][..]));

    let one = [1];
    assert_eq!(chunks3(&one), (&[][..], &[1][..]));
    assert_eq!(rchunks3(&one), (&[1][..], &[][..]));

    let two = [1, 2];
    assert_eq!(chunks3(&two), (&[][..], &[1, 2][..]));
    assert_eq!(rchunks3(&two), (&[1, 2][..], &[][..]));
}

#[test]
fn exact_multiple_has_no_remainder() {
    let data = [1, 2, 3, 4, 5, 6];
    assert_eq!(chunks3(&data), (&[[1, 2, 3], [4, 5, 6]][..], &[][..]));
    assert_eq!(rchunks3(&data), (&[][..], &[[1, 2, 3], [4, 5, 6]][..]));
}

#[test]
fn remainder_positions() {
    let data = [1, 2, 3, 4, 5, 6, 7];
    assert_eq!(chunks3(&data), (&[[1, 2, 3], [4, 5, 6]][..], &[7][..]));
    assert_eq!(rchunks3(&data), (&[1][..], &[[2, 3, 4], [5, 6, 7]][..]));

    let data = [1, 2, 3, 4, 5, 6, 7, 8];
    assert_eq!(chunks3(&data), (&[[1, 2, 3], [4, 5, 6]][..], &[7, 8][..]));
    assert_eq!(rchunks3(&data), (&[1, 2][..], &[[3, 4, 5], [6, 7, 8]][..]));
}

#[test]
fn every_length_from_zero_to_ten() {
    let all: Vec<i32> = (0..10).collect();
    for length in 0..=10 {
        let data = &all[..length];
        let (chunks, remainder) = chunks3(data);
        assert_eq!(chunks.len(), length / 3);
        assert_eq!(remainder.len(), length % 3);
        let mut rebuilt: Vec<i32> = chunks.iter().flatten().copied().collect();
        rebuilt.extend_from_slice(remainder);
        assert_eq!(rebuilt, data);

        let (front, chunks) = rchunks3(data);
        let mut rebuilt: Vec<i32> = front.to_vec();
        for chunk in chunks {
            rebuilt.extend_from_slice(chunk);
        }
        assert_eq!(rebuilt, data);
    }
}

#[test]
fn values_are_in_order() {
    let data = [10, 20, 30, 40, 50, 60, 70];
    let (chunks, remainder) = chunks3(&data);
    assert_eq!(chunks[0], [10, 20, 30]);
    assert_eq!(chunks[1], [40, 50, 60]);
    assert_eq!(remainder, [70]);

    let (front, chunks) = rchunks3(&data);
    assert_eq!(front, [10]);
    assert_eq!(chunks[0], [20, 30, 40]);
    assert_eq!(chunks[1], [50, 60, 70]);
}

