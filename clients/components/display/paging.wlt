Package "kb:braille-display@0.1.0"

Def layout-wide Fn {w: s64} ge(w 220)

Def display-header-h Fn {w: s64} If layout-wide(w) 40 25
Def display-footer-h Fn {w: s64} If layout-wide(w) 34 25
Def display-menu-row-h Fn {w: s64} If layout-wide(w) 34 23

Def renderer-columns Fn {section: s64 w: s64}
  If lt(section 4) If layout-wide(w) 4 3 1

Def display-reference-row-h Fn {section: s64 w: s64}
  If layout-wide(w) 35 If ge(section 6) 44 24

Def display-row-space Fn {w: s64 h: s64}
  sub(h add(add(display-header-h(w) display-footer-h(w)) 6))

Def display-reference-rows Fn {section: s64 w: s64 h: s64}
  If lt(section 4) 4
    Let {legend: If ge(section 6) display-footer-h(w) 0}
      max(1 min(6 div(sub(display-row-space(w h) legend) display-reference-row-h(section w))))

Def renderer-page Fn {section: s64 w: s64 h: s64}
  mul(renderer-columns(section w) display-reference-rows(section w h))

Def display-menu-preview-h Fn {screen: u8} If eq(screen 8) 50 0

Def display-menu-list-row-h Fn {screen: u8 w: s64 h: s64 host-switch: bool}
  If If eq(screen 2) true eq(screen 6)
    If If layout-wide(w) true host-switch
      div(display-row-space(w h) display-menu-count(screen host-switch))
      display-menu-row-h(w)
    display-menu-row-h(w)

Def renderer-menu-rows Fn {screen: u8 w: s64 h: s64 host-switch: bool}
  Let {available: sub(display-row-space(w h) display-menu-preview-h(screen))}
    max(1 min(If eq(screen 15) 4 8 div(available display-menu-list-row-h(screen w h host-switch))))

Def renderer-help-rows The s64 4
