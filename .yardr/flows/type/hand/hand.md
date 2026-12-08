summary: The person works the branch on their own machine and says Done once their commits are pushed.

The person works this stage, on their own machine, and no agent does.
`scripts/hand-out` pushed `yard/<bead>` to the remote, and its note on the bead
has the head it was pushed at and the commands that fetch and fast-forward the
branch. The person commits on top of that head and pushes the branch back
under the same name. Only a fast-forward is taken back, and `scripts/hand-back`
fails on a rebase, an amend or a reset of what was handed out.

The card has two answers. Done, once the person's commits are pushed:
`scripts/hand-back` fetches them next, and review and landing follow. Shelve,
when the person does not want to polish yet: the bead goes back to `backlog`,
and when it is handed out again, `scripts/hand-out` moves a branch with no
commits of the person's up to the base as it is then. Not yet is Put aside; the
ask comes back.

## Ask
kind: choice
question: Are your commits pushed to this bead's branch?
context:
- The note from hand-out on this bead has the branch's head and the commands that fetch and fast-forward it on your machine.
- Commit on that branch and push it under the same name. Only a fast-forward is taken back: do not rebase, amend or reset what was handed out.
recommend: 1
why: Done is the answer once your commits are pushed; shelve is for when you will not get to polishing this soon.
done: Your commits are pushed; hand-back fetches them next, and review and landing follow.
shelve: Not now. The bead goes back to backlog; when it is handed out again, a branch with no commits of yours starts from main as it is then.
