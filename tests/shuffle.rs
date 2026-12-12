use mdflash::shuffle::{Rng, shuffle};

#[test]
fn same_seed_gives_same_order() {
    let mut a: Vec<u32> = (0..50).collect();
    let mut b = a.clone();
    shuffle(&mut a, &mut Rng::new(123));
    shuffle(&mut b, &mut Rng::new(123));
    assert_eq!(a, b);
}

#[test]
fn shuffle_is_a_permutation() {
    let mut items: Vec<u32> = (0..100).collect();
    shuffle(&mut items, &mut Rng::new(9));
    assert_ne!(items, (0..100).collect::<Vec<_>>());
    items.sort();
    assert_eq!(items, (0..100).collect::<Vec<_>>());
}

#[test]
fn empty_and_single_element() {
    let mut empty: Vec<u32> = vec![];
    shuffle(&mut empty, &mut Rng::new(1));
    let mut one = vec![1];
    shuffle(&mut one, &mut Rng::new(1));
    assert_eq!(one, [1]);
}

#[test]
fn below_stays_in_range() {
    let mut rng = Rng::new(0);
    assert!((0..1000).all(|_| rng.below(7) < 7));
}

#[test]
fn every_position_is_reachable() {
    // The first element should end up in every slot for some seed
    let mut seen = [false; 5];
    for seed in 0..200 {
        let mut items = [0, 1, 2, 3, 4];
        shuffle(&mut items, &mut Rng::new(seed));
        let pos = items.iter().position(|&x| x == 0).unwrap();
        seen[pos] = true;
    }
    assert!(seen.iter().all(|&s| s));
}
