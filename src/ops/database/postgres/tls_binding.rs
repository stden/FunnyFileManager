//! Purpose: RFC 5929 `tls-server-end-point` channel-binding digest selection from leaf DER certificates.

use sha2::{Digest, Sha256, Sha384, Sha512};

const OID_RSA_SHA384: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0c];
const OID_RSA_SHA512: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0d];
const OID_ECDSA_SHA384: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x03];
const OID_ECDSA_SHA512: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x04];

/// Computes RFC 5929 §4.1 `tls-server-end-point` bytes for a DER X.509 certificate.
pub(super) fn server_end_point(cert_der: &[u8]) -> Vec<u8> {
    match signature_algorithm_oid(cert_der) {
        Some(OID_RSA_SHA384 | OID_ECDSA_SHA384) => Sha384::digest(cert_der).to_vec(),
        Some(OID_RSA_SHA512 | OID_ECDSA_SHA512) => Sha512::digest(cert_der).to_vec(),
        _ => Sha256::digest(cert_der).to_vec(),
    }
}

fn signature_algorithm_oid(cert_der: &[u8]) -> Option<&[u8]> {
    let (cert_tag, cert_seq, _) = parse_tlv(cert_der)?;
    if cert_tag != 0x30 {
        return None;
    }
    let (tbs_tag, _, rest) = parse_tlv(cert_seq)?;
    if tbs_tag != 0x30 {
        return None;
    }
    let (alg_tag, alg_seq, _) = parse_tlv(rest)?;
    if alg_tag != 0x30 {
        return None;
    }
    let (oid_tag, oid_bytes, _) = parse_tlv(alg_seq)?;
    (oid_tag == 0x06).then_some(oid_bytes)
}

fn parse_tlv(input: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *input.first()?;
    let after_tag = input.get(1..)?;
    let (len, content) = parse_der_length(after_tag)?;
    let (value, rest) = content.split_at_checked(len)?;
    Some((tag, value, rest))
}

fn parse_der_length(input: &[u8]) -> Option<(usize, &[u8])> {
    let first = *input.first()?;
    let rest = input.get(1..)?;
    if first < 0x80 {
        return Some((usize::from(first), rest));
    }
    let count = usize::from(first & 0x7f);
    if count == 0 || count > size_of::<usize>() {
        return None;
    }
    let (len_bytes, content) = rest.split_at_checked(count)?;
    let len = len_bytes.iter().try_fold(0_usize, |acc, &byte| {
        acc.checked_shl(8)?.checked_add(usize::from(byte))
    })?;
    Some((len, content))
}

#[cfg(test)]
mod tests;
