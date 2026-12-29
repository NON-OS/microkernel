// NONOS Operating System (AGPL-3.0-or-later)
//! ADT trees for the tests, written as iBoot lays them out, with an M5's
//! (t8142) shape and values.

/// A node to write: properties, then children.
#[derive(Clone)]
pub struct N {
    pub props: Vec<(&'static str, Vec<u8>)>,
    pub children: Vec<N>,
}

pub fn node(name: &str, mut props: Vec<(&'static str, Vec<u8>)>, children: Vec<N>) -> N {
    let mut v = name.as_bytes().to_vec();
    v.push(0);
    props.insert(0, ("name", v));
    N { props, children }
}

pub fn write(n: &N, out: &mut Vec<u8>) {
    out.extend_from_slice(&(n.props.len() as u32).to_le_bytes());
    out.extend_from_slice(&(n.children.len() as u32).to_le_bytes());
    for (name, value) in &n.props {
        let mut field = [0u8; 32];
        field[..name.len()].copy_from_slice(name.as_bytes());
        out.extend_from_slice(&field);
        out.extend_from_slice(&(value.len() as u32).to_le_bytes());
        out.extend_from_slice(value);
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
    }
    for c in &n.children {
        write(c, out);
    }
}

mod m5;
pub use m5::m5_tree;

pub fn u32v(v: u32) -> Vec<u8> {
    v.to_le_bytes().to_vec()
}

pub fn u64s(vals: &[u64]) -> Vec<u8> {
    vals.iter().flat_map(|v| v.to_le_bytes()).collect()
}

pub fn strs(vals: &[&str]) -> Vec<u8> {
    vals.iter().flat_map(|s| s.bytes().chain(std::iter::once(0))).collect()
}

pub fn bytes(tree: &N) -> Vec<u8> {
    let mut out = Vec::new();
    write(tree, &mut out);
    out
}

pub fn m5() -> Vec<u8> {
    bytes(&m5_tree())
}

/// The node at `path` below `tree`, by name, to edit before writing.
pub fn at<'a>(tree: &'a mut N, path: &[&str]) -> &'a mut N {
    path.iter().fold(tree, |n, name| {
        let want = format!("{name}\0").into_bytes();
        n.children.iter_mut().find(|c| c.props[0].1 == want).expect("fixture path")
    })
}

/// Replace or add property `name` of `n`.
pub fn set(n: &mut N, name: &'static str, value: Vec<u8>) {
    match n.props.iter_mut().find(|p| p.0 == name) {
        Some(p) => p.1 = value,
        None => n.props.push((name, value)),
    }
}
