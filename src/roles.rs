//! What someone is in the house. kernoid keeps who has which role, as roles of the Sanatorium's project.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Nurse,
    Doctor,
    FrontDesk,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Nurse, Role::Doctor, Role::FrontDesk];

    /// The role's key in kernoid.
    pub fn key(self) -> &'static str {
        match self {
            Role::Nurse => "nurse",
            Role::Doctor => "doctor",
            Role::FrontDesk => "front_desk",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Role::Nurse => "Nurse",
            Role::Doctor => "Doctor",
            Role::FrontDesk => "Front desk",
        }
    }

    /// The Sanatorium's roles among the keys kernoid names. A key we do not know gives nothing.
    pub fn known(keys: &BTreeSet<String>) -> BTreeSet<Role> {
        Role::ALL.into_iter().filter(|role| keys.contains(role.key())).collect()
    }
}
