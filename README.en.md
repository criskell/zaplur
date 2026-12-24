# Zaplur

[Português](README.md) | English

Chrome extension that covers names, photos and messages on WhatsApp Web.

When turned on, what was already in the chat is covered. New messages show up.

| Off | On |
|---|---|
| ![Visible chat](docs/off.png) | ![Covered chat](docs/on.png) |

Screenshots come from a demo page. The interface is in Portuguese.

## Install

1. Open `chrome://extensions` and turn on Developer mode.
2. Click "Load unpacked" and choose the `extension` folder.
3. Reload WhatsApp Web.

## Use

Control it from the Chrome toolbar icon or with shortcuts:

| Shortcut | Action |
|---|---|
| Alt+Z | turn on and off |
| Alt+B | cover and show the chat list |
| Alt+M | cover the whole chat |

The eye button reveals one message at a time.

<img src="docs/popup.png" alt="Toolbar controls" width="270">

## Limits

- Protects screenshots and screen sharing. The text stays in the page.
- Does not cover notifications or full-screen media.
- May stop working if WhatsApp changes the page.

## Develop

```sh
cargo test
node build.mjs
```

Requires Node and Rust with the `wasm32-unknown-unknown` target.
