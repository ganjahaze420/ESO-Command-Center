// Version 1 authenticates the complete header. Only ciphertext goes to disk.
use super::{err, Result, MB};
use aes_gcm::{aead::AeadInPlace, Aes256Gcm, KeyInit, Nonce, Tag};
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::Zeroizing;
pub(super) const MAGIC: &[u8; 8] = b"ECCBAK01";
const HEADER: usize = 8 + 16 + 12;
const MAX: usize = 530 * MB;
const ERROR: &str = "Incorrect password or damaged backup.";
pub(super) const FILE_LIMIT: usize = HEADER + MAX + 16;

fn cipher(password: &str, salt: &[u8]) -> Result<Aes256Gcm> {
    if password.is_empty() || password.len() > 1024 {
        return Err("Enter a password of up to 1,024 bytes.".into());
    }
    let params = Params::new(65536, 3, 1, Some(32)).map_err(err)?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut *key)
        .map_err(err)?;
    Ok(Aes256Gcm::new((&*key).into()))
}
pub(super) fn write(mut dest: impl std::io::Write, password: &str, mut zip: Vec<u8>) -> Result<()> {
    if zip.len() > MAX {
        return Err("Backup too large.".into());
    }
    let mut header = [0u8; HEADER];
    header[..8].copy_from_slice(MAGIC);
    getrandom::fill(&mut header[8..]).map_err(err)?;
    let tag = cipher(password, &header[8..24])?
        .encrypt_in_place_detached(Nonce::from_slice(&header[24..]), &header, &mut zip)
        .map_err(|_| "Could not encrypt backup.")?;
    dest.write_all(&header)
        .and_then(|_| dest.write_all(&zip))
        .and_then(|_| dest.write_all(&tag))
        .map_err(err)
}
pub(super) fn open(mut data: Vec<u8>, password: &str) -> Result<Zeroizing<Vec<u8>>> {
    if data.len() <= HEADER + 16 || data.len() > FILE_LIMIT || !data.starts_with(MAGIC) {
        return Err("Unsupported or incomplete protected backup.".into());
    }
    let end = data.len() - 16;
    let (header, rest) = data.split_at_mut(HEADER);
    let (body, tag) = rest.split_at_mut(end - HEADER);
    cipher(password, &header[8..24])?
        .decrypt_in_place_detached(
            Nonce::from_slice(&header[24..]),
            header,
            body,
            Tag::from_slice(tag),
        )
        .map_err(|_| ERROR)?;
    data.truncate(end);
    data.drain(..HEADER);
    Ok(Zeroizing::new(data))
}
