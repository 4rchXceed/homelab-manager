use openssl::asn1::Asn1Time;
use openssl::bn::{BigNum, MsbOption};
use openssl::hash::MessageDigest;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::x509::extension::{
    AuthorityKeyIdentifier, BasicConstraints, ExtendedKeyUsage, KeyUsage, SubjectAlternativeName,
    SubjectKeyIdentifier,
};
use openssl::x509::{X509, X509NameBuilder};

use crate::common::net::errors::CertGenerationError;

/// ! Disclaimer: this has been "vibe coded", I don't know shit about OpenSSL / certs, so if you know how to do this code cleaner, please do so. I just wanted to get it working for now.
/// This is one of the rare times I use a 100% AI generated code. (maybe the only time in this project)
/// I belive AI transparency is an important concept, so I'll be honest about it. Thanks and sorry for the mess.
/// (Affected functions: generate_ca, generate_server_leaf)
pub fn generate_ca() -> Result<(X509, PKey<Private>), CertGenerationError> {
    let rsa = Rsa::generate(3072).map_err(|_| CertGenerationError::FailedToGenerateRSAKey)?;
    let ca_key = PKey::from_rsa(rsa).map_err(|_| CertGenerationError::FailedToGenerateRSAKey)?;

    let mut name_builder =
        X509NameBuilder::new().map_err(|_| CertGenerationError::FailedToBuildName)?;
    name_builder
        .append_entry_by_text("CN", "My Local CA")
        .map_err(|_| CertGenerationError::FailedToBuildName)?;
    let name = name_builder.build();

    let mut cert_builder =
        X509::builder().map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .set_version(2)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .set_subject_name(&name)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .set_issuer_name(&name)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .set_pubkey(&ca_key)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let not_before =
        Asn1Time::days_from_now(0).map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;
    let not_after = Asn1Time::days_from_now(3650)
        .map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;
    cert_builder
        .set_not_before(&not_before)
        .map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;
    cert_builder
        .set_not_after(&not_after)
        .map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;

    let mut serial = BigNum::new().map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;
    serial
        .rand(159, MsbOption::MAYBE_ZERO, false)
        .map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;
    let asn1_serial = serial
        .to_asn1_integer()
        .map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;
    cert_builder
        .set_serial_number(&asn1_serial)
        .map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;

    // CA = TRUE
    let basic_constraints = BasicConstraints::new()
        .critical()
        .ca()
        .build()
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .append_extension(basic_constraints)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let key_usage = KeyUsage::new()
        .critical()
        .key_cert_sign()
        .crl_sign()
        .build()
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .append_extension(key_usage)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    cert_builder
        .sign(&ca_key, MessageDigest::sha256())
        .map_err(|_| CertGenerationError::FailedToSignCertificate)?;
    Ok((cert_builder.build(), ca_key))
}

pub fn generate_server_leaf(
    ips: &[String],
    ca_cert: &X509,
    ca_key: &PKey<Private>,
) -> Result<(X509, PKey<Private>), CertGenerationError> {
    let rsa = Rsa::generate(2048).map_err(|_| CertGenerationError::FailedToGenerateRSAKey)?;
    let server_key =
        PKey::from_rsa(rsa).map_err(|_| CertGenerationError::FailedToGenerateRSAKey)?;

    let mut cert_builder =
        X509::builder().map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .set_version(2)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    if ips.is_empty() {
        return Err(CertGenerationError::FailedToAddValidIPAddresses);
    }

    let mut name_builder =
        X509NameBuilder::new().map_err(|_| CertGenerationError::FailedToBuildName)?;
    name_builder
        .append_entry_by_text("CN", &ips[0])
        .map_err(|_| CertGenerationError::FailedToBuildName)?;
    let name = name_builder.build();

    cert_builder
        .set_subject_name(&name)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    cert_builder
        .set_issuer_name(ca_cert.subject_name())
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .set_pubkey(&server_key)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let not_before =
        Asn1Time::days_from_now(0).map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;
    let not_after =
        Asn1Time::days_from_now(365).map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;
    cert_builder
        .set_not_before(&not_before)
        .map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;
    cert_builder
        .set_not_after(&not_after)
        .map_err(|_| CertGenerationError::FailedToSetValidityPeriod)?;

    let mut serial = BigNum::new().map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;
    serial
        .rand(159, MsbOption::MAYBE_ZERO, false)
        .map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;
    let asn1_serial = serial
        .to_asn1_integer()
        .map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;
    cert_builder
        .set_serial_number(&asn1_serial)
        .map_err(|_| CertGenerationError::FailedToSetSerialNumber)?;

    let basic_constraints = BasicConstraints::new()
        .critical()
        .build()
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .append_extension(basic_constraints)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let key_usage = KeyUsage::new()
        .critical()
        .digital_signature()
        .key_encipherment()
        .build()
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    cert_builder
        .append_extension(key_usage)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let ext_key_usage = ExtendedKeyUsage::new()
        .server_auth()
        .client_auth()
        .build()
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;
    cert_builder
        .append_extension(ext_key_usage)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let mut san_builder = SubjectAlternativeName::new();
    for ip in ips.iter() {
        if let Ok(ip) = ip.parse::<std::net::IpAddr>() {
            san_builder.ip(&ip.to_string());
        } else {
            san_builder.dns(ip);
        }
    }

    let san_ext = {
        let ctx = cert_builder.x509v3_context(Some(ca_cert), None);
        san_builder
            .build(&ctx)
            .map_err(|_| CertGenerationError::FailedToAddValidIPAddresses)?
    };
    cert_builder
        .append_extension(san_ext)
        .map_err(|_| CertGenerationError::FailedToAddValidIPAddresses)?;

    let ski = {
        let ctx = cert_builder.x509v3_context(Some(ca_cert), None);
        SubjectKeyIdentifier::new()
            .build(&ctx)
            .map_err(|_| CertGenerationError::FailedToBuildCertificate)?
    };
    cert_builder
        .append_extension(ski)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    let aki = {
        let ctx = cert_builder.x509v3_context(Some(ca_cert), None);
        AuthorityKeyIdentifier::new()
            .keyid(false)
            .issuer(false)
            .build(&ctx)
            .map_err(|_| CertGenerationError::FailedToBuildCertificate)?
    };
    cert_builder
        .append_extension(aki)
        .map_err(|_| CertGenerationError::FailedToBuildCertificate)?;

    cert_builder
        .sign(ca_key, MessageDigest::sha256())
        .map_err(|_| CertGenerationError::FailedToSignCertificate)?;

    Ok((cert_builder.build(), server_key))
}
