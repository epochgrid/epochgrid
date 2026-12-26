# Troubleshooting

Use this guide for local development problems with epochgrid, such as a client that will not start, a relay that will not accept a connection, or a message that is not delivered. Epochgrid is unaudited research code, as the README states, so use disposable test identities and never debug with real private keys or sensitive messages.

## Record your setup first

Note the epochgrid commit, Rust toolchain, operating system, and which parts you ran: client, relay, key server, or the Docker Compose setup. Keep the exact error message, but remove private keys, session material, and message contents before sharing it.

## The build or tests fail

1. Confirm that the toolchain selected by `rust-toolchain.toml` is installed.
2. Build from a clean checkout so that local configuration cannot hide the real error.
3. Read the first compiler or test error. Later failures often follow from the first one.
4. If a test needs a relay or another local service, confirm that the service is running before treating the failure as a code problem.

## A client will not start

- Check that only one client is using the same home directory at a time, unless the documentation for your build says otherwise.
- Confirm that the home directory is writable and that the keyring unlock step completed.
- If you changed environment variables such as the key server or relay address, print their names and values with secrets removed and compare them with the README examples.
- Try a new disposable home directory. If that starts, the problem is likely in the old local state or configuration rather than the build.

## Messages are not delivered

- Confirm that both clients are using the relay and key server addresses you intended.
- Check whether the recipient was offline and whether the relay was restarted before delivery. Note the timing in your report.
- Send a short test message between two disposable identities before testing attachments or larger payloads.
- Compare the client and relay logs for the same attempt, using timestamps to line them up.

## Reporting a problem

Open an issue with the setup details above, the smallest sequence of steps that reproduces the problem, the expected result, and the actual result. Use disposable identities and remove keys, tokens, and private message contents. For security problems, follow `SECURITY.md` instead of posting details in a public issue.
