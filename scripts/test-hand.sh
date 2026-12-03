#!/bin/sh
# Tests for scripts/hand-out and scripts/hand-back, which take a bead's branch
# out to a remote for a person and fetch their head back. Each script is run
# the way an exec group runs it, in the depot with the bead in its
# environment, but under env -i with a PATH of its own (a stand-in yardr, then
# git's directory and the system's): nothing of the caller's YARDR_* reaches
# it, and no call can reach a real yardr. The depot is a throwaway repository
# with a bare one for its remote, and a clone of that remote stands in for the
# person's laptop. What the scripts asked of yardr is asserted from the
# stand-in's call log: the arguments, and what a call read from stdin.
set -eu

script_dir=$(CDPATH= cd "$(dirname "$0")" && pwd)
hand_out=$script_dir/hand-out
hand_back=$script_dir/hand-back
tmp=$(mktemp -d)
cleanup() {
    rm -rf "$tmp"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

fail() {
    echo "test-hand.sh: $1" >&2
    exit 1
}

n=0
ok() {
    echo "ok - $1"
    n=$((n + 1))
}

if ! command -v git >/dev/null 2>&1; then
    echo "test-hand.sh: requires git" >&2
    exit 77
fi

# Nothing of the caller's reaches the fixture: a yard session carries the
# YARDR_* of the bead it works and sets core.hooksPath through GIT_CONFIG_*,
# which the repositories made here must not read.
for v in $(env | sed -n 's/^\(GIT_[A-Za-z0-9_]*\)=.*/\1/p; s/^\(YARDR_[A-Za-z0-9_]*\)=.*/\1/p'); do
    unset "$v"
done
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
gitdir=$(dirname "$(command -v git)")

BEAD=footplate-hand1
BR=yard/$BEAD

bin=$tmp/bin
mkdir -p "$bin"
# The stand-in yardr logs every call, with what it read on stdin where an
# argument is "-" (a note or a move's note), and answers prime with the
# outcomes of the case's flow. It reads stdin only where asked: a call that
# does not ask would wait for ever on a stdin that stands open.
cat >"$bin/yardr" <<'EOF'
#!/bin/sh
printf 'yardr %s\n' "$*" >>"$FAKE_DIR/calls.log"
if [ "$1 $2" = "prime --bead" ]; then
  cat "$FAKE_DIR/prime.json"
  exit 0
fi
for a in "$@"; do
  if [ "$a" = - ]; then
    { echo "--stdin--"; cat; echo "--end--"; } >>"$FAKE_DIR/calls.log"
    break
  fi
done
exit 0
EOF
chmod +x "$bin/yardr"

# offers <outcome>...: the outcomes the flow gives from here, in the shape
# has_outcome greps.
offers() {
    {
        printf '{\n  "next": {\n    "stage": "here",\n    "outcomes": [\n'
        sep=""
        for o in "$@"; do
            printf '%s      {\n        "name": "%s",\n        "to": "somewhere"\n      }' "$sep" "$o"
            sep=",
"
        done
        printf '\n    ]\n  }\n}\n'
    } >"$casedir/prime.json"
}

# begin <name>: a fresh case: a bare remote and a depot that has main on it
# (and nothing else), the flow offering done, failed and question. ELSE is
# where a case may check the branch out away from WORKTREE, which is where
# the yard would put it and where nothing is until a case makes it.
begin() {
    name=$1
    casedir=$tmp/$1
    ORIGIN=$casedir/origin.git
    DEPOT=$casedir/depot
    LAPTOP=$casedir/laptop
    WORKTREE=$casedir/worktrees/$BEAD
    ELSE=$casedir/elsewhere
    mkdir -p "$casedir/home"
    offers done failed question
    git init --bare -q -b main "$ORIGIN"
    git init -q -b main "$DEPOT"
    git -C "$DEPOT" remote add origin "$ORIGIN"
    printf 'v1\n' >"$DEPOT/file"
    git -C "$DEPOT" add -A
    git -C "$DEPOT" commit -qm one
    git -C "$DEPOT" push -q origin main
}

# builder: the bead's branch as a builder leaves it: made at main, checked out
# in the bead's worktree, with one commit on it.
builder() {
    git -C "$DEPOT" worktree add -q -b "$BR" "$WORKTREE" main
    printf 'built\n' >"$WORKTREE/built"
    git -C "$WORKTREE" add -A
    git -C "$WORKTREE" commit -qm "build the view"
}

# handed: the builder's branch as hand-out leaves it, pushed.
handed() {
    builder
    git -C "$DEPOT" push -q origin "$BR"
}

# laptop: the person's clone of the remote, with the branch got as the note
# says to get it (or made at main where the remote has none yet).
laptop() {
    git clone -q -b main "$ORIGIN" "$LAPTOP"
    if git -C "$LAPTOP" fetch -q origin "$BR" 2>/dev/null; then
        git -C "$LAPTOP" switch -q "$BR"
    else
        git -C "$LAPTOP" switch -q -c "$BR"
    fi
}

# person <file> <text> [<message>]: what a person does on their laptop: one
# commit on top of the branch, and a push.
person() {
    [ -d "$LAPTOP" ] || laptop
    printf '%s\n' "$2" >"$LAPTOP/$1"
    git -C "$LAPTOP" add -A
    git -C "$LAPTOP" commit -qm "${3:-polish $1}"
    git -C "$LAPTOP" push -q origin "$BR"
}

# moves_on: main moves on by a commit in the depot, as it does when a bead
# lands there.
moves_on() {
    printf 'later\n' >"$DEPOT/later"
    git -C "$DEPOT" add -A
    git -C "$DEPOT" commit -qm later
}

# rewritten: what a person does that hand-back does not take: the head that
# was handed out amended, and pushed over.
rewritten() {
    [ -d "$LAPTOP" ] || laptop
    git -C "$LAPTOP" commit -q --amend -m rewritten
    git -C "$LAPTOP" push -q --force origin "$BR"
}

# state: what a run that fails must leave as it was: the depot's branches, the
# remote's refs and the head and status of each worktree a case made. (Not
# the depot's remote-tracking refs: fetching is the first thing hand-back does.)
state() {
    git -C "$DEPOT" for-each-ref refs/heads
    git --git-dir="$ORIGIN" for-each-ref
    for wt in "$WORKTREE" "$ELSE"; do
        if [ -d "$wt" ]; then
            git -C "$wt" rev-parse HEAD
            git -C "$wt" status --porcelain
        fi
    done
}

# run <script> [VAR=value ...]: the script as the exec group runs it: in the
# depot, with the bead, and nothing but what it needs. A VAR=value after the
# script overrides one of the usual ones, or adds HAND_REMOTE.
run() {
    script=$1
    shift
    (
        cd "$DEPOT"
        env -i PATH="$bin:$gitdir:/usr/bin:/bin" HOME="$casedir/home" \
            GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 \
            GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t \
            GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t \
            FAKE_DIR="$casedir" YARDR_BIN="$bin/yardr" YARDR_BEAD="$BEAD" \
            YARDR_BRANCH="$BR" YARDR_BASE=main YARDR_DEPOT_PATH="$DEPOT" \
            YARDR_WORKTREE="$WORKTREE" \
            "$@" "$script" </dev/null >"$casedir/out.log" 2>&1
    ) || fail "$name: ${script##*/} exited $?: $(tail -n 20 "$casedir/out.log")"
}

log() {
    cat "$casedir/calls.log" 2>/dev/null || true
}

# forget: the next run's calls are the only ones in the log.
forget() {
    : >"$casedir/calls.log"
}

want() {
    log | grep -q -F -- "$1" || fail "$name: want [$1] in: $(log)"
}

# want_line <text>: a line that is exactly text, as a person copies a command.
want_line() {
    log | grep -q -x -F -- "$1" || fail "$name: want the line [$1] in: $(log)"
}

lack() {
    if log | grep -q -F -- "$1"; then fail "$name: want no [$1] in: $(log)"; fi
}

# said <text>: the last run's own output has the text, and unsaid: it has not.
said() {
    grep -q -F -- "$1" "$casedir/out.log" || fail "$name: want [$1] in the output: $(tail -n 20 "$casedir/out.log")"
}

unsaid() {
    if grep -q -F -- "$1" "$casedir/out.log"; then
        fail "$name: want no [$1] in the output: $(tail -n 20 "$casedir/out.log")"
    fi
}

# before <first> <second>: the first call is logged above the second. A move
# ends the session, so a note is always written before it.
before() {
    a=$(log | grep -n -F -m 1 -- "$1" | cut -d: -f1 || true)
    b=$(log | grep -n -F -m 1 -- "$2" | cut -d: -f1 || true)
    if [ -z "$a" ] || [ -z "$b" ] || [ "$a" -ge "$b" ]; then
        fail "$name: want [$1] above [$2] in: $(log)"
    fi
}

# is <what> <got> <want>: two ids that must be the same.
is() {
    [ "$2" = "$3" ] || fail "$name: $1 is $2, want $3: $(tail -n 20 "$casedir/out.log")"
}

head_of() {
    git -C "$1" rev-parse "$2"
}

# moved_nothing <state>: state is what it was before the run.
moved_nothing() {
    after=$(state)
    [ "$1" = "$after" ] || fail "$name: a run that failed moved something: was [$1] now [$after]"
}

# ---------------------------------------------------------------- hand-out

# A bead straight from backlog has no branch: it is made at the base, whatever
# the depot has checked out, pushed, and the bead is told the head and the two
# commands, in a note that is written before the move.
begin out-makes-branch
base=$(head_of "$DEPOT" main)
git -C "$DEPOT" switch -q -c side
printf 'side\n' >"$DEPOT/side"
git -C "$DEPOT" add -A
git -C "$DEPOT" commit -qm side
run "$hand_out"
is "the branch made here" "$(head_of "$DEPOT" "refs/heads/$BR")" "$base"
is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$base"
is "the depot's checkout" "$(git -C "$DEPOT" symbolic-ref HEAD)" "refs/heads/side"
git -C "$DEPOT" config --get "branch.$BR.remote" >/dev/null &&
    fail "out-makes-branch: the new branch follows a remote"
want "yardr bead note $BEAD -"
want "$BR is on origin at $base"
want_line "git fetch origin $BR"
want_line "git switch $BR"
want_line "git merge --ff-only FETCH_HEAD"
want "yardr bead done $BEAD --note -"
lack "--outcome"
lack "yardr bead hold"
before "yardr bead note $BEAD -" "yardr bead done $BEAD --note -"
ok "hand-out makes the branch at the base, pushes it and notes the head and the three lines"

# The base may be a remote's branch or a commit, as a bead from a linked yard
# names it, and the commit need not be a branch's tip.
for kind in remote-branch commit; do
    begin "out-base-$kind"
    base=$(head_of "$DEPOT" main)
    case $kind in
    remote-branch) from=origin/main ;;
    commit)
        printf 'v2\n' >"$DEPOT/file"
        git -C "$DEPOT" commit -qam two
        from=$base
        ;;
    esac
    run "$hand_out" "YARDR_BASE=$from"
    is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$base"
    git -C "$DEPOT" config --get "branch.$BR.remote" >/dev/null &&
        fail "$name: the new branch follows a remote"
    want "yardr bead done $BEAD --note -"
    ok "hand-out makes the branch at a base given as a $kind"
done

# The builder's branch is pushed where it stands, its worktree left alone;
# handed out again with more on it, it is a fast-forward; again with nothing
# new, the push has nothing to do and the run still ends done.
begin out-pushes-branch
builder
built=$(head_of "$WORKTREE" HEAD)
worktree=$(
    git -C "$WORKTREE" status --porcelain
    head_of "$WORKTREE" HEAD
)
run "$hand_out"
is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$built"
is "the worktree" "$(
    git -C "$WORKTREE" status --porcelain
    head_of "$WORKTREE" HEAD
)" "$worktree"
want "$BR is on origin at $built"
want "yardr bead done $BEAD --note -"
printf 'more\n' >"$WORKTREE/more"
git -C "$WORKTREE" add -A
git -C "$WORKTREE" commit -qm more
more=$(head_of "$WORKTREE" HEAD)
forget
run "$hand_out"
is "the branch pushed over its own earlier head" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$more"
want "yardr bead done $BEAD --note -"
forget
run "$hand_out"
is "the branch pushed again" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$more"
want "yardr bead done $BEAD --note -"
lack "--outcome"
ok "hand-out pushes the builder's branch, fast-forwards it and is done at the same head"

# A branch nobody committed on is behind once main has moved on: a bead handed
# out, shelved and handed out again would go out from the main of the first
# time. It goes out at main as it is now, moved up (its ref where it is checked
# out nowhere, its tree where it is checked out in a worktree) and pushed over
# the head the remote has as a fast-forward, which a remote that takes no other
# push shows; the note names the new head. Handed out once more with main where
# it was, nothing moves and the run is done at the same head.
for where in nowhere worktree; do
    begin "out-moves-up-$where"
    git --git-dir="$ORIGIN" config receive.denyNonFastForwards true
    old=$(head_of "$DEPOT" main)
    run "$hand_out"
    is "the branch handed out" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$old"
    if [ "$where" = worktree ]; then
        git -C "$DEPOT" worktree add -q "$WORKTREE" "$BR"
    else
        laptop
    fi
    moves_on
    new=$(head_of "$DEPOT" main)
    forget
    run "$hand_out"
    said "refreshed $BR from $old to $new"
    is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$new"
    is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$new"
    git --git-dir="$ORIGIN" merge-base --is-ancestor "$old" "$new" ||
        fail "$name: the branch went out over $old as no fast-forward"
    is "the depot's checkout" "$(git -C "$DEPOT" symbolic-ref HEAD)" "refs/heads/main"
    if [ "$where" = worktree ]; then
        is "the worktree" "$(head_of "$WORKTREE" HEAD)" "$new"
        [ -f "$WORKTREE/later" ] || fail "$name: main's file did not come with the branch"
        is "the worktree's status" "$(git -C "$WORKTREE" status --porcelain)" ""
    fi
    want "$BR is on origin at $new"
    want "which stood at $old, so it was moved up to main as it is now"
    if [ "$where" = nowhere ]; then
        commands=$(log | grep -E '^git (fetch|switch|merge) ')
        [ "$(printf '%s\n' "$commands" | grep -c .)" -eq 3 ] ||
            fail "$name: want fetch, switch and fast-forward commands, got: $commands"
        while IFS= read -r line; do
            (cd "$LAPTOP" && sh -c "$line") >"$casedir/laptop.log" 2>&1 ||
                fail "$name: [$line] failed on the laptop: $(cat "$casedir/laptop.log")"
        done <<EOF
$commands
EOF
        is "the laptop's branch" "$(head_of "$LAPTOP" "refs/heads/$BR")" "$new"
    fi
    want "yardr bead done $BEAD --note -"
    lack "--outcome"
    before "yardr bead note $BEAD -" "yardr bead done $BEAD --note -"
    forget
    run "$hand_out"
    unsaid "refreshed"
    is "the branch pushed again" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$new"
    want "yardr bead done $BEAD --note -"
    lack "--outcome"
    ok "hand-out moves a branch nobody committed on up to main ($where) and pushes it as a fast-forward"
done

# A tree that cannot take the move keeps the branch where it is: git refuses to
# overwrite the file, nothing is pushed, and the person's files stay as they were.
begin out-move-up-refused
old=$(head_of "$DEPOT" main)
run "$hand_out"
git -C "$DEPOT" worktree add -q "$WORKTREE" "$BR"
moves_on
new=$(head_of "$DEPOT" main)
printf 'mine\n' >"$WORKTREE/later"
kept=$(state)
forget
run "$hand_out"
want "yardr bead done $BEAD --outcome failed --note -"
want "up from $old to $new failed; nothing was pushed"
want "untracked working tree files would be overwritten"
lack "yardr bead hold"
unsaid "refreshed"
moved_nothing "$kept"
ok "hand-out fails and moves nothing where the branch's tree cannot take the move"

# A branch with a commit of its own goes out as it stands, whatever main did:
# nothing of main is merged into it, nothing rebased, and its worktree stays
# where it was.
begin out-keeps-own-commits
builder
built=$(head_of "$WORKTREE" HEAD)
moves_on
run "$hand_out"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$built"
is "the worktree" "$(head_of "$WORKTREE" HEAD)" "$built"
is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$built"
unsaid "refreshed"
want "$BR is on origin at $built"
lack "moved up"
want "yardr bead done $BEAD --note -"
lack "--outcome"
ok "hand-out sends a branch with commits of its own as it stands, whatever main did"

# Where the base is no commit here (or the bead names none) the branch goes out
# as it stands, as it did before the base was read for a branch that was there.
begin out-base-unknown-keeps-branch
old=$(head_of "$DEPOT" main)
run "$hand_out"
moves_on
for base_is in YARDR_BASE=nowhere YARDR_BASE=; do
    forget
    run "$hand_out" "$base_is"
    said "so $BR is left as it stands"
    unsaid "refreshed"
    is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$old"
    is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$old"
    want "$BR is on origin at $old"
    want "yardr bead done $BEAD --note -"
    lack "--outcome"
done
ok "hand-out leaves a branch as it stands where its base is no commit here"

# Never over what the remote has and the branch here does not: a person's
# commits that were not taken back, or an unrelated branch of that name. Both
# heads are in the note, and nothing moves, nowhere.
begin out-remote-ahead
handed
person polished "by hand"
mine=$(head_of "$DEPOT" "refs/heads/$BR")
theirs=$(head_of "$ORIGIN" "refs/heads/$BR")
kept=$(state)
run "$hand_out"
want "yardr bead done $BEAD --outcome failed --note -"
want "origin has $BR at $theirs"
want "the branch here ($mine)"
lack "yardr bead hold"
lack "yardr bead note"
moved_nothing "$kept"
ok "hand-out fails with both heads when the remote has commits the branch lacks"

begin out-remote-unrelated
builder
person stranger "somebody else's"
mine=$(head_of "$DEPOT" "refs/heads/$BR")
theirs=$(head_of "$ORIGIN" "refs/heads/$BR")
kept=$(state)
run "$hand_out"
want "yardr bead done $BEAD --outcome failed --note -"
want "origin has $BR at $theirs"
want "the branch here ($mine)"
moved_nothing "$kept"
ok "hand-out fails with both heads when the remote's branch is another's"

# An untouched branch that is behind main stays where it is when the remote has
# commits beyond it: hand-back takes a person's commits as a fast-forward of
# the head that was handed out, and could not once the branch had been moved up
# to the new main. Both heads are in the note, nothing moves, and hand-back
# still takes the commit.
begin out-remote-ahead-of-untouched-branch
run "$hand_out"
person polished "by hand"
mine=$(head_of "$DEPOT" "refs/heads/$BR")
theirs=$(head_of "$ORIGIN" "refs/heads/$BR")
moves_on
kept=$(state)
forget
run "$hand_out"
want "yardr bead done $BEAD --outcome failed --note -"
want "origin has $BR at $theirs"
want "the branch here ($mine)"
lack "yardr bead hold"
lack "yardr bead note"
unsaid "refreshed"
moved_nothing "$kept"
forget
run "$hand_back"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$theirs"
want "took 1 commit of $BR"
lack "--outcome"
ok "hand-out does not move a branch up past commits the remote has, and hand-back takes them"

# The remote can gain a person's commit between the check and the push. Even
# though the branch was moved up locally before that push, a rejected
# non-fast-forward push puts the branch back where it stood, so hand-back can
# still take the person's commit.
begin out-remote-moves-meanwhile-untouched-branch
run "$hand_out"
old=$(head_of "$DEPOT" "refs/heads/$BR")
git -C "$DEPOT" worktree add -q "$WORKTREE" "$BR"
person polished "by hand"
theirs=$(head_of "$ORIGIN" "refs/heads/$BR")
git --git-dir="$ORIGIN" update-ref "refs/heads/$BR" "$old" "$theirs"
moves_on
mkdir "$casedir/race"
cat >"$casedir/race/git" <<EOF
#!/bin/sh
case "\$*" in
*ls-remote*)
  out=\$("$gitdir/git" "\$@") || exit \$?
  "$gitdir/git" --git-dir="$ORIGIN" update-ref "refs/heads/$BR" "$theirs" "$old" || exit \$?
  printf '%s\\n' "\$out"
  exit 0
  ;;
esac
exec "$gitdir/git" "\$@"
EOF
chmod +x "$casedir/race/git"
forget
run "$hand_out" "PATH=$casedir/race:$bin:$gitdir:/usr/bin:/bin"
want "yardr bead done $BEAD --outcome failed --note -"
want "pushing $BR at"
want "the local refresh was undone"
want "rejected"
is "the branch after the rejected push" "$(head_of "$DEPOT" "refs/heads/$BR")" "$old"
is "the worktree after the rejected push" "$(head_of "$WORKTREE" HEAD)" "$old"
is "the worktree status after the rejected push" "$(git -C "$WORKTREE" status --porcelain)" ""
is "the remote's branch" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$theirs"
forget
run "$hand_back"
is "the branch after hand-back" "$(head_of "$DEPOT" "refs/heads/$BR")" "$theirs"
want "took 1 commit of $BR"
lack "--outcome"
ok "hand-out restores an untouched branch after a racing remote commit, so hand-back can take it"

# Never forced, whatever the check saw: the remote moves after hand-out has read
# it (a git that finds the branch gone from the remote stands in for that), and
# git itself refuses the push.
begin out-remote-moves-meanwhile
handed
person polished "by hand"
theirs=$(head_of "$ORIGIN" "refs/heads/$BR")
mkdir "$casedir/blind"
cat >"$casedir/blind/git" <<EOF
#!/bin/sh
case "\$*" in
*ls-remote*) exit 0 ;;
esac
exec "$gitdir/git" "\$@"
EOF
chmod +x "$casedir/blind/git"
kept=$(state)
run "$hand_out" "PATH=$casedir/blind:$bin:$gitdir:/usr/bin:/bin"
want "yardr bead done $BEAD --outcome failed --note -"
want "pushing $BR at"
want "(it is never forced)"
want "rejected"
moved_nothing "$kept"
is "the remote's branch" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$theirs"
ok "hand-out never forces a push, whatever its own check saw"

# A flow that names no done holds the bead with the note, after the push; one
# that names no failed holds it with the reason. No bare exit.
begin out-flow-without-done
offers question
builder
run "$hand_out"
is "the branch pushed" "$(head_of "$ORIGIN" "refs/heads/$BR")" "$(head_of "$DEPOT" "refs/heads/$BR")"
want "yardr bead hold $BEAD"
want "pushed $BR at"
lack "yardr bead done"
ok "hand-out holds the bead where the flow names no done"

begin out-flow-without-failed
offers done question
handed
person polished "by hand"
run "$hand_out"
want "yardr bead hold $BEAD"
want "does not descend from"
lack "yardr bead done"
ok "hand-out holds the bead with the reason where the flow names no failed"

# The remote is HAND_REMOTE's, and the note's commands name it.
begin out-other-remote
git init --bare -q -b main "$casedir/upstream.git"
git -C "$DEPOT" remote add upstream "$casedir/upstream.git"
builder
run "$hand_out" HAND_REMOTE=upstream
is "the branch on upstream" "$(head_of "$casedir/upstream.git" "refs/heads/$BR")" "$(head_of "$DEPOT" "refs/heads/$BR")"
git --git-dir="$ORIGIN" rev-parse --verify -q "refs/heads/$BR" >/dev/null &&
    fail "out-other-remote: the branch went to origin as well"
want_line "git fetch upstream $BR"
want_line "git switch $BR"
want_line "git merge --ff-only FETCH_HEAD"
want "yardr bead done $BEAD --note -"
ok "hand-out pushes to HAND_REMOTE"

# What stops it before a push, and what each says. The branch is not made, and
# nothing is pushed, nowhere.
while IFS='|' read -r label setting text; do
    begin "out-refuses-$label"
    kept=$(state)
    run "$hand_out" "$setting"
    want "$text"
    if [ "$label" = base-missing ] || [ "$label" = no-remote ]; then
        want "yardr bead done $BEAD --outcome failed --note -"
    else
        want "yardr bead hold $BEAD"
        lack "yardr bead done"
    fi
    moved_nothing "$kept"
    git -C "$DEPOT" rev-parse --verify -q "refs/heads/$BR" >/dev/null &&
        fail "$name: the branch was made"
    ok "hand-out refuses ($label)"
done <<EOF
not-a-bead-branch|YARDR_BRANCH=main|is not this bead's branch
another-bead-branch|YARDR_BRANCH=yard/another-bead|is not this bead's branch
branch-is-the-base|YARDR_BASE=$BR|is the bead's base
dash-remote|HAND_REMOTE=-x|begins with a dash
dir-depot|YARDR_DEPOT_KIND=dir|is a dir depot
no-depot|YARDR_DEPOT_PATH=|has no depot
no-remote|HAND_REMOTE=nowhere|has no remote nowhere
base-missing|YARDR_BASE=nowhere|is no commit there
EOF

# --------------------------------------------------------------- hand-back

# The person's commits come back as a fast-forward where the branch is checked
# out in its worktree: the tree moves with it, and the note has the old head,
# the new one and the commits between, written before the move.
begin back-worktree
handed
old=$(head_of "$DEPOT" "refs/heads/$BR")
person polished "by hand" "polish the view by hand"
new=$(head_of "$ORIGIN" "refs/heads/$BR")
run "$hand_back"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$new"
is "the worktree" "$(head_of "$WORKTREE" HEAD)" "$new"
[ -f "$WORKTREE/polished" ] || fail "back-worktree: the person's file did not come with the branch"
is "the worktree's status" "$(git -C "$WORKTREE" status --porcelain)" ""
is "main" "$(git -C "$DEPOT" symbolic-ref HEAD)" "refs/heads/main"
want "moved in the worktree at"
want "from $old to $new"
want "polish the view by hand"
want "yardr bead done $BEAD --note -"
lack "--outcome"
before "yardr bead note $BEAD -" "yardr bead done $BEAD --note -"
ok "hand-back fast-forwards the branch in its worktree and notes what came"

# Checked out nowhere, its ref moves, and the depot's own checkout does not, nor
# the worktree of a branch whose name only begins like this one's.
begin back-no-worktree
handed
git -C "$DEPOT" worktree remove "$WORKTREE"
git -C "$DEPOT" worktree add -q -b "${BR}0" "$ELSE" main
person polished "by hand" "polish the view by hand"
new=$(head_of "$ORIGIN" "refs/heads/$BR")
run "$hand_back"
is "the other bead's worktree" "$(head_of "$ELSE" HEAD)" "$(head_of "$DEPOT" main)"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$new"
is "the depot's checkout" "$(git -C "$DEPOT" symbolic-ref HEAD)" "refs/heads/main"
is "the depot's status" "$(git -C "$DEPOT" status --porcelain)" ""
[ ! -e "$WORKTREE" ] || fail "back-no-worktree: a worktree was made"
want "which is checked out nowhere"
want "polish the view by hand"
want "yardr bead done $BEAD --note -"
ok "hand-back moves the ref of a branch that is checked out nowhere"

# A branch that moves after hand-back has looked at it (a git that moves it
# right after the worktree list stands in for that) is not overwritten: the
# ref is moved only from the head it was read at.
begin back-branch-moves-meanwhile
handed
git -C "$DEPOT" worktree remove "$WORKTREE"
old=$(head_of "$DEPOT" "refs/heads/$BR")
person polished "by hand"
moved=$(git -C "$DEPOT" commit-tree -p "$old" -m "moved meanwhile" "$old^{tree}")
mkdir "$casedir/racy"
cat >"$casedir/racy/git" <<EOF
#!/bin/sh
"$gitdir/git" "\$@"
rc=\$?
case "\$*" in
*"worktree list"*) "$gitdir/git" -C "$DEPOT" update-ref "refs/heads/$BR" "$moved" ;;
esac
exit \$rc
EOF
chmod +x "$casedir/racy/git"
run "$hand_back" "PATH=$casedir/racy:$bin:$gitdir:/usr/bin:/bin"
want "yardr bead done $BEAD --outcome failed --note -"
want "moving $BR from $old to"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$moved"
ok "hand-back does not overwrite a branch that moved while it ran"

# Checked out where the yard would not put it: it is found, and moved there. A
# ref moved under that tree would leave it behind.
begin back-elsewhere
handed
git -C "$DEPOT" worktree remove "$WORKTREE"
git -C "$DEPOT" worktree add -q "$ELSE" "$BR"
person polished "by hand" "polish the view by hand"
new=$(head_of "$ORIGIN" "refs/heads/$BR")
run "$hand_back"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$new"
is "the checkout" "$(head_of "$ELSE" HEAD)" "$new"
[ -f "$ELSE/polished" ] || fail "back-elsewhere: the person's file did not come with the branch"
is "the checkout's status" "$(git -C "$ELSE" status --porcelain)" ""
want "moved in the worktree at"
want "yardr bead done $BEAD --note -"
ok "hand-back finds the branch's checkout wherever it is"

# Nothing added is no failure: done, saying so, and nothing moves.
begin back-nothing-added
handed
head=$(head_of "$DEPOT" "refs/heads/$BR")
kept=$(state)
run "$hand_back"
moved_nothing "$kept"
want "nothing was added"
want "$head"
want "yardr bead done $BEAD --note -"
lack "--outcome"
lack "yardr bead hold"
ok "hand-back is done where nothing was added"

# A head handed out and then rewritten is no fast-forward, and neither is a
# remote that is behind a branch that moved on after it was handed out: failed,
# with both heads, and nothing moves. (Commits the person added and then
# amended are no problem: only the handed-out head must stay.)
begin back-rewritten
handed
rewritten
old=$(head_of "$DEPOT" "refs/heads/$BR")
new=$(head_of "$ORIGIN" "refs/heads/$BR")
kept=$(state)
run "$hand_back"
want "yardr bead done $BEAD --outcome failed --note -"
want "$BR on origin is at $new"
want "the branch here ($old)"
want "no fast-forward"
lack "yardr bead hold"
lack "yardr bead note"
moved_nothing "$kept"
ok "hand-back fails with both heads when the person rewrote the branch"

begin back-behind
handed
printf 'later\n' >"$WORKTREE/later"
git -C "$WORKTREE" add -A
git -C "$WORKTREE" commit -qm later
old=$(head_of "$DEPOT" "refs/heads/$BR")
new=$(head_of "$ORIGIN" "refs/heads/$BR")
kept=$(state)
run "$hand_back"
want "yardr bead done $BEAD --outcome failed --note -"
want "$BR on origin is at $new"
want "the branch here ($old)"
moved_nothing "$kept"
ok "hand-back fails with both heads when the remote is behind the branch"

# A checkout with uncommitted or untracked files fails before anything moves,
# and its files are left as they were.
begin back-dirty
handed
person polished "by hand"
printf 'edited\n' >>"$WORKTREE/built"
printf 'stray\n' >"$WORKTREE/stray"
kept=$(state)
run "$hand_back"
want "yardr bead done $BEAD --outcome failed --note -"
want "uncommitted or untracked files"
want " M built"
want "?? stray"
moved_nothing "$kept"
ok "hand-back fails on a dirty worktree and moves nothing"

# A remote without the branch, and a depot without it: failed, with what git or
# the script said.
begin back-remote-lacks-branch
builder
kept=$(state)
run "$hand_back"
want "yardr bead done $BEAD --outcome failed --note -"
want "fetching $BR from origin failed"
want "couldn't find remote ref"
moved_nothing "$kept"
ok "hand-back fails where the remote has no such branch"

begin back-no-branch
kept=$(state)
run "$hand_back"
want "yardr bead done $BEAD --outcome failed --note -"
want "$BR does not exist in $DEPOT"
moved_nothing "$kept"
ok "hand-back fails where the depot has no such branch"

# No failed in the flow: held, with the reason, and nothing moves. No done in
# the flow after a fast-forward: held, saying the branch moved.
begin back-flow-without-failed
offers done question
handed
rewritten
kept=$(state)
run "$hand_back"
want "yardr bead hold $BEAD"
want "no fast-forward"
lack "yardr bead done"
moved_nothing "$kept"
ok "hand-back holds the bead with the reason where the flow names no failed"

begin back-flow-without-done
offers failed question
handed
person polished "by hand"
new=$(head_of "$ORIGIN" "refs/heads/$BR")
run "$hand_back"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$new"
want "yardr bead hold $BEAD"
want "took 1 commit of $BR"
lack "yardr bead done"
ok "hand-back holds the bead where the flow names no done"

while IFS='|' read -r label setting text; do
    begin "back-refuses-$label"
    handed
    person polished "by hand"
    kept=$(state)
    run "$hand_back" "$setting"
    want "$text"
    if [ "$label" = no-remote ]; then
        want "yardr bead done $BEAD --outcome failed --note -"
    else
        want "yardr bead hold $BEAD"
        lack "yardr bead done"
    fi
    moved_nothing "$kept"
    ok "hand-back refuses ($label)"
done <<EOF
not-a-bead-branch|YARDR_BRANCH=main|is not this bead's branch
another-bead-branch|YARDR_BRANCH=yard/another-bead|is not this bead's branch
branch-is-the-base|YARDR_BASE=$BR|is the bead's base
dash-remote|HAND_REMOTE=-x|begins with a dash
dir-depot|YARDR_DEPOT_KIND=dir|is a dir depot
no-depot|YARDR_DEPOT_PATH=|has no depot
no-remote|HAND_REMOTE=nowhere|has no remote nowhere
EOF

# ---------------------------------------------------------- both, together

# The whole round: a bead from backlog is handed out, the person runs the three
# lines of the note in their clone, commits and pushes, and it comes back to a
# branch that is checked out nowhere.
begin round
run "$hand_out"
git clone -q -b main "$ORIGIN" "$LAPTOP"
fetch_switch=$(log | grep -E '^git (fetch|switch|merge) ')
[ "$(printf '%s\n' "$fetch_switch" | grep -c .)" -eq 3 ] || fail "round: want three commands in the note, got: $fetch_switch"
while IFS= read -r line; do
    (cd "$LAPTOP" && sh -c "$line") >"$casedir/laptop.log" 2>&1 ||
        fail "round: [$line] failed on the laptop: $(cat "$casedir/laptop.log")"
done <<EOF
$fetch_switch
EOF
printf 'by hand\n' >"$LAPTOP/polished"
git -C "$LAPTOP" add -A
git -C "$LAPTOP" commit -qm "polish the view by hand"
git -C "$LAPTOP" push -q origin "$BR"
forget
run "$hand_back"
is "the branch" "$(head_of "$DEPOT" "refs/heads/$BR")" "$(head_of "$LAPTOP" HEAD)"
want "polish the view by hand"
want "yardr bead done $BEAD --note -"
ok "a branch handed out, worked on and handed back round"

echo "test-hand.sh: pass ($n cases)"
