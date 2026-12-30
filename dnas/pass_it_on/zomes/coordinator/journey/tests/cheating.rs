//! Every attempt here uses a tampered-with app, so only the shared rules stand in the way.
mod common;
use common::{ask, hand_over, *};
use hdk::prelude::*;
use journey::*;
use journey_integrity::*;
use std::time::Duration;

fn chapter(turn: &ActionHash) -> Chapter {
    Chapter { turn: turn.clone(), text: "Hello".into(), photo: None, place: None }
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_can_act_in_someone_elses_turn() {
    let (d, [ana, ben, cleo]) = same_device().await;
    let object = new_object(&d, &ana, "Map").await;
    let other = new_object(&d, &ana, "Compass").await;

    let e = EntryTypes::Chapter(chapter(&object));
    cheat(&d, &ben, "write", e, "Only the person whose turn it is can add a chapter").await;

    let theft = Offer { object: object.clone(), turn: object.clone(), to: cleo.key() };
    let rule = "Only the person whose turn it is can hand the object over";
    cheat(&d, &ben, "write", EntryTypes::Offer(theft.clone()), rule).await;
    let to_self = Offer { to: ana.key(), ..theft.clone() };
    cheat(&d, &ana, "write", EntryTypes::Offer(to_self), "hand an object to yourself").await;
    let mixed = Offer { object: other.clone(), ..theft };
    cheat(&d, &ana, "write", EntryTypes::Offer(mixed), "different object from its turn").await;

    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    let accept = EntryTypes::Accept(Accept { offer: to_ben.clone() });
    let rule = "Only the person it was offered to can accept";
    cheat(&d, &cleo, "write", accept, rule).await;
    let accept = EntryTypes::Accept(Accept { offer: to_ben.clone() });
    cheat(&d, &ana, "write", accept, rule).await;
    let accept = EntryTypes::Accept(Accept { offer: object.clone() });
    cheat(&d, &ben, "write", accept, "Only an offer can be accepted").await;

    // An offer isn't a turn, so Ben can't act on it before accepting.
    let e = EntryTypes::Chapter(chapter(&to_ben));
    cheat(&d, &ben, "write", e, "A chapter must belong to a turn").await;
    let early = Offer { object: object.clone(), turn: to_ben, to: cleo.key() };
    cheat(&d, &ben, "write", EntryTypes::Offer(early), "An offer must come from a turn").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_creator_can_take_back_and_only_the_right_object() {
    let (d, [ana, ben, cleo]) = same_device().await;
    let object = new_object(&d, &ana, "Map").await;
    let other = new_object(&d, &ana, "Compass").await;
    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    let ben_turn: ActionHash = ask(&d, &ben, "accept", to_ben.clone()).await;
    let take = |object: &ActionHash, last_turn: &ActionHash| {
        EntryTypes::TakeBack(TakeBack { object: object.clone(), last_turn: last_turn.clone() })
    };

    let rule = "Only the object's creator can take it back";
    cheat(&d, &cleo, "write", take(&object, &ben_turn), rule).await;
    cheat(&d, &ben, "write", take(&object, &object), rule).await;
    cheat(&d, &ana, "write", take(&other, &ben_turn), "belongs to a different object").await;
    cheat(&d, &ana, "write", take(&object, &object), "You already have this object").await;
    cheat(&d, &ana, "write", take(&object, &to_ben), "must follow a turn").await;
    cheat(&d, &ana, "write", take(&ben_turn, &ben_turn), "Only an object can be taken back").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_can_be_edited_or_removed_or_misfiled() {
    let (d, [ana, ben]) = same_device().await;
    let object = new_object(&d, &ana, "Map").await;
    let other = new_object(&d, &ana, "Compass").await;
    let page: ActionHash = ask(&d, &ana, "add_chapter", text(&object, "True story")).await;

    let renamed = Object { name: "Not a map".into(), photo: None };
    let rule = "Records can't be changed or removed";
    cheat(&d, &ana, "edit", (object.clone(), renamed.clone()), rule).await;
    cheat(&d, &ben, "edit", (object.clone(), renamed), rule).await;
    cheat(&d, &ana, "remove", page.clone(), rule).await;
    cheat(&d, &ben, "remove", page.clone(), rule).await;
    cheat(&d, &ben, "link_member", object.clone(), "can only contain members").await;
    let rule = "isn't part of this object's story";
    cheat(&d, &ben, "link_story", (other.clone(), page), rule).await;
    cheat(&d, &ben, "link_story", (object, other), rule).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn size_and_content_limits_hold() {
    let (d, [ana]) = same_device().await;
    let object = new_object(&d, &ana, &"é".repeat(MAX_NAME_CHARS)).await;
    let named = |name: String| EntryTypes::Object(Object { name, photo: None });
    cheat(&d, &ana, "write", named("  ".into()), "needs a name").await;
    cheat(&d, &ana, "write", named("x".repeat(MAX_NAME_CHARS + 1)), "name is too long").await;

    let called = |nickname: String| EntryTypes::Member(Member { nickname });
    cheat(&d, &ana, "write", called(" ".into()), "nickname is empty").await;
    let long = "x".repeat(MAX_NICKNAME_CHARS + 1);
    cheat(&d, &ana, "write", called(long), "nickname is too long").await;

    force(&d, &ana, EntryTypes::Photo(photo(MAX_PHOTO_BYTES))).await;
    let big = EntryTypes::Photo(photo(MAX_PHOTO_BYTES + 1));
    cheat(&d, &ana, "write", big, "photo is too large").await;
    cheat(&d, &ana, "write", EntryTypes::Photo(photo(0)), "photo is empty").await;
    let script = Photo { mime: "text/html".into(), data: vec![1] };
    cheat(&d, &ana, "write", EntryTypes::Photo(script), "photo type isn't allowed").await;

    let page = chapter(&object);
    let with = |c: Chapter| EntryTypes::Chapter(c);
    force(&d, &ana, with(Chapter { text: "x".repeat(MAX_TEXT_CHARS), ..page.clone() })).await;
    let long = Chapter { text: "x".repeat(MAX_TEXT_CHARS + 1), ..page.clone() };
    cheat(&d, &ana, "write", with(long), "chapter is too long").await;
    let empty = Chapter { text: " ".into(), ..page.clone() };
    cheat(&d, &ana, "write", with(empty), "needs text or a photo").await;
    let far = Chapter { place: Some("x".repeat(MAX_PLACE_CHARS + 1)), ..page.clone() };
    cheat(&d, &ana, "write", with(far), "place name is too long").await;
    let not_a_photo = Object { name: "Decoy".into(), photo: None };
    force(&d, &ana, EntryTypes::Object(not_a_photo.clone())).await;
    let hash = hash_of(&not_a_photo);
    let fake = Chapter { photo: Some(hash), ..page };
    cheat(&d, &ana, "write", with(fake), "isn't a photo").await;
}

/// Ben's device has every check switched off, so the theft really is sent out. The others must
/// refuse it themselves.
#[tokio::test(flavor = "multi_thread")]
async fn other_devices_reject_a_fully_tampered_one() {
    let (d, [ana, ben, cleo]) = devices_with_tampered(Some(1)).await;
    let object = new_object(&d, &ana, "Map").await;
    let to_cleo = hand_over(&d, &object, &ana, &cleo).await;
    synced(&[&ana, &ben, &cleo]).await;

    let theft = force(&d, &ben, EntryTypes::Accept(Accept { offer: to_cleo.clone() })).await;
    let _: ActionHash =
        d[ben.device].call(&ben.cell.zome("cheat"), "link_story", (object.clone(), theft.clone())).await;
    // Then build on the theft, to check the lie can't get in one step later.
    let boast = Chapter { text: "Mine now".into(), ..chapter(&theft) };
    let boast = force(&d, &ben, EntryTypes::Chapter(boast)).await;
    let _: ActionHash =
        d[ben.device].call(&ben.cell.zome("cheat"), "link_story", (object.clone(), boast)).await;
    // Holochain's name for "I caught this person breaking the rules" is a warrant.
    for honest in [&ana, &cleo] {
        let caught = async {
            let store = d[honest.device].get_dht_store(honest.cell.dna_hash()).unwrap();
            while store.as_read().get_warrants_by_warrantee(ben.key()).await.unwrap().is_empty() {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(45), caught).await.expect("never caught");
        let seen = journey(&d, honest, &object).await;
        assert_eq!(seen.turns.len(), 1);
        assert_eq!(seen.current, [object.clone()]);
        assert!(seen.turns[0].chapters.is_empty());
    }

    // The rightful receiver can still accept.
    let _: ActionHash = ask(&d, &cleo, "accept", to_cleo).await;
    let seen: Journey = journey(&d, &cleo, &object).await;
    assert_eq!(seen.turns.last().unwrap().holder, cleo.key());
}

fn hash_of(object: &Object) -> EntryHash {
    let entry = Entry::app(object.clone().try_into().unwrap()).unwrap();
    holochain::prelude::EntryHashed::from_content_sync(entry).into_hash()
}
