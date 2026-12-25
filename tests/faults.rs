use std::collections::BTreeMap;
use ternary_btree::TernaryBTree;

fn rng(x: &mut u64) -> u64 {
    *x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
    *x >> 33
}

#[test]
fn behaves_like_btreemap() {
    let mut x = 7;
    for trial in 0..20_000 {
        let keys = 1 + rng(&mut x) % 40;
        let mut tree = TernaryBTree::new();
        let mut map = BTreeMap::new();
        let mut log = Vec::new();
        for step in 0..120 {
            let k = rng(&mut x) % keys;
            let insert = rng(&mut x) % 9 < 4 + trial % 3;
            log.push((insert, k));
            if insert {
                tree.insert(k, step);
                map.insert(k, step);
            } else {
                assert_eq!(tree.delete(&k), map.remove(&k).is_some(), "{log:?}");
            }
            assert_eq!(tree.len(), map.len(), "{log:?}");
            assert_eq!(tree.search(&k), map.get(&k), "{log:?}");
        }
        let want: Vec<_> = map.iter().collect();
        assert_eq!(tree.iter(), want, "{log:?}");
        let (lo, hi) = (rng(&mut x) % keys, rng(&mut x) % keys);
        let want: Vec<_> = map.iter().filter(|(k, _)| (lo..=hi).contains(*k)).collect();
        assert_eq!(tree.range(&lo, &hi), want, "{log:?}");
        for k in 0..keys {
            assert_eq!(tree.delete(&k), map.remove(&k).is_some(), "{log:?}");
        }
        assert!(tree.is_empty() && tree.iter().is_empty());
    }
}
