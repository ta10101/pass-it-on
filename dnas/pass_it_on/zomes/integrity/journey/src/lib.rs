//! The rules of "Pass it on". Every device in a group runs these on every record it receives.
//!
//! A *turn* is one person's time with an object. A turn starts with an `Object`, an `Accept` or a
//! `TakeBack` record, and belongs to whoever wrote that record. Everything else follows from that:
//! only the owner of a turn can add chapters to it or offer the object onwards from it.
use hdi::prelude::*;

pub const MAX_NAME_CHARS: usize = 80;
pub const MAX_NICKNAME_CHARS: usize = 40;
pub const MAX_TEXT_CHARS: usize = 2000;
pub const MAX_PLACE_CHARS: usize = 80;
pub const MAX_PHOTO_BYTES: usize = 400_000;
pub const PHOTO_TYPES: [&str; 3] = ["image/jpeg", "image/webp", "image/png"];

/// A thing being passed around. Writing one starts its creator's turn.
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Object {
    pub name: String,
    pub photo: Option<EntryHash>,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Photo {
    pub mime: String,
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Chapter {
    pub turn: ActionHash,
    pub text: String,
    pub photo: Option<EntryHash>,
    pub place: Option<String>,
}

/// "I'm handing this to you." Changes nothing until the receiver accepts.
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Offer {
    pub object: ActionHash,
    pub turn: ActionHash,
    pub to: AgentPubKey,
}

/// "I have it now." Starts the receiver's turn.
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Accept {
    pub offer: ActionHash,
}

/// The creator reclaims a lost or stuck object. Starts the creator's turn.
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct TakeBack {
    pub object: ActionHash,
    pub last_turn: ActionHash,
}

/// What someone is called in this group. Writing another one changes it.
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Member {
    pub nickname: String,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
#[hdk_entry_types]
#[unit_enum(UnitEntryTypes)]
pub enum EntryTypes {
    Object(Object),
    Photo(Photo),
    Chapter(Chapter),
    Offer(Offer),
    Accept(Accept),
    TakeBack(TakeBack),
    Member(Member),
}

#[derive(Serialize, Deserialize)]
#[hdk_link_types]
pub enum LinkTypes {
    /// The group's list of objects.
    AllObjects,
    /// From an object to each chapter, offer, accept and take-back about it.
    ObjectToStory,
    /// The group's list of members.
    AllMembers,
}

type Check = ExternResult<ValidateCallbackResult>;

fn valid() -> Check {
    Ok(ValidateCallbackResult::Valid)
}

fn invalid(reason: &str) -> Check {
    Ok(ValidateCallbackResult::Invalid(reason.to_string()))
}

/// The app entry inside a record, or `None` if it isn't one of ours.
pub fn app_entry(record: &Record) -> ExternResult<Option<EntryTypes>> {
    let Ok(action) = TypedAction::<EntryCreationData>::try_from_action(record.action().clone())
    else {
        return Ok(None);
    };
    let (EntryType::App(def), Some(entry)) = (action.entry_type(), record.entry().as_option())
    else {
        return Ok(None);
    };
    EntryTypes::deserialize_from_type(def.zome_index, def.entry_index, entry)
}

pub struct Turn {
    pub holder: AgentPubKey,
    pub object: ActionHash,
}

/// Read a turn from the record that started it, or `None` if that record doesn't start one.
fn read_turn(hash: &ActionHash) -> ExternResult<Option<Turn>> {
    let record = must_get_valid_record(hash.clone())?;
    let object = match app_entry(&record)? {
        Some(EntryTypes::Object(_)) => hash.clone(),
        Some(EntryTypes::Accept(accept)) => match read_offer(&accept.offer)? {
            Some(offer) => offer.object,
            None => return Ok(None),
        },
        Some(EntryTypes::TakeBack(take_back)) => take_back.object,
        _ => return Ok(None),
    };
    Ok(Some(Turn {
        holder: record.action().author().clone(),
        object,
    }))
}

fn read_offer(hash: &ActionHash) -> ExternResult<Option<Offer>> {
    match app_entry(&must_get_valid_record(hash.clone())?)? {
        Some(EntryTypes::Offer(offer)) => Ok(Some(offer)),
        _ => Ok(None),
    }
}

fn too_long(text: &str, max: usize) -> bool {
    text.chars().count() > max
}

fn check_photo_ref(photo: &Option<EntryHash>) -> Check {
    let Some(hash) = photo else { return valid() };
    match Photo::try_from(must_get_entry(hash.clone())?.content) {
        Ok(photo) => check_photo(&photo),
        Err(_) => invalid("That isn't a photo"),
    }
}

fn check_photo(photo: &Photo) -> Check {
    match photo_problem(photo) {
        Some(problem) => invalid(problem),
        None => valid(),
    }
}

pub fn photo_problem(photo: &Photo) -> Option<&'static str> {
    if photo.data.is_empty() {
        Some("The photo is empty")
    } else if photo.data.len() > MAX_PHOTO_BYTES {
        Some("The photo is too large")
    } else if !PHOTO_TYPES.contains(&photo.mime.as_str()) {
        Some("That photo type isn't allowed")
    } else {
        None
    }
}

/// What's wrong with a record's own content, if anything. Needs no other records, so the app also
/// runs it on everything it is about to show.
pub fn content_problem(entry: &EntryTypes) -> Option<&'static str> {
    match entry {
        EntryTypes::Photo(photo) => photo_problem(photo),
        EntryTypes::Object(object) if object.name.trim().is_empty() => {
            Some("The object needs a name")
        }
        EntryTypes::Object(object) if too_long(&object.name, MAX_NAME_CHARS) => {
            Some("The object's name is too long")
        }
        EntryTypes::Member(member) if member.nickname.trim().is_empty() => {
            Some("The nickname is empty")
        }
        EntryTypes::Member(member) if too_long(&member.nickname, MAX_NICKNAME_CHARS) => {
            Some("The nickname is too long")
        }
        EntryTypes::Chapter(chapter) => {
            if chapter.text.trim().is_empty() && chapter.photo.is_none() {
                Some("A chapter needs text or a photo")
            } else if too_long(&chapter.text, MAX_TEXT_CHARS) {
                Some("The chapter is too long")
            } else if chapter.place.as_deref().is_some_and(|p| too_long(p, MAX_PLACE_CHARS)) {
                Some("The place name is too long")
            } else {
                None
            }
        }
        _ => None,
    }
}

fn check_entry(author: &AgentPubKey, entry: EntryTypes) -> Check {
    if let Some(problem) = content_problem(&entry) {
        return invalid(problem);
    }
    match entry {
        EntryTypes::Photo(_) | EntryTypes::Member(_) => valid(),
        EntryTypes::Object(object) => check_photo_ref(&object.photo),
        EntryTypes::Chapter(chapter) => {
            match read_turn(&chapter.turn)? {
                None => return invalid("A chapter must belong to a turn"),
                Some(turn) if turn.holder != *author => {
                    return invalid("Only the person whose turn it is can add a chapter")
                }
                Some(_) => {}
            }
            check_photo_ref(&chapter.photo)
        }
        EntryTypes::Offer(offer) => match read_turn(&offer.turn)? {
            None => invalid("An offer must come from a turn"),
            Some(turn) if turn.holder != *author => {
                invalid("Only the person whose turn it is can hand the object over")
            }
            Some(turn) if turn.object != offer.object => {
                invalid("The offer names a different object from its turn")
            }
            Some(_) if offer.to == *author => invalid("You can't hand an object to yourself"),
            Some(_) => valid(),
        },
        EntryTypes::Accept(accept) => match read_offer(&accept.offer)? {
            None => invalid("Only an offer can be accepted"),
            Some(offer) if offer.to != *author => {
                invalid("Only the person it was offered to can accept")
            }
            Some(_) => valid(),
        },
        EntryTypes::TakeBack(take_back) => {
            let object = must_get_valid_record(take_back.object.clone())?;
            if !matches!(app_entry(&object)?, Some(EntryTypes::Object(_))) {
                return invalid("Only an object can be taken back");
            }
            if object.action().author() != author {
                return invalid("Only the object's creator can take it back");
            }
            match read_turn(&take_back.last_turn)? {
                None => invalid("A take-back must follow a turn"),
                Some(turn) if turn.object != take_back.object => {
                    invalid("That turn belongs to a different object")
                }
                Some(turn) if turn.holder == *author => invalid("You already have this object"),
                Some(_) => valid(),
            }
        }
    }
}

fn check_link(kind: LinkTypes, base: AnyLinkableHash, target: AnyLinkableHash) -> Check {
    let Some(target) = target.into_action_hash() else {
        return invalid("Links must point at a record");
    };
    let entry = app_entry(&must_get_valid_record(target.clone())?)?;
    match kind {
        LinkTypes::AllObjects => match entry {
            Some(EntryTypes::Object(_)) => valid(),
            _ => invalid("The object list can only contain objects"),
        },
        LinkTypes::AllMembers => match entry {
            Some(EntryTypes::Member(_)) => valid(),
            _ => invalid("The member list can only contain members"),
        },
        LinkTypes::ObjectToStory => {
            let object = match entry {
                Some(EntryTypes::Chapter(chapter)) => read_turn(&chapter.turn)?.map(|t| t.object),
                Some(EntryTypes::Offer(offer)) => Some(offer.object),
                Some(EntryTypes::Accept(_)) | Some(EntryTypes::TakeBack(_)) => {
                    read_turn(&target)?.map(|t| t.object)
                }
                _ => None,
            };
            if object.is_some() && object == base.into_action_hash() {
                valid()
            } else {
                invalid("That record isn't part of this object's story")
            }
        }
    }
}

const PERMANENT: &str = "Records can't be changed or removed";

#[hdk_extern]
pub fn validate(op: Op) -> ExternResult<ValidateCallbackResult> {
    match op.flattened::<EntryTypes, LinkTypes>()? {
        // The same rule runs on both, because other rules rely on `must_get_valid_record`, which
        // only sees the outcome for the whole record.
        FlatOp::CreateEntry(OpEntry::CreateEntry { app_entry, action }) => {
            check_entry(action.author(), app_entry)
        }
        FlatOp::CreateRecord(OpRecord::CreateEntry { app_entry, action }) => {
            check_entry(action.author(), app_entry)
        }
        FlatOp::Link(OpLink::CreateLink { link_type, action }) => check_link(
            link_type,
            action.base_address.clone(),
            action.target_address.clone(),
        ),
        FlatOp::CreateRecord(OpRecord::CreateLink { link_type, action }) => check_link(
            link_type,
            action.base_address.clone(),
            action.target_address.clone(),
        ),
        FlatOp::CreateEntry(OpEntry::UpdateEntry { .. })
        | FlatOp::CreateRecord(OpRecord::UpdateEntry { .. })
        | FlatOp::CreateRecord(OpRecord::DeleteEntry { .. })
        | FlatOp::CreateRecord(OpRecord::DeleteLink { .. })
        | FlatOp::Update(OpUpdate::Entry { .. })
        | FlatOp::Delete(_)
        | FlatOp::Link(OpLink::DeleteLink { .. }) => invalid(PERMANENT),
        _ => valid(),
    }
}
