# Integration workflow

## Choose the integration path

| User need | Path | Read |
| --- | --- | --- |
| standard checkout page and fastest supported integration | hosted checkout | [setup-and-hosted-checkout.md](setup-and-hosted-checkout.md) |
| branded QR/invoice UI or explicit checkout state machine | custom checkout | [custom-checkout.md](custom-checkout.md) |
| Server Actions, route handlers, payouts, balances, or paid APIs | server API | [server-api.md](server-api.md) |
| order fulfillment, polling, success page, expiry, retries | verification | [payment-verification.md](payment-verification.md) |

Prefer hosted checkout unless the requested UX requires control the exported `<Checkout>`
component cannot provide. A custom UI depends on lower-level checkout operations that may not
be public exports in the installed version.

## Inspect before editing

1. Read `package.json`, the lockfile, and the app's Next/React versions.
2. If installed, inspect `node_modules/@moneydevkit/nextjs/package.json` and its `.d.ts` files.
3. Compare the installed version's README/types with the official docs.
4. Identify existing `app/api/mdk/route.*`, `app/checkout/[id]/page.*`, success route, env
   handling, `next.config.*`, order model, and fulfillment path.
5. Choose hosted, custom, server-only, or a combination before changing code.

Use the existing package manager and conventions. If package source and docs disagree, code to
the installed declarations and mention the version mismatch.

## Core setup

The supported App Router shape is:

```text
client useCheckout() -> /api/mdk POST -> checkout ID
                                      -> /checkout/[id] renders <Checkout>
MoneyDevKit webhook -> /api/mdk POST -> merchant Lightning node
success URL -> presentation verification; server -> authoritative fulfillment
```

Keep `MDK_ACCESS_TOKEN` and `MDK_MNEMONIC` server-only. Never prefix them with `NEXT_PUBLIC_`,
send them to a Client Component, log them, or include them in an error response. Wire the MDK
route and `withMdkCheckout` plugin exactly as documented for the installed version.

## Implementation workflow

1. Add or reconcile package setup, environment validation, MDK route, and Next config.
2. Implement checkout creation with the installed `useCheckout` input type.
3. Add the hosted page or a typed custom state machine.
4. Persist the application's order/payment attempt before relying on a checkout ID.
5. Implement server-authoritative, idempotent fulfillment.
6. Surface actionable client errors and bounded retry behavior.
7. Verify build/typecheck and exercise create, pending, paid, expired, retry, and duplicate
   fulfillment paths.

Use sandbox/test facilities only when supported by the installed package and account. Never
trigger a real payout or payment as part of routine verification.
