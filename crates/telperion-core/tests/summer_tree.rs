//! A growth session hands back its solved tree, not only a mesh of it.

use telperion_core::{mesh::GrowthSession, presets, tree::Tree};

fn beech_at(years: &[u32]) -> Tree {
    let mut family = presets::by_identity("european-beech").expect("a shipped preset");
    family.age = 12.0;
    let mut session = GrowthSession::begin(family).expect("a session");
    for &year in years {
        session.grow_to(f64::from(year)).expect("a year grown");
    }
    session.summer_tree().expect("a tree")
}

#[test]
fn a_session_returns_its_tree_in_leaf() {
    let tree = beech_at(&[12]);
    assert!(tree.nodes.len() > 50);
    assert!(tree.bearing_edges().into_iter().next().is_some());
}

#[test]
fn a_tree_read_along_the_way_is_the_same_tree() {
    let (straight, stepped) = (beech_at(&[12]), beech_at(&[4, 8, 12]));
    assert_eq!(straight.nodes.len(), stepped.nodes.len());
    for (a, b) in straight.nodes.iter().zip(&stepped.nodes) {
        assert_eq!(a.position, b.position);
        assert_eq!(a.radius, b.radius);
    }
}
