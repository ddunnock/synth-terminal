/**
 * Keyboard input handler
 *
 * Translates keyboard events to terminal escape sequences
 */

type InputCallback = (data: string) => Promise<void>;

// Track bracketed paste mode state (updated from terminal stream)
let bracketedPasteMode = false;

/**
 * Set bracketed paste mode state (called from main.ts when receiving terminal updates)
 */
export function setBracketedPasteMode(enabled: boolean) {
  bracketedPasteMode = enabled;
}

export function setupKeyboardHandler(onInput: InputCallback) {
  // Focus handler - terminal should always capture keyboard
  document.addEventListener('click', () => {
    document.body.focus();
  });
  
  // Make body focusable
  document.body.tabIndex = 0;
  document.body.focus();
  
  document.addEventListener('keydown', async (event) => {
    // Prevent default for most keys (except system shortcuts)
    if (!event.metaKey || event.key === 'v') {
      event.preventDefault();
    }
    
    const data = translateKeyEvent(event);
    if (data) {
      await onInput(data);
    }
  });
  
  // Handle paste with bracketed paste mode support
  document.addEventListener('paste', async (event) => {
    event.preventDefault();

    const text = event.clipboardData?.getData('text');
    if (!text) return;

    if (bracketedPasteMode) {
      // Wrap paste in bracketed paste sequences
      // ESC[200~ = start of paste, ESC[201~ = end of paste
      const wrapped = '\x1b[200~' + text + '\x1b[201~';
      await onInput(wrapped);
    } else {
      await onInput(text);
    }
  });
}

function translateKeyEvent(event: KeyboardEvent): string | null {
  const { key, ctrlKey, altKey, shiftKey, metaKey } = event;
  
  // Meta key combinations (Cmd on macOS) - let system handle most
  if (metaKey) {
    // Allow Cmd+V for paste (handled separately)
    if (key === 'v') return null;
    // Allow Cmd+C for copy
    if (key === 'c') return null;
    // Allow other Cmd shortcuts to pass through
    return null;
  }
  
  // Control key combinations
  if (ctrlKey) {
    // Ctrl+A through Ctrl+Z
    if (key.length === 1 && key >= 'a' && key <= 'z') {
      return String.fromCharCode(key.charCodeAt(0) - 96);
    }
    if (key.length === 1 && key >= 'A' && key <= 'Z') {
      return String.fromCharCode(key.charCodeAt(0) - 64);
    }
    
    // Special control characters
    switch (key) {
      case '[': return '\x1b'; // Escape
      case '\\': return '\x1c';
      case ']': return '\x1d';
      case '^': return '\x1e';
      case '_': return '\x1f';
      case '?': return '\x7f'; // Delete
      case ' ': return '\x00'; // Null
    }
  }
  
  // Alt key combinations (Option on macOS)
  if (altKey && !ctrlKey) {
    if (key.length === 1) {
      return '\x1b' + key; // ESC + key
    }
  }
  
  // Function keys
  switch (key) {
    case 'F1': return '\x1bOP';
    case 'F2': return '\x1bOQ';
    case 'F3': return '\x1bOR';
    case 'F4': return '\x1bOS';
    case 'F5': return '\x1b[15~';
    case 'F6': return '\x1b[17~';
    case 'F7': return '\x1b[18~';
    case 'F8': return '\x1b[19~';
    case 'F9': return '\x1b[20~';
    case 'F10': return '\x1b[21~';
    case 'F11': return '\x1b[23~';
    case 'F12': return '\x1b[24~';
  }
  
  // Arrow keys
  const arrowPrefix = '\x1b[';
  switch (key) {
    case 'ArrowUp':
      if (ctrlKey) return '\x1b[1;5A';
      if (shiftKey) return '\x1b[1;2A';
      return arrowPrefix + 'A';
    case 'ArrowDown':
      if (ctrlKey) return '\x1b[1;5B';
      if (shiftKey) return '\x1b[1;2B';
      return arrowPrefix + 'B';
    case 'ArrowRight':
      if (ctrlKey) return '\x1b[1;5C';
      if (shiftKey) return '\x1b[1;2C';
      return arrowPrefix + 'C';
    case 'ArrowLeft':
      if (ctrlKey) return '\x1b[1;5D';
      if (shiftKey) return '\x1b[1;2D';
      return arrowPrefix + 'D';
  }
  
  // Navigation keys
  switch (key) {
    case 'Home':
      if (ctrlKey) return '\x1b[1;5H';
      return '\x1b[H';
    case 'End':
      if (ctrlKey) return '\x1b[1;5F';
      return '\x1b[F';
    case 'PageUp': return '\x1b[5~';
    case 'PageDown': return '\x1b[6~';
    case 'Insert': return '\x1b[2~';
    case 'Delete': return '\x1b[3~';
  }
  
  // Special keys
  switch (key) {
    case 'Enter': return '\r';
    case 'Tab': return '\t';
    case 'Backspace': return '\x7f';
    case 'Escape': return '\x1b';
  }
  
  // Regular printable characters
  if (key.length === 1) {
    return key;
  }
  
  return null;
}
