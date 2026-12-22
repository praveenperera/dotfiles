# Away mode

The root tracks the user's availability. Keep the same task, plan, agents, permissions and progress. Never repeat startup or ask for an interview.

## Enter or update

“Enable away mode”, “I’m away for 8 hours” or `@orchestrate away` takes effect immediately. Reuse the current `TASKS.md`. For a new solo task, create `_scratch/<short-task>/TASKS.md` with the [recovery instructions](state-file.md#template), goal, limits and next steps. Keep one availability line near the top.

- `Availability: available` is the default.
- `Availability: away until return` applies when no duration was given.
- `Availability: away until <absolute timestamp with offset> | reminder <message UUID>` records a timed absence. Keep the task deadline separate.

For a timed absence, [schedule a reminder](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/messages.md#send-at-a-set-time) in the root thread. Set `tasks` to the absolute checklist path. Use the requested duration or `--at` with an absolute timestamp for a specific return time.

```sh
homebased --json message send --self --steer --in 8h \
  --message "Read $tasks and ~/.agents/skills/orchestrate/references/away.md. Check the current return time before acting."
```

Save `message.deliver_at` and `message.request.message_id` from the waiting response. State the return date and time in US Central time. When changing the window, save the new state before cancelling the old reminder. If scheduling fails, record the cutoff with `reminder unavailable`, report the failure and check the cutoff on each wake.

## While away

- Check the current availability on every wake, after compaction and before each decision. Honor the cutoff even if delivery is late. Ignore reminders for a superseded window or closed run.
- Never ask the user questions or send progress alerts. Route agent questions to the root. Make routine decisions and [log](../../show-me-your-work/SKILL.md) the evidence, choices and blockers. Record anything that needs user input under `Deferred decisions`, with the affected step and recommendation.
- Continue all authorized work. Defer steps that need new permission, including unresolved [ship](../../ship/SKILL.md) confirmations. If all remaining work needs input, preserve the checklist and reminder and end the turn.
- A safety filter can stop a message. A headless run or subagent then fails, and an interactive thread waits for a choice. Log the stopped step under `Deferred decisions`, continue other work and report it on return. Never reword the request to get past the filter or switch models on your own.
- Follow the usual [model selection](agents.md) and [wait rules](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/SKILL.md). For measurable improvements, use [hill climbing](hill-climb.md).

## Return or finish

Write `Availability: available` first. Cancel any pending reminder with `homebased message cancel <message UUID>`. Log the transition.

- **“I’m back”** — resume normal coordination immediately. Give a short status with deferred decisions first. No push is needed.
- **Time expired** — resume normal coordination and send one `expired` notification with status and the next decision. Keep running work in place.
- **Task finished or cancelled while away** — close the log and send one `done` notification with the outcome. Include checks, decisions and log paths in the final report.

Only the root sends [notifications](../scripts/notify.sh). Use the existing `RUN_AUTO_NTFY_TOPIC` setting. Omit private data and log any delivery failure.

```sh
~/.agents/skills/orchestrate/scripts/notify.sh expired "<repo> away mode ended" "<status and next step>"
```
