# Contributing to SYNTH Terminal

Thank you for your interest in contributing to SYNTH Terminal! This document provides guidelines and information for contributors.

## Code of Conduct

Please be respectful and constructive in all interactions. We're building something together.

## Getting Started

### Prerequisites

- **Rust** (latest stable, edition 2024)
- **Node.js** (v22+)
- **pnpm** (v9+)
- **Platform-specific requirements**:
  - **macOS**: Xcode Command Line Tools
  - **Linux**: `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`
  - **Windows**: Visual Studio Build Tools with C++ workload

### Development Setup

1. **Clone the repository**
   ```bash
   git clone https://github.com/dunnock/synth-terminal.git
   cd synth-terminal
   ```

2. **Install dependencies**
   ```bash
   pnpm install
   ```

3. **Run in development mode**
   ```bash
   pnpm tauri:dev
   ```

4. **Build for production**
   ```bash
   pnpm tauri:build
   ```

## Development Workflow

### Branch Naming

- `feature/description` - New features
- `fix/description` - Bug fixes
- `docs/description` - Documentation changes
- `refactor/description` - Code refactoring

### Commit Messages

Use clear, descriptive commit messages:

```
<type>: <short description>

<optional longer description>
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

Example:
```
feat: add keyboard shortcut for new tab

Implements Cmd+T / Ctrl+T to open a new terminal tab.
The shortcut is configurable in the settings.
```

### Pull Request Process

1. **Create a feature branch** from `main`
2. **Make your changes** with clear commits
3. **Run checks locally**:
   ```bash
   # TypeScript
   pnpm exec tsc --noEmit

   # Rust linting
   cd src-tauri && cargo clippy -- -D warnings

   # Rust tests
   cargo test
   ```
4. **Push and create a PR** with a clear description
5. **Address review feedback** promptly

## Project Structure

```
synth-terminal/
├── src/                 # Frontend (TypeScript/Vite)
│   ├── main.ts         # Entry point
│   ├── terminal.ts     # xterm.js integration
│   └── styles/         # CSS styles
├── src-tauri/          # Backend (Rust/Tauri)
│   ├── src/
│   │   ├── lib.rs     # Tauri plugin setup
│   │   ├── main.rs    # Entry point
│   │   ├── pty/       # PTY management
│   │   └── terminal/  # Terminal state
│   └── Cargo.toml
└── package.json
```

## Architecture Notes

### PTY Communication

Terminal I/O uses binary MessagePack over Tauri IPC for performance. See `src-tauri/src/pty/` for the implementation.

### Platform-Specific Code

macOS-specific features (like liquid glass transparency) are conditionally compiled:
```rust
#[cfg(target_os = "macos")]
```

### Testing

- **Rust unit tests**: `cargo test` in `src-tauri/`
- **Integration tests**: Coming soon via Tauri MCP

## Issue Guidelines

### Bug Reports

Use the bug report template and include:
- Steps to reproduce
- Expected vs actual behavior
- Platform and version info
- Relevant logs

### Feature Requests

Use the feature request template and describe:
- The problem you're solving
- Your proposed solution
- Alternatives you've considered

### RFCs

For significant changes, create an RFC issue to discuss the design before implementation.

## License

By contributing, you agree that your contributions will be licensed under the GPL-3.0 license.

## Questions?

- Open a [Discussion](https://github.com/dunnock/synth-terminal/discussions)
- Check existing issues and PRs

Thank you for contributing!
