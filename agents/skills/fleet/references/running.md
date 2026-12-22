# Run remote work

- To run a coding agent on another machine as a T3 Code thread, use `homebased t3`: `homebased t3 launch` starts the thread there and `homebased t3 project` adds the project first when the machine lacks it.
- Run long commands, such as builds, test suites, and training, as homebased tasks, and send all GPU work through the homebased resource queue, as the `homebased` skill says. Use a named tmux session only for an interactive session or a hand-off to Praveen, and read [sessions.md](sessions.md) first. Run short, non-interactive checks and routine commands directly.
- For GPU work, shared files, and image builds, also read [compute.md](compute.md).
- Run build and test checks that need a slot of a kind, not a particular machine, on the homebased CI queue: `homebased ci run --class <rust|xcode|sim>` places each job on whichever machine has a free slot of the class (`homebased ci slots`). `forge` offers `rust` (6 slots), and `main` offers `rust` (1 slot, since it is the workstation), `xcode`, and `sim`. For Cove's offloaded checks, run `~/code/offload/cove-ci-run <sha> [qa,clippy,test|android]`; `playbooks/cove-ci-offload.md` in private-workbench describes it.
- iOS work and physical devices stay on the Mac mini.
