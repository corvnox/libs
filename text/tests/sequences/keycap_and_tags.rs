// SPDX-License-Identifier: GPL-3.0-or-later

//! Keycap and tag sequence joining behavior.

use corvnox_text::Cluster;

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
