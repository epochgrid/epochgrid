# Support

Use this guide when an epochgrid client, relay, or group message flow does not work as expected.

## Before opening an issue

1. Check the [README](README.md) and the documents under `docs/` for the current architecture and setup guidance.
2. Search existing issues for the same NATS, MLS, key package, or relay error.
3. Retry with a test group and synthetic accounts so the problem can be reproduced without private messages.
4. Note whether the problem affects joining a group, sending or receiving messages, key updates, or relay delivery.

## Information to include

Include the epochgrid version or commit, your operating system, the client or crate involved, the steps that reproduce the problem, and relevant logs with secrets removed.

## Protect private data

Never post private keys, key package secrets, group message contents, access tokens, or NATS credentials in an issue. Replace identifiers that could expose a private group with synthetic values. If a credential was shared publicly, rotate or revoke it straight away.

## Other routes

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for code changes. Follow [SECURITY.md](SECURITY.md) for a suspected security vulnerability instead of posting exploit details in a public issue.
