# The recipes of the commit message convention, imported by `cardinal/cardinal.just`. Managed by `cardinal sync`: change them in the Cardinal repository.

# Validate a commit message against the commit convention (default: HEAD).
check-commit rev="HEAD":
    cardinal run commit-check {{rev}}

# Validate every non-merge commit of base..head (the CI runs `cardinal run check-commits` itself).
check-commits base head:
    cardinal run check-commits {{base}} {{head}}
