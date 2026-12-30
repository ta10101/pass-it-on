#![allow(dead_code)]
use hdk::prelude::*;
use holochain::conductor::api::error::ConductorApiError;
use holochain::sweettest::*;
use journey::*;
use journey_integrity::*;
use std::path::{Path as FilePath, PathBuf};

pub fn dna_path(folder: &str) -> PathBuf {
    FilePath::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../../{folder}/pass_it_on.dna"))
}

/// One member of a group. `conductor` is their device.
pub struct Person {
    pub cell: SweetCell,
    pub device: usize,
}

impl Person {
    pub fn key(&self) -> AgentPubKey {
        self.cell.agent_pubkey().clone()
    }
}

/// Several people sharing one device's Holochain, so records are visible to all at once.
/// Enough for testing rules; real syncing is tested with `separate_devices`.
pub async fn same_device<const N: usize>() -> (SweetConductorBatch, [Person; N]) {
    let mut devices = SweetConductorBatch::standard(1).await;
    let dna = SweetDnaFile::from_bundle(&dna_path("test_workdir")).await.unwrap();
    let apps = devices[0].setup_apps("group", N, &[dna]).await.unwrap();
    let people = apps.cells_flattened().into_iter().map(|cell| Person { cell, device: 0 });
    let people: Vec<Person> = people.collect();
    (devices, people.try_into().ok().unwrap())
}

pub async fn separate_devices<const N: usize>() -> (SweetConductorBatch, [Person; N]) {
    devices_with_tampered(None).await
}

/// Like `separate_devices`, but one device skips all of its own checks before sending records out.
pub async fn devices_with_tampered<const N: usize>(
    tampered: Option<usize>,
) -> (SweetConductorBatch, [Person; N]) {
    // Shows Holochain's own log when RUST_LOG is set.
    holochain_trace::test_run();
    let configs = (0..N).map(|i| {
        SweetConductorConfig::standard()
            .tune_conductor(|c| c.disable_self_validation = Some(i) == tampered)
    });
    let mut devices =
        SweetConductorBatch::from_configs_rendezvous(configs.collect::<Vec<_>>()).await;
    let dna = SweetDnaFile::from_bundle(&dna_path("test_workdir")).await.unwrap();
    let apps = devices.setup_app("group", &[dna]).await.unwrap();
    devices.exchange_peer_info().await;
    let people: Vec<Person> = apps
        .cells_flattened()
        .into_iter()
        .enumerate()
        .map(|(device, cell)| Person { cell, device })
        .collect();
    (devices, people.try_into().ok().unwrap())
}

pub async fn synced(people: &[&Person]) {
    await_consistency(people.iter().map(|p| &p.cell)).await.unwrap();
}

/// Use the app the normal way.
pub async fn ask<I, O>(d: &SweetConductorBatch, who: &Person, name: &str, input: I) -> O
where
    I: serde::Serialize + std::fmt::Debug,
    O: serde::de::DeserializeOwned + std::fmt::Debug,
{
    d[who.device].call(&who.cell.zome("journey"), name, input).await
}

/// Use the app and expect it to say no with this message.
pub async fn refused<I>(d: &SweetConductorBatch, who: &Person, name: &str, input: I, why: &str)
where
    I: serde::Serialize + std::fmt::Debug,
{
    let result: Result<ExternIO, ConductorApiError> =
        d[who.device].call_fallible(&who.cell.zome("journey"), name, input).await;
    let error = format!("{:?}", result.expect_err("the app should have refused"));
    assert!(error.contains(why), "expected {why:?}, got: {error}");
}

/// Write a record with a tampered-with app, skipping the app's own checks.
pub async fn force(d: &SweetConductorBatch, who: &Person, entry: EntryTypes) -> ActionHash {
    d[who.device].call(&who.cell.zome("cheat"), "write", entry).await
}

/// Try something with a tampered-with app and expect the *shared rules* to reject it for this
/// reason. `InvalidCommit` is what separates that from any other kind of failure.
pub async fn cheat<I>(d: &SweetConductorBatch, who: &Person, name: &str, input: I, rule: &str)
where
    I: serde::Serialize + std::fmt::Debug,
{
    let result: Result<ActionHash, ConductorApiError> =
        d[who.device].call_fallible(&who.cell.zome("cheat"), name, input).await;
    let error = format!("{:?}", result.expect_err("the rules should have rejected this"));
    assert!(error.contains("InvalidCommit"), "not a rule rejection: {error}");
    assert!(error.contains(rule), "expected {rule:?}, got: {error}");
}

pub fn photo(size: usize) -> Photo {
    Photo { mime: "image/jpeg".into(), data: vec![7; size] }
}

pub async fn new_object(d: &SweetConductorBatch, who: &Person, name: &str) -> ActionHash {
    ask(d, who, "create_object", NewObject { name: name.into(), photo: None }).await
}

pub fn text(object: &ActionHash, text: &str) -> NewChapter {
    NewChapter { object: object.clone(), text: text.into(), photo: None, place: None }
}

pub async fn hand_over(
    d: &SweetConductorBatch,
    object: &ActionHash,
    from: &Person,
    to: &Person,
) -> ActionHash {
    ask(d, from, "offer", NewOffer { object: object.clone(), to: to.key() }).await
}

pub async fn journey(d: &SweetConductorBatch, who: &Person, object: &ActionHash) -> Journey {
    ask(d, who, "get_journey", object.clone()).await
}
