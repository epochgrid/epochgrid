# Same-version restart

Use this procedure for planned maintenance on an existing deployment. Keep
the broker running. A broker outage, migration, restore or machine replacement
requires separate planning. Rehearse with disposable data first. Independent
operator review is pending.

The [engineering.3 deployment record](../archive/m38-engineering-3.md)
shows the expected observations for a configuration/R1 rehearsal.
Record your own values, including a UTC start time and the interval from
authority start to ready status on both roles.

## Before the window

1. Run the [deployment preflight](../compatibility.md#deployment-preflight).
   Compare the installed bundle digest or image digest with the deployment
   record. Record both binary versions, the broker mode and replica count.
   A matching version string alone cannot identify a development build.
2. Record the authority's current `instance`, readiness and reconciliation
   state from [status](diagnostics.md). Confirm the broker operator has
   no planned topology or storage changes during the window.
3. Ask users to finish pending sends and confirm delivery. A retained draft
   can disappear when the TUI closes. Preserve unsent work before exiting.
   In a rehearsal, send a distinct test message and confirm it arrived once.
4. Identify who owns each home, its associated keyring session and the
   broker data. Confirm the last coordinated backup and recovery procedure
   with those owners. A copy of a home alone is incomplete. An
   [administration recovery export](../encrypted-recovery.md) cannot restore
   transcripts or MLS history. If restoration is required, pause here.

## Stop and restart

For native roles, pause supervisor auto-restart. Stop control first with
SIGINT (Ctrl-C in the foreground). Confirm the process exited using the
supervisor. Stop the authority the same way and confirm its exit. A failed
status request by itself does not establish that a process stopped.
For Compose use the [existing project and role definitions](containers.md#provision-and-run-with-compose).
Stop each role separately, waiting for exit before continuing.

```sh
egcompose stop control
egcompose stop authority
```

Keep both homes, the keyring sessions, service bindings and broker stores
in place. Follow the [offline checks](first-run.md#check-both-accounts-while-stopped)
under the original accounts. Stop on failure and preserve the state for
diagnosis. Do not rerun initialization.

Start the authority and wait for reconciliation. Start a fresh control
process only after that succeeds. Follow the [native sequence](first-run.md#start-the-authority-first)
or the Compose sequence linked above. Use a bounded observation window
agreed before maintenance. If it expires, record the last status and
[troubleshoot](diagnostics.md) before another start.

## Accept the restart

- Require a new authority instance, both roles ready, and successful
  online validation for the configured endpoints. Restore supervision.
- Reopen the same client homes. Confirm device fingerprints and history.
  In a rehearsal leave Bob offline, send two numbered messages from Alice,
  then reopen Bob twice. Expect the two messages in order, once each,
  with no additional copies on the second launch. Send a reply to Alice.
- If delivery is uncertain, inspect history before resubmitting. Record
  any duplicate or missing message as a failed rehearsal.

Record the UTC window, release revision and digests, topology, role check
exit codes, whether the instance changed, time to readiness, message counts,
unexpected steps and reviewer. Keep message text, tokens and raw logs out
of the record. This rehearsal covers routine restart only.
