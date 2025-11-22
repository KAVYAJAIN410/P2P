use clap::Parser;
use iroh::RelayUrl;
use iroh_gossip::proto::TopicId;
use std::path::PathBuf;

#[derive(Parser, Debug)]
pub struct Args {
    /// secret key to derive our endpoint id from.
    #[clap(long)]
    pub secret_key: Option<String>,
    /// Set a custom relay server. By default, the relay server hosted by n0 will be used.
    #[clap(short, long)]
    pub relay: Option<RelayUrl>,
    /// Disable relay completely.
    #[clap(long)]
    pub no_relay: bool,
    /// Set your nickname.
    #[clap(short, long)]
    pub name: Option<String>,
    /// Set the bind port for our socket. By default, a random port will be used.
    #[clap(short, long, default_value = "0")]
    pub bind_port: u16,
    #[clap(subcommand)]
    pub command: Command,
}

#[derive(Parser, Debug)]
pub enum Command {
    /// Open a chat room for a topic and print a ticket for others to join.
    ///
    /// If no topic is provided, a new topic will be created.
    Open {
        /// Optionally set the topic id (64 bytes, as hex string).
        topic: Option<TopicId>,
        /// Optionally send a file to the chat.
        #[clap(long)]
        send_file: Option<PathBuf>,
    },
    /// Join a chat room from a ticket.
    Join {
        /// The ticket, as base32 string.
        ticket: String,
    },
}
