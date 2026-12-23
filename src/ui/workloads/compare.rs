use crate::watchers::NodeItem;
use std::cmp::Ordering;
use std::net::IpAddr;

pub(super) fn usage(a: &Option<f32>, b: &Option<f32>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => a.total_cmp(b),
        _ => a.is_some().cmp(&b.is_some()),
    }
}

pub(super) fn taint_count<T>(a: &Option<Vec<T>>, b: &Option<Vec<T>>) -> Ordering {
    a.as_ref()
        .map_or(0, Vec::len)
        .cmp(&b.as_ref().map_or(0, Vec::len))
}

pub(super) fn label_count(a: &[String], b: &[String]) -> Ordering {
    a.len().cmp(&b.len())
}

pub fn node_pressure(node: &NodeItem) -> (bool, bool) {
    let mut disk = false;
    let mut memory = false;
    for taint in node.taints.iter().flatten() {
        if taint.effect == "NoSchedule" && taint.value.as_deref().unwrap_or_default().is_empty() {
            match taint.key.as_str() {
                "node.kubernetes.io/disk-pressure" => disk = true,
                "node.kubernetes.io/memory-pressure" => memory = true,
                _ => {}
            }
        }
    }
    (disk, memory)
}

pub(super) fn node_status(a: &NodeItem, b: &NodeItem) -> Ordering {
    a.status
        .cmp(&b.status)
        .then_with(|| a.scheduling_disabled.cmp(&b.scheduling_disabled))
        .then_with(|| node_pressure(a).cmp(&node_pressure(b)))
}

// Compare digit runs by magnitude without parsing arbitrary version components into integers.
fn parts(value: &str) -> impl Iterator<Item = (usize, &[u8])> {
    value
        .as_bytes()
        .chunk_by(|a, b| a.is_ascii_digit() == b.is_ascii_digit())
        .map(|part| {
            if part[0].is_ascii_digit() {
                let start = part
                    .iter()
                    .position(|&byte| byte != b'0')
                    .unwrap_or(part.len() - 1);
                (part.len() - start, &part[start..])
            } else {
                (0, part)
            }
        })
}

pub(super) fn numeric_text(a: &Option<String>, b: &Option<String>) -> Ordering {
    parts(a.as_deref().unwrap_or_default()).cmp(parts(b.as_deref().unwrap_or_default()))
}

pub(super) fn addresses(a: &str, b: &str) -> Ordering {
    fn keys(value: &str) -> impl Iterator<Item = Result<IpAddr, &str>> {
        value.split(", ").map(|s| s.parse().map_err(|_| s))
    }
    keys(a).cmp(keys(b))
}

pub(super) fn ports(a: &str, b: &str) -> Ordering {
    // Services use port/protocol➡target; Endpoints use name:port.
    fn numbers(value: &str) -> impl Iterator<Item = Option<u16>> + '_ {
        value.split(", ").map(|entry| {
            let port = entry.split_once('/').map_or(entry, |(port, _)| port);
            port.rsplit(':').next()?.parse().ok()
        })
    }
    numbers(a)
        .cmp(numbers(b))
        .then_with(|| parts(a).cmp(parts(b)))
}
