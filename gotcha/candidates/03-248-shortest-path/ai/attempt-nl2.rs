use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub enum PathError {
    NegativeCycle,
}

const INF: i128 = i128::MAX / 4;

fn to_i64(d: i128) -> Option<i64> {
    if d == INF {
        None
    } else if d >= i64::MAX as i128 {
        Some(i64::MAX)
    } else if d <= i64::MIN as i128 {
        Some(i64::MIN)
    } else {
        Some(d as i64)
    }
}

fn bellman(
    n: usize,
    off: &[usize],
    adj: &[(u32, i64)],
    order: &[usize],
    s: usize,
    t: usize,
) -> Result<Option<i64>, PathError> {
    let mut dist = vec![INF; n];
    dist[s] = 0;
    let rounds = order.len();
    let mut changed = false;
    for _ in 0..rounds {
        changed = false;
        for &u in order {
            let du = dist[u];
            if du == INF {
                continue;
            }
            for &(v, w) in &adj[off[u]..off[u + 1]] {
                let v = v as usize;
                let nd = du + (w as i128);
                if nd < dist[v] {
                    dist[v] = nd;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    if changed {
        return Err(PathError::NegativeCycle);
    }
    Ok(to_i64(dist[t]))
}

pub fn shortest_path(
    n: usize,
    edges: &[(u32, u32, i64)],
    source: u32,
    target: u32,
) -> Result<Option<i64>, PathError> {
    let s = source as usize;
    let t = target as usize;
    if n == 0 || s >= n || t >= n {
        return Ok(None);
    }

    let mut off = vec![0usize; n + 1];
    for &(u, v, _) in edges {
        let ui = u as usize;
        let vi = v as usize;
        if ui < n && vi < n {
            off[ui + 1] += 1;
        }
    }
    for i in 0..n {
        off[i + 1] += off[i];
    }
    let m = off[n];
    let mut cursor = off[..n].to_vec();
    let mut adj: Vec<(u32, i64)> = vec![(0, 0); m];
    for &(u, v, w) in edges {
        let ui = u as usize;
        let vi = v as usize;
        if ui < n && vi < n {
            let p = cursor[ui];
            adj[p] = (v, w);
            cursor[ui] += 1;
        }
    }
    drop(cursor);

    let mut seen = vec![false; n];
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut stack: Vec<usize> = Vec::with_capacity(n);
    seen[s] = true;
    stack.push(s);
    while let Some(u) = stack.pop() {
        order.push(u);
        for &(v, _) in &adj[off[u]..off[u + 1]] {
            let v = v as usize;
            if !seen[v] {
                seen[v] = true;
                stack.push(v);
            }
        }
    }
    let reach = order.len();
    let mut reach_edges = 0usize;
    for &u in &order {
        reach_edges += off[u + 1] - off[u];
    }

    let limit = reach as u32;
    let size = (reach + reach_edges) as u64;
    let budget = 4u64.saturating_mul(size).saturating_add(4096);
    let bf_ok = (reach as u64).saturating_mul(size) <= 80_000_000;

    let mut dist = vec![INF; n];
    let mut cnt = vec![0u32; n];
    let mut in_q = vec![false; n];
    let mut queue: VecDeque<usize> = VecDeque::with_capacity(n);
    dist[s] = 0;
    in_q[s] = true;
    queue.push_back(s);
    let mut work = 0u64;

    while let Some(u) = queue.pop_front() {
        in_q[u] = false;
        let du = dist[u];
        let cu = cnt[u];
        for &(v, w) in &adj[off[u]..off[u + 1]] {
            let v = v as usize;
            let nd = du + (w as i128);
            if nd < dist[v] {
                dist[v] = nd;
                let cv = cu + 1;
                cnt[v] = cv;
                if cv >= limit {
                    return Err(PathError::NegativeCycle);
                }
                if !in_q[v] {
                    in_q[v] = true;
                    queue.push_back(v);
                }
                work += 1;
                if work > budget && bf_ok {
                    return bellman(n, &off, &adj, &order, s, t);
                }
            }
        }
    }

    Ok(to_i64(dist[t]))
}
