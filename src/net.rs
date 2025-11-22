use super::{
    cli::{Args, Command},
    protocol::{Message, SignedMessage, Ticket},
    UIEvent,
};
use futures_lite::StreamExt;
use iroh::{
    discovery::static_provider::StaticProvider, Endpoint, RelayMode, SecretKey,
};
use iroh_blobs::{
    format::collection::Collection,
    store::mem::MemStore,
    ticket::BlobTicket,
    BlobFormat, BlobsProtocol, ALPN,
};
use iroh_gossip::{
    api::{Event, GossipReceiver, GossipSender},
    net::{Gossip, GOSSIP_ALPN},
};
use n0_error::{bail_any, Result};
use std::net::{Ipv4Addr, SocketAddrV4};
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;
use tokio::sync::mpsc;
use walkdir::WalkDir;

pub async fn run_app_net(
    args: Args,
    ui_tx: mpsc::Sender<UIEvent>,
    msg_rx: mpsc::Receiver<String>,
    file_rx: mpsc::Receiver<String>,
) -> Result<()> {
    let (topic, peers, initial_file) = match &args.command {
        Command::Open { topic, send_file } => {
            let topic =
                topic.unwrap_or_else(|| iroh_gossip::proto::TopicId::from_bytes(rand::random()));
            (topic, vec![], send_file.clone())
        }
        Command::Join { ticket } => {
            let Ticket { topic, peers } = Ticket::from_str(ticket)?;
            (topic, peers, None)
        }
    };

    let secret_key = match args.secret_key {
        None => SecretKey::generate(&mut rand::rng()),
        Some(key) => key.parse()?,
    };
    let _ = ui_tx
        .send(UIEvent::StatusUpdate(format!(
            "Secret key: {}",
            data_encoding::HEXLOWER.encode(&secret_key.to_bytes())
        )))
        .await;

    let relay_mode = match (args.no_relay, args.relay) {
        (false, None) => RelayMode::Default,
        (false, Some(url)) => RelayMode::Custom(url.into()),
        (true, None) => RelayMode::Disabled,
        (true, Some(_)) => bail_any!("You cannot set --no-relay and --relay at the same time"),
    };
    let _ = ui_tx
        .send(UIEvent::StatusUpdate(format!(
            "Relay: {:?}",
            relay_mode
        )))
        .await;

    let static_provider = StaticProvider::new();
    let endpoint = Endpoint::builder()
        .secret_key(secret_key.clone())
        .discovery(static_provider.clone())
        .relay_mode(relay_mode.clone())
        .bind_addr_v4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, args.bind_port))
        .bind()
        .await?;

    let store = MemStore::default();
    let blobs = BlobsProtocol::new(&store, None);

    let _ = ui_tx
        .send(UIEvent::Connected {
            id: endpoint.id().fmt_short().to_string(),
            ticket: "generating...".to_string(),
        })
        .await;

    let gossip = Gossip::builder().spawn(endpoint.clone());

    if !matches!(relay_mode, RelayMode::Disabled) {
        endpoint.online().await;
    }

    let ticket = {
        let me = endpoint.addr();
        let peers = peers.iter().cloned().chain([me]).collect();
        Ticket { topic, peers }
    };
    let _ = ui_tx
        .send(UIEvent::Connected {
            id: endpoint.id().fmt_short().to_string(),
            ticket: ticket.to_string(),
        })
        .await;

    let _router = iroh::protocol::Router::builder(endpoint.clone())
        .accept(GOSSIP_ALPN, gossip.clone())
        .accept(ALPN, blobs.clone())
        .spawn();

    let peer_ids = peers.iter().map(|p| p.id).collect();
    if !peers.is_empty() {
        for peer in peers.into_iter() {
            static_provider.add_endpoint_info(peer);
        }
    };
    let (sender, receiver) = gossip.subscribe_and_join(topic, peer_ids).await?.split();
    let _ = ui_tx.send(UIEvent::ConnectedToTopic).await;

    if let Some(name) = args.name {
        let message = Message::AboutMe { name };
        let encoded_message = SignedMessage::sign_and_encode(&secret_key, &message)?;
        sender.broadcast(encoded_message).await?;
    }

    if let Some(path) = initial_file {
        send_file(
            path,
            endpoint.clone(),
            blobs.clone(),
            sender.clone(),
            &secret_key,
        )
        .await?;
    }

    tokio::spawn(subscribe_loop(receiver, ui_tx.clone()));
    tokio::spawn(send_loop(msg_rx, sender.clone(), secret_key.clone()));
    tokio::spawn(file_loop(
        file_rx,
        endpoint.clone(),
        blobs,
        sender,
        secret_key,
        ui_tx.clone(),
    ));

    // Keep the network runtime alive
    tokio::signal::ctrl_c().await?;

    Ok(())
}

async fn send_loop(mut msg_rx: mpsc::Receiver<String>, sender: GossipSender, secret_key: SecretKey) {
    while let Some(text) = msg_rx.recv().await {
        let message = Message::Message { text };
        if let Ok(encoded) = SignedMessage::sign_and_encode(&secret_key, &message) {
            let _ = sender.broadcast(encoded).await;
        }
    }
}

async fn file_loop(
    mut file_rx: mpsc::Receiver<String>,
    endpoint: Endpoint,
    blobs: BlobsProtocol,
    sender: GossipSender,
    secret_key: SecretKey,
    ui_tx: mpsc::Sender<UIEvent>,
) {
    let mut download_index = 0usize;
    while let Some(input) = file_rx.recv().await {
        if let Ok(ticket) = BlobTicket::from_str(&input) {
            // This is a ticket, so we are downloading
            if let Err(e) = download_file(endpoint.clone(), blobs.clone(), ticket, ui_tx.clone(), download_index).await {
                tracing::error!("Download failed: {}", e);
            }
            download_index += 1;
        } else {
            // This is a path, so we are sending
            let path = PathBuf::from(input);
            if let Err(e) = send_file(path, endpoint.clone(), blobs.clone(), sender.clone(), &secret_key).await {
                tracing::error!("File send failed: {}", e);
            }
        }
    }
}

async fn download_file(
    endpoint: Endpoint,
    blobs: BlobsProtocol,
    ticket: BlobTicket,
    ui_tx: mpsc::Sender<UIEvent>,
    file_index: usize,
) -> Result<()> {
    use iroh_blobs::api::{
        blobs::{ExportMode, ExportProgressItem},
        remote::GetProgressItem,
    };
    
    tracing::info!("Starting download for ticket: {}", ticket);
    let hash_and_format = ticket.hash_and_format();
    tracing::info!("Hash: {}, Format: {:?}", hash_and_format.hash, hash_and_format.format);
    
    let local = blobs.store().remote().local(hash_and_format).await?;
    tracing::info!("Local check complete. Is complete: {}", local.is_complete());

    let mut total_size = 0u64;
    let mut downloaded = 0u64;

    if !local.is_complete() {
        tracing::info!("File not complete, starting download from {}", ticket.addr().id);
        let connection = endpoint.connect(ticket.addr().clone(), ALPN).await?;
        tracing::info!("Connection established");
        
        let get = blobs.store().remote().execute_get(connection, local.missing());
        let mut stream = get.stream();

        while let Some(item) = stream.next().await {
            match item {
                GetProgressItem::Progress(offset) => {
                    downloaded = offset;
                    if total_size > 0 {
                        let progress = downloaded as f64 / total_size as f64;
                        let _ = ui_tx.send(UIEvent::FileDownloadProgress {
                            index: file_index,
                            progress,
                        }).await;
                    }
                    tracing::debug!("Download progress: {} bytes", offset);
                }
                GetProgressItem::Done(stats) => {
                    total_size = stats.total_bytes_read();
                    tracing::info!("Download complete. Stats: {:?}", stats);
                    let _ = ui_tx.send(UIEvent::FileDownloadProgress {
                        index: file_index,
                        progress: 1.0,
                    }).await;
                    break;
                }
                GetProgressItem::Error(cause) => {
                    tracing::error!("Download error: {}", cause);
                    bail_any!("Download failed: {}", cause);
                }
            }
        }
    } else {
        tracing::info!("File already complete, skipping download");
        let _ = ui_tx.send(UIEvent::FileDownloadProgress {
            index: file_index,
            progress: 1.0,
        }).await;
    }

    tracing::info!("Loading collection from hash: {}", ticket.hash());
    let collection = Collection::load(ticket.hash(), blobs.store()).await?;
    tracing::info!("Collection loaded with {} items", collection.len());
    
    let export_dir = std::env::current_dir()?;
    tracing::info!("Export directory: {}", export_dir.display());
    
    for (name, hash) in collection.iter() {
        tracing::info!("Exporting file: {} (hash: {})", name, hash);
        let export_path = get_export_path(&export_dir, name)?;
        tracing::info!("Export path: {}", export_path.display());
        
        if let Some(parent) = export_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
            tracing::debug!("Created parent directories for {}", export_path.display());
        }
        
        let export_options = iroh_blobs::api::blobs::ExportOptions {
            hash: *hash,
            target: export_path.clone(),
            mode: ExportMode::Copy,
        };
        
        tracing::info!("Starting export for {}", name);
        let mut stream = blobs.store().export_with_opts(export_options).stream().await;
        
        while let Some(item) = stream.next().await {
            match item {
                ExportProgressItem::Size(size) => {
                    if total_size == 0 {
                        total_size = size;
                    }
                    tracing::info!("Export size for {}: {} bytes", name, size);
                }
                ExportProgressItem::CopyProgress(offset) => {
                    tracing::debug!("Export progress for {}: {} bytes", name, offset);
                }
                ExportProgressItem::Done => {
                    tracing::info!("Successfully exported '{}' to {}", name, export_path.display());
                    break;
                }
                ExportProgressItem::Error(cause) => {
                    tracing::error!("Export error for {}: {}", name, cause);
                    bail_any!("error exporting {}: {}", name, cause);
                }
            }
        }
    }

    tracing::info!("Download and export complete");
    Ok(())
}

fn get_export_path(root: &Path, name: &str) -> Result<PathBuf> {
    let parts = name.split('/');
    let mut path = root.to_path_buf();
    for part in parts {
        if part.contains('/') || part.contains('\\') || part == ".." || part == "." {
            bail_any!("invalid path component");
        }
        path.push(part);
    }
    
    // Append " - iroh" to the filename before the extension
    if let Some(file_name) = path.file_name() {
        let file_name = file_name.to_string_lossy();
        let new_name = if let Some(dot_pos) = file_name.rfind('.') {
            let (name, ext) = file_name.split_at(dot_pos);
            format!("{} - iroh{}", name, ext)
        } else {
            format!("{} - iroh", file_name)
        };
        path.set_file_name(new_name);
    }
    
    Ok(path)
}

async fn send_file(
    path: PathBuf,
    endpoint: Endpoint,
    blobs: BlobsProtocol,
    sender: GossipSender,
    secret_key: &SecretKey,
) -> Result<()> {
    use iroh_blobs::api::blobs::{AddPathOptions, AddProgressItem, ImportMode};
    
    tracing::info!("Starting file send for path: {}", path.display());
    
    let file_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    
    tracing::info!("File/directory name: {}", file_name);
    
    // Canonicalize the path
    let path = path.canonicalize().map_err(|e| anyhow::anyhow!("failed to canonicalize path: {}", e))?;
    tracing::info!("Canonicalized path: {}", path.display());
    
    let root = path.parent().ok_or_else(|| anyhow::anyhow!("failed to get parent"))?;
    
    // Get all files
    let files = WalkDir::new(&path).into_iter();
    let data_sources: Vec<(String, PathBuf)> = files
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if !entry.file_type().is_file() {
                return None;
            }
            let file_path = entry.into_path();
            let relative = file_path.strip_prefix(root).ok()?;
            
            // Convert path to string
            let parts: Vec<&str> = relative
                .components()
                .filter_map(|c| match c {
                    Component::Normal(x) => x.to_str(),
                    _ => None,
                })
                .collect();
            let name = parts.join("/");
            
            Some((name, file_path))
        })
        .collect();
    
    tracing::info!("Found {} files to import", data_sources.len());
    
    // Import all files and collect their hashes
    let mut collection_items = Vec::new();
    
    for (name, file_path) in data_sources {
        tracing::info!("Importing file: {} from {}", name, file_path.display());
        
        let import = blobs.store().add_path_with_opts(AddPathOptions {
            path: file_path.clone(),
            mode: ImportMode::TryReference,
            format: BlobFormat::Raw,
        });
        
        let mut stream = import.stream().await;
        let temp_tag = loop {
            let item = stream.next().await.ok_or_else(|| anyhow::anyhow!("import stream ended without a tag"))?;
            match item {
                AddProgressItem::Size(size) => {
                    tracing::info!("Import size for {}: {} bytes", name, size);
                }
                AddProgressItem::CopyProgress(offset) => {
                    tracing::debug!("Import progress for {}: {} bytes", name, offset);
                }
                AddProgressItem::Done(tt) => {
                    tracing::info!("Import complete for {}, hash: {}", name, tt.hash());
                    break tt;
                }
                AddProgressItem::Error(cause) => {
                    tracing::error!("Import error for {}: {}", name, cause);
                    bail_any!("error importing: {}", cause);
                }
                _ => {}
            }
        };
        
        collection_items.push((name, temp_tag));
    }
    
    tracing::info!("All files imported, creating collection");
    
    // Create a collection from the imported files
    let collection: Collection = collection_items
        .iter()
        .map(|(name, tag)| (name.clone(), tag.hash()))
        .collect();
    
    tracing::info!("Collection created with {} items", collection.len());
    
    // Store the collection and get its hash
    let collection_tag = collection.clone().store(blobs.store()).await?;
    let collection_hash = collection_tag.hash();
    
    tracing::info!("Collection stored with hash: {}", collection_hash);
    
    // Create a ticket with the collection hash using HashSeq format
    let ticket = BlobTicket::new(
        endpoint.addr(),
        collection_hash,
        BlobFormat::HashSeq,
    );
    
    tracing::info!("Created ticket: {}", ticket);
    
    let message = Message::FileShare {
        name: file_name.clone(),
        ticket: ticket.to_string(),
    };
    let encoded = SignedMessage::sign_and_encode(secret_key, &message)?;
    sender.broadcast(encoded).await?;
    
    tracing::info!("File share message broadcast for: {}", file_name);
    
    Ok(())
}

async fn subscribe_loop(mut receiver: GossipReceiver, ui_tx: mpsc::Sender<UIEvent>) {
    while let Ok(Some(event)) = receiver.try_next().await {
        if let Event::Received(msg) = event {
            if let Ok((from, message)) = SignedMessage::verify_and_decode(&msg.content) {
                let event = match message {
                    Message::AboutMe { name } => UIEvent::NameUpdate {
                        id: from.fmt_short().to_string(),
                        name,
                    },
                    Message::Message { text } => UIEvent::NewMessage {
                        from: from.fmt_short().to_string(),
                        text,
                    },
                    Message::FileShare { name, ticket } => UIEvent::FileShared { name, ticket, download_path: None },
                };
                let _ = ui_tx.send(event).await;
            }
        }
    }
}
