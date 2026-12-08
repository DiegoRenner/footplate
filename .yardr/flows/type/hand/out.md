summary: The bead's branch is pushed to the remote, and the commands that fetch it are noted on the bead.

An exec group works this stage (`scripts/hand-out`, the group's cmd): it pushes
`yard/<bead>` to the remote, `origin` or the `HAND_REMOTE` the group's cmd
sets, under the same name and never forced, for the person to fetch and work on
their own machine. Where the depot has no `yard/<bead>` it makes the branch at
the bead's base first, since a hand bead may come straight from backlog with no
builder before it. Where it has one that nobody committed on (its head is an
ancestor of the base, and not the base), it moves the branch up to the base as
it is then before it pushes, so that a bead shelved in `hand` and handed out
again does not go out from an old main; a branch with commits of its own goes
out as it stands. It then notes on the bead the head it pushed and the three
commands that fetch and fast-forward it, and reports done. No agent works this
stage by hand.

Before the bead leaves as `done`:

- `yard/<bead>` is on the remote, at the head the note names;
- a note on the bead has that head and the three commands that fetch and
  fast-forward it.

Outcomes:

- `done`: both hold. The bead goes to `hand`, where the person is asked whether
  their commits are pushed.
- `failed`: the branch did not go out, and the note says why. For example, the
  remote has a `yard/<bead>` that the branch here does not descend from. That
  is work this depot does not hold, a person's that `scripts/hand-back` has not
  taken or someone else's: it stays, nothing is pushed, and the note has both
  heads. The bead goes to `decide`, to a human.
