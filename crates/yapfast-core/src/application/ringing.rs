//! Whom a Discord DM's or group DM's call rings: choosing them before a
//! group's call starts, and ringing or no longer ringing someone during it.

use super::*;

/// The header's Ring popover: choosing whom a group DM's call rings, before
/// it starts, or in a call, ringing who isn't in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingPicker {
    pub room: String,
    pub offers: Ringable,
    /// Those a call to start won't ring, by user id: everyone else is rung,
    /// someone listed late too.
    pub left_out: Vec<String>,
}

/// Someone in a DM who isn't in its call.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Absent<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub avatar: Option<&'a str>,
    /// The call rings them now.
    pub ringing: bool,
}

/// What the open DM offers of ringing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ringable {
    /// Its call hasn't started: choose whom it rings.
    Choose,
    /// This account is in its call: ring who isn't.
    InCall,
}

/// Everyone in a DM but this account who isn't in its call, by user id.
fn absent_from(room: &ChatRoom) -> impl Iterator<Item = &String> {
    room.person
        .iter()
        .chain(&room.recipients)
        .filter(|user| !room.people.iter().any(|person| &person.id == *user))
}

impl AppState {
    /// What the open DM offers of ringing now: a group whose call hasn't
    /// started, or a call this account is in that someone isn't.
    pub fn ringable(&self) -> Option<Ringable> {
        let room = self
            .selected_room()
            .filter(|room| room.direct && room.capabilities.dm_calls && !room.request)?;
        if !self.discord_online {
            return None;
        }
        if self.in_dm_call(room) {
            return absent_from(room).next().map(|_| Ringable::InCall);
        }
        let in_it = self.voice.room.as_ref() == Some(&room.id);
        (room.person.is_none()
            && room.people.is_empty()
            && !in_it
            && !room.recipients.is_empty()
            && self.can_join_voice(&room.id))
        .then_some(Ringable::Choose)
    }

    fn in_dm_call(&self, room: &ChatRoom) -> bool {
        self.voice.phase == Phase::Connected && self.voice.room.as_ref() == Some(&room.id)
    }

    /// Everyone in the open DM but this account and those in its call, as
    /// Discord lists them.
    pub fn absent(&self) -> Vec<Absent<'_>> {
        let Some(room) = self.selected_room() else {
            return vec![];
        };
        let members = || {
            self.members
                .iter()
                .flatten()
                .flat_map(|members| members.iter())
        };
        absent_from(room)
            .map(|user| {
                let rung = room.ringing.iter().find(|person| &person.id == user);
                let (name, avatar) = if room.person.as_ref() == Some(user) {
                    (room.name.as_str(), room.avatar.as_deref())
                } else if let Some(member) = members().find(|member| &member.id == user) {
                    (member.name.as_str(), member.avatar.as_deref())
                } else if let Some(person) = rung {
                    (person.name.as_str(), person.avatar.as_deref())
                } else {
                    (crate::i18n::tr("Discord user"), None)
                };
                Absent {
                    id: user.as_str(),
                    name,
                    avatar,
                    ringing: rung.is_some(),
                }
            })
            .collect()
    }

    /// Whether someone is being rung for the DM call this account is in;
    /// none if they can't be: they're in it already, or not in its DM.
    pub fn rung(&self, user: &str) -> Option<bool> {
        let room = self
            .rooms
            .iter()
            .find(|room| room.direct && room.capabilities.dm_calls && self.in_dm_call(room))?;
        let absent = self.discord_online && absent_from(room).any(|absent| absent == user);
        absent.then(|| room.ringing.iter().any(|person| person.id == user))
    }
}

impl Application {
    /// Opens the header's Ring popover: whom a group's call will ring, or in
    /// a call, who isn't in it.
    pub(super) fn open_ringing(&mut self) -> Vec<Effect> {
        let Some((offers, room)) = self.state.ringable().zip(self.state.selected.clone()) else {
            return vec![];
        };
        self.state.pins = None;
        self.state.add_people = None;
        self.state.group_edit = None;
        self.state.ring_picker = Some(RingPicker {
            room,
            offers,
            left_out: vec![],
        });
        vec![]
    }

    /// Leaves someone out of those the call will ring, or takes them back.
    pub(super) fn choose_rung(&mut self, user: String) -> Vec<Effect> {
        if let Some(picker) = &mut self.state.ring_picker {
            match picker.left_out.iter().position(|left| *left == user) {
                Some(index) => {
                    picker.left_out.remove(index);
                }
                None => picker.left_out.push(user),
            }
        }
        vec![]
    }

    /// Starts the group's call, with the camera on for a `video` one,
    /// ringing those chosen.
    pub(super) fn start_ringing(&mut self, video: bool) -> Vec<Effect> {
        if self.state.ringable() != Some(Ringable::Choose) {
            return vec![];
        }
        let Some(picker) = self.state.ring_picker.take() else {
            return vec![];
        };
        self.state.pending_ring = (!picker.left_out.is_empty()).then(|| {
            let ring = self
                .state
                .absent()
                .into_iter()
                .filter(|person| !picker.left_out.iter().any(|left| left == person.id))
                .map(|person| person.id.to_owned())
                .collect();
            (picker.room.clone(), ring)
        });
        self.state.pending_camera = video.then(|| picker.room.clone());
        self.join_or_switch(picker.room)
    }

    /// Joins a call, ringing only those chosen for it if any were.
    pub(super) fn join_call(&mut self, room: String) -> Vec<Effect> {
        let ring = self.state.pending_ring.take();
        self.voice_command(match ring {
            Some((chosen, ring)) if chosen == room => voice::Command::Call { room, ring },
            _ => voice::Command::Join(room),
        })
    }

    /// Rings someone for the DM call this account is in, or stops ringing
    /// them.
    pub(super) fn ring_person(&self, user: String, ring: bool) -> Vec<Effect> {
        if self.state.rung(&user) != Some(!ring) {
            return vec![];
        }
        let Some(room) = self.state.voice.room.clone() else {
            return vec![];
        };
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::RingPerson { room, user, ring },
        ))]
    }

    /// The Ring popover goes once the open DM no longer offers what it
    /// shows: the call started, ended or has everyone in it, or Discord went
    /// offline.
    pub(super) fn settle_ringing(&mut self) {
        if let Some(picker) = &self.state.ring_picker
            && self.state.ringable() != Some(picker.offers)
        {
            self.state.ring_picker = None;
        }
    }
}
