<!-- Do not open a pull request for a security vulnerability. Report it privately, as SECURITY.md describes. -->

## Summary

<!-- What the change does and why. For a change to what the crate reads, writes or compares, cite the clause of ISO 8601-1 or XSD 1.1 Part 2 that requires it. Link the issue it resolves, for example "Closes #12". A new public item, a new dependency or a breaking change needs an agreed issue first. -->

## Checklist

- [ ] The commit messages follow Conventional Commits, in lowercase, with `!` on a breaking change.
- [ ] Every check in CONTRIBUTING.md passes with no warnings.
- [ ] New behaviour has tests.
- [ ] A change to the public API updates every caller, test and doc example in this pull request.
- [ ] The crate still builds without `std` and does not allocate.
