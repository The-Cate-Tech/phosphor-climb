# Contributing

Run `cargo fmt`, `cargo clippy -- -D warnings` and `make test` before you send something.

A new drill needs three things: an entry in `data/drills.json`, a solution in `tests/solutions.json`, and a run against a throwaway VM that shows it fails before the solution and passes after it:

```bash
cargo run --example vmtest -- root@vm solve 1 my-drill
```

Never submit anything from a real exam. A change at Red Hat is an edit in `data/trail.json`, with a new `checked` date.

A flash question goes in `data/flash.json`: the right answer first of four, and a `why` of one or two short sentences. Check it against the man page on RHEL or Rocky 10 and say in the pull request that you did.

If AI wrote a significant part, say so with `Assisted-by: MODEL (COMPANY)` in the commit. See [AI-POLICY.md](AI-POLICY.md). Security problems go through [SECURITY.md](SECURITY.md).
