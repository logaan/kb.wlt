Package "kb:braille-display@0.1.0"

Def display-width Fn {width: u16} to-s64(max(128 width))
Def display-height Fn {height: u16} to-s64(max(144 height))
Def display-wide Fn {w: s64} ge(w 220)
