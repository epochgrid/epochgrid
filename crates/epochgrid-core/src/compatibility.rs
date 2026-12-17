//! Independent v1 reference bytes. Synthetic payloads are never used for admission.
use crate::wire::RegistrationPayload;
use anyhow::Result;
use data_encoding::HEXLOWER;
use serde::Deserialize;
use std::collections::BTreeMap;

pub(crate) const GID: &str = "0123456789abcdef0123456789abcdef";

#[derive(Deserialize)]
struct Record {
    bytes: String,
    signature: String,
}

#[derive(Deserialize)]
pub(crate) struct References {
    pub device: String,
    pub peer: String,
    directory: String,
    records: BTreeMap<String, Record>,
}

impl References {
    pub fn load() -> Result<Self> {
        Ok(serde_json::from_str(include_str!("signed-v1.json"))?)
    }

    pub fn verify(&self, name: &str, bytes: &[u8]) -> Result<()> {
        let reference = &self.records[name];
        assert_eq!(HEXLOWER.encode(bytes), reference.bytes, "{name}");
        let signer = match name {
            "transparency" | "revocation" => &self.directory,
            _ => &self.device,
        };
        nkeys::KeyPair::from_public_key(signer)?
            .verify(bytes, &HEXLOWER.decode(reference.signature.as_bytes())?)?;
        Ok(())
    }

    pub fn checkpoint(&self, name: &str) -> Result<crate::transparency::Checkpoint> {
        Ok(crate::transparency::Checkpoint {
            version: 1,
            size: 0,
            root: crate::transparency::hash(&[])?,
            signer: self.directory.clone(),
            signature: HEXLOWER.decode(self.records[name].signature.as_bytes())?,
        })
    }
}

pub(crate) fn application(name: &str) -> Result<Vec<u8>> {
    let data: BTreeMap<String, String> = serde_json::from_str(include_str!("application-v1.json"))?;
    Ok(HEXLOWER.decode(data[name].as_bytes())?)
}

#[test]
fn m36_registration() -> Result<()> {
    let r = References::load()?;
    let payload = RegistrationPayload {
        protocol_version: 1,
        user_id: "alice".into(),
        device_id: "laptop".into(),
        nats_public_key: r.device.clone(),
        mls_credential: b"abc".to_vec(),
        mls_key_package: b"def".to_vec(),
        generation: 129,
        created_at: 1_700_000_000,
    };
    r.verify("registration", &payload.signing_bytes()?)
}
