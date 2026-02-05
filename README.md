# Leaf Chat

![Build Status](https://img.shields.io/badge/build-passing-brightgreen)
![Tauri](https://img.shields.io/badge/Tauri-v2-blue)
![Rust](https://img.shields.io/badge/Rust-Edition%202021-orange)
![License](https://img.shields.io/badge/license-MIT-green)

**Leaf Chat** is a lightweight, privacy-focused WhatsApp Web client built with **Rust** and **Tauri**. It provides a native desktop experience for WhatsApp Web, leveraging the performance and security of Rust with a minimal resource footprint.

## Features

- **Native Experience**: Runs as a standalone desktop application.
- **Lightweight**: Built with Tauri, ensuring a tiny binary size and low memory usage compared to Electron-based alternatives.
- **Privacy Focused**: Minimal telemetry and designed with privacy in mind.
- **System Tray Support**: Minimize to tray for background operation (if enabled).

## Tech Stack

- **Core**: [Rust](https://www.rust-lang.org/)
- **Framework**: [Tauri v2](https://tauri.app/)
- **Frontend**: TypeScript, Vite

## Prerequisites

Before building Leaf Chat, ensure you have the following installed:

- **Rust**: Install via [rustup](https://rustup.rs/).
- **Node.js & npm/pnpm/yarn**: Required for the frontend build.
- **System Dependencies**: ensure you have the necessary build tools for Tauri (usually `build-essential`, `libwebkit2gtk-4.0-dev`, etc. on Linux).

## Installation

### Clone the Repository

```bash
git clone https://github.com/hasan-psl/leaf-chat.git
cd leaflet-chat
```

### Install Dependencies

```bash
npm install
# or
pnpm install
# or
yarn install
```

## Development

To start the application in development mode with hot-reloading:

```bash
npm run tauri dev
```

## Build

To build the optimized release binary/bundle:

```bash
npm run tauri build
```

The output binary will be located in `src-tauri/target/release/bundle/`.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License.
