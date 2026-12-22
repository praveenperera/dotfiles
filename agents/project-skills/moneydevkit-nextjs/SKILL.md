---
name: moneydevkit-nextjs
description: Integrate MoneyDevKit (MDK) Lightning payments in Next.js App Router, including checkout, server operations, and verification. Excludes generic wallet code.
---

# MoneyDevKit for Next.js

The installed package is the API authority. Check its version, exports and types against the [official docs](https://docs.moneydevkit.com/nextjs) before coding. Never invent handlers, statuses, headers or response shapes.

Payment rules:

- Treat browser state, redirects, query parameters and success pages as untrusted. Fulfill only after a server-authoritative payment check, and make fulfillment idempotent.
- Never treat `amountSatsReceived > 0` or an unknown status as paid.
- Keep `MDK_ACCESS_TOKEN` and `MDK_MNEMONIC` server-only and out of logs and errors.
- Never trigger a real payment or payout during routine verification.

Prefer hosted checkout. Start with the [integration workflow](references/integration-workflow.md), then read:

- [Setup and hosted checkout](references/setup-and-hosted-checkout.md)
- [Custom checkout](references/custom-checkout.md) for a branded UI
- [Server API](references/server-api.md) for actions, payouts, balances or paid APIs
- [Payment invariants](references/payment-invariants.md) and [verification](references/payment-verification.md) before any fulfillment, polling or retry code
- [States and API boundaries](references/states-and-public-api.md) for status mapping or before using internals
