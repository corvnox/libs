// SPDX-License-Identifier: GPL-3.0-or-later

//! ZWJ families, variation selectors and byte-length bounds.

use corvnox_text::Cluster;

#[test]
fn zwj_family_sequence_stays_one_width_two_cluster() {
    let mut family = Cluster::new('👨');
    for ch in ['\u{200D}', '👩', '\u{200D}', '👧', '\u{200D}', '👦'] {
        assert!(family.try_push(ch));
        assert_eq!(family.width(), 2);
    }
    assert_eq!(family.text(), "👨\u{200D}👩\u{200D}👧\u{200D}👦");
    assert_eq!(family.width(), 2);
}

#[test]
fn vs15_stays_narrow_and_vs16_never_lowers_width() {
    let mut heart = Cluster::new('\u{2764}');
    assert!(heart.try_push('\u{FE0E}'));
    assert_eq!((heart.text(), heart.width()), ("\u{2764}\u{FE0E}", 1));
    assert!(heart.try_push('\u{FE0F}'));
    assert_eq!(
        (heart.text(), heart.width()),
        ("\u{2764}\u{FE0E}\u{FE0F}", 2)
    );

    let mut wide = Cluster::new('😀');
    assert_eq!(wide.width(), 2);
    assert!(wide.try_push('\u{FE0F}'));
    assert_eq!((wide.text(), wide.width()), ("😀\u{FE0F}", 2));

    let mut modded = Cluster::new('👍');
    assert!(modded.try_push('🏽'));
    assert!(modded.try_push('\u{FE0F}'));
    assert_eq!((modded.text(), modded.width()), ("👍🏽\u{FE0F}", 2));
}

#[test]
fn byte_cap_counts_utf8_and_rejects_without_mutation() {
    let mut cluster = Cluster::new('\u{1F44D}');
    assert_eq!(cluster.text().len(), 4);
    for _ in 0..30 {
        assert!(cluster.try_push('\u{0301}'));
    }
    assert_eq!(cluster.text().len(), 64);
    assert_eq!(cluster.width(), 2);

    let before = (String::from(cluster.text()), cluster.width());
    for ch in ['a', '\u{0301}', '🏽', '\u{E0067}'] {
        assert!(!cluster.try_push(ch));
        assert_eq!((String::from(cluster.text()), cluster.width()), before);
    }
}
