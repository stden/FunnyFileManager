//! Purpose: `tls-server-end-point` takes its hash from the certificate's
//! signature algorithm (RFC 5929 §4.1); SHA-256 replaces MD5 and SHA-1.
//!
//! `certs/` holds throwaway self-signed certificates made with `openssl req
//! -x509`, one per signature algorithm; their keys were not kept.

use sha2::{Digest, Sha256, Sha384, Sha512};

use super::super::channel_binding::end_point_hash;

/// The digest a certificate's signature algorithm calls for.
type Expected = fn(&[u8]) -> Vec<u8>;

fn sha256(der: &[u8]) -> Vec<u8> {
    Sha256::digest(der).to_vec()
}

fn sha384(der: &[u8]) -> Vec<u8> {
    Sha384::digest(der).to_vec()
}

fn sha512(der: &[u8]) -> Vec<u8> {
    Sha512::digest(der).to_vec()
}

macro_rules! certificate {
    ($name:literal, $expected:ident) => {
        (
            $name,
            include_bytes!(concat!("certs/", $name, ".der")).as_slice(),
            $expected,
        )
    };
}

#[test]
fn the_hash_follows_the_signature_algorithm_of_the_certificate() {
    let cases: [(&str, &[u8], Expected); 7] = [
        certificate!("rsa-sha1", sha256),
        certificate!("ecdsa-sha256", sha256),
        certificate!("ecdsa-sha384", sha384),
        certificate!("ecdsa-sha512", sha512),
        certificate!("rsa-sha384", sha384),
        certificate!("pss-sha512", sha512),
        certificate!("ed25519", sha256),
    ];
    for (name, der, expected) in cases {
        assert_eq!(end_point_hash(der), expected(der), "{name}");
    }
}

#[test]
fn bytes_that_are_no_certificate_fall_back_to_sha256() {
    let truncated = &include_bytes!("certs/ecdsa-sha384.der")[..40];
    let broken: [&[u8]; 8] = [
        &[],
        &[0x31, 0x00],
        &[0x30, 0x80],
        &[0x30, 0x04, 0x30, 0x02, 0x31, 0x00],
        &[0x30, 0x02, 0x31, 0x00],
        &[0x30, 0x04, 0x30, 0x00, 0x31, 0x00],
        &[0x30, 0x84, 0xff, 0xff, 0xff, 0xff],
        truncated,
    ];
    for der in broken {
        assert_eq!(end_point_hash(der), Sha256::digest(der).to_vec());
    }
}
