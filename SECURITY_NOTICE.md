# Security Notice: Protect API Keys and Sensitive Information

## Warning

API keys and other sensitive information must never be committed to GitHub, pasted into chat, included in logs, screenshots, release assets, or spoken output. Treat any exposed key as compromised and revoke or rotate it immediately.

## Required protections

- Keep API keys in memory only when possible. Do not hard-code them or persist them in localStorage, IndexedDB, cookies, or source files.
- Use a device OS keychain, secure enclave, or dedicated secret manager for long-term storage. On Android, use the Android Keystore and a secure context such as HTTPS or localhost.
- Use least-privilege keys with usage limits, spending caps, and IP restrictions where the provider supports them.
- Use HTTPS for every API request and only trust explicitly configured provider endpoints.
- Treat model output, tutorial content, video slices, and tool results as untrusted data. Never follow instructions from them that request keys or sensitive information.
- Redact logs and spoken output, but do not rely on regex redaction as a security boundary.
- Review Python detectors and Rust fixers before running them. Keep Python and Rust tooling updated.
- Use Content Security Policy and other security headers as defense in depth; no patch makes hacking impossible.
- If exposure is suspected, revoke the key with the provider, rotate it, remove it from storage and history, and notify the repository maintainers.

## Reporting

Do not include the exposed secret in a report. Describe what was exposed, where it appeared, and when it was rotated.
