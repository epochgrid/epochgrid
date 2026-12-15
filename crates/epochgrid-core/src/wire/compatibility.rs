//! Format-only vectors. The synthetic fields are deliberately not valid credentials.
use super::*;
use crate::{
    authorization::{Member, PolicyUpdate, SignedPolicy, WelcomeRelay},
    revocation::{RevocationLog, RevokeRequest},
    transparency::{Checkpoint, Snapshot},
};

#[test]
fn v1_reference_bytes_and_refusals() {
    let user = || "a".to_string();
    let device = || "b".to_string();
    let gid = || "g".to_string();
    let registration = || DeviceRegistration {
        payload: RegistrationPayload {
            protocol_version: 1,
            user_id: user(),
            device_id: device(),
            nats_public_key: "k".into(),
            mls_credential: vec![3],
            mls_key_package: vec![4],
            generation: 1,
            created_at: 5,
        },
        signature: vec![6],
    };
    let checkpoint = || Checkpoint {
        version: 1,
        size: 0,
        root: [7; 32],
        signer: "s".into(),
        signature: vec![8],
    };
    let bodies = [
        Body::Register(registration()),
        Body::Registered,
        Body::Rejected,
        Body::Lookup {
            user: user(),
            device: device(),
        },
        Body::Found(registration()),
        Body::NotFound,
        Body::ClaimKeyPackage {
            user: user(),
            device: device(),
            group: gid(),
        },
        Body::Welcome { payload: vec![9] },
        Body::ListDevices { user: user() },
        Body::Devices(vec![registration()]),
        Body::Audit,
        Body::AuditLog(Snapshot {
            checkpoint: checkpoint(),
            entries: vec![],
        }),
        Body::RegistrationAudit,
        Body::RevocationAudit,
        Body::RevocationLog(RevocationLog {
            checkpoint: checkpoint(),
            entries: vec![],
        }),
        Body::Revoke(RevokeRequest {
            version: 1,
            user: user(),
            device: device(),
            nkey: "k".into(),
            author: "s".into(),
            signature: vec![10],
        }),
        Body::Revoked,
        Body::Enroll {
            token: EnrollmentToken::new("t"),
            registration: registration(),
        },
        Body::GroupPolicy(SignedPolicy {
            update: PolicyUpdate {
                version: 1,
                gid: gid(),
                expected_generation: 2,
                epoch: 3,
                signer: "s".into(),
                members: vec![Member {
                    nkey: "k".into(),
                    leaf: 4,
                }],
            },
            signature: vec![5],
        }),
        Body::PolicyApplied { generation: 300 },
        Body::PolicyQuery { gid: gid() },
        Body::PolicyState(None),
        Body::RelayWelcome(WelcomeRelay {
            version: 1,
            gid: gid(),
            epoch: 2,
            recipient: "r".into(),
            sender: "s".into(),
            id: 3,
            payload: vec![4],
            signature: vec![5],
        }),
        Body::WelcomeRelayed,
    ];
    let vectors: Vec<Vec<u8>> = serde_json::from_str(include_str!("v1-reference.json")).unwrap();
    assert_eq!(vectors.len(), bodies.len());
    for (tag, (bytes, body)) in vectors.iter().zip(bodies).enumerate() {
        assert_eq!(bytes[..2], [1, tag as u8]);
        assert_eq!(decode(bytes).unwrap(), body);
        assert_eq!(encode(body).unwrap(), *bytes);
        for len in 0..bytes.len() {
            assert!(decode(&bytes[..len]).is_err(), "truncated tag {tag}");
        }
        let mut invalid = bytes.clone();
        invalid.push(0);
        assert!(decode(&invalid).is_err());
        invalid.pop();
        invalid[0] = 2;
        assert!(matches!(decode(&invalid), Err(ProtocolError::Version)));
    }
    assert!(decode(&[1, 24]).is_err());
    assert_eq!(
        registration().payload.signing_bytes().unwrap(),
        [
            b"EpochGrid device registration v1\0".as_slice(),
            &vectors[0][2..vectors[0].len() - 2]
        ]
        .concat()
    );
}
