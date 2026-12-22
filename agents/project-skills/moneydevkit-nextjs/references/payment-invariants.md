# Payment invariants

## Non-negotiable payment invariants

- Treat browser state, redirects, query parameters, and success pages as untrusted.
- Fulfill only after a server-authoritative payment check.
- Make fulfillment idempotent with a unique checkout/order key and transactional state change
  or outbox; retries must not double-grant or double-ship.
- Never treat `invoice.amountSatsReceived > 0` as full payment. It can represent a partial or
  intermediate receipt; use the authoritative paid status and expected checkout identity.
- Keep checkout creation separate from fulfillment. A created invoice is not revenue.
- Distinguish retryable transport/service failures, terminal validation/auth failures, and
  invoice expiry. Do not retry every error forever or swallow polling errors.
