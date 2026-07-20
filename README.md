# iocraft — OSC 8 hyperlinks stripped (and visible text corrupted)

There is no way to render an [OSC 8 hyperlink](https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda)
through iocraft: an OSC 8 escape passed as `Text` content is stripped, and the
surrounding visible text is corrupted in the process.

## Reproduction

```bash
cargo run
```

## Expected

The rendered output contains the OSC 8 hyperlink escape (so the terminal makes
`click-here` a clickable link), or at minimum the visible text `click-here` is
preserved intact.

## Actual

```
rendered ANSI bytes: "\u{1b}[0mclick-her\u{1b}[Ke\u{1b}[0m\r\n"

OSC8 escape present in output: false   (expected: true)
visible link text intact:      false   (expected: true)

=> BUG: OSC8 hyperlink stripped AND visible text corrupted
```

The OSC 8 sequence is gone, and the visible text is mangled (`click-her` … `e`).

## Why

- `CanvasCell` / `CanvasTextStyle` carry no hyperlink/link field.
- `Text` / `MixedText` run `strip_ansi` on their content, so any escape in the
  content is removed.
- `write_row_impl` emits a fixed SGR vocabulary (fg/bold/dim/underline/italic/
  reverse/bg) with no OSC path, so even a custom low-level `Component` calling
  `CanvasSubviewMut::set_text` cannot attach a link.

## Use case

Rendering terminal-style content with clickable links — e.g. embedding a live
terminal (a pty driven through a VT emulator) inside an iocraft app, where the
emulated cells may carry OSC 8 links.

## Possible fix

Add an optional `hyperlink: Option<Arc<str>>` to `CanvasCell` / `CanvasTextStyle`
and emit the OSC 8 open/close around runs sharing a link in `write_row_impl`.

## Versions

- iocraft: 0.8.4
- Runtime: rustc (stable)
- OS: Linux

## Related issue

https://github.com/ccbrown/iocraft/issues/215
