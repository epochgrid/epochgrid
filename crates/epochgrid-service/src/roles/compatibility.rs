use super::*;
use epochgrid_core::diagnostics::{Reason, Report, Role};
use serde_json::{Value, json};

#[tokio::test]
async fn ipc_v1_reference_operations() -> Result<()> {
    let expected: Vec<Value> = serde_json::from_str(include_str!("ipc-v1.json"))?;
    let operations = [
        Operation::Ready,
        Operation::Heartbeat,
        Operation::Request {
            subject: wire::LOOKUP.into(),
            payload: vec![1, 3, 1, 97, 1, 98],
        },
        Operation::Response {
            payload: vec![1, 5],
        },
        Operation::Inspect,
        Operation::Status {
            reconciled: true,
            worker_live: false,
        },
        Operation::Diagnose { version: 1 },
        Operation::Diagnostic {
            report: Box::new(Report::unknown(Role::Authority, Reason::ObservationTimeout)),
        },
    ];
    assert_eq!(operations.len(), expected.len());
    for (index, operation) in operations.into_iter().enumerate() {
        let (mut sender, mut receiver) = UnixStream::pair()?;
        let seq = index as u64 + 1;
        write(&mut sender, seq, operation).await?;
        let size = receiver.read_u32().await? as usize;
        assert!(size <= LIMIT);
        let mut bytes = vec![0; size];
        receiver.read_exact(&mut bytes).await?;
        let reference = json!({"version":1,"sequence":seq,"operation":expected[index]});
        assert_eq!(serde_json::from_slice::<Value>(&bytes)?, reference);
        let input = serde_json::to_vec(&reference)?;
        sender.write_u32(input.len() as u32).await?;
        sender.write_all(&input).await?;
        let decoded = read(&mut receiver).await?;
        assert_eq!(serde_json::to_value(decoded)?, reference);
    }
    Ok(())
}

#[tokio::test]
async fn ipc_refuses_unknown_or_ambiguous_frames() -> Result<()> {
    for input in [
        r#"{"version":2,"sequence":1,"operation":{"operation":"ready"}}"#,
        r#"{"version":1,"sequence":1,"sequence":2,"operation":{"operation":"ready"}}"#,
        r#"{"version":1,"sequence":1,"operation":{"operation":"future"}}"#,
        r#"{"version":1,"sequence":1,"extra":true,"operation":{"operation":"ready"}}"#,
        r#"{"version":1,"sequence":1,"operation":{"operation":"diagnose","version":1,"extra":1}}"#,
    ] {
        let (mut sender, mut receiver) = UnixStream::pair()?;
        sender.write_u32(input.len() as u32).await?;
        sender.write_all(input.as_bytes()).await?;
        assert!(read(&mut receiver).await.is_err());
    }
    Ok(())
}
