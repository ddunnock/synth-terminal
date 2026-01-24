//! PTY (Pseudo-Terminal) Manager
//!
//! Handles spawning shell processes and managing I/O

use portable_pty::{native_pty_system, CommandBuilder, PtyPair, PtySize};
use std::io::{Read, Write};
use std::sync::Arc;
use parking_lot::Mutex;
use crossbeam_channel::{bounded, Receiver, Sender};
use std::thread;

/// Manages a single PTY instance
pub struct PtyManager {
    pair: PtyPair,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    output_rx: Receiver<Vec<u8>>,
    _reader_thread: thread::JoinHandle<()>,
}

impl PtyManager {
    /// Get a clone of the output receiver for streaming
    pub fn output_receiver(&self) -> Receiver<Vec<u8>> {
        self.output_rx.clone()
    }
}

impl PtyManager {
    /// Create a new PTY with the default shell
    pub fn new(cols: u16, rows: u16) -> Result<Self, PtyError> {
        let pty_system = native_pty_system();
        
        let pair = pty_system.openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        }).map_err(|e| PtyError::OpenFailed(e.to_string()))?;
        
        // Get the default shell
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
        
        let mut cmd = CommandBuilder::new(&shell);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("LANG", "en_US.UTF-8");
        
        // Spawn the shell
        let _child = pair.slave.spawn_command(cmd)
            .map_err(|e| PtyError::SpawnFailed(e.to_string()))?;
        
        // Get reader and writer
        let reader = pair.master.try_clone_reader()
            .map_err(|e| PtyError::CloneFailed(e.to_string()))?;
        let writer = pair.master.take_writer()
            .map_err(|e| PtyError::CloneFailed(e.to_string()))?;
        
        // Channel for output (bounded for backpressure)
        let (output_tx, output_rx) = bounded::<Vec<u8>>(1000);
        
        // Spawn reader thread
        let reader_thread = thread::spawn(move || {
            Self::read_loop(reader, output_tx);
        });
        
        Ok(Self {
            pair,
            writer: Arc::new(Mutex::new(writer)),
            output_rx,
            _reader_thread: reader_thread,
        })
    }
    
    /// Background thread that reads from PTY
    fn read_loop(mut reader: Box<dyn Read + Send>, tx: Sender<Vec<u8>>) {
        let mut buf = [0u8; 8192];
        
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break, // EOF
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break; // Channel closed
                    }
                }
                Err(e) => {
                    tracing::error!("PTY read error: {}", e);
                    break;
                }
            }
        }
    }
    
    /// Write data to the PTY (keyboard input)
    pub fn write(&self, data: &[u8]) -> Result<(), PtyError> {
        let mut writer = self.writer.lock();
        writer.write_all(data)
            .map_err(|e| PtyError::WriteFailed(e.to_string()))?;
        writer.flush()
            .map_err(|e| PtyError::WriteFailed(e.to_string()))?;
        Ok(())
    }
    
    /// Try to receive output (non-blocking)
    pub fn try_recv(&self) -> Option<Vec<u8>> {
        self.output_rx.try_recv().ok()
    }
    
    /// Receive all available output
    pub fn recv_all(&self) -> Vec<u8> {
        let mut all_output = Vec::new();
        while let Ok(data) = self.output_rx.try_recv() {
            all_output.extend(data);
        }
        all_output
    }
    
    /// Resize the PTY
    pub fn resize(&self, cols: u16, rows: u16) -> Result<(), PtyError> {
        self.pair.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        }).map_err(|e| PtyError::ResizeFailed(e.to_string()))
    }
}

/// PTY-related errors
#[derive(Debug, thiserror::Error)]
pub enum PtyError {
    #[error("Failed to open PTY: {0}")]
    OpenFailed(String),
    
    #[error("Failed to spawn shell: {0}")]
    SpawnFailed(String),
    
    #[error("Failed to clone PTY handle: {0}")]
    CloneFailed(String),
    
    #[error("Failed to write to PTY: {0}")]
    WriteFailed(String),
    
    #[error("Failed to resize PTY: {0}")]
    ResizeFailed(String),
}
