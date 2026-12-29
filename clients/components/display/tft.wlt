Package "kb:braille-display@0.1.0"

Def display-wide Fn {w: s64} true

Def display-body-h Fn {w: s64} The s64 31
Def display-font-size Fn {w: s64 size: u8} Match size [(1 36) (2 48) (_ 28)]

Def renderer-frame Fn {screen: u8 selected: s64 model: list(u8) detail: string width: u16 height: u16}
  standard-frame(screen selected model detail 280 240)
