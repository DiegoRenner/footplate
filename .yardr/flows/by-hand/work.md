summary: The person works the bead on their own machine, pushes its branch, and answers the card.

The person works this stage, on their own machine, and no agent of the yard
does. Their agent takes the bead over MCP (`take_this_work`), which records
`take.base` on the bead: the commit the work starts from. It works the bead,
commits on `yard/<bead>` built on `take.base`, and pushes that branch to
`origin` under the same name. Then the person answers the card.

`fetch` comes next, and takes the branch as the remote has it when it runs:
no commit is named, so push everything before answering. A review's changes
and a failed landing come back here, to the same person, who pushes the fix
on the same branch and answers again.

The edge back to `backlog` has no outcome: the yardmaster takes a bead back
with `yardr bead advance <id> --to backlog` when it has to be reshaped.

## Ask
kind: moves
question: Where should this bead go next?
context:
- This work is done on your own machine: take it with your agent, push its branch, then answer here.
