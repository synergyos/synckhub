# Contributing

Issues and bug reports are welcome.

## Contributor agreement

SynckHub Core is offered under the AGPL and under a commercial licence, so
SynergyOS must hold the rights to every line. A code contribution is accepted
only from someone who has signed the SynckHub contributor agreement. The
agreement is not published yet; until it is, pull requests with code from
outside SynergyOS are not accepted.

## Branches

Work lands on `dev`. `main` holds only released commits: a release tags a `dev`
commit, then fast-forwards `main` to it.

## Building and testing

Use the checked-in Rust toolchain and `--locked`:

```bash
cargo build --locked -p synckhub-community
cargo test --locked -p synckhub-core
```

The tests build the `synck` client from the Synck revision pinned in
`Cargo.toml`. Persisted state, the Synck wire and the command line are
compatibility contracts: say what a change does to them.

Synck crates are pinned to one public revision of
[synergyos/synck](https://github.com/synergyos/synck). Dependencies must not be
under the GPL or AGPL (`deny.toml`), or the commercial licence would not be
possible.
