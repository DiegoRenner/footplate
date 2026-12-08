summary: The person's branch is fetched from origin for review; an exec group runs take-branch here.

An exec group runs yardr's `contrib/byhand/take-branch` here, and no person
works this stage. It fetches `yard/<bead>` from the depot's `origin` as the
remote has it now, checks that it is built on `take.base` and comes after the
yard's own `yard/<bead>`, and makes it the yard's `yard/<bead>`, by
fast-forward and never by force, so that review and landing see the work.

Outcomes:

- `done`: the branch is taken, with a note `took yard/<bead> at <sha> from
  origin`. The bead goes to `review`.
- `failed`: the branch is missing on `origin`, has no commit beyond
  `take.base`, is not built on it, or does not come after the yard's own
  `yard/<bead>`. The note carries git's words, and the bead goes back to
  `work`, to the person.

The bead is held instead, with nothing taken, and waits for a person, when
it has no `take.base`, the depot has no `origin`, the branch is not
`yard/<bead>`, or a worktree that has the branch checked out cannot be moved.
