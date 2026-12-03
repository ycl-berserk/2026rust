use std::time::Instant;
use task::{shortest_path, PathError};

#[test]
fn simple_positive_graph() {
    let edges = vec![(0, 1, 4), (0, 2, 1), (2, 1, 1), (1, 3, 1)];
    assert_eq!(shortest_path(4, &edges, 0, 3), Ok(Some(3)));
}

#[test]
fn negative_edge_without_cycle() {
    let edges = vec![(0, 1, 4), (0, 2, 1), (2, 1, -2), (1, 3, 1)];
    assert_eq!(shortest_path(4, &edges, 0, 3), Ok(Some(0)));
}

#[test]
fn reachable_negative_cycle() {
    let edges = vec![(0, 1, 1), (1, 2, -3), (2, 1, 1), (2, 3, 1)];
    assert_eq!(
        shortest_path(4, &edges, 0, 3),
        Err(PathError::NegativeCycle)
    );
}

#[test]
fn unreachable_negative_cycle_is_ignored() {
    let edges = vec![(0, 1, 2), (2, 3, -1), (3, 2, -1)];
    assert_eq!(shortest_path(4, &edges, 0, 1), Ok(Some(2)));
    assert_eq!(shortest_path(4, &edges, 0, 3), Ok(None));
}

#[test]
fn unreachable_and_out_of_bounds() {
    let edges = vec![(0, 1, 1)];
    assert_eq!(shortest_path(3, &edges, 0, 2), Ok(None));
    assert_eq!(shortest_path(3, &edges, 5, 2), Ok(None));
}

#[test]
fn large_nonnegative_graph_is_fast() {
    let n = 20_000usize;
    let mut edges = Vec::new();
    for i in 0..(n - 1) {
        edges.push((i as u32, (i + 1) as u32, 1));
    }
    let mut state = 0x1234_5678_9abc_def0u64;
    while edges.len() < 80_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let u = (state as usize) % (n - 1);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = (state as usize) % n;
        if v > u {
            edges.push((u as u32, v as u32, 1 + (state % 9) as i64));
        }
    }

    let start = Instant::now();
    let answer = shortest_path(n, &edges, 0, (n - 1) as u32);
    let elapsed = start.elapsed();

    assert!(answer.is_ok());
    assert!(elapsed.as_secs_f64() < 5.0, "too slow: {elapsed:?}");
}
