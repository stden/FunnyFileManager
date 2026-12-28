//! Purpose: Verify RFC 5929 channel-binding hash selection and malformed DER fallbacks.

use super::*;

fn tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    if content.len() < 128 {
        out.push(u8::try_from(content.len()).expect("short len"));
    } else {
        let bytes = content.len().to_be_bytes();
        let first = bytes
            .iter()
            .position(|&b| b != 0)
            .unwrap_or(bytes.len() - 1);
        let slice = &bytes[first..];
        out.push(0x80 | u8::try_from(slice.len()).expect("len octets"));
        out.extend_from_slice(slice);
    }
    out.extend_from_slice(content);
    out
}

fn fake_cert(oid: &[u8], tbs_pad: usize) -> Vec<u8> {
    let tbs = tlv(0x30, &vec![0xaa; tbs_pad]);
    let alg = tlv(0x30, &tlv(0x06, oid));
    let mut body = tbs;
    body.extend_from_slice(&alg);
    tlv(0x30, &body)
}

#[test]
fn picks_hash_matching_signature_algorithm_per_rfc5929() {
    for (oid, expected_len) in [
        (OID_RSA_SHA384, 48),
        (OID_ECDSA_SHA384, 48),
        (OID_RSA_SHA512, 64),
        (OID_ECDSA_SHA512, 64),
        (&[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0b], 32), // SHA-256
        (&[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x05], 32), // SHA-1 -> SHA-256
        (&[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x04], 32), // MD5 -> SHA-256
    ] {
        let der = fake_cert(oid, 140);
        assert_eq!(server_end_point(&der).len(), expected_len);
    }
}

#[test]
fn malformed_or_indefinite_der_falls_back_to_sha256() {
    for bad in [
        &b""[..],
        &[0x31, 0x00],
        &[0x30, 0x80],
        &[0x30, 0x04, 0x30, 0x02, 0x31, 0x00],
        &[0x30, 0x02, 0x31, 0x00],
        &[0x30, 0x04, 0x30, 0x00, 0x31, 0x00],
    ] {
        assert_eq!(server_end_point(bad), Sha256::digest(bad).to_vec());
    }
}
