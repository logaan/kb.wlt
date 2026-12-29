Package "kb:braille-display@0.1.0"

Def display-wide Fn {w: s64} layout-wide(w)

Def display-body-h Fn {w: s64} If display-wide(w) 31 22
Def display-font-size Fn {w: s64 size: u8}
  If display-wide(w) Match size [(1 36) (2 48) (_ 28)]
    If eq(size 2) 32 20

Def renderer-frame Fn {screen: u8 selected: s64 model: list(u8) detail: string width: u16 height: u16}
  standard-frame(screen selected model detail to-s64(max(128 width)) to-s64(max(144 height)))
