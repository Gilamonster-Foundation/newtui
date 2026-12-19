# NewtUI pull requests

## Issue closure on merge

- In a PR targeting `main`, put `Fixes #N` on its own line in the description
  for each issue whose acceptance criteria the PR completes. Include issues
  started in earlier PRs when this PR finishes their remaining work.
- Use `Refs #N` for partial work and say what remains. Use plain references
  for context. Omit issue lines when no issue applies.
- Before merge, check `gh pr view <number> --json closingIssuesReferences`
  against the completed issues. After merge, verify those issues closed.

For example, when reviewing CompoundPicker (#57), check the outstanding
integration criteria in Dialer (#55) and Picker (#56). If the PR completes
all three issues, include three separate closing lines.
