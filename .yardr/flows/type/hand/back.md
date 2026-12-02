summary: What the person pushed is fetched and taken as a fast-forward of the bead's branch.

An exec group works this stage (`scripts/hand-back`, the group's cmd): it
fetches `yard/<bead>` from the remote, `origin` or the `HAND_REMOTE` the
group's cmd sets, and takes it only as a fast-forward, so the fetched head must
have the branch here as an ancestor. Where git has the branch checked out it
moves there (`git merge --ff-only`), so that the tree goes with it; where it is
checked out nowhere, its ref moves. It then notes on the bead the old head, the
new one and the commits between, and reports done. No agent works this stage by
hand.

Before the bead leaves as `done`:

- the branch here is at the head on the remote, by a fast-forward or because it
  stood there already (the person added nothing, which is no failure);
- a note on the bead says what came: the old head, the new one and the commits
  between, or that nothing was added.

Outcomes:

- `done`: both hold. The bead goes to `review`, and landing follows as for any
  bead.
- `failed`: nothing moved, since the script never resets and never forces.
  Either the fetched head is no fast-forward of the branch here (the person
  rebased, amended or reset, or this branch has commits the remote lacks), or
  the branch's checkout has uncommitted or untracked files. A head that is no
  fast-forward comes with both heads in the note. The bead goes to `decide`, to
  a human.
