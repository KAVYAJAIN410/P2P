# iroh-connect

A TUI application for peer-to-peer connections and chat using Iroh.

## Features

- **Provider Mode**: Create a connection and generate a ticket for others to join
- **Joiner Mode**: Join an existing connection using a ticket
- **Real-time Chat**: Send and receive messages after connection is established
- **File Sharing**: Share files and directories with other peers in the chat.
- **Real-time TUI**: Interactive terminal interface with live updates
- **Network Events**: Monitor connection status and network activities

## Usage

### Run as Provider

```bash
cargo run -- open
```

This will:
1. Create an Iroh node
2. Generate a connection ticket for a chat topic
3. Display the ticket in the TUI for sharing
4. Wait for connections
5. Press Enter to start chatting once connected

### Join as Client

```bash
cargo run -- join --ticket "YOUR_TICKET_HERE"
```

or use the short flag:

```bash
cargo run -- join -t "YOUR_TICKET_HERE"
```

This will:
1. Connect to the provider using the ticket
2. Show connection status
3. Press Enter to start chatting once connected

### Send a file

To send a file, you can start the application with the `send` command:

```bash
cargo run -- open --send-file <PATH_TO_FILE>
```

This will share the file with anyone who joins the chat.

Alternatively, you can use the `/send <PATH_TO_FILE>` command in the chat input box.

## Controls

### Connection Screen
- `q` - Quit the application
- `Enter` - Start chatting (after connection is established)

### Chat Screen
- `ESC` - Return to connection info
- `Ctrl+C` - Quit the application
- `Enter` - Send message
- `Backspace` - Delete character
- `/send <PATH>` - Share a file or directory.
- `/get <FILE_INDEX>` - Download a shared file.

## Building

```bash
cargo build --release
```

## Dependencies

- `iroh` - Peer-to-peer networking
- `ratatui` - Terminal UI framework
- `tokio` - Async runtime
- `clap` - Command-line argument parsing