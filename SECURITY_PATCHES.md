# Security Patches

These are hardening measures for the self-contained BYOK voice assistant. They reduce risk but do not guarantee that hacking is impossible.

## Applied patches

- No API keys are hard-coded. Keys are entered by the user in masked settings fields and can be cleared.
- Logs and spoken output redact API-key-like values, bearer tokens, hashes, scores, and raw shell flags.
- Connection and endpoint errors report status information without returning provider response bodies that could contain sensitive data.
- Tutorial titles and tags are HTML-escaped before rendering to reduce injection risk.
- Tool arguments are parsed defensively; invalid arguments and unknown tools return errors.
- Camera capture is muted, and video slices have size/duration limits with blob release after each turn.
- IndexedDB startup cannot indefinitely block the app: `file://` uses the localStorage fallback, and IndexedDB open has timeout and blocked-error handling.
- The HTML is self-contained and does not include a backend proxy or public ingress configuration.

## Verification

- JavaScript syntax check passed.
- Local logic tests passed for endpoint configuration, log redaction, tutorials, video slices, and correction/TTS sanitization.
- Headless Chromium smoke test passed with the ready message rendered and no page errors.
