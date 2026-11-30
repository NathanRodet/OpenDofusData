//! A breaking is kept as its coefficient only: the history of the percentages is all the site needs.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use odd_core::{Brisage, BrisageItem, Effect, Event, HdvLots, Payload, Rune, SCHEMA_VERSION};

fn event(payload: Payload) -> Event {
    Event {
        schema: SCHEMA_VERSION,
        event_id: "e".to_owned(),
        observed_at: "2026-11-30T10:00:00Z".to_owned(),
        game_server: "Kourial".to_owned(),
        client_version: "2.4.4".to_owned(),
        payload,
    }
}

fn breaking() -> Brisage {
    Brisage {
        item: BrisageItem {
            id: 6718,
            quantity: 3,
            effects: vec![Effect::value(125, 15)],
            unmapped: vec![],
        },
        focus_effect_id: Some(182),
        coefficient: 1.4829,
        coefficient_alt: Some(0.5),
        runes: vec![Rune {
            item_id: 7442,
            quantity: 2,
        }],
    }
}

#[test]
fn a_breaking_keeps_the_item_and_the_coefficient_and_nothing_else() {
    let slim = event(Payload::Brisage(breaking())).slimmed();
    let Payload::Brisage(kept) = slim.payload else {
        panic!("still a breaking")
    };
    assert_eq!(kept.item.id, 6718);
    assert!((kept.coefficient - 1.4829).abs() < f32::EPSILON);
    assert!(kept.item.effects.is_empty() && kept.item.unmapped.is_empty());
    assert!(kept.runes.is_empty());
    assert_eq!((kept.focus_effect_id, kept.coefficient_alt), (None, None));
}

#[test]
fn the_envelope_and_the_other_kinds_are_left_as_they_are() {
    let lots = event(Payload::HdvLots(HdvLots::unique(1, Some(2), vec![])));
    assert_eq!(lots.slimmed(), lots);
    let slim = event(Payload::Brisage(breaking())).slimmed();
    assert_eq!(
        (
            slim.event_id.as_str(),
            slim.observed_at.as_str(),
            slim.game_server.as_str()
        ),
        ("e", "2026-11-30T10:00:00Z", "Kourial")
    );
}

#[test]
fn slimming_twice_changes_nothing() {
    let once = event(Payload::Brisage(breaking())).slimmed();
    assert_eq!(once.clone().slimmed(), once);
}
