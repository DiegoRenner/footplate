summary: The person works the branch on their own machine and says Done once their commits are pushed.

The person works this stage, on their own machine, and no agent does.
`scripts/hand-out` pushed `yard/<bead>` to the remote, and its note on the bead
has the head it was pushed at and the two commands that fetch the branch. The
person commits on top of that head and pushes the branch back under the same
name. Only a fast-forward is taken back, and `scripts/hand-back` fails on a
rebase, an amend or a reset of what was handed out.

The bead moves on when the person says Done, once their commits are pushed.
`scripts/hand-back` fetches them next, and review and landing follow. Later is
not yet; the ask comes back.

## Ask
kind: check
question: Are your commits pushed to this bead's branch?
context:
- The note from hand-out on this bead has the branch's head and the two commands that fetch it on your machine.
- Commit on that branch and push it under the same name. Only a fast-forward is taken back: do not rebase, amend or reset what was handed out.
- Done means your commits are pushed; hand-back fetches them next, and review and landing follow. Not yet is Later: the ask comes back.
move: done
