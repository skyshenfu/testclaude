# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a small personal project containing:

- **resume.html** — A single-page static resume website (Chinese language). Fully self-contained HTML with inline CSS/JS, no build step or dependencies. Uses Google Fonts (Noto Sans SC, Noto Serif SC, Playfair Display).
- **SPEC.md** — Design specification for the resume website (colors, layout, components, animations, breakpoints).
- **ssh_tunnel.sh / ssh_tunnel.rs** — Interactive CLI tools for SSH local port forwarding. Bash and Rust implementations with identical functionality.

## Development

### Resume Website

- Open `resume.html` directly in a browser — no server or build required.
- Design spec is in `SPEC.md`; primary color is `#2D8B57` (forest green).
- Responsive breakpoints: desktop ≥1024px, tablet 768–1023px, mobile <768px.

### SSH Tunnel Scripts

```bash
# Bash version
./ssh_tunnel.sh

# Rust version
rustc ssh_tunnel.rs -o ssh_tunnel && ./ssh_tunnel
```

Both scripts are interactive (prompt for SSH host, ports, and destination).
