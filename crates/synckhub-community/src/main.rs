//! `synckhub-community`: SynckHub Community's command line.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use synckhub_core::tokens::{self, Role};
use synckhub_core::{Error, Result, ServedRepository, Server};

/// Serve your repositories from your own server over Synck protocols 2 and 3.
///
/// `synckhub-community init STATE` makes a state root, `synckhub-community
/// token add` prints a token for a device, agent or person, and
/// `synckhub-community STATE --listen 127.0.0.1:8740 REPOSITORY...` serves.
/// Clients run `synck clone https://HOST/v2/repositories/REPO_ID`. Caddy in
/// front provides TLS: see deploy/Caddyfile and docs/community-server.md.
#[derive(Debug, Parser)]
#[command(name = "synckhub-community", version)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
struct ServeArgs {
    #[command(subcommand)]
    command: Option<ServeCommand>,
    /// State root made by `synckhub-community init`.
    #[arg(required = true)]
    state: Option<PathBuf>,
    /// Loopback address; a TLS proxy on the same host faces the network.
    #[arg(long, required = true)]
    listen: Option<SocketAddr>,
    /// Repository directories that order their own history.
    #[arg(required = true)]
    repositories: Vec<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum ServeCommand {
    /// Create a private state root: its lock and token database.
    Init {
        /// Directory for the state root, made if absent.
        state: PathBuf,
    },
    /// Manage named bearer tokens. They take effect while the server runs.
    #[command(subcommand)]
    Token(TokenCommand),
}

#[derive(Debug, Subcommand)]
enum TokenCommand {
    /// Print a new token once; only its hash is kept.
    Add {
        /// State root made by `synckhub-community init`.
        state: PathBuf,
        /// Unique name to list and revoke the token by.
        #[arg(long)]
        name: String,
        /// `read-only` clones, pulls and reads; `member` also commits and leases.
        #[arg(long, value_enum)]
        role: Role,
        /// A repository directory the token may use. Repeat for more.
        #[arg(long = "repository", required = true)]
        repositories: Vec<PathBuf>,
    },
    /// Print each token's name, role, creation time and repository IDs.
    List {
        /// State root made by `synckhub-community init`.
        state: PathBuf,
    },
    /// Refuse a token from its next request on.
    Revoke {
        /// State root made by `synckhub-community init`.
        state: PathBuf,
        /// The token's name.
        name: String,
    },
}

fn state_root(path: &Path) -> Result<PathBuf> {
    std::path::absolute(path).map_err(|error| Error::filesystem("resolve state root", path, error))
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(ServeArgs::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("synckhub-community: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(args: ServeArgs) -> Result<()> {
    match args.command {
        Some(ServeCommand::Init { state }) => synckhub_core::init(&state_root(&state)?),
        Some(ServeCommand::Token(TokenCommand::Add {
            state,
            name,
            role,
            repositories,
        })) => {
            let repositories = repositories
                .iter()
                .map(|root| Ok(ServedRepository::open(root)?.repository_id().clone()))
                .collect::<Result<Vec<_>>>()?;
            let text = tokens::add(&state_root(&state)?, &name, role, &repositories)?;
            eprintln!("token {name} ({role}); it is not shown again");
            println!("{text}");
            Ok(())
        }
        Some(ServeCommand::Token(TokenCommand::List { state })) => {
            for token in tokens::list(&state_root(&state)?)? {
                let created = token
                    .created_at
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |since| since.as_secs());
                let repositories: Vec<&str> = token
                    .repositories
                    .iter()
                    .map(|repo| repo.as_str())
                    .collect();
                println!(
                    "{}\t{}\t{created}\t{}",
                    token.name,
                    token.role,
                    repositories.join(",")
                );
            }
            Ok(())
        }
        Some(ServeCommand::Token(TokenCommand::Revoke { state, name })) => {
            if !tokens::revoke(&state_root(&state)?, &name)? {
                return Err(Error::Invalid(format!("no token is named {name}")));
            }
            Ok(())
        }
        None => {
            let (Some(state), Some(listen)) = (args.state, args.listen) else {
                unreachable!("clap requires the state root and address without a subcommand");
            };
            let server = Server::open(&state_root(&state)?, &args.repositories)?;
            for repository in server.repositories() {
                eprintln!(
                    "serving {} from {}",
                    repository.repository_id(),
                    repository.root().display()
                );
            }
            synckhub_core::serve(server, listen).await
        }
    }
}
