# SynckHub Core and SynckHub Community

SynckHub Community lets you run your repositories on your own server and keep
working without SynckHub: with our apps, your own apps or the
[`synck`](https://github.com/synergyos/synck) command line. It is your way out.

This repository holds two crates:

- [`synckhub-core`](crates/synckhub-core): the Synck protocol server that
  SynckHub Community, SynckHub Personal and the SynckHub Hub share. It serves
  whole repositories to people with a repository role.
- [`synckhub-community`](crates/synckhub-community): the `synckhub-community`
  program, Core on SQLite and plain repository directories.

Community has no folder permissions, encryption, mail or web UI. Each token
carries one repository role, Read-only or Member, on the repositories it names;
the role is the most the token may do.

## Use

```bash
synckhub-community init ~/synck-state
synckhub-community token add ~/synck-state --name laptop --role member --repository ~/Documents/personal
synckhub-community ~/synck-state --listen 127.0.0.1:8740 ~/Documents/personal
```

On another machine, through Caddy for TLS:

```bash
SYNCK_TOKEN=<token> synck clone https://sync.example.com/v2/repositories/<repo_id> ~/personal --author laptop
```

[docs/community-server.md](docs/community-server.md) covers tokens, TLS with
Caddy, the write path, clients and every route. Build from source with:

```bash
cargo build --locked --release -p synckhub-community
```

## Licence

SynckHub Core and SynckHub Community are licensed under the
[GNU Affero General Public License v3.0 only](LICENSE). They are also available
under a commercial licence from SynergyOS, for products that cannot meet the
AGPL's terms. Synck, the engine, format and client this builds on, is
Apache-2.0.

"SynckHub" is a trademark of SynergyOS. The licence covers the code, not the
name: a modified or hosted version must not be called SynckHub.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Code contributions need a signed
contributor agreement.
