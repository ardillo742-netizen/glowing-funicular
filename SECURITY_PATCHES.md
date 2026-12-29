# Security Patches

These are hardening measures for the self-contained BYOK voice assistant. They reduce risk but do not guarantee that hacking is impossible.

## Applied patches

- API keys are kept in memory only. Settings persistence stores sanitized values with keys emptied, and settings loading no longer reads keys from IndexedDB.
- Streaming responses are capped at 1 MiB and have a 30-second idle timeout.
- A baseline Content Security Policy is included. Inline assets require `unsafe-inline`; externalizing assets would allow a stronger policy.
- Logs and spoken output redact API-key-like values, bearer tokens, hashes, scores, and raw shell flags.
- Connection and endpoint errors report status information without returning provider response bodies that could contain sensitive data.
- Tutorial titles and tags are HTML-escaped before rendering to reduce injection risk.
- Tool arguments are parsed defensively; invalid arguments and unknown tools return errors.
- Camera capture is muted, and video slices have size/duration limits with blob release after each turn.
- IndexedDB startup cannot indefinitely block the app: `file://` uses the localStorage fallback, and IndexedDB open has timeout and blocked-error handling.
- The HTML is self-contained and does not include a backend proxy or public ingress configuration.

## Verification

- The three Python detectors in `secpatch/` flag the original issues and pass after the fixes.
- The three Rust fixers in `secpatch/` compile with `rustc` and apply successfully.
- JavaScript syntax and headless Chromium smoke tests pass after the patches.
