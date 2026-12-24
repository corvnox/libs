// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_text::{Cluster, ClusterTable};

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
