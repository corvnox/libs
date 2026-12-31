// SPDX-License-Identifier: GPL-3.0-or-later

//! Basic cluster joining for marks, ZWJ, VS16 and regional indicators.

use corvnox_text::Cluster;

#[test]
fn clusters_join_combining_marks() {
    let mut cluster = Cluster::new('e');
    assert_eq!((cluster.text(), cluster.width()), ("e", 1));
    assert!(cluster.try_push('\u{0301}'));
    assert_eq!((cluster.text(), cluster.width()), ("e\u{0301}", 1));

    let standalone = Cluster::new('\u{0301}');
    assert_eq!((standalone.text(), standalone.width()), ("\u{0301}", 1));
}

#[test]
fn clusters_join_zwj_and_vs16_and_reject_others() {
    let mut emoji = Cluster::new('👩');
    assert_eq!(emoji.width(), 2);
    assert!(emoji.try_push('\u{200D}'));
    assert!(emoji.try_push('💻'));
    assert_eq!((emoji.text(), emoji.width()), ("👩\u{200D}💻", 2));

    let mut heart = Cluster::new('\u{2764}');
    assert_eq!(heart.width(), 1);
    assert!(heart.try_push('\u{FE0F}'));
    assert_eq!((heart.text(), heart.width()), ("\u{2764}\u{FE0F}", 2));

    let mut plain = Cluster::new('a');
    assert_eq!(plain.width(), 1);
    assert!(plain.try_push('\u{FE0E}'));
    assert_eq!((plain.text(), plain.width()), ("a\u{FE0E}", 1));
    assert!(!plain.try_push('b'));
    assert_eq!((plain.text(), plain.width()), ("a\u{FE0E}", 1));
}

#[test]
fn clusters_join_regional_indicator_pair_only() {
    let mut flag = Cluster::new('\u{1F1E6}');
    assert_eq!(flag.width(), 2);
    assert!(flag.try_push('\u{1F1E7}'));
    assert_eq!((flag.text(), flag.width()), ("\u{1F1E6}\u{1F1E7}", 2));
    assert!(!flag.try_push('\u{1F1E8}'));
    assert_eq!(flag.text(), "\u{1F1E6}\u{1F1E7}");
}
