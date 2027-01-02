#!/bin/sh
# deny-git-stash.sh の判定を確認する。失敗した場合は 1 で終了する。
hook="$(dirname "$0")/deny-git-stash.sh"
failed=0
expect() {
    got=$(jq -n --arg c "$2" '{tool_name: "Bash", tool_input: {command: $c}}' | "$hook" | jq -r '.hookSpecificOutput.permissionDecision // "pass"')
    [ -z "$got" ] && got=pass
    if [ "$got" != "$1" ]; then
        printf 'expected %s, got %s: %s\n' "$1" "$got" "$2"
        failed=1
    fi
}
# 2026-12-06 に作業ツリーを退避したコマンド。
expect deny 'suikou check CLAUDE.md --format json | python3 -I -c "x"; git stash -q 2>/dev/null; true'
expect deny 'git stash'
expect deny 'git stash push -u -m wip'
expect deny 'cd x && git -C /repo stash save'
expect deny 'git --no-pager stash'
expect deny '(git stash)'
expect deny 'git stash drop'
expect deny 'git stash clear'
expect deny 'git stash list; git stash'
expect pass 'git stash list | head -3 && git stash pop'
expect pass 'git stash show -p'
expect pass 'git stash apply'
expect pass 'git status --short'
expect pass 'grep -rn "git stash" docs'
expect pass 'git log --grep stash'
expect pass 'git commit -m "stash を禁止する"'
exit $failed
