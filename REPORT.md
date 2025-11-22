# Secure Peer-to-Peer Chat and File Sharing Application

## Complete Project Report

### Abstract

This project presents the development of a secure and decentralized peer-to-peer communication system that enables private real-time messaging and encrypted file sharing. While not entirely serverless, as it can optionally use untrusted relays for NAT traversal, it significantly reduces reliance on centralized infrastructures. Traditional communication platforms store and manage user data on corporate-controlled servers, which can lead to privacy breaches, data surveillance, and censorship. To overcome these limitations, this application adopts a decentralized architecture where users communicate directly with one another through encrypted peer-to-peer channels. The system is implemented using the Rust programming language for performance and memory safety, while the Iroh framework is used to manage secure peer discovery, distributed messaging, and encrypted file transfer. A terminal-based user interface is integrated to provide an efficient and lightweight user experience. The resulting system ensures a high degree of data sovereignty, censorship resistance, and strong confidentiality of shared information. This project demonstrates that highly decentralized and privacy-preserving communication platforms are both practical and effective.

### Introduction

Communication in the digital world is dominated by centralized platforms that store user messages and shared files on remote servers. This centralized model raises concerns regarding privacy, surveillance, censorship, and data misuse. To provide users with more secure digital communication, this project presents a decentralized peer-to-peer chat and file sharing application that operates with minimal reliance on central servers, ensuring a high degree of data ownership, privacy, and resilience.

### Problem Statement, Gap Identification & Objectives

#### Problem Statement

Most traditional messaging and file-sharing services rely on centrally controlled servers. This centralization exposes users to privacy risks such as unauthorized monitoring, data leaks, censorship, server outages, and lack of control over personal information.

#### Gap Identification

Although some modern applications provide encryption, many still depend on servers for routing or identity management. There is a lack of truly decentralized, accessible, and privacy-first communication platforms that minimize server dependency.

#### Objectives

*   Develop a decentralized peer-to-peer communication system with optional, untrusted relays.
*   Implement real-time chat messaging over encrypted channels.
*   Enable secure direct file and directory sharing between peers using encryption.
*   Promote data sovereignty, privacy, censorship resistance, and reliability.
*   Provide a lightweight terminal-based UI for accessibility and efficiency.

### Design Methodology, Innovation & Creativity

#### Design Methodology

*   The application is built using the **Rust programming language** to ensure performance and memory safety.
*   The **Iroh framework** is used to establish peer-to-peer connections and manage data transfer. It can use optional, untrusted relay servers for NAT traversal, but these relays cannot decrypt the data they forward.
*   A **gossip-based communication protocol** enables message broadcasting within a shared topic.
*   **Cryptographic key pairs** ensure message authenticity and prevent identity spoofing.
*   File and directory sharing is implemented using **Iroh Blobs and Collections**, with a `BlobTicket` used to securely encode the information needed for direct retrieval.

#### Innovation & Creativity

*   The application is genuinely decentralized in its data handling, with optional untrusted relays for connectivity.
*   All communication occurs over encrypted transport channels, ensuring only intended peers can read data.
*   A terminal user interface (TUI) provides efficiency and low system resource usage.
*   The system inherently resists censorship and single points of failure for data storage.

### Implementation

| Component               | Technology Used             | Purpose                                                 |
| ----------------------- | --------------------------- | ------------------------------------------------------- |
| Programming Language    | Rust                        | Secure, memory-safe, high-performance implementation    |
| P2P Framework           | Iroh                        | Peer discovery, encrypted channels, data blobs          |
| Messaging Protocol      | Gossip Model                | Real-time distributed message flow between peers        |
| File Transfer Mechanism | Blob Tickets & Collections  | Secure encrypted file/directory retrieval & distribution|
| User Interface          | Ratatui + Crossterm         | Terminal-based interactive user interface               |

#### Execution Flow

1.  A user starts the application, either opening a new chat topic or joining an existing one with a ticket. A username can be set.
2.  The system generates cryptographic identity keys.
3.  For a new topic, a shareable ticket is generated. Users join the same communication topic.
4.  Messages are broadcast, signed, and verified cryptographically by peers.
5.  Files or directories are shared through encrypted Blob Tickets and downloaded directly from peers.
6.  The UI displays chat messages, status updates, and file transfer progress in real time.

### Key Features

*   **Transport Encryption**: Ensures private and secure messaging over encrypted channels.
*   **Decentralized Data**: Data is exchanged directly between peers and never stored on a central server.
*   **Direct File Sharing**: Files and directories are transmitted securely through peer connections.
*   **Identity Verification**: Digital signatures prevent message tampering and impersonation.
*   **Censorship Resistant**: The decentralized nature makes it difficult for any single authority to block or monitor communication.
*   **Lightweight & Efficient**: Operable on simple terminal environments.

### Findings & Conclusion

#### Findings

*   True serverless communication is challenging due to network address translation (NAT), but a model with untrusted relays provides a practical balance of connectivity and privacy.
*   Encryption and digital key signatures effectively protect against data interception and identity spoofing.
*   The decentralized model ensures privacy, autonomy, and resilience against outages and censorship.
*   File transfers using Iroh Blobs and Collections provide a secure and efficient method for sharing both single files and entire directories.

#### Performance and Limitations

The system is designed for high performance, with no artificial bottlenecks. While the underlying `iroh` framework does not provide official static benchmarks, its goal is to maximize throughput based on the environment. Practical limitations are imposed by the underlying hardware and network conditions of the peers.

*   **Transfer Speeds**: Data transfer rates are bound by the slowest peer's network bandwidth, latency between peers, and CPU capacity for handling encryption/decryption. `iroh-blobs` is capable of saturating network links in optimal conditions.
*   **Scalability**: While the gossip protocol is generally efficient, a very large number of peers in a single topic can lead to increased background network traffic and potential message delivery latency.
*   **Resource Usage**: The application is lightweight, but handling very large files or collections will consume significant disk space and memory during the import and export processes.

#### Conclusion

The developed application successfully demonstrates a secure, private, censorship-resistant, and decentralized communication system. By leveraging Rust and Iroh, the system allows real-time encrypted chatting and file sharing without reliance on trusted central servers. This empowers users with greater control over their data, making the application a practical and privacy-focused alternative to conventional messaging platforms.
