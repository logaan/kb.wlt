# Paintbrush

Each Paintbrush runs on its own in Solo, works with its partner in Duo, or sends keys to a Prospector in Trio. Each half remembers its mode and direct host. Fresh installs start in Trio with USB as the saved direct host. Both halves drive a portrait 128×32 SSD1306 OLED at I²C address `0x3c` with SDA on P0.17 (D2), SCL on P0.20 (D3), and the header facing the user.

## Choose a mode or host

The gear on the home screen shows the local mode shortcut. Tap the two middle bottom-row keys together and release. In Solo, include the outer bottom key (Space) in that tap. Count positions left to right on the half you are configuring.

| Top-row key | Selection |
| --- | --- |
| 1 | Solo. This half types independently. |
| 2 | Duo. Set both halves to Duo. The right half connects to the left, which sends both halves’ keystrokes to its selected host. |
| 3 | Trio. Set both halves to Trio and connect the Paintbrush Prospector to the computer by USB. |
| 4 | Host selection. Available in Solo and on the Duo left half. |

In host selection, the four top-row keys select BT 1 through BT 4. The first bottom-row key selects BT 5 and the second selects USB. The fourth bottom-row key cancels either picker. For Bluetooth, select a slot and pair **Paintbrush Left** or **Paintbrush Right** on the computer. For USB, plug the hosting half into the computer with a data cable. For Duo and Trio, the inter-board links connect automatically.

The portrait OLED uses the Toucan Braille interface. At rest it shows the connection and battery status. While you chord, it shows the Braille cell and character preview. After release the output stays on screen for one second. In Duo the right screen follows the left half’s typing and menus. In Trio both screens follow the Prospector, including touch navigation. Flash the matching images on all participating boards for display synchronization.

Solo rows are listed from left to right as viewed while typing.

| Half | Top row | Bottom row |
| --- | --- | --- |
| Right | 1 · 2 · 3 · 7 | 4 · 5 · 6 · Space |
| Left | 7 · 3 · 2 · 1 | Space · 6 · 5 · 4 |

Tap Space to type a space, or keep it pressed while adding dots to a chord. To type Enter, tap Space and dot 7 together (the two keys in the outer column).

Board-specific code lives in `paintbrush/firmware/`. The active host runs the canonical [Wavelet Braille client](../clients/components/braille/braille.wlt). The current Paintbrush firmware still needs hardware validation.

## Build and flash

Run from the repository root:

```sh
cargo xtask build paintbrush-left
cargo xtask build paintbrush-right
cargo xtask build paintbrush-prospector
```

Enter each board's UF2 bootloader and flash one board at a time, substituting the actual mounted volume:

```sh
./scripts/flash dist/paintbrush-left.uf2 /Volumes/NICENANO
./scripts/flash dist/paintbrush-right.uf2 /Volumes/NICENANO
./scripts/flash dist/paintbrush-prospector.uf2 /Volumes/XIAO-SENSE
```

The stock nice!nano v2 S140 v6 application window is `0x26000` through `0xACFFF`. Both Paintbrush halves link within this window. Paintbrush defaults to nice!nano S140 v6 at `0x26000`; Prospector defaults to XIAO S140 v7 at `0x27000`. `--s140v6`, `--s140v7`, and `--nosd` select alternative origins and suffixed outputs for compatible bootloaders.

For subsequent Prospector updates, keep it connected by USB and open **Main Menu → Debug → UF2 Bootloader**. Select **Prospector** and choose **Enter UF2**. Double-tap reset to enter UF2 on the Paintbrush halves or directly on Prospector.

In Trio, keep the Prospector on USB and power the halves from USB or batteries. The computer sees **kb.wlt Split Receiver**. In Solo or Duo with USB selected, the hosting half types as **kb.wlt Paintbrush USB**.

## Braille menus

Tap Space and **⠟** together to open the Braille menu. The home screen shows the shortcut beside the three-line menu icon. Each bordered grid represents a half, with one lit pixel per pressed key. Duo and Trio show the left and right grids side by side. Release the dots to choose another chord while keeping Space held.

Menu pages show Prev, Next, Open or Save, and Back beside diagrams of the keys to tap for each available action. In menu lists, the underlined P and N mean you can tap the Braille letters P and N to move to the previous and next items. In menus, Space+**⠁** goes to the previous item, Space+**⠈** goes to the next item, Space+**⠑** opens the selected item, and Space+**⠃** goes back. **⠓** opens Help. The active host handles menu chords. Release all keys before resuming typing. Settings and bindings save asynchronously. Bluetooth reconnection and pairing reset are available in Configuration.

The Prospector uses the shared landscape ST7789 driver and LVGL renderer. On a touch-wired Prospector, tap to open the menu or selected item, swipe to navigate, and hold to go back. Touch can enter the local UF2 bootloader through **Main Menu → Debug → UF2 Bootloader** while the halves are disconnected. Touch still needs hardware validation. [Prospector wiring](../firmware/README.md)

Trackpad input and automatic brightness are unavailable.
