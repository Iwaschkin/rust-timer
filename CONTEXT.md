# Pomodoro

A run alternates work and breaks until the user quits.

## Language

**Phase** means one timed period of work, a short break or a long break.

**Round** means one work phase and the break that follows it. Skipped work
still counts towards the long break.

**Cycle** means the rounds from the first work phase through the long break.

**Ready** means the next phase is waiting at full length. A phase becomes
Ready after the previous phase ran out of time or was skipped.

**Paused** means the current phase is stopped with its elapsed time preserved.

**Phase end** means the running phase reached its full length and earns one
bell. A skip moves on silently.
