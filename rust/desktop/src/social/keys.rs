//! Who one is among friends, and how everything is shut before leaving the computer.
//!
//! A person is an Ed25519 key that comes out of twelve words: how it gets to another computer is in `door`. With the same key, two friends reach a secret only
//! they know, and everything between them goes shut with it. What is shared with several has its own key, handed to each one shut.
use anyhow::{Context, Result, ensure};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use curve25519_dalek::edwards::CompressedEdwardsY;
use ed25519_dalek::{Signer, SigningKey};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use nakar_language::t;
use sha2::Sha256;

pub(super) type Secret = [u8; 32];

pub(super) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(b)
}
pub(super) fn to64(b: &[u8]) -> String {
    glib::base64_encode(b)
        .trim_end_matches('=')
        .replace('+', "-")
        .replace('/', "_")
}
pub(super) fn from64(s: &str) -> Option<Vec<u8>> {
    let fine = s
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !fine || s.len() % 4 == 1 {
        return None;
    }
    let mut s = s.replace('-', "+").replace('_', "/");
    while !s.len().is_multiple_of(4) {
        s.push('=');
    }
    Some(glib::base64_decode(&s))
}
pub(super) fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
pub(super) fn sha(b: &[u8]) -> Secret {
    use sha2::Digest;
    Sha256::digest(b).into()
}
fn derive(from: &[u8], what: &str) -> Secret {
    let mut out = [0; 32];
    // 32 bytes is always a length it can give
    let _ = Hkdf::<Sha256>::new(None, from).expand(what.as_bytes(), &mut out);
    out
}

/// Shuts `data` with `key`. `what` says what it is: something shut as one thing does not open as another.
pub(super) fn shut(key: &Secret, what: &str, data: &[u8]) -> Result<Vec<u8>> {
    shut_as(key, what, random()?, data)
}
fn shut_as(key: &Secret, what: &str, nonce: [u8; 24], data: &[u8]) -> Result<Vec<u8>> {
    let body = XChaCha20Poly1305::new(key.into())
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: data,
                aad: what.as_bytes(),
            },
        )
        .map_err(|_| anyhow::anyhow!("shut"))?;
    Ok([&nonce[..], &body].concat())
}
pub(super) fn open(key: &Secret, what: &str, b: &[u8]) -> Result<Vec<u8>> {
    let wrong = || t("What arrived has been changed on the way, so it wasn’t opened");
    ensure!(b.len() > 24, wrong());
    let (nonce, body) = b.split_at(24);
    let nonce: [u8; 24] = nonce.try_into()?;
    XChaCha20Poly1305::new(key.into())
        .decrypt(
            &XNonce::from(nonce),
            Payload {
                msg: body,
                aad: what.as_bytes(),
            },
        )
        .map_err(|_| anyhow::anyhow!(wrong()))
}

/// From a PIN, what shows that one has it and the key it opens with. Slow and with much memory on purpose: it is short, and this is what makes
/// guessing it expensive for whoever got hold of what the cloud keeps.
pub(super) fn pin(pin: &str, salt: &[u8]) -> Result<(Secret, Secret)> {
    let how = argon2::Params::new(64 << 10, 3, 1, Some(32)).map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut out = [0; 32];
    argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, how)
        .hash_password_into(pin.as_bytes(), salt, &mut out)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok((derive(&out, "proof"), derive(&out, "lock")))
}
/// The lock of a PIN is only whole with the half the cloud gives to whoever got the PIN right.
pub(super) fn joined(lock: &Secret, half: &str) -> Secret {
    derive(&[&lock[..], half.as_bytes()].concat(), "joined")
}

/// The key of something shared: names its pieces and shuts them.
pub(super) struct Content(Secret);
impl Content {
    pub fn new(key: Secret) -> Self {
        Self(key)
    }
    /// The key of the letter that tells what it is.
    pub fn letter(&self) -> Secret {
        derive(&self.0, "letter")
    }
    /// The same piece always has the same name, so it goes up only once; without the key, the name says nothing of what is inside.
    pub fn name(&self, piece: &[u8]) -> Result<Secret> {
        let mut m = <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(&derive(&self.0, "names"))?;
        m.update(piece);
        Ok(m.finalize().into_bytes().into())
    }
    pub fn shut(&self, name: &Secret, piece: &[u8]) -> Result<Vec<u8>> {
        let light = zstd::bulk::compress(piece, 3)?;
        let (how, data) = if light.len() < piece.len() {
            (1, &light[..])
        } else {
            (0, piece)
        };
        // Its nonce comes from what it holds: two different pieces never share it
        shut_as(
            &derive(&self.0, "pieces"),
            "piece",
            name[..24].try_into()?,
            &[&[how], data].concat(),
        )
    }
    pub fn open(&self, name: &Secret, b: &[u8], most: usize) -> Result<Vec<u8>> {
        let b = open(&derive(&self.0, "pieces"), "piece", b)?;
        let (how, data) = b.split_first().context("piece")?;
        let piece = if *how == 1 {
            zstd::bulk::decompress(data, most)?
        } else {
            data.to_vec()
        };
        ensure!(
            self.name(&piece)? == *name,
            t("What arrived has been changed on the way, so it wasn’t opened")
        );
        Ok(piece)
    }
}

/// Oneself.
pub(super) struct Me {
    entropy: [u8; 16],
    key: SigningKey,
}
impl Me {
    pub fn new(entropy: [u8; 16]) -> Self {
        Self {
            entropy,
            key: SigningKey::from_bytes(&derive(&entropy, "person")),
        }
    }
    pub fn entropy(&self) -> &[u8; 16] {
        &self.entropy
    }
    /// The words that bring this person back on another computer.
    pub fn words(&self) -> Result<String> {
        Ok(bip39::Mnemonic::from_entropy(&self.entropy)?.to_string())
    }
    pub fn from_words(words: &str) -> Result<Self> {
        let wrong = || t("Those aren’t the twelve words, or one of them is misspelled");
        let clean = words
            .to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let m = bip39::Mnemonic::parse_normalized(&clean).map_err(|_| anyhow::anyhow!(wrong()))?;
        let e: [u8; 16] = m
            .to_entropy()
            .try_into()
            .map_err(|_| anyhow::anyhow!(wrong()))?;
        Ok(Self::new(e))
    }
    pub fn id(&self) -> String {
        to64(self.key.verifying_key().as_bytes())
    }
    pub fn sign(&self, what: &str) -> String {
        to64(&self.key.sign(what.as_bytes()).to_bytes())
    }
    /// For what only oneself opens: the copy of the friends that is kept outside.
    pub fn own(&self) -> Secret {
        derive(&self.entropy, "own")
    }
    /// The secret with another person: the same one from both sides.
    pub fn with(&self, other: &str) -> Result<Secret> {
        let b: [u8; 32] = person(other).context("person")?;
        let point = CompressedEdwardsY(b)
            .decompress()
            .context("person")?
            .to_montgomery();
        let shared = point.mul_clamped(self.key.to_scalar_bytes());
        ensure!(shared.to_bytes() != [0; 32], "person");
        Ok(derive(&shared.to_bytes(), "between two")) // untranslated
    }
}
/// The 32 bytes of a person, if it is written as it should.
pub(super) fn person(id: &str) -> Option<[u8; 32]> {
    let b: [u8; 32] = from64(id)?.try_into().ok()?;
    (id.len() == 43 && to64(&b) == id).then_some(b)
}
/// How a friend is called among the files of this computer.
pub(super) fn short(id: &str) -> String {
    format!("f{}", &hex(&sha(id.as_bytes()))[..16])
}

/// What one sends for somebody to come in: who one is and a ticket that works once.
pub(super) struct Invitation {
    pub who: String,
    pub token: [u8; 16],
    pub name: String,
}
pub(super) const CODE: &str = "nakar-";
impl Invitation {
    pub fn code(&self) -> Result<String> {
        let mut b = vec![1];
        b.extend(person(&self.who).context("person")?);
        b.extend(self.token);
        b.extend(self.name.as_bytes());
        let mark = sha(&b);
        b.extend(&mark[..4]);
        Ok(format!("{CODE}{}", to64(&b)))
    }
    pub fn read(code: &str) -> Result<Self> {
        let wrong = || t("That code isn’t complete. Copy it again, whole");
        // Messages break long lines and people copy a space too many
        let code: String = code.split_whitespace().collect();
        let b = code
            .strip_prefix(CODE)
            .and_then(from64)
            .filter(|b| b.len() > 53)
            .context(wrong())?;
        let (body, mark) = b.split_at(b.len() - 4);
        ensure!(sha(body)[..4] == *mark, wrong());
        ensure!(
            body[0] == 1,
            t("That code is from a newer version of NakarOS")
        );
        Ok(Self {
            who: to64(&body[1..33]),
            token: body[33..49].try_into()?,
            name: super::valid_person(std::str::from_utf8(&body[49..])?)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_bring_the_same_person_back() {
        let a = Me::new([7; 16]);
        let w = a.words().unwrap();
        assert_eq!(w.split(' ').count(), 12);
        assert_eq!(
            Me::from_words(&format!("  1. {}\n", w.to_uppercase().replace(' ', ",  ")))
                .unwrap()
                .id(),
            a.id()
        );
        assert!(Me::from_words("one two three").is_err());
    }

    #[test]
    fn only_the_two_of_them_open_it() {
        let (a, b, c) = (Me::new([1; 16]), Me::new([2; 16]), Me::new([3; 16]));
        let s = shut(&a.with(&b.id()).unwrap(), "msg", b"hola").unwrap();
        assert_eq!(open(&b.with(&a.id()).unwrap(), "msg", &s).unwrap(), b"hola");
        assert!(open(&c.with(&a.id()).unwrap(), "msg", &s).is_err());
        assert!(open(&b.with(&a.id()).unwrap(), "other", &s).is_err());
        let mut bad = s.clone();
        bad[30] ^= 1;
        assert!(open(&b.with(&a.id()).unwrap(), "msg", &bad).is_err());
        assert!(a.with("x").is_err() && a.with(&"A".repeat(43)).is_err());
    }

    #[test]
    fn a_piece_is_named_the_same_only_with_its_key() {
        let (k, other) = (Content::new([1; 32]), Content::new([2; 32]));
        for piece in [vec![7; 90_000], (0..=255).collect::<Vec<u8>>()] {
            let n = k.name(&piece).unwrap();
            assert_eq!(n, k.name(&piece).unwrap());
            assert_ne!(n, other.name(&piece).unwrap());
            let s = k.shut(&n, &piece).unwrap();
            assert_eq!(k.open(&n, &s, 1 << 20).unwrap(), piece);
            assert!(other.open(&n, &s, 1 << 20).is_err());
        }
    }

    #[test]
    fn a_code_says_the_same_on_the_other_side() {
        let a = Invitation {
            who: Me::new([9; 16]).id(),
            token: [5; 16],
            name: "Ana Peña".into(),
        };
        let code = a.code().unwrap();
        assert!(code.len() < 100, "{}", code.len());
        let b = Invitation::read(&format!(" {}\n{} ", &code[..40], &code[40..])).unwrap();
        assert_eq!((b.who, b.token, b.name), (a.who, a.token, a.name));
        for bad in [&code[..code.len() - 3], &code[6..], "nakar-", "hola"] {
            assert!(Invitation::read(bad).is_err());
        }
    }
}
