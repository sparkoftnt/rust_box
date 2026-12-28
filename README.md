# rust_box

A fan-made recreation of WorldBox (PC 0.51.2) in Rust. It is a 2D pixel sandbox god game. One window runs the whole game.

## Features

- World generation: 8 sizes (Tiny 128 to Iceberg 576), 16 templates, 17 sliders.
- Powers and tools: 199 powers, 50 laws, ages, plots, magical rites and events.
- Living worlds: cities, kingdoms, armies, wars, rebellions, diplomacy, families, subspecies and evolved animal peoples.
- Boats, trade, fishing, settling and transport by water.
- Trees and biomes: many tree species, growth laws, fire, drought and frost.
- 12 map layers, drifting clouds, minimap and 6 save slots.
- Procedural pixel art, custom pixel font and sound. No external assets.

## Build and run

You need Linux with X11 and a Rust toolchain.

```
cargo build --release
./target/release/rust_box
```

The game uses only two crates: `winit` for the window and `softbuffer` for drawing.

To run the tests:

```
cargo test --release
```

## Controls

| Input | Action |
| --- | --- |
| Left mouse | Use the selected power or pick a creature |
| Right mouse | Clear the tool, selection or close a panel |
| Mouse wheel, `+` / `-` | Zoom |
| Middle mouse drag, arrows, WASD | Pan the map |
| `F` | Fit the world or follow the pinned creature |
| `[` / `]` | Brush size |
| `Space` | Pause |
| `1` / `2` / `3`, `4` | Game speed (press `1` again for half speed), slow motion |
| `W` | Open or close the world panel: laws, ages, layers, plots, options |
| `F5` / `F9` | Save or load the current slot |
| `F6` / `F7` | Previous or next save slot |
| `R` | New world |
| `M` | Sound on or off |
| `F1` | Help and controls |
| `H` / `F10` | Hide or show the UI |
| `F11` | Fullscreen |
| `Del` / `Backspace` | Clear the selection |
| `Esc` | Close the panel |

## Notes

- This is a fan project. It is not connected to the original WorldBox or its developer.
- The window needs an X11 display. Set `DISPLAY` if it is not set.
- Saves go to `$XDG_DATA_HOME/rust_box/` (default `~/.local/share/rust_box/`).

## License

This project is licensed under the GNU General Public License v3.0 (GPL-3.0-only). See the [LICENSE](LICENSE) file for the full text.

---

Made with [Freebuff](https://freebuff.com/?ref=ref-41654063-deb0-49eb-854f-0584bd604c86&via=rewards_link).
