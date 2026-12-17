# Backup ownership and recovery limits

Before enrollment, name a custodian for each row. Agree how long to retain
each item, who can access it and when to repeat the rehearsal. Use synthetic
identities for practice. Keep secrets out of the exercise record.

| Custodian | What to preserve | Recovery boundary |
| --- | --- | --- |
| Client owner | Current encrypted recovery package off the client host, random recovery secret in a separate protected location, independently recorded fingerprint | Restores identity administration and trust evidence only. Revoked credentials stay revoked. |
| Host operator | Each role's private home, original Linux account and corresponding Secret Service collection, role binding and deployment configuration | Keep these together operationally for a [same-version restart](routine-restart.md). A directory copy alone cannot unlock the database. No backend restore procedure is qualified. |
| Authority operator | [Audit exports](audit.md) with their verification evidence and retention record | Verify exports before pruning. An export cannot rebuild the registry or resume service. |
| Broker operator | Broker configuration, credentials under separate custody, account and stream inventory, JetStream backups and restore exercise records | Record snapshot time, acceptable data loss and time to recover. Replication alone cannot recover deleted state. Broker recovery does not recover client history. |
| Release operator | Verified artifact digests, revision, release evidence, topology and documented settings | Reinstall the same verified build for rehearsal. Check [compatibility](../compatibility.md) before any change. |

## Choose the procedure

- **Planned outage or locked collection.** Keep the original homes. Restore
  access to the original session and follow [diagnostics](diagnostics.md).
  Never initialize over a failed startup.
- **Client loss.** Follow the [administrative recovery exercise](first-run.md#5-rehearse-administrative-recovery).
  For an actual loss, coordinate directory review, fresh device enrollment,
  revocation and new channel invitations with the operator and peers.
  The [replacement example](../encrypted-recovery.md) uses development
  fixtures. Do not run its bootstrap against an operator-managed deployment.
- **Authority, keyring or broker data loss.** Stop affected writers, preserve
  remaining state and involve the corresponding custodian. Record the last
  successful operation and snapshot time. Rehearse any proposed recovery in
  isolation before reconnecting roles. No coordinated point-in-time restore
  across these systems has been demonstrated.

Never start a second messaging client from a database snapshot or roll back
a live home. That can reuse MLS state. Do not copy a running database as a
backup. If a recovery export fails, retain the last verified pair and use
two new filenames on retry. If restore is interrupted, correct the underlying
problem and retry only in the same still-uninitialized destination. Preserve
unexpected existing state for review.

Record whether the restored fingerprint matched and whether messaging was
disabled. Retain the previous verified package and secret until the new pair
passes both checks. Track the additional keyring credential from each drill.
