// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_text::{Cluster, char_width, is_zero_width};

#[test]
fn keycap_sequences_use_vs16_and_combining_enclosure() {
    let mut one = Cluster::new('1');
    assert_eq!(one.width(), 1);
    assert!(one.try_push('\u{FE0F}'));
    assert!(one.try_push('\u{20E3}'));
    assert_eq!((one.text(), one.width()), ("1\u{FE0F}\u{20E3}", 2));

    let mut hash = Cluster::new('#');
    assert!(hash.try_push('\u{FE0F}'));
    assert!(hash.try_push('\u{20E3}'));
    assert_eq!((hash.text(), hash.width()), ("#\u{FE0F}\u{20E3}", 2));

    let mut bare = Cluster::new('1');
    assert!(bare.try_push('\u{20E3}'));
    assert_eq!((bare.text(), bare.width()), ("1\u{20E3}", 1));
}

#[test]
fn tag_sequences_join_as_zero_width_and_keep_flag_width() {
    let mut england = Cluster::new('\u{1F3F4}');
    assert_eq!(england.width(), 2);
    for tag in [
        '\u{E0067}',
        '\u{E0062}',
        '\u{E0065}',
        '\u{E006E}',
        '\u{E0067}',
        '\u{E007F}',
    ] {
        assert!(england.try_push(tag));
    }
    assert_eq!(
        england.text(),
        "\u{1F3F4}\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}"
    );
    assert_eq!(england.width(), 2);
    assert_eq!(england.text().len(), 4 + 6 * 4);
    assert!(england.try_push('\u{FE0F}'));
    assert_eq!((england.text().len(), england.width()), (4 + 6 * 4 + 3, 2));
    let before = String::from(england.text());
    assert!(!england.try_push('a'));
    assert_eq!(england.text(), before);
}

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

#[test]
fn width_table_helpers_agree_on_sequence_scalars() {
    for ch in [
        '\n',
        '\u{0301}',
        '\u{FE0E}',
        '\u{FE0F}',
        '\u{200D}',
        '\u{20E3}',
        '\u{E0067}',
    ] {
        assert_eq!(char_width(ch), 0);
        assert!(is_zero_width(ch));
    }
    for ch in ['👍', '🏽', '\u{1F1E6}', '\u{1F3F4}', '💻'] {
        assert_eq!(char_width(ch), 2);
        assert!(!is_zero_width(ch));
    }
}
