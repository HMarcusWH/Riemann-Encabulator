//! Exact costs of supplied finite rooted binary mathematical trees.
//!
//! Only static finite scalar identities are evaluated. No recursive stack,
//! hidden allocation, or construction of application-specific trees is used.

use crate::{rational::Rational, Error};

/// A leaf or a binary fork in a flat, parent-before-child tree.
/// A node alone does not establish a valid topology.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node {
    Leaf(Rational),
    Fork {
        cost: Rational,
        left: usize,
        right: usize,
    },
}

/// Validate a nonempty tree rooted at index zero, and write node depths.
/// Every child must have a strictly greater index than its parent, and every
/// nonroot node must have exactly one parent. `depths.len()` must equal
/// `nodes.len()`. A length error leaves the workspace unchanged; on other
/// errors discard its contents. Successful validation is O(n) with O(n)
/// caller workspace and O(1) auxiliary storage.
pub fn validate(nodes: &[Node], depths: &mut [usize]) -> Result<(), Error> {
    if depths.len() != nodes.len() {
        return Err(Error::DimensionMismatch);
    }
    if nodes.is_empty() {
        return Err(Error::InvalidDomain);
    }
    depths.fill(usize::MAX);
    depths[0] = 0;
    for (i, node) in nodes.iter().enumerate() {
        let depth = depths[i];
        if depth == usize::MAX {
            return Err(Error::InvalidDomain);
        }
        if let Node::Fork { left, right, .. } = *node {
            let child_depth = depth.checked_add(1).ok_or(Error::Overflow)?;
            if child_depth == usize::MAX {
                return Err(Error::Overflow);
            }
            for child in [left, right] {
                if child <= i || child >= nodes.len() || depths[child] != usize::MAX {
                    return Err(Error::InvalidDomain);
                }
                depths[child] = child_depth;
            }
        }
    }
    Ok(())
}

/// Evaluate the exact finite tree value with an eligibility delay measured
/// from the root. Leaves are eligible at every delay. At a fork before the
/// delay, take the maximum of its two child values; at an eligible fork take
/// the minimum of its cost and that maximum.
///
/// Both workspaces must have exactly one entry per node. Length errors leave
/// both unchanged; a topology error can modify depths but not values. On any
/// error neither workspace is an accepted result. On success `values[0]`
/// equals the return value. No recursion or delay-sized allocation is needed.
pub fn value(
    nodes: &[Node],
    delay: usize,
    depths: &mut [usize],
    values: &mut [Rational],
) -> Result<Rational, Error> {
    if depths.len() != nodes.len() || values.len() != nodes.len() {
        return Err(Error::DimensionMismatch);
    }
    validate(nodes, depths)?;
    for (i, node) in nodes.iter().enumerate().rev() {
        let v = match *node {
            Node::Leaf(cost) => cost,
            Node::Fork { cost, left, right } => {
                let children = values[left].max(values[right]);
                if depths[i] >= delay {
                    cost.min(children)
                } else {
                    children
                }
            }
        };
        values[i] = v;
    }
    Ok(values[0])
}

/// Exact Boolean complete-cover predicate, including equality at the limit.
/// The workspace and error contracts are those of [`value`].
pub fn can_cover(
    nodes: &[Node],
    limit: Rational,
    delay: usize,
    depths: &mut [usize],
    values: &mut [Rational],
) -> Result<bool, Error> {
    Ok(value(nodes, delay, depths, values)? <= limit)
}

/// Exact Boolean strict high-path predicate. A cost equal to the limit is
/// not strictly high. The workspace and error contracts are those of [`value`].
pub fn has_high_path(
    nodes: &[Node],
    limit: Rational,
    delay: usize,
    depths: &mut [usize],
    values: &mut [Rational],
) -> Result<bool, Error> {
    Ok(limit < value(nodes, delay, depths, values)?)
}
