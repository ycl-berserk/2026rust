use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq)]
pub enum PathError {
    NegativeCycle,
}

pub fn shortest_path(
    n: usize,
    edges: &[(u32, u32, i64)],
    source: u32,
    target: u32,
) -> Result<Option<i64>, PathError> {
    if source as usize >= n || target as usize >= n {
        return Ok(None);
    }
    if source == target {
        return Ok(Some(0));
    }

    let has_negative = edges.iter().any(|&(_, _, weight)| weight < 0);
    if !has_negative {
        return Ok(dijkstra(n, edges, source, target));
    }
    bellman_ford(n, edges, source, target)
}

fn dijkstra(
    n: usize,
    edges: &[(u32, u32, i64)],
    source: u32,
    target: u32,
) -> Option<i64> {
    let mut graph: Vec<Vec<(usize, i64)>> = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        graph[u as usize].push((v as usize, w));
    }

    let mut dist = vec![i64::MAX; n];
    let mut heap = BinaryHeap::new();
    dist[source as usize] = 0;
    heap.push((Reverse(0i64), source as usize));

    while let Some((Reverse(d), u)) = heap.pop() {
        if d != dist[u] {
            continue;
        }
        if u == target as usize {
            return Some(d);
        }
        for &(v, w) in &graph[u] {
            let next = d.saturating_add(w);
            if next < dist[v] {
                dist[v] = next;
                heap.push((Reverse(next), v));
            }
        }
    }
    None
}

fn bellman_ford(
    n: usize,
    edges: &[(u32, u32, i64)],
    source: u32,
    target: u32,
) -> Result<Option<i64>, PathError> {
    let mut dist = vec![i64::MAX; n];
    dist[source as usize] = 0;

    for _ in 0..n.saturating_sub(1) {
        let mut changed = false;
        for &(u, v, w) in edges {
            let u = u as usize;
            let v = v as usize;
            if dist[u] == i64::MAX {
                continue;
            }
            let next = dist[u].saturating_add(w);
            if next < dist[v] {
                dist[v] = next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    for &(u, v, w) in edges {
        let u = u as usize;
        let v = v as usize;
        if dist[u] != i64::MAX && dist[u].saturating_add(w) < dist[v] {
            return Err(PathError::NegativeCycle);
        }
    }

    if dist[target as usize] == i64::MAX {
        Ok(None)
    } else {
        Ok(Some(dist[target as usize]))
    }
}
