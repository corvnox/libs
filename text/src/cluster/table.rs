// SPDX-License-Identifier: GPL-3.0-or-later

//! Cluster intern table with stable numeric identifiers.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use corvnox_types::{ErrorCode, ProtocolError};

use super::value::Cluster;

/// An intern table that assigns stable `u32` identifiers to clusters.
#[derive(Clone, Debug, Default)]
pub struct ClusterTable {
    clusters: Vec<Cluster>,
    index: BTreeMap<String, u32>,
}

impl ClusterTable {
    /// Creates an empty cluster table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Interns a cluster, returning an existing id when its text is known.
    ///
    /// Returns [`ErrorCode::LimitExceeded`] if the `u32` id space is exhausted.
    pub fn try_intern(&mut self, cluster: Cluster) -> corvnox_types::Result<u32> {
        if let Some(&id) = self.index.get(cluster.text()) {
            return Ok(id);
        }
        let id = u32::try_from(self.clusters.len()).map_err(|_| {
            ProtocolError::new(ErrorCode::LimitExceeded, "cluster id space exhausted")
        })?;
        let key = String::from(cluster.text());
        self.index.insert(key, id);
        self.clusters.push(cluster);
        Ok(id)
    }

    /// Interns a cluster, returning an existing id when its text is known.
    pub fn intern(&mut self, cluster: Cluster) -> u32 {
        self.try_intern(cluster).unwrap_or(u32::MAX)
    }

    /// Returns the cluster for `id`, if it exists.
    #[must_use]
    pub fn get(&self, id: u32) -> Option<&Cluster> {
        let index = usize::try_from(id).ok()?;
        self.clusters.get(index)
    }

    /// Returns the number of interned clusters.
    #[must_use]
    pub fn len(&self) -> usize {
        self.clusters.len()
    }

    /// Returns `true` when the table has no clusters.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.clusters.is_empty()
    }
}
