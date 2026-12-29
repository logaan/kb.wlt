# Changelog

## [Unreleased]

### Added

- The Toucan left half opens the Braille menu from QWERTY when Space and Q are held together.

- Compare OLED, MIP, and TFT screens in a single PNG with `./scripts/proof-sheet`. CI and GitHub releases include the sheet.

- Toucan and Paintbrush save Bluetooth host names at pairing and show the address when no name is available. Long labels wrap and the list follows the selected host. Key 7 browses the Paintbrush host picker.

- Paintbrush Braille menus show the available navigation actions beside diagrams of the keys to tap.

- Paintbrush halves have portrait OLEDs and a local selector for Solo, Duo and Prospector Trio. Solo and Duo can type over USB or one of five Bluetooth host slots.

- The Toucan Braille menu selects Prospector, one of five saved Bluetooth hosts, or direct USB through the left half. Both displays show the selected target and its connection state.
- Added a browser emulator for Toucan typing, Braille menus, both displays, and simulated connections.
- The Toucan home screens show link state and both halves’ battery levels.
- The Braille Debug menu can request USB UF2 bootloader entry for selected, reachable XIAO boards.
- A touch-wired Prospector supports menu gestures and can enter its local UF2 bootloader without a connected keyboard.
- Added `scripts/clean` to remove local build outputs and stale firmware artifacts.

### Changed

- QWERTY Space on the Toucan left half is sent on release, or after 200 ms when held, so the Space and Q menu chord types nothing.

- Braille Help starts with Back (Space+B) and Enter (Space+E) on all displays.

- Firmware builds check nested stack usage before creating UF2s. On macOS, flashing the Toucan left half checks for a USB keyboard restart when the bootloader port is identifiable.

- Both keyboards share Braille menus, navigation, and typing previews. Each display sizes its own pages. In Toucan Braille mode, tap the two middle keys of the right top row together to open the shortcut picker. Paintbrush halves can enter their local bootloader from the menu when hosting.

- The Toucan left home screen shows the menu chord in a single-line black footer beneath the connection and battery indicators.

- Paintbrush Solo keeps Space active for the entire press. Space with dot 7 types Enter.

- Paintbrush Solo places dots 1, 2, 3, 7 above dots 4, 5, 6 and Space on the right half and mirrors both rows on the left.

- Paintbrush home screens show the Braille and mode menu shortcuts as physical key diagrams. Tap and release the mode chord to open it.

- The flash picker shows each UF2 file’s local modification date and time.

- The flash helper offers fuzzy-searchable firmware and bootloader tables using fzf and waits for confirmation even when only one bootloader is mounted.
- Toucan and Paintbrush half images and build targets now use `left` and `right`, such as `toucan-left.uf2` and `paintbrush-right.uf2`.

- Paintbrush OLEDs use the Toucan Braille interface with a portrait layout for live chord previews and menus. Linked halves follow the active host’s display.

- The live Braille cell and its preview are centered together, with more space between the dots. Chords with no output leave the preview slot blank.
- The emulator follows Toucan’s column stagger and thumb angles and places the Prospector above both halves.
- Wavelet defines both kits’ display scenes and menu navigation. LVGL draws them on the Prospector and Toucan MIP.
- The Braille reference uses cell diagrams and a four-column letter grid. Menus use larger text and keep command reminders in Help.
- Install kits include UTF-8 Braille keymaps and board-specific connection instructions.
- Each Toucan half has all eight Braille dots and an inner Space thumb. Tap or hold either outer thumb to activate Braille. Removed the navigation layer.
- Toucan Prospector redraws changed dashboard regions rather than streaming a full screen for each chord, and shows the menu gesture as two braille cells.
- The UF2 flash helper prompts for a firmware image or bootloader volume when its path is omitted.
- The clean script removes obsolete Prospector and Braille reference screenshots from `dist/`.
- Renamed the Paintbrush receiver image from `prospector-pair.uf2` to `paintbrush-prospector.uf2` to match the Toucan naming.
- Exposed `build`, `test`, `flash`, `release`, and `clean` under `scripts/`. The build command regenerates Wasm before producing UF2s.
- Removed the Space underline legend from Braille Help.
- Build output uses component names for optimized Wasm fixtures and shows concise progress and a final file list. Use `--verbose` for detailed logs or `--quiet` for just the file list.

### Fixed

- Fixed a startup stack overflow while loading saved Bluetooth devices that could leave the Toucan left display showing static and prevent USB detection.

- Enabled the Bluetooth controller commands used when pairings change. Toucan Settings now includes the host picker, and radio notices leave menu choices visible.

- Toucan prioritizes keyboard discovery while waiting for a Bluetooth host. Switching Bluetooth slots reuses the HID service, and right-half key updates continue during bootloader status checks. The left display shows the menu chord and battery estimates use the XIAO Plus divider.

- Paintbrush half images fit the stock nice!nano v2 S140 v6 bootloader. Builds and releases enforce the size limit, and the flash helper checks the mounted board’s range before writing.

- Braille chords forget keys released for 50 ms or more, so you can correct an extra key while holding the intended chord.
- Toucan host changes release held keys and discard pending reports. Bluetooth input resumes with neutral reports after protocol or suspend changes.
- The Toucan emulator cancels pending input during route switches and uses portrait Reference paging when the Prospector is offline.
- The Toucan emulator aligns both displays to the device pixel grid for sharp text and Braille cells.
- Page navigation follows the active display layout in Reference, Help, and the binding list.
- Keep the Toucan receiver's component loader off the display poll stack and reserve display buffers in place so partial refresh does not exhaust startup RAM.

## [0.2.0] - 2026-11-20

### Added

- Toucan Prospector now switches between conventional and braille typing with left outer thumb + P, including the Space+qq menu, saved bindings and UEB Grade 1.

### Changed

- The Toucan Prospector shows named layers, typing guidance, live chord release previews and buffered braille cells instead of key counts and raw reports.
- Releases provide separate Toucan and Paintbrush install ZIPs with three matching images, a flash helper, instructions, generated ASCII keymaps and a plain-text braille reference.

### Fixed

- Firmware and UF2 builds now stay below the stock bootloader's reserved flash region; the flash helper waits for bootloader disconnect instead of reporting success on copy alone.

## [0.1.1] - 2026-11-14

### Changed

- Support only the two three-board Toucan and Paintbrush configurations: removed standalone USB/Bluetooth keyboard modes, single-keyboard receivers, OLED support, LED demos, composed firmware variants, diagnostic/reset images, the external resetter, and their build/release paths.
- Releases now enforce exactly six production UF2s and remove stale images from the release output directory.

## [0.1.0] - 2026-11-13

### Added

- Standalone Prospector LCD color-cycle diagnostic using software SPI, independent of Bluetooth, hardware SPI/DMA, and keyboard rendering.

- Optional two-component Toucan firmware without displays, with optimized Wavelet middleware, a Cortex-M heap probe, and a native RAM reserve check before UF2 generation.

- A separate atomic flash journal for keyboard preferences, asynchronous saves, and menu-safe Bluetooth link restart and pairing reset commands.

- Build-time component heap probes, a shared firmware target catalog, and hardware checklists for all ten milestones, including a two-component LED example.

- Prospector braille reference mode enumerates the active Wavelet module, renders six- and eight-dot cells with separate Space labels, and captures namespace, browsing, and lookup input without sending it to the host.

- The Prospector QuickBrailleFox menu provides reference and diagnostics screens, Bluetooth controls, a Computer 8 and UEB Grade 1 switch, and persistent chord and contraction editing.

- Toucan 2 Bluetooth firmware with a Wavelet keymap, held-key reports, momentary layers, Toucan display output, and a two-half Prospector USB receiver.
- Independent USB reset controller for a third XIAO, with two open-drain reset channels, serial commands, and a wiring diagram.
- ST7789 display rendering and Prospector display wiring support.
- Bluetooth links for a single Paintbrush through Prospector, two Paintbrush halves, and a two-half Prospector receiver, with persistent peer pairing and stale-chord cancellation.
- A dedicated firmware image that clears saved Bluetooth pairing records.
- A portrait display renderer and serial VCOM maintenance for Toucan display integration.
- Display status for conventional keyboard key counts and active layers alongside HID output.
- Automated host tests and nRF52840 firmware builds on pushes and pull requests to `master`.
- Manual versioned releases with changelog notes, tagged source, UF2 firmware, source/example bundles, and checksums.

### Changed

- Reorganized the repository into Toucan, Paintbrush, Rust host, Wasm clients, shared support, and platform areas; retired milestone folders in favor of normal build instructions and per-area READMEs.

- Normal Toucan builds and release artifacts now use the tested two-layer layout with the left outer thumb as the momentary layer key; braille bindings remain inactive.

- Toucan Prospector status now uses a clockwise-rotated 280×240 landscape dashboard with larger key/layer values and HID details instead of the inset portrait display.

- Prospector LCD transfers use SPI2 at 4 MHz instead of SPI3 at 16 MHz while retaining the same display pins and initialization.

- Milestone 10 uses the personal two-layer Toucan bindings, with a held left-thumb layer and inactive braille placeholders; braille runtime behavior is unchanged.

- The UF2 flashing script reports validation steps and verbose copy output before confirming completion.

- Redesigned the Toucan MIP status screen for 144×168 pixels with a full-width header, link indicator, larger key and layer values, and a separate HID report section.

- Split Paintbrush layouts now assign all eight braille dots to the top rows and braille Space to each inner bottom key.

### Fixed

- Inset the Toucan Prospector dashboard title to keep its letters clear of the LCD's rounded corners.

- Prospector LCD initialization now enables extended register writes and explicitly configures the panel interface and gamma settings before leaving sleep.

- Prospector LCD backlight now uses active-high control instead of turning off after initialization, fixing a dark screen while keyboard input still works.

- Prospector dongles declare 500 ppm Bluetooth sleep-clock accuracy to accommodate measured clock drift and avoid split-link handshake timeouts, including the display-free Toucan dongle.

- Corrected the upgraded Toucan 1 display from 160×68 geometry to its original 144×168 MIP panel, and documented verified Toucan and Prospector display specifications.

- Paintbrush supports one-shot Shift, Control, Alt, Command, and Globe chords. Armed modifiers apply to the next key and expire after one second.

- Prospector displays ⢀ and Space separately in the live braille status view.

- Toucan keeps a shared HID key pressed until all physical keys that map to it have been released.

- Toucan discards expired key snapshots after USB or Bluetooth report backpressure and requires neutral keys when a split link resumes.

- Toucan 2 retains its left display when Prospector handles the keymap and USB. The display receives split link, key, layer, HID, and fault status over Bluetooth.

- Split keyboard link loss discards pending contractions and HID reports even when the disconnected keyboard has released its keys.

- USB suspend, reset, and disconnect cancel pending keyboard report writes. The next USB session starts with a neutral report.

- Interrupted Bluetooth saves preserve newly learned pairings in memory, and clearing saved pairings commits an empty journal record before erasing the previous page.

- Preferences retry transient flash failures, and unchanged Bluetooth subscriptions retry a failed pairing save.

- Bonded Bluetooth notification subscriptions survive firmware restarts and remain isolated by peer identity and server schema.

- Pairing flash failures preserve active keyboards and volatile bonds, with a separate warning on displays and a distinct blink pattern on headless boards.

- Firmware and resetter builds apply their Cortex-M linker script even when invoked from the repository root with `--manifest-path`.

- Displays distinguish unsaved Bluetooth pairing records from connection state and fatal component errors.

- Reference mapping discovery yields to USB and Bluetooth tasks while loading custom modules.

- USB and Bluetooth HID descriptors cover the full encoded keyboard usage range, including F13–F24 from custom Wavelet keymaps.

- Paintbrush component traps release typing state and keep USB or Bluetooth alive; failed keyboard and LED components signal a latched fault until firmware is replaced.

- Toucan link loss cancels pending middleware actions, and component failures release all held keys while Bluetooth, USB, and fault displays remain active.

- Prospector component failures stop typing, release pending HID state, preserve USB and radio tasks, and display a persistent firmware fault instead of halting the device.

- Pairing records reject truncated, trailing, or unsupported payloads and fall back to the previous valid flash journal entry.

- Split links reconnect after stalled GATT discovery or missing key heartbeats, and Bluetooth advertising failures retry without halting firmware.

- Bluetooth HID suspend and protocol changes cancel pending chords, reconnect starts with released keys, and saved host pairings are restored together.

- USB suspend, reset, and reconnect cancel in-progress chords and discard reports from earlier connection sessions.

- USB keyboards accept boot protocol, LED output reports, and host idle requests, and return their current HID report.
