Package "kb:braille-display@0.1.0"

Def display-wide Fn {w: s64} false

Def display-body-h Fn {w: s64} The s64 22
Def display-font-size Fn {w: s64 size: u8} If eq(size 2) 32 20

Def renderer-frame Fn {screen: u8 selected: s64 model: list(u8) detail: string width: u16 height: u16}
  standard-frame(screen selected model detail 144 168)
