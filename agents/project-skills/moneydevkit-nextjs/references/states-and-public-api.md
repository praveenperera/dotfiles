# Checkout states and API boundaries

## Model checkout states explicitly

Do not scatter string checks across components. Represent UI state as a discriminated union and
centralize mapping from the SDK's checkout status. Current package schemas distinguish:

- `UNCONFIRMED`: customer input or confirmation is still required
- `CONFIRMED`: checkout is confirmed, but payment is not complete
- `PENDING_PAYMENT`: invoice exists and payment is pending
- `PAYMENT_RECEIVED`: payment-complete state
- `EXPIRED`: terminal invoice expiry

Verify this union in installed types. Unknown statuses must remain unknown/error states, never
silently become paid.

## Public APIs before internals

Prefer package exports and exported types. Current upstream exposes client hooks/components and
specific server helpers, but not a public general-purpose `getCheckout` server helper. Do not
copy private route wire shapes into application code without verifying the exact installed
package.

A synthetic `Request` sent directly to the exported MDK route, using a secret header to bypass
CSRF, is an internal compatibility technique - not a default API. Recommend it only after
confirming the installed implementation accepts the exact handler/body/header combination,
isolating it behind a server-only adapter, and adding a targeted test. Otherwise use a
documented/exported server API or ask the user to choose a supported webhook/API strategy.
