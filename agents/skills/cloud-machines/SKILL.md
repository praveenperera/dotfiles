---
name: cloud-machines
description: Run CPU batch jobs on temporary cloud machines via homebased pools and cloudlease when Fleet machines cannot finish by the deadline.
disable-model-invocation: true
---

# Cloud machines

Use a homebased pool only when the Fleet cannot finish CPU batch work by its deadline, or Praveen asks for one. Builds and tests use Fleet CI classes. GPU work uses the Fleet queue first.

1. Check the [requirements](references/approval.md), measure one unit of work and [size the machine](references/sizing.md).
2. [Choose the class](references/choosing.md) by effective cost. Check the live Worker config and `/v1/health` first. [Provider facts](references/providers.md) are a snapshot.
3. Every machine is billable. [Get Praveen's approval](references/approval.md) for the class, limits and cost, and create nothing while you wait.
4. [Run the pool](references/running.md) with one job per unit. Jobs must be safe to rerun and verify their uploads before exiting, because deleted machines lose local files.
5. [Confirm every machine is gone](references/cleanup.md). Report stop codes instead of retrying.

Never create or keep a machine outside cloudlease, and never read provider or cloudlease tokens. Never write a dispatcher, watchdog or cleanup loop, use `task run --machine` on pool machines, or release a pool while jobs run.

See [sources](references/sources.md) for design, runbook and research paths.
