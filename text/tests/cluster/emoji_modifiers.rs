// SPDX-License-Identifier: GPL-3.0-or-later

//! Emoji modifier joining rules.

use corvnox_text::Cluster;

#[test]
fn emoji_modifiers_join_emoji_bases_only() {
    let mut thumbs = Cluster::new('👍');
    assert_eq!(thumbs.width(), 2);
    assert!(thumbs.try_push('🏽'));
    assert_eq!((thumbs.text(), thumbs.width()), ("👍🏽", 2));
    assert!(!thumbs.try_push('🏿'));
    assert_eq!((thumbs.text(), thumbs.width()), ("👍🏽", 2));

    let mut woman = Cluster::new('👩');
    assert!(woman.try_push('🏽'));
    assert!(woman.try_push('\u{200D}'));
    assert!(woman.try_push('💻'));
    assert_eq!((woman.text(), woman.width()), ("👩🏽\u{200D}💻", 2));

    let mut heart = Cluster::new('\u{2764}');
    assert_eq!(heart.width(), 1);
    assert!(heart.try_push('🏽'));
    assert_eq!((heart.text(), heart.width()), ("\u{2764}🏽", 2));

    for base in ['a', 'é', '中', '\n'] {
        let mut cluster = Cluster::new(base);
        let before = (String::from(cluster.text()), cluster.width());
        assert!(!cluster.try_push('🏽'));
        assert_eq!((String::from(cluster.text()), cluster.width()), before);
    }

    let mut modifier = Cluster::new('🏽');
    assert_eq!(modifier.width(), 2);
    assert!(!modifier.try_push('🏿'));
    assert_eq!(modifier.text(), "🏽");
}

#[test]
fn emoji_modifiers_after_vs16_and_zwj() {
    let mut heart = Cluster::new('\u{2764}');
    assert!(heart.try_push('\u{FE0F}'));
    assert!(heart.try_push('🏽'));
    assert_eq!((heart.text(), heart.width()), ("\u{2764}\u{FE0F}🏽", 2));

    let mut ascii_vs16 = Cluster::new('a');
    assert!(ascii_vs16.try_push('\u{FE0F}'));
    assert!(!ascii_vs16.try_push('🏽'));
    assert_eq!((ascii_vs16.text(), ascii_vs16.width()), ("a\u{FE0F}", 2));

    let mut lone_vs16 = Cluster::new('\u{FE0F}');
    assert!(!lone_vs16.try_push('🏽'));

    let mut zwj_modifier = Cluster::new('👍');
    assert!(zwj_modifier.try_push('\u{200D}'));
    assert!(zwj_modifier.try_push('🏽'));
    assert_eq!(
        (zwj_modifier.text(), zwj_modifier.width()),
        ("👍\u{200D}🏽", 2)
    );
}
