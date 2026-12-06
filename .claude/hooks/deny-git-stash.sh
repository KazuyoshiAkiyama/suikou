#!/bin/sh
# PreToolUse(Bash): 作業ツリーを退避する git stash を拒否する。経緯は D-112 にある。
command=$(jq -r '.tool_input.command // empty')
# git の後ろに、全体のオプション（-C <dir>、-c <k=v>、--no-pager など）を挟んで stash が続く形。
stash='(^|[^[:alnum:]_./-])git([[:space:]]+-[^[:space:]]+([[:space:]]+[^-;&|[:space:]][^;&|[:space:]]*)?)*[[:space:]]+stash'
# 一覧と表示、および退避した変更を戻す操作は拒否しない。
allowed="${stash}[[:space:]]+(list|show|pop|apply)([[:space:]]|\$|[;&|)])"
remaining=$(printf '%s\n' "$command" | sed -E "s/${allowed}/ /g")
if printf '%s\n' "$remaining" | grep -Eq "${stash}([[:space:]]|\$|[;&|)])"; then
    jq -n '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: "git stash は、このリポジトリでは使用しない。作業ツリーには、並行して動くエージェントの未コミットの変更がある。コミット済みの内容は git show HEAD:<path> か git diff で読み、分離した作業は git worktree add で行う。退避済みの変更は git stash pop で戻せる（docs/content/ja/development.md）。"}}'
fi
exit 0
