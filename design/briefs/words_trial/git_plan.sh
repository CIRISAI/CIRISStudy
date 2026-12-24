#!/bin/sh
# t7: the plan of WORDS.md 4.4, "the program's own way", tried against a source made as its 4.9 says.
# usage: sh git_plan.sh WORK     WORK is a new and empty folder. Nothing outside it is read or written, and no network is used.
# Every line printed names folders from WORK. What is fetched is hashed and never run.
set -u
W=$(cd "$1" && pwd) || exit 2
cd "$W" || exit 2
mkdir home
# Whoever makes a source: git's own plumbing, with nothing of the caller's.
mk() { env -i PATH=/usr/bin:/bin HOME="$W/home" GIT_CONFIG_NOSYSTEM=1 GIT_AUTHOR_NAME='Study pins' \
  GIT_AUTHOR_EMAIL=pins@example.invalid GIT_COMMITTER_NAME='Study pins' GIT_COMMITTER_EMAIL=pins@example.invalid \
  GIT_AUTHOR_DATE="$DATE +0000" GIT_COMMITTER_DATE="$DATE +0000" git --git-dir="$W/src" "$@"; }
DATE=1700000000
mk init --quiet --bare "$W/src"
blob() { printf "$1" | mk hash-object -w --stdin; }
B_TOP=$(blob 'top\n'); B_TOP2=$(blob 'top 2\n'); B_RUN=$(blob '#!/bin/sh\n'); B_ONE=$(blob 'one\n'); B_TWO=$(blob 'two\r\n')
B_LINK=$(blob 'a/one.txt'); OTHER=1234567890123456789012345678901234567890
T_A=$(printf '100644 blob %s\tone.txt\n100644 blob %s\ttwo.txt\n' "$B_ONE" "$B_TWO" | mk mktree)
tree() { printf '100644 blob %s\ttop.txt\n100755 blob %s\trun.sh\n040000 tree %s\ta\n120000 blob %s\tlink\n160000 commit %s\tsub\n' \
  "$1" "$B_RUN" "$T_A" "$B_LINK" "$OTHER" | mk mktree --missing; }
T1=$(tree "$B_TOP"); T2=$(tree "$B_TOP2")
C1=$(printf 'first\n' | mk commit-tree "$T1")
DATE=1700000060
C2=$(printf 'second\n' | mk commit-tree -p "$C1" "$T2")
mk config uploadpack.allowAnySHA1InWant true
mk config uploadpack.allowFilter true
echo "the source: commits $C1 and $C2; no branch and no tag names either"

# A caller's own repository, and a caller's environment that names it: as inside a git hook.
env -i PATH=/usr/bin:/bin HOME="$W/home" git init --quiet "$W/callers"
BEFORE=$(cat "$W/callers/.git/config" | sha256sum | cut -c1-16)
export GIT_DIR="$W/callers/.git" GIT_WORK_TREE="$W/callers" GIT_DEFAULT_HASH=sha256 HOME="$W/home" GIT_CONFIG_NOSYSTEM=1
# A setting the caller gives through the environment, as a caller may give access to a source.
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=trial.given GIT_CONFIG_VALUE_0=yes

# The program's git: the caller's environment without the variables git itself lists as belonging to one repository,
# but for the two that carry a caller's settings, which git itself keeps when it goes into a submodule;
# with git's own questions off, paths taken as they are written, and no standard input.
LOCAL=$(env -i PATH=/usr/bin:/bin git rev-parse --local-env-vars)
echo "git lists $(echo $LOCAL | wc -w) variables that belong to one repository, GIT_DIR among them: $(echo $LOCAL | grep -c GIT_DIR)"
g() { ( for v in $LOCAL; do case $v in GIT_CONFIG_PARAMETERS|GIT_CONFIG_COUNT) ;; *) unset "$v";; esac; done
        GIT_TERMINAL_PROMPT=0 GIT_LITERAL_PATHSPECS=1 git "$@" </dev/null ); }
r() { g --git-dir="$W/work/r" "$@"; }
mkdir work
g init --quiet --bare --object-format=sha1 "$W/work/r"; echo "init: $?"
r remote add origin "$W/src"; r config remote.origin.promisor true; r config remote.origin.partialclonefilter blob:none
AFTER=$(cat "$W/callers/.git/config" | sha256sum | cut -c1-16)
echo "the caller's repository: its configuration is unchanged: $([ "$BEFORE" = "$AFTER" ] && echo yes || echo NO); objects in it: $(find "$W/callers/.git/objects" -type f | wc -l)"
echo "the work repository's object format: $(r rev-parse --show-object-format)"
echo "a setting the caller gave through the environment, as the program's git reads it: $(r config --get trial.given)"
# The same as access to a source: a second work repository whose source is a name that only a caller's setting resolves.
export GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_1="url.$W/src.insteadOf" GIT_CONFIG_VALUE_1=nick://src
g init --quiet --bare --object-format=sha1 "$W/work/n"; g --git-dir="$W/work/n" remote add origin nick://src
g --git-dir="$W/work/n" fetch --quiet --no-tags --depth 1 --filter=blob:none origin "$C1" 2>/dev/null
echo "a source named only through the caller's setting: fetch $?, the object is: $(g --git-dir="$W/work/n" cat-file -t "$C1" 2>/dev/null)"
( unset GIT_CONFIG_COUNT; g --git-dir="$W/work/n" fetch --quiet --no-tags --depth 1 --filter=blob:none origin "$C2" 2>/dev/null
  echo "the same with the setting taken out: fetch $?" )
export GIT_CONFIG_COUNT=1

# Step 1: the commits, in one call; where the call fails, each alone.
BAD=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
r fetch --quiet --no-tags --depth 1 --filter=blob:none origin "$C1" "$C2" "$BAD" 2>/dev/null; echo "step 1, one call with a commit the source lacks: $?"
for c in "$C1" "$C2" "$BAD" "$T1"; do
  r fetch --quiet --no-tags --depth 1 --filter=blob:none origin "$c" 2>/dev/null; code=$?
  kind=$(r cat-file -t "$c" 2>/dev/null)
  case $c in "$C1") n=c1;; "$C2") n=c2;; "$BAD") n="an id the source lacks";; *) n="a tree's id";; esac
  echo "step 1, alone, $n: fetch $code, the object is: ${kind:-nothing}"
done
echo "held after step 1: $(r cat-file --batch-all-objects --batch-check='%(objecttype)' 2>/dev/null | sort | uniq -c | tr -s ' ' | tr '\n' ';')"

# Step 2: each path, by the entry the commit's tree has there.
for p in top.txt run.sh a/one.txt a/two.txt a link sub nope.txt a/nope 'a/*' ':(glob)*' ':/top.txt'; do
  out=$(r ls-tree "$C1" -- "$p" 2>/dev/null); code=$?
  echo "step 2, c1 at '$p': ls-tree $code: $(echo "$out" | sed 's/\t.*//' | cut -d' ' -f1,2 | tr '\n' ' ')"
done
ID_TOP=$(r ls-tree "$C1" -- top.txt | cut -f1 | cut -d' ' -f3); ID_TWO=$(r ls-tree "$C1" -- a/two.txt | cut -f1 | cut -d' ' -f3)
ID_TOP2=$(r ls-tree "$C2" -- top.txt | cut -f1 | cut -d' ' -f3)

# Step 3: the blobs, in one call; where the call fails, each alone.
r fetch --quiet --no-tags --filter=blob:none origin "$ID_TOP" "$ID_TWO" "$BAD" 2>/dev/null; echo "step 3, one call with an id the source lacks: $?"
echo "held after it: $(r cat-file --batch-all-objects --batch-check='%(objecttype)' 2>/dev/null | sort | uniq -c | tr -s ' ' | tr '\n' ';')"
for b in "$ID_TOP" "$ID_TWO" "$ID_TOP2" "$BAD"; do
  r fetch --quiet --no-tags --filter=blob:none origin "$b" 2>/dev/null; echo "step 3, alone: $?"
done
echo "held after step 3: $(r cat-file --batch-all-objects --batch-check='%(objecttype)' 2>/dev/null | sort | uniq -c | tr -s ' ' | tr '\n' ';')"

# Step 4: the bytes, as git gives them.
for pair in "top.txt:$ID_TOP:top\n" "a/two.txt:$ID_TWO:two\r\n" "top.txt at c2:$ID_TOP2:top 2\n"; do
  name=${pair%%:*}; rest=${pair#*:}; id=${rest%%:*}; text=${rest#*:}
  got=$(r cat-file blob "$id" | sha256sum | cut -c1-16); want=$(printf "$text" | sha256sum | cut -c1-16)
  echo "step 4, $name: the bytes are those written: $([ "$got" = "$want" ] && echo yes || echo NO)"
done
r cat-file blob "$BAD" >/dev/null 2>&1; echo "step 4, an id the source lacks: cat-file $?"
AFTER=$(cat "$W/callers/.git/config" | sha256sum | cut -c1-16)
echo "at the end, the caller's repository: its configuration is unchanged: $([ "$BEFORE" = "$AFTER" ] && echo yes || echo NO); objects in it: $(find "$W/callers/.git/objects" -type f | wc -l)"

# Beside the plan: what git itself hands to another repository's process, a submodule's, when its caller names a
# repository and gives a setting through the environment. The plan above keeps and drops the same.
plain() { env -i PATH=/usr/bin:/bin HOME="$W/home" GIT_CONFIG_NOSYSTEM=1 GIT_AUTHOR_NAME='Study pins' \
  GIT_AUTHOR_EMAIL=pins@example.invalid GIT_COMMITTER_NAME='Study pins' GIT_COMMITTER_EMAIL=pins@example.invalid "$@"; }
plain git init --quiet "$W/inner"
( cd "$W/inner" && echo x > f && plain git add f && plain git commit --quiet -m one )
plain git init --quiet "$W/outer"
( cd "$W/outer" && plain git -c protocol.file.allow=always submodule --quiet add "$W/inner" sub 2>/dev/null
  plain GIT_DIR="$W/outer/.git" GIT_WORK_TREE="$W/outer" GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=trial.given GIT_CONFIG_VALUE_0=yes \
    git submodule foreach --quiet 'echo "git itself, in a submodule: the setting is $(git config --get trial.given); GIT_DIR is $GIT_DIR and no longer the one given; GIT_WORK_TREE is ${GIT_WORK_TREE:-not handed on}"' )
echo "git: $(git --version)"
