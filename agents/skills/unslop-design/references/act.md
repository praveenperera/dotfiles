# Act or edit

Walk the task from the user's starting state through completion. At each step, check whether they can predict what will change, which object is affected, and whether the change can be undone.

- Keep the current selection, scope, and unsaved work apparent. Place relevant constraints and consequences where the decision happens.
- Make available actions discoverable without hover. Keep targets easy to reach. Prevent invalid actions and explain how to proceed.
- Distinguish pending, completed, and failed work. Preserve input through recoverable errors and make the next step clear.

Trace a successful attempt and a mistake through recovery. Check focus order, keyboard operation, and relevant hover, pressed, selected, disabled, loading, empty, and error states. Watch for layout shifts or feedback that disappears before it can be read.
