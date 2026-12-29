Package "kb:braille-display@0.1.0"

Def display-home-menu-keys Fn {mode: u8 side: u8}
  If eq(mode 1) If eq(side 1) The list(u8) [222] The list(u8) [183]
    The list(u8) [142 3]

Def display-home-mode-keys Fn {mode: u8 side: u8}
  If eq(mode 1) If eq(side 1) The u8 112 The u8 224 The u8 96

Def display-navigation-keys Fn {mode: u8 side: u8 row: s64 letter: bool}
  If eq(mode 1)
    Let {mask: If eq(side 1)
           If letter get(The list(u8) [142 202] row) get(The list(u8) [24 144 88 28] row)
           If letter get(The list(u8) [23 53] row) get(The list(u8) [129 144 161 131] row)}
      The list(u8) [mask]
    Let {left: If letter get(The list(u8) [14 10] row) get(The list(u8) [136 128 136 140] row)
         right: If letter get(The list(u8) [1 3] row) get(The list(u8) [0 1 2 0] row)}
      The list(u8) [left right]
