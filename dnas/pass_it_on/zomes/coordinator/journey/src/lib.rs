//! What the app can do, and how it reads an object's story back.
//!
//! The checks here give people a clear message before anything is written. They are a courtesy:
//! the rules that can't be skipped are in `journey_integrity`.
use hdk::prelude::*;
use journey_integrity::*;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewObject {
    pub name: String,
    pub photo: Option<Photo>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewChapter {
    pub object: ActionHash,
    pub text: String,
    pub photo: Option<Photo>,
    pub place: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewOffer {
    pub object: ActionHash,
    pub to: AgentPubKey,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MemberView {
    pub key: AgentPubKey,
    pub nickname: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TurnStart {
    Created,
    Accepted,
    TakenBack,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ChapterView {
    pub hash: ActionHash,
    pub text: String,
    pub photo: Option<EntryHash>,
    pub place: Option<String>,
    pub written_at: Timestamp,
    /// Written after the object had already moved on.
    pub late: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct OfferView {
    pub hash: ActionHash,
    pub to: AgentPubKey,
    pub offered_at: Timestamp,
    pub accepted: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TurnView {
    pub hash: ActionHash,
    pub holder: AgentPubKey,
    pub started_at: Timestamp,
    pub start: TurnStart,
    /// The turn this one follows; `None` for the first.
    pub previous: Option<ActionHash>,
    pub chapters: Vec<ChapterView>,
    pub offers: Vec<OfferView>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Journey {
    pub object: ActionHash,
    pub name: String,
    pub photo: Option<EntryHash>,
    pub creator: AgentPubKey,
    /// Every turn, oldest first.
    pub turns: Vec<TurnView>,
    /// Turns nobody has followed. Normally one; more means the story split.
    pub current: Vec<ActionHash>,
    pub split: bool,
    /// Some records are known about but haven't reached this device yet.
    pub incomplete: bool,
}

impl Journey {
    fn turn(&self, hash: &ActionHash) -> Option<&TurnView> {
        self.turns.iter().find(|turn| turn.hash == *hash)
    }

    fn current_turns(&self) -> impl Iterator<Item = &TurnView> {
        self.current.iter().filter_map(|hash| self.turn(hash))
    }
}

fn stop<T>(message: &str) -> ExternResult<T> {
    Err(wasm_error!(WasmErrorInner::Guest(message.to_string())))
}

fn me() -> ExternResult<AgentPubKey> {
    Ok(agent_info()?.agent_initial_pubkey)
}

fn all_objects() -> ExternResult<EntryHash> {
    Path::from("all_objects").path_entry_hash()
}

fn all_members() -> ExternResult<EntryHash> {
    Path::from("all_members").path_entry_hash()
}

fn save_photo(photo: Option<Photo>) -> ExternResult<Option<EntryHash>> {
    let Some(photo) = photo else { return Ok(None) };
    let hash = hash_entry(&photo)?;
    create_entry(&EntryTypes::Photo(photo))?;
    Ok(Some(hash))
}

/// Write a record and attach it to its object's story.
fn write(object: &ActionHash, entry: EntryTypes) -> ExternResult<ActionHash> {
    let hash = create_entry(&entry)?;
    create_link(object.clone(), hash.clone(), LinkTypes::ObjectToStory, ())?;
    Ok(hash)
}

#[hdk_extern]
pub fn set_nickname(nickname: String) -> ExternResult<ActionHash> {
    let hash = create_entry(&EntryTypes::Member(Member { nickname }))?;
    create_link(all_members()?, hash.clone(), LinkTypes::AllMembers, ())?;
    Ok(hash)
}

/// Everyone who has picked a nickname, with their latest one, in the order they joined.
#[hdk_extern]
pub fn list_members() -> ExternResult<Vec<MemberView>> {
    let links = get_links(
        LinkQuery::try_new(all_members()?, LinkTypes::AllMembers)?,
        GetStrategy::default(),
    )?;
    let mut seen = HashSet::new();
    let mut written = Vec::new();
    for hash in links.into_iter().filter_map(|link| link.target.into_action_hash()) {
        if !seen.insert(hash.clone()) {
            continue;
        }
        let Some(record) = get(hash.clone(), GetOptions::default())? else { continue };
        if let Some(entry) = app_entry(&record)? {
            if let (None, EntryTypes::Member(member)) = (content_problem(&entry), &entry) {
                let key = record.action().author().clone();
                let nickname = member.nickname.trim().to_string();
                written.push((record.action().timestamp(), hash, MemberView { key, nickname }));
            }
        }
    }
    written.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    let mut members: Vec<MemberView> = Vec::new();
    for (_, _, member) in written {
        match members.iter_mut().find(|known| known.key == member.key) {
            Some(known) => known.nickname = member.nickname,
            None => members.push(member),
        }
    }
    Ok(members)
}

#[hdk_extern]
pub fn create_object(new: NewObject) -> ExternResult<ActionHash> {
    let photo = save_photo(new.photo)?;
    let hash = create_entry(&EntryTypes::Object(Object { name: new.name, photo }))?;
    create_link(all_objects()?, hash.clone(), LinkTypes::AllObjects, ())?;
    Ok(hash)
}

#[hdk_extern]
pub fn add_chapter(new: NewChapter) -> ExternResult<ActionHash> {
    let turn = my_turn(&get_journey(new.object.clone())?)?;
    let photo = save_photo(new.photo)?;
    write(
        &new.object,
        EntryTypes::Chapter(Chapter { turn, text: new.text, photo, place: new.place }),
    )
}

#[hdk_extern]
pub fn offer(new: NewOffer) -> ExternResult<ActionHash> {
    let turn = my_turn(&get_journey(new.object.clone())?)?;
    write(
        &new.object,
        EntryTypes::Offer(Offer { object: new.object.clone(), turn, to: new.to }),
    )
}

#[hdk_extern]
pub fn accept(offer_hash: ActionHash) -> ExternResult<ActionHash> {
    let Some(record) = get(offer_hash.clone(), GetOptions::default())? else {
        return stop("That offer hasn't reached this device yet");
    };
    let Some(EntryTypes::Offer(offer)) = app_entry(&record)? else {
        return stop("That isn't an offer");
    };
    if offer.to != me()? {
        return stop("This was offered to someone else");
    }
    let journey = get_journey(offer.object.clone())?;
    let known = journey.turns.iter().flat_map(|t| &t.offers).any(|o| o.hash == offer_hash);
    if !known {
        return stop("The story behind that offer hasn't reached this device yet");
    }
    if !journey.current.contains(&offer.turn) {
        return stop("The object has already moved on");
    }
    write(&offer.object, EntryTypes::Accept(Accept { offer: offer_hash }))
}

/// The creator reclaims the object from whoever has it. If the story split, this ends every branch
/// held by someone else.
#[hdk_extern]
pub fn take_back(object: ActionHash) -> ExternResult<Vec<ActionHash>> {
    let journey = get_journey(object.clone())?;
    let me = me()?;
    if journey.creator != me {
        return stop("Only the object's creator can take it back");
    }
    let elsewhere: Vec<ActionHash> = journey
        .current_turns()
        .filter(|turn| turn.holder != me)
        .map(|turn| turn.hash.clone())
        .collect();
    if elsewhere.is_empty() {
        return stop("You already have this object");
    }
    elsewhere
        .into_iter()
        .map(|last_turn| {
            write(&object, EntryTypes::TakeBack(TakeBack { object: object.clone(), last_turn }))
        })
        .collect()
}

#[hdk_extern]
pub fn list_objects() -> ExternResult<Vec<Journey>> {
    let links = get_links(
        LinkQuery::try_new(all_objects()?, LinkTypes::AllObjects)?,
        GetStrategy::default(),
    )?;
    let mut seen = HashSet::new();
    let mut journeys = Vec::new();
    for hash in links.into_iter().filter_map(|link| link.target.into_action_hash()) {
        if !seen.insert(hash.clone()) {
            continue;
        }
        // Leave out an object that hasn't arrived yet, or that breaks the rules.
        if let Some(record) = get(hash.clone(), GetOptions::default())? {
            if object_problem(&record)?.is_none() {
                journeys.push(get_journey(hash)?);
            }
        }
    }
    Ok(journeys)
}

#[hdk_extern]
pub fn get_photo(hash: EntryHash) -> ExternResult<Option<Photo>> {
    match get(hash, GetOptions::default())? {
        Some(record) => match app_entry(&record)? {
            Some(EntryTypes::Photo(photo)) => match photo_problem(&photo) {
                Some(problem) => stop(problem),
                None => Ok(Some(photo)),
            },
            _ => stop("That isn't a photo"),
        },
        None => Ok(None),
    }
}

#[hdk_extern]
pub fn get_journey(object_hash: ActionHash) -> ExternResult<Journey> {
    let Some(record) = get(object_hash.clone(), GetOptions::default())? else {
        return stop("That object hasn't reached this device yet");
    };
    let Some(EntryTypes::Object(object)) = app_entry(&record)? else {
        return stop("That isn't an object");
    };
    if let Some(problem) = object_problem(&record)? {
        return stop(problem);
    }
    let creator = record.action().author().clone();

    let links = get_links(
        LinkQuery::try_new(object_hash.clone(), LinkTypes::ObjectToStory)?,
        GetStrategy::default(),
    )?;
    let mut story = Story::new(TurnView {
        hash: object_hash.clone(),
        holder: creator.clone(),
        started_at: record.action().timestamp(),
        start: TurnStart::Created,
        previous: None,
        chapters: vec![],
        offers: vec![],
    });
    let mut waiting = Vec::new();
    let mut incomplete = false;
    let mut seen = HashSet::new();
    for hash in links.into_iter().filter_map(|link| link.target.into_action_hash()) {
        if !seen.insert(hash.clone()) {
            continue;
        }
        match get(hash.clone(), GetOptions::default())? {
            Some(record) => {
                if let Some(entry) = app_entry(&record)? {
                    let author = record.action().author().clone();
                    waiting.push(Step { hash, author, at: record.action().timestamp(), entry });
                }
            }
            None => incomplete = true,
        }
    }

    // Records arrive in any order. Keep going round until nothing more fits.
    loop {
        let before = waiting.len();
        waiting.retain(|step| story.add(step, &object_hash) == Fit::NotYet);
        if waiting.is_empty() || waiting.len() == before {
            break;
        }
    }
    incomplete |= !waiting.is_empty();
    let Story { mut turns, .. } = story;

    // When each turn was first followed by another.
    let mut followed: HashMap<ActionHash, Timestamp> = HashMap::new();
    for turn in &turns {
        if let Some(previous) = &turn.previous {
            let at = followed.entry(previous.clone()).or_insert(turn.started_at);
            *at = (*at).min(turn.started_at);
        }
    }
    for turn in &mut turns {
        if let Some(at) = followed.get(&turn.hash) {
            turn.chapters.iter_mut().for_each(|chapter| chapter.late = chapter.written_at > *at);
        }
    }

    // Break ties by hash so every device shows the same order.
    turns.sort_by(|a, b| (a.started_at, &a.hash).cmp(&(b.started_at, &b.hash)));
    for turn in &mut turns {
        turn.chapters.sort_by(|a, b| (a.written_at, &a.hash).cmp(&(b.written_at, &b.hash)));
        turn.offers.sort_by(|a, b| (a.offered_at, &a.hash).cmp(&(b.offered_at, &b.hash)));
    }
    // A person holds the object once. Someone who starts a newer turn, as the creator does when
    // taking back both halves of a split, leaves any older open turn of theirs behind.
    let newest: HashMap<&AgentPubKey, &ActionHash> =
        turns.iter().map(|turn| (&turn.holder, &turn.hash)).collect();
    let current: Vec<ActionHash> = turns
        .iter()
        .filter(|turn| !followed.contains_key(&turn.hash) && newest[&turn.holder] == &turn.hash)
        .map(|turn| turn.hash.clone())
        .collect();

    Ok(Journey {
        object: object_hash,
        name: object.name,
        photo: object.photo,
        creator,
        turns,
        split: current.len() > 1,
        current,
        incomplete,
    })
}

fn object_problem(record: &Record) -> ExternResult<Option<&'static str>> {
    Ok(match app_entry(record)? {
        Some(entry @ EntryTypes::Object(_)) => content_problem(&entry),
        _ => Some("That isn't an object"),
    })
}

/// A record waiting to find its place in the story.
struct Step {
    hash: ActionHash,
    author: AgentPubKey,
    at: Timestamp,
    entry: EntryTypes,
}

#[derive(PartialEq)]
enum Fit {
    Added,
    /// Breaks a rule, or builds on something that does.
    Refused,
    /// Builds on a record that isn't here yet.
    NotYet,
}

/// The story so far. It grows outward from the object, and a step is only added if it is allowed
/// to follow what is already there.
///
/// Every device checks the shared rules on the records it stores. But when it *fetches* a record,
/// a tampered-with device may be the one to answer, so nothing is shown without checking it here.
struct Story {
    turns: Vec<TurnView>,
    refused: HashSet<ActionHash>,
}

impl Story {
    fn new(first: TurnView) -> Self {
        Story { turns: vec![first], refused: HashSet::new() }
    }

    fn add(&mut self, step: &Step, object: &ActionHash) -> Fit {
        let fit = if content_problem(&step.entry).is_some() {
            Fit::Refused
        } else {
            self.place(step, object)
        };
        if fit == Fit::Refused {
            self.refused.insert(step.hash.clone());
        }
        fit
    }

    /// What to do about a step that builds on a record we don't have.
    fn without(&self, needed: &ActionHash) -> Fit {
        if self.refused.contains(needed) {
            Fit::Refused
        } else {
            Fit::NotYet
        }
    }

    fn start_turn(&mut self, step: &Step, start: TurnStart, previous: ActionHash) -> Fit {
        self.turns.push(TurnView {
            hash: step.hash.clone(),
            holder: step.author.clone(),
            started_at: step.at,
            start,
            previous: Some(previous),
            chapters: vec![],
            offers: vec![],
        });
        Fit::Added
    }

    fn place(&mut self, step: &Step, object: &ActionHash) -> Fit {
        let creator = self.turns[0].holder.clone();
        match &step.entry {
            EntryTypes::Chapter(chapter) => {
                let Some(turn) = self.turns.iter_mut().find(|t| t.hash == chapter.turn) else {
                    return self.without(&chapter.turn);
                };
                if turn.holder != step.author {
                    return Fit::Refused;
                }
                turn.chapters.push(ChapterView {
                    hash: step.hash.clone(),
                    text: chapter.text.clone(),
                    photo: chapter.photo.clone(),
                    place: chapter.place.clone(),
                    written_at: step.at,
                    late: false,
                });
                Fit::Added
            }
            EntryTypes::Offer(offer) => {
                let Some(turn) = self.turns.iter_mut().find(|t| t.hash == offer.turn) else {
                    return self.without(&offer.turn);
                };
                if turn.holder != step.author || offer.to == step.author || offer.object != *object
                {
                    return Fit::Refused;
                }
                turn.offers.push(OfferView {
                    hash: step.hash.clone(),
                    to: offer.to.clone(),
                    offered_at: step.at,
                    accepted: false,
                });
                Fit::Added
            }
            EntryTypes::Accept(accept) => {
                let found = self.turns.iter_mut().find_map(|turn| {
                    let previous = turn.hash.clone();
                    let offer = turn.offers.iter_mut().find(|o| o.hash == accept.offer)?;
                    Some((previous, offer))
                });
                let Some((previous, offer)) = found else {
                    return self.without(&accept.offer);
                };
                if offer.to != step.author {
                    return Fit::Refused;
                }
                offer.accepted = true;
                self.start_turn(step, TurnStart::Accepted, previous)
            }
            EntryTypes::TakeBack(take_back) => {
                if step.author != creator || take_back.object != *object {
                    return Fit::Refused;
                }
                match self.turns.iter().find(|t| t.hash == take_back.last_turn) {
                    None => self.without(&take_back.last_turn),
                    Some(turn) if turn.holder == creator => Fit::Refused,
                    Some(_) => {
                        self.start_turn(step, TurnStart::TakenBack, take_back.last_turn.clone())
                    }
                }
            }
            EntryTypes::Object(_) | EntryTypes::Photo(_) | EntryTypes::Member(_) => Fit::Refused,
        }
    }
}

fn my_turn(journey: &Journey) -> ExternResult<ActionHash> {
    let me = me()?;
    let turn = journey.current_turns().filter(|turn| turn.holder == me).last();
    match turn {
        Some(turn) => Ok(turn.hash.clone()),
        None => stop("It isn't your turn with this object"),
    }
}
