//! TEST ONLY, never shipped. Writes any record exactly as asked, like a tampered-with app would,
//! so the tests can prove that the shared rules refuse it.
use hdk::prelude::*;
use journey_integrity::*;

#[hdk_extern]
pub fn write(entry: EntryTypes) -> ExternResult<ActionHash> {
    create_entry(&entry)
}

#[hdk_extern]
pub fn edit((original, entry): (ActionHash, Object)) -> ExternResult<ActionHash> {
    update_entry(original, &entry)
}

#[hdk_extern]
pub fn remove(original: ActionHash) -> ExternResult<ActionHash> {
    delete_entry(original)
}

#[hdk_extern]
pub fn link_member(target: ActionHash) -> ExternResult<ActionHash> {
    create_link(Path::from("all_members").path_entry_hash()?, target, LinkTypes::AllMembers, ())
}

#[hdk_extern]
pub fn link_story((object, target): (ActionHash, ActionHash)) -> ExternResult<ActionHash> {
    create_link(object, target, LinkTypes::ObjectToStory, ())
}
