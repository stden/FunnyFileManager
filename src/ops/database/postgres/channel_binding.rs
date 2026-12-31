//! Purpose: The `tls-server-end-point` data of a server certificate (RFC 5929),
//! whose hash is named by the certificate's own signature algorithm.
//!
//! Only that one field is read, from a certificate the TLS handshake already
//! accepted, so no X.509 library is pulled in for it.

use sha2::{Digest, Sha256, Sha384, Sha512};

const SEQUENCE: u8 = 0x30;
const OBJECT_ID: u8 = 0x06;
const EXPLICIT_0: u8 = 0xa0;

/// sha384WithRSAEncryption, ecdsa-with-SHA384 and id-sha384.
const SHA384: [&[u8]; 3] = [
    &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0c],
    &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x03],
    &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02],
];
/// sha512WithRSAEncryption, ecdsa-with-SHA512 and id-sha512.
const SHA512: [&[u8]; 3] = [
    &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0d],
    &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x04],
    &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03],
];
/// RSASSA-PSS names its hash in the parameters.
const RSA_PSS: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0a];

/// Hash of the certificate `der`. MD5 and SHA-1 are replaced by SHA-256, which
/// is also what anything unrecognized gets.
pub(super) fn end_point_hash(der: &[u8]) -> Vec<u8> {
    match signature_hash_id(der) {
        Some(id) if SHA384.contains(&id) => Sha384::digest(der).to_vec(),
        Some(id) if SHA512.contains(&id) => Sha512::digest(der).to_vec(),
        _ => Sha256::digest(der).to_vec(),
    }
}

/// The OID that names the signature's hash: the algorithm itself, or for
/// RSASSA-PSS the hash in its parameters.
fn signature_hash_id(der: &[u8]) -> Option<&[u8]> {
    let (certificate, _) = element(der, SEQUENCE)?;
    let (_signed, after) = element(certificate, SEQUENCE)?;
    let (algorithm, _) = element(after, SEQUENCE)?;
    let (id, parameters) = element(algorithm, OBJECT_ID)?;
    if id != RSA_PSS {
        return Some(id);
    }
    let (fields, _) = element(parameters, SEQUENCE)?;
    let (hash, _) = element(fields, EXPLICIT_0)?;
    let (hash, _) = element(hash, SEQUENCE)?;
    element(hash, OBJECT_ID).map(|(id, _)| id)
}

/// Split the DER element tagged `tag` off `input`: its content, then the rest.
fn element(input: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
    let (&found, input) = input.split_first()?;
    let (&first, mut input) = input.split_first()?;
    if found != tag {
        return None;
    }
    let mut length = usize::from(first);
    if first >= 0x80 {
        let (digits, rest) = input.split_at_checked(usize::from(first - 0x80))?;
        if digits.is_empty() || digits.len() > 4 {
            return None;
        }
        length = digits
            .iter()
            .fold(0, |sum, &digit| (sum << 8) | usize::from(digit));
        input = rest;
    }
    input.split_at_checked(length)
}
