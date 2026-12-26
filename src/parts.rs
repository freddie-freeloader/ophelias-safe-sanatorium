//! The parts of the program, and which of them each edition has switched on (plan/ROADMAP.md, "Two editions, one program").

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    Hospital,
    Practice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Patients,
    Wards,
    Documents,
    Booking,
    Appointments,
    WaitingRoom,
    VisitNotes,
    Operations,
}

impl Edition {
    pub fn name(self) -> &'static str {
        match self {
            Edition::Hospital => "Hospital",
            Edition::Practice => "Practice",
        }
    }

    fn parts(self) -> &'static [Part] {
        match self {
            Edition::Hospital => &[Part::Patients, Part::Wards, Part::Documents, Part::Booking, Part::Operations],
            Edition::Practice => &[
                Part::Patients,
                Part::Documents,
                Part::Booking,
                Part::Appointments,
                Part::WaitingRoom,
                Part::VisitNotes,
            ],
        }
    }

    /// The edition's parts, with single ones switched on or off by the configuration.
    pub fn with(self, switches: &BTreeMap<Part, bool>) -> Result<BTreeSet<Part>, String> {
        let mut parts: BTreeSet<Part> = self.parts().iter().copied().collect();
        for (part, on) in switches {
            if *on {
                parts.insert(*part)
            } else {
                parts.remove(part)
            };
        }
        if !parts.contains(&Part::Patients) {
            return Err("the part `patients` cannot be switched off: every other part needs it".into());
        }
        Ok(parts)
    }
}

impl Part {
    pub const ALL: [Part; 8] = [
        Part::Patients,
        Part::Wards,
        Part::Documents,
        Part::Booking,
        Part::Appointments,
        Part::WaitingRoom,
        Part::VisitNotes,
        Part::Operations,
    ];

    /// The part's place in the address.
    pub fn path(self) -> &'static str {
        match self {
            Part::Patients => "patients",
            Part::Wards => "wards",
            Part::Documents => "documents",
            Part::Booking => "booking",
            Part::Appointments => "appointments",
            Part::WaitingRoom => "waiting-room",
            Part::VisitNotes => "visit-notes",
            Part::Operations => "operations",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Patients => "Patients",
            Part::Wards => "Wards and beds",
            Part::Documents => "Documents",
            Part::Booking => "Rooms and devices",
            Part::Appointments => "Appointments",
            Part::WaitingRoom => "Waiting room",
            Part::VisitNotes => "Visit notes",
            Part::Operations => "Operations",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Part::Patients => "🧸",
            Part::Wards => "🛏️",
            Part::Documents => "📄",
            Part::Booking => "🚪",
            Part::Appointments => "📅",
            Part::WaitingRoom => "🪑",
            Part::VisitNotes => "📝",
            Part::Operations => "🩹",
        }
    }

    /// Whether there is something behind the door yet.
    pub fn built(self) -> bool {
        matches!(self, Part::Patients | Part::Wards)
    }

    pub fn at(path: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.path() == path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_practice_has_no_wards_and_no_operations() {
        let parts = Edition::Practice.with(&BTreeMap::new()).unwrap();
        assert!(!parts.contains(&Part::Wards) && !parts.contains(&Part::Operations));
        assert!(parts.contains(&Part::Appointments) && parts.contains(&Part::WaitingRoom));
    }

    #[test]
    fn a_single_part_can_be_switched() {
        let switches = BTreeMap::from([(Part::Operations, false), (Part::Appointments, true)]);
        let parts = Edition::Hospital.with(&switches).unwrap();
        assert!(!parts.contains(&Part::Operations) && parts.contains(&Part::Appointments));
    }

    #[test]
    fn patients_stay_on() {
        assert!(Edition::Hospital.with(&BTreeMap::from([(Part::Patients, false)])).is_err());
    }
}
