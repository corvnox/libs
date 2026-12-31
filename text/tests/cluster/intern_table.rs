// SPDX-License-Identifier: GPL-3.0-or-later

//! Cluster intern table and byte-length bound tests.

use corvnox_text::{Cluster, ClusterTable};

#[test]
fn cluster_table_dedupes_by_text() {
    let mut table = ClusterTable::new();
    assert!(table.is_empty());
    assert_eq!(table.len(), 0);
    assert!(table.get(0).is_none());

    let first = table.intern(Cluster::new('a'));
    assert_eq!(first, 0);
    let again = table.intern(Cluster::new('a'));
    assert_eq!(again, 0);
    assert_eq!(table.len(), 1);

    let second = table.intern(Cluster::new('b'));
    assert_eq!(second, 1);
    assert_eq!(table.len(), 2);
    assert_eq!(table.get(1).map(Cluster::text), Some("b"));

    let mut joined = Cluster::new('e');
    assert!(joined.try_push('\u{0301}'));
    let third = table.intern(joined.clone());
    assert_eq!(third, 2);
    assert_eq!(table.intern(joined), 2);
    assert_eq!(table.len(), 3);
    assert_eq!(table.get(2).map(Cluster::width), Some(1));
    assert!(table.get(9).is_none());
}

#[test]
fn cluster_length_is_bounded() {
    let mut cluster = Cluster::new('a');
    let combining = '\u{0301}';
    for _ in 0..100 {
        let _ = cluster.try_push(combining);
    }
    assert_eq!(cluster.text().len(), 63);
    assert!(cluster.text().len() <= 64);
}
