// SPDX-License-Identifier: GPL-3.0-or-later

//! Cluster push bounds and rejection inertness.

use corvnox_text::Cluster;

use crate::generator::{ALPHABET, Lcg};

#[test]
fn cluster_pushes_stay_bounded_and_rejections_are_inert() {
    let mut rng = Lcg(0xF00D_CAFE_1234_5678);
    for _ in 0..48 {
        let start = ALPHABET[rng.index(ALPHABET.len())];
        let mut cluster = Cluster::new(start);
        assert_eq!(cluster.text().chars().count(), 1);
        assert!(cluster.text().len() <= 64);
        assert!((1..=2).contains(&cluster.width()));

        let mut pushes = 1 + rng.index(80);
        while pushes > 0 {
            pushes -= 1;
            let ch = ALPHABET[rng.index(ALPHABET.len())];
            let before_text = String::from(cluster.text());
            let before_width = cluster.width();
            let before_len = cluster.text().len();
            if cluster.try_push(ch) {
                assert_eq!(cluster.text().len(), before_len + ch.len_utf8());
                assert!(cluster.text().len() <= 64);
                assert!((1..=2).contains(&cluster.width()));
                assert!(cluster.width() >= before_width);
            } else {
                assert_eq!(cluster.text(), before_text);
                assert_eq!(cluster.width(), before_width);
                assert_eq!(cluster.text().len(), before_len);
            }
        }
    }
}
