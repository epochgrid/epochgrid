# Retire a disposable deployment

For temporary downtime use [ordered restart](routine-restart.md). Keep the
homes, credentials, keyrings and broker data intact. Stopping processes
leaves device authorizations in place.

1. Inventory the deployment with the broker owner. Record the exact account,
   streams, consumers, buckets, credentials, volumes, homes and Secret Service
   entries owned by the installation. Identify shared resources and retained
   [backups](backup.md). Before cleanup, agree who receives the export,
   who verifies it separately, how long evidence is retained and who may
   approve disposal. If expiry is unknown, preserve the evidence and record
   the unresolved decision. Pause new writes and inventory pending work.
2. While authority, control and NATS are healthy, verify the target user and
   device label against enrollment records. Using the authorized administration
   identity in the authority account, revoke each retiring device. For example,
   for the disposable Bob laptop only, run

   ```sh
   epochgrid --home "$AUTH_HOME/control" --server "$SERVER" device revoke "$BOB_USER" laptop
   ```

3. Close the old client. From its original account and home, try
   `epochgrid --home "$BOB_HOME" --server "$SERVER" identity register`.
   Require a fresh refusal, corroborate the reason with broker and authority
   evidence, and verify a retained client still connects. A network error is
   inconclusive. Resolve pending reconciliation and account for outstanding
   leases. Revocation cannot withdraw previously read data or guarantee
   immediate group rekeying.
4. Stop remaining clients, then control, then authority. Confirm clean exits
   and preserve [audit evidence](audit.md) before removing any keys. Check
   separately held copies, retention obligations and recovery ownership.
5. Obtain deletion authorization for the inventoried resources. Have the
   broker owner withdraw dedicated access and remove only approved resources.
   Check other tenants remain healthy. Never clear an entire shared account,
   keyring or volume. If ownership is uncertain, leave the item in place.
6. Remove approved service units, containers, private homes, matching keyring
   entries and temporary credentials under their respective owners. Include
   offline media, recovery secrets, exports and partial files in the disposition
   record. List retained copies with custodian and expiry. Verify the supervisor
   cannot restart retired roles and compare remaining resources with inventory.
   Deleting a file does not establish secure erasure.
