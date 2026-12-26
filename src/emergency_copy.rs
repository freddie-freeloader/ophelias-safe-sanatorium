//! The emergency copy: a ward's board, sealed so that only the ward's nurses and doctors can open it, without any server.
//!
//! After its PIN and a touch, a security key gives a secret that nothing else can give (WebAuthn's PRF extension). A key
//! pair is made from it, anew each time. The server knows the public half alone and seals to it, so nothing that is kept,
//! here or on a staff computer, opens a copy. `trials/offline-login` tried this against other ways.

use std::fmt;

use kernoid_codec::base64::URL_SAFE_NO_PAD;
use kernoid_crypt::{
    Domain,
    pq::{self, HybridKeys, HybridReceivingKey},
    seal::{self, Key},
};
use serde::{Deserialize, Serialize};

const DOMAIN: Domain = Domain { label: "sanatorium/emergency-copy", scheme: "sanatorium" };

/// How long a copy can be opened. Tablets get lost more easily.
pub fn lifetime(tablet: bool) -> i64 {
    let hours = if tablet { 2 } else { 8 };
    hours * 60 * 60
}

/// In plain sight on the staff computer, but bound to all that is sealed: with anything changed here, nothing opens.
/// Times are seconds since 1970.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// The row in `copies` that says who is in it.
    pub copy: i64,
    pub computer: String,
    pub ward: String,
    pub made_at: i64,
    pub ends_at: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Copy {
    pub about: About,
    to: Vec<SealedTo>,
    board: String,
}

#[derive(Serialize, Deserialize)]
struct SealedTo {
    credential: String,
    /// An [`Inside`].
    sealed: String,
}

#[derive(Serialize, Deserialize)]
struct Inside {
    subject: String,
    name: String,
    /// What the board is sealed with.
    key: String,
}

/// Someone a copy is sealed to.
#[derive(sqlx::FromRow)]
pub struct Reader {
    pub subject: String,
    pub name: String,
    pub credential: String,
    pub receiving: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bed {
    pub name: String,
    pub patient: Option<Lying>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lying {
    pub id: i64,
    pub name: String,
    pub born: String,
    pub admitted: i64,
}

/// A look at a copy, as the staff computer notes it. Nobody is named: the server knows who and which patients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub copy: i64,
    pub subject: String,
    pub at: i64,
}

/// Something could not be sealed; there is nothing to say about why.
#[derive(Debug)]
pub struct Unsealable;

impl fmt::Display for Unsealable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the copy could not be sealed")
    }
}

impl std::error::Error for Unsealable {}

fn keys(secret: [u8; 32]) -> HybridKeys {
    HybridKeys::from_seed(DOMAIN, secret)
}

/// The public half of a security key's secret: what the server may know.
pub fn receiving(secret: [u8; 32]) -> Vec<u8> {
    keys(secret).receiving().0.clone()
}

/// Whether this can be sealed to.
pub fn is_receiving(key: &[u8]) -> bool {
    key.len() == pq::RECEIVING_KEY_LEN && pq::seal(DOMAIN, &HybridReceivingKey(key.to_vec()), b"trying", b"").is_ok()
}

fn json(value: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(value).expect("text and numbers")
}

pub fn make(about: About, readers: &[Reader], beds: &[Bed]) -> Result<Copy, Unsealable> {
    let bound = json(&about);
    let key = Key::random().map_err(|_| Unsealable)?;
    let board = seal::seal(&key, &bound, &json(&beds)).map_err(|_| Unsealable)?;
    let to = readers
        .iter()
        .map(|reader| {
            let key = URL_SAFE_NO_PAD.encode(key.as_bytes());
            let inside = json(&Inside { subject: reader.subject.clone(), name: reader.name.clone(), key });
            let sealed = pq::seal(DOMAIN, &HybridReceivingKey(reader.receiving.clone()), &bound, &inside)
                .map_err(|_| Unsealable)?;
            Ok(SealedTo { credential: reader.credential.clone(), sealed: URL_SAFE_NO_PAD.encode(sealed) })
        })
        .collect::<Result<_, Unsealable>>()?;
    Ok(Copy { about, to, board: URL_SAFE_NO_PAD.encode(board) })
}

/// Who opened a copy, and what is in it.
#[derive(Debug, PartialEq, Eq)]
pub struct Opened {
    pub subject: String,
    pub name: String,
    pub beds: Vec<Bed>,
}

impl Copy {
    /// The security keys the browser may ask for.
    pub fn credentials(&self) -> Vec<&str> {
        self.to.iter().map(|to| to.credential.as_str()).collect()
    }

    /// Opens it with the secret of a security key, if it is sealed to that one and nothing was changed.
    pub fn open(&self, credential: &str, secret: [u8; 32]) -> Option<Opened> {
        let bound = json(&self.about);
        let to = self.to.iter().find(|to| to.credential == credential)?;
        let inside = keys(secret).open(&bound, &URL_SAFE_NO_PAD.decode(&to.sealed).ok()?).ok()?;
        let inside: Inside = serde_json::from_slice(&inside).ok()?;
        let key = Key::from_slice(&URL_SAFE_NO_PAD.decode(&inside.key).ok()?)?;
        let board = seal::open(&key, &bound, &URL_SAFE_NO_PAD.decode(&self.board).ok()?).ok()?;
        Some(Opened { subject: inside.subject, name: inside.name, beds: serde_json::from_slice(&board).ok()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy() -> (Copy, Vec<Bed>) {
        let about = About { copy: 7, computer: "Desk".into(), ward: "Moonflower".into(), made_at: 1000, ends_at: 2000 };
        let reader = |name: &str, secret| Reader {
            subject: name.to_lowercase(),
            name: name.into(),
            credential: format!("{name}s-key"),
            receiving: receiving(secret),
        };
        let bea = Lying { id: 1001, name: "Bea Buttercup".into(), born: "1980-05-04".into(), admitted: 900 };
        let beds = vec![Bed { name: "Bed 1".into(), patient: Some(bea) }, Bed { name: "Bed 2".into(), patient: None }];
        (make(about, &[reader("Nell", [1; 32]), reader("Dahlia", [2; 32])], &beds).unwrap(), beds)
    }

    #[test]
    fn it_opens_with_the_right_key_alone() {
        let (copy, beds) = copy();
        let opened = copy.open("Nells-key", [1; 32]).unwrap();
        assert_eq!(opened, Opened { subject: "nell".into(), name: "Nell".into(), beds });
        assert_eq!(copy.open("Dahlias-key", [2; 32]).unwrap().name, "Dahlia");
        for (credential, secret) in [("Nells-key", [2; 32]), ("Nells-key", [0; 32]), ("Nicos-key", [1; 32])] {
            assert_eq!(copy.open(credential, secret), None);
        }
    }

    #[test]
    fn nothing_about_it_can_be_changed() {
        for change in [
            |about: &mut About| about.ends_at += 1,
            |about: &mut About| about.made_at += 1,
            |about: &mut About| about.ward = "Starlight".into(),
            |about: &mut About| about.copy = 8,
        ] {
            let (mut copy, _) = copy();
            change(&mut copy.about);
            assert_eq!(copy.open("Nells-key", [1; 32]), None);
        }
    }

    #[test]
    fn it_says_nothing_about_people() {
        let (copy, _) = copy();
        let mut seen = String::from_utf8(json(&copy)).unwrap();
        for sealed in copy.to.iter().map(|to| &to.sealed).chain([&copy.board]) {
            seen += &String::from_utf8_lossy(&URL_SAFE_NO_PAD.decode(sealed).unwrap());
        }
        for word in ["Bea", "Buttercup", "1980", "1001", "nell", "\"Nell\""] {
            assert!(!seen.contains(word), "{word}");
        }
    }

    #[test]
    fn only_a_real_public_key_is_taken() {
        assert!(is_receiving(&receiving([1; 32])));
        assert!(!is_receiving(&[]) && !is_receiving(&[0xff; pq::RECEIVING_KEY_LEN]));
    }
}
