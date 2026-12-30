//! Normal use, on separate devices that really sync with each other.
mod common;
use common::*;
use hdk::prelude::*;
use holochain::sweettest::SweetDnaFile;
use journey::*;
use journey_integrity::*;

/// The test build has an extra module. Prove it carries exactly the same rules as the real one:
/// the network's identity is computed from the rules, so equal hashes mean equal rules.
#[tokio::test(flavor = "multi_thread")]
async fn the_tested_rules_are_the_shipped_rules() {
    let shipped = SweetDnaFile::from_bundle(&dna_path("workdir")).await.unwrap();
    let tested = SweetDnaFile::from_bundle(&dna_path("test_workdir")).await.unwrap();
    assert_eq!(shipped.dna_hash(), tested.dna_hash());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_object_travels_through_three_people() {
    let (d, [ana, ben, cleo]) = separate_devices().await;
    let object: ActionHash = ask(
        &d,
        &ana,
        "create_object",
        NewObject { name: "Blue guitar".into(), photo: Some(photo(300_000)) },
    )
    .await;
    let _: ActionHash = ask(&d, &ana, "add_chapter", text(&object, "Found it in the attic")).await;
    let first = hand_over(&d, &object, &ana, &ben).await;
    synced(&[&ana, &ben, &cleo]).await;

    let _: ActionHash = ask(&d, &ben, "accept", first).await;
    let chapter = NewChapter {
        object: object.clone(),
        text: "New strings".into(),
        photo: Some(photo(1000)),
        place: Some("Near the harbour".into()),
    };
    let _: ActionHash = ask(&d, &ben, "add_chapter", chapter).await;
    let second = hand_over(&d, &object, &ben, &cleo).await;
    synced(&[&ana, &ben, &cleo]).await;

    let _: ActionHash = ask(&d, &cleo, "accept", second).await;
    synced(&[&ana, &ben, &cleo]).await;

    let seen = journey(&d, &ana, &object).await;
    assert_eq!(seen, journey(&d, &ben, &object).await);
    assert_eq!(seen, journey(&d, &cleo, &object).await);
    let holders: Vec<_> = seen.turns.iter().map(|t| t.holder.clone()).collect();
    assert_eq!(holders, [ana.key(), ben.key(), cleo.key()]);
    assert_eq!(seen.turns[0].chapters[0].text, "Found it in the attic");
    assert_eq!(seen.turns[1].chapters[0].place.as_deref(), Some("Near the harbour"));
    assert_eq!(seen.current, [seen.turns[2].hash.clone()]);
    assert!(!seen.split && !seen.incomplete);

    let listed: Vec<Journey> = ask(&d, &cleo, "list_objects", ()).await;
    assert_eq!(listed, [seen.clone()]);
    let picture: Option<Photo> = ask(&d, &cleo, "get_photo", seen.photo.unwrap()).await;
    assert_eq!(picture, Some(photo(300_000)));
}

/// Ana's phone is off by the time Cleo opens the app, so Cleo can only get Ana's part from Ben.
#[tokio::test(flavor = "multi_thread")]
async fn someone_offline_catches_up_from_another_member() {
    let (mut d, [ana, ben, cleo]) = separate_devices().await;
    synced(&[&ana, &ben, &cleo]).await;
    d[cleo.device].shutdown().await;

    let object = new_object(&d, &ana, "Travel mug").await;
    let _: ActionHash = ask(&d, &ana, "add_chapter", text(&object, "Day one")).await;
    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    synced(&[&ana, &ben]).await;
    d[ana.device].shutdown().await;

    let _: ActionHash = ask(&d, &ben, "accept", to_ben).await;
    let _: ActionHash = ask(&d, &ben, "add_chapter", text(&object, "Day two")).await;

    d[cleo.device].startup().await;
    synced(&[&ben, &cleo]).await;
    let seen = journey(&d, &cleo, &object).await;
    let story: Vec<_> =
        seen.turns.iter().flat_map(|t| &t.chapters).map(|c| c.text.as_str()).collect();
    assert_eq!(story, ["Day one", "Day two"]);
    assert_eq!(seen.turns[1].holder, ben.key());
    assert!(!seen.incomplete);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_double_offer_shows_as_a_split_and_the_creator_can_end_it() {
    let (d, [ana, ben, cleo]) = same_device().await;
    let object = new_object(&d, &ana, "Lucky coin").await;
    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    let to_cleo = hand_over(&d, &object, &ana, &cleo).await;

    let _: ActionHash = ask(&d, &ben, "accept", to_ben).await;
    // Cleo's app would refuse if it knew about Ben. Skip that check to act as if Cleo was offline.
    refused(&d, &cleo, "accept", to_cleo.clone(), "already moved on").await;
    let turn = force(&d, &cleo, EntryTypes::Accept(Accept { offer: to_cleo })).await;
    let _: ActionHash = d[0]
        .call(&cleo.cell.zome("cheat"), "link_story", (object.clone(), turn.clone()))
        .await;

    let seen = journey(&d, &ana, &object).await;
    assert!(seen.split);
    assert_eq!(seen.current.len(), 2);
    assert!(seen.current.contains(&turn));

    // Both branches come back to Ana, so nobody else is still shown as holding it.
    let back: Vec<ActionHash> = ask(&d, &ana, "take_back", object.clone()).await;
    assert_eq!(back.len(), 2);
    refused(&d, &ben, "add_chapter", text(&object, "Mine?"), "isn't your turn").await;
    refused(&d, &cleo, "add_chapter", text(&object, "Mine?"), "isn't your turn").await;
    let _: ActionHash = ask(&d, &ana, "add_chapter", text(&object, "Home again")).await;
    let seen = journey(&d, &cleo, &object).await;
    assert!(!seen.split);
    assert_eq!(seen.current.len(), 1);

    // And the story stays in one piece when it's handed on again.
    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    let turn: ActionHash = ask(&d, &ben, "accept", to_ben).await;
    let seen = journey(&d, &cleo, &object).await;
    assert!(!seen.split);
    assert_eq!(seen.current, [turn]);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_creator_can_take_back_a_lost_object() {
    let (d, [ana, ben, cleo]) = same_device().await;
    let object = new_object(&d, &ana, "Umbrella").await;
    refused(&d, &ana, "take_back", object.clone(), "already have").await;
    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    let ben_turn: ActionHash = ask(&d, &ben, "accept", to_ben.clone()).await;

    refused(&d, &cleo, "take_back", object.clone(), "Only the object's creator").await;
    let _: Vec<ActionHash> = ask(&d, &ana, "take_back", object.clone()).await;
    let seen = journey(&d, &cleo, &object).await;
    assert_eq!(seen.turns[2].start, TurnStart::TakenBack);
    assert_eq!(seen.turns[2].previous, Some(ben_turn.clone()));
    assert!(!seen.split);

    // Ben's phone turns up again: the app refuses, and a forced chapter is marked late.
    refused(&d, &ben, "add_chapter", text(&object, "Found it"), "isn't your turn").await;
    refused(&d, &ben, "accept", to_ben, "already moved on").await;
    let late = Chapter { turn: ben_turn, text: "Found it".into(), photo: None, place: None };
    let late = force(&d, &ben, EntryTypes::Chapter(late)).await;
    let _: ActionHash =
        d[0].call(&ben.cell.zome("cheat"), "link_story", (object.clone(), late)).await;
    let seen = journey(&d, &ana, &object).await;
    assert!(seen.turns[1].chapters[0].late);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_holder_can_use_the_app_on_an_object() {
    let (d, [ana, ben, cleo]) = same_device().await;
    let object = new_object(&d, &ana, "Red scarf").await;
    let not_yours = "isn't your turn";
    refused(&d, &ben, "add_chapter", text(&object, "Hi"), not_yours).await;
    let hand = |to: &Person| NewOffer { object: object.clone(), to: to.key() };
    refused(&d, &ben, "offer", hand(&cleo), not_yours).await;
    let to_ben = hand_over(&d, &object, &ana, &ben).await;
    refused(&d, &cleo, "accept", to_ben.clone(), "offered to someone else").await;

    // An offer alone changes nothing; after Ben accepts, Ana's turn is over.
    let _: ActionHash = ask(&d, &ana, "add_chapter", text(&object, "Last words")).await;
    let _: ActionHash = ask(&d, &ben, "accept", to_ben).await;
    refused(&d, &ana, "add_chapter", text(&object, "One more"), not_yours).await;
    refused(&d, &ana, "offer", hand(&cleo), not_yours).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn nicknames_can_change_and_belong_to_their_owner() {
    let (d, [ana, ben]) = same_device().await;
    let _: ActionHash = ask(&d, &ana, "set_nickname", "Ana").await;
    let _: ActionHash = ask(&d, &ben, "set_nickname", " Ana ").await;
    let _: ActionHash = ask(&d, &ben, "set_nickname", "Ben").await;
    let members: Vec<MemberView> = ask(&d, &ana, "list_members", ()).await;
    let expected = [(ana.key(), "Ana"), (ben.key(), "Ben")];
    assert_eq!(members.len(), 2);
    for (member, (key, nickname)) in members.iter().zip(expected) {
        assert_eq!((&member.key, member.nickname.as_str()), (&key, nickname));
    }
}
