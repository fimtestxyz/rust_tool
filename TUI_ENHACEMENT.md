✦ I have designed a plan to transform your basic TUI dashboard into a visually impressive and colorful interface.

  Proposed UI Features:
   1. Cyberpunk Palette: Using high-contrast colors like Magenta, Cyan, and Lime for a modern feel.
   2. Semantic Icons: Integrating Nerd Font icons:
       *   for CPU metrics
       *   for Memory usage
       * 󰋊  for Storage
       * 󱄔  for the Application Header
   3. Advanced Widgets:
       * Gauges for real-time CPU and Memory tracking.
       * Tables for the process list (replacing the simple list) with color-coded rows for high-resource usage.
   4. Polished Layout: A dedicated header and footer status bar showing shortcut keys.

  Here is the detailed plan:

  Plan: Enhance Ratatui UI with Impressive Design and Semantic Icons

  The goal is to transform the basic devkit-tui dashboard into a visually striking, colorful, and information-rich
  interface using Ratatui and Nerd Font icons.

  Objective
   - Implement a modern, colorful TUI dashboard.
   - Use semantic icons (Nerd Fonts) to represent system metrics.
   - Improve data visualization with gauges and tables.

  Key Files & Context
   - devkit-rs/crates/tui/src/lib.rs: The main TUI logic and UI rendering.
   - devkit-rs/Cargo.toml: Dependencies (Ratatui 0.26, Crossterm 0.27).

  Proposed Changes

  1. Styling & Color Palette
   - Define a cohesive color theme (e.g., Cyberpunk: Magenta, Cyan, Lime).
   - Use Style and Stylize traits for rich text and widget borders.

  2. Header & Footer
   - Create a prominent Header with a stylized application name and icon (󱄔  DEVKIT-RS).
   - Add a Footer status bar showing keybindings (e.g., [Q] Quit, [R] Refresh).

  3. System Metrics (Left Panel)
   - Replace plain text with Gauges for CPU and Memory usage.
   - Add semantic icons:
       -   for CPU
       -   for Memory
       - 󰋊  for Storage

  4. Process List (Right Panel)
   - Upgrade List to a Table for better readability.
   - Columns: PID, Name, CPU%, Mem%.
   - Add color highlighting for high-resource processes.

  5. Code Structure Improvements
   - Refactor the ui function into smaller components (e.g., render_header, render_metrics, render_processes).
   - Use ratatui::text::Line and Span for multi-colored text segments.

  Verification & Testing
   - Run cargo run -- dashboard to verify the visual changes.
   - Ensure icons render correctly (requires Nerd Font compatible terminal).
   - Verify responsiveness of the layout when resizing the terminal.
