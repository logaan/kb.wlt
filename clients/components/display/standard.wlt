Package "kb:braille-display@0.1.0"

Def display-header-h Fn {w: s64} If display-wide(w) 40 25
Def display-footer-h Fn {w: s64} If display-wide(w) 34 25
Def display-menu-row-h Fn {w: s64} If display-wide(w) 34 23

Def renderer-columns Fn {section: s64 w: s64}
  If lt(section 4) If display-wide(w) 4 3 1

Def display-reference-row-h Fn {section: s64 w: s64}
  If display-wide(w) 35 If ge(section 6) 44 24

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
    If If display-wide(w) true host-switch
      div(display-row-space(w h) display-menu-count(screen host-switch))
      display-menu-row-h(w)
    display-menu-row-h(w)

Def renderer-menu-rows Fn {screen: u8 w: s64 h: s64 host-switch: bool}
  Let {available: sub(display-row-space(w h) display-menu-preview-h(screen))}
    max(1 min(If eq(screen 15) 4 8 div(available display-menu-list-row-h(screen w h host-switch))))

Def renderer-help-rows The s64 4

Def display-body-h Fn {w: s64} If display-wide(w) 31 22
Def display-font-size Fn {w: s64 size: u8}
  If display-wide(w) Match size [(1 36) (2 48) (_ 28)]
    If eq(size 2) 32 20

Def display-available-glyph-width Fn {glyph: string}
  If lt(glyph " ") 320
  If gt(glyph "~") 320
    If lt(glyph "O")
      If lt(glyph "7")
        If lt(glyph "+")
          If lt(glyph "%")
            If lt(glyph "\"")
              If lt(glyph "!") 86 86
              If lt(glyph "#")
                125
                If lt(glyph "$") 225 199
            If lt(glyph "(")
              If lt(glyph "&")
                270
                If lt(glyph "'") 220 67
              If lt(glyph ")")
                108
                If lt(glyph "*") 108 128
          If lt(glyph "1")
            If lt(glyph ".")
              If lt(glyph ",")
                186
                If lt(glyph "-") 73 123
              If lt(glyph "/")
                73
                If lt(glyph "0") 113 213
            If lt(glyph "4")
              If lt(glyph "2")
                118
                If lt(glyph "3") 184 183
              If lt(glyph "5")
                214
                If lt(glyph "6") 184 197
        If lt(glyph "C")
          If lt(glyph "=")
            If lt(glyph ":")
              If lt(glyph "8")
                191
                If lt(glyph "9") 206 197
              If lt(glyph ";")
                73
                If lt(glyph "<") 73 186
            If lt(glyph "@")
              If lt(glyph ">")
                186
                If lt(glyph "?") 186 183
              If lt(glyph "A")
                331
                If lt(glyph "B") 234 242
          If lt(glyph "I")
            If lt(glyph "F")
              If lt(glyph "D")
                231
                If lt(glyph "E") 264 214
              If lt(glyph "G")
                203
                If lt(glyph "H") 247 260
            If lt(glyph "L")
              If lt(glyph "J")
                99
                If lt(glyph "K") 164 230
              If lt(glyph "M")
                190
                If lt(glyph "N") 306 260
      If lt(glyph "g")
        If lt(glyph "[")
          If lt(glyph "U")
            If lt(glyph "R")
              If lt(glyph "P")
                269
                If lt(glyph "Q") 231 269
              If lt(glyph "S")
                233
                If lt(glyph "T") 199 188
            If lt(glyph "X")
              If lt(glyph "V")
                253
                If lt(glyph "W") 228 360
              If lt(glyph "Y")
                215
                If lt(glyph "Z") 207 210
          If lt(glyph "a")
            If lt(glyph "^")
              If lt(glyph "\\")
                107
                If lt(glyph "]") 113 107
              If lt(glyph "_")
                187
                If lt(glyph "`") 160 192
            If lt(glyph "d")
              If lt(glyph "b")
                191
                If lt(glyph "c") 218 183
              If lt(glyph "e")
                218
                If lt(glyph "f") 196 113
        If lt(glyph "s")
          If lt(glyph "m")
            If lt(glyph "j")
              If lt(glyph "h")
                221
                If lt(glyph "i") 218 89
              If lt(glyph "k")
                91
                If lt(glyph "l") 197 89
            If lt(glyph "p")
              If lt(glyph "n")
                338
                If lt(glyph "o") 218 203
              If lt(glyph "q")
                218
                If lt(glyph "r") 218 131
          If lt(glyph "y")
            If lt(glyph "v")
              If lt(glyph "t")
                160
                If lt(glyph "u") 132 217
              If lt(glyph "w")
                179
                If lt(glyph "x") 288 177
            If lt(glyph "|")
              If lt(glyph "z")
                179
                If lt(glyph "{") 167 112
              If lt(glyph "}")
                96
                If lt(glyph "~") 112 186

Def display-width-units Fn {text: string}
  If eq(len(text) 1) display-available-glyph-width(text)
    fold(Fn {total: s64 glyph: string}
      If eq(len(glyph) 0) total add(total display-available-glyph-width(glyph))
      0 split(text ""))

Def display-text-width Fn {text: string viewport: s64 size: u8}
  div(add(mul(display-width-units(text) display-font-size(viewport size)) 319) 320)

Def display-centered Fn {frame: display-frame x: s64 w: s64 y: s64 color: u8 size: u8 text: string viewport: s64}
  Let {estimate: display-text-width(text viewport size)}
    display-text(frame add(x max(0 div(sub(w estimate) 2))) y color size text)

Def display-home-battery Fn {frame: display-frame mid: s64 y: s64 w: s64 level: u8 active: bool}
  Let {wide: display-wide(w)
       width: If wide 64 40
       height: If wide 31 23
       x: sub(mid div(width 2))
       color: If active The u8 5 The u8 6
       label-w: If wide 112 72
       label-x: max(1 sub(mid div(label-w 2)))
       reading: If active If eq(level 255) "?" str-cat(to-string(min(level 100)) "%") "Offline"
       frame: display-box(frame 2 x y width height color 4)
       frame: display-box(frame 1 add(x width) add(y div(height 3)) 4 div(height 3) color 1)
       frame: If active
         If eq(level 255)
           display-box(frame 1 sub(mid 4) add(y div(height 2)) 8 2 color 1)
         If eq(level 0) frame
           display-box(frame 1 add(x 4) add(y 4) max(1 div(mul(sub(width 8) to-s64(min(level 100))) 100))
             sub(height 8) color 2)
         display-line(frame add(x 5) add(y 4) add(x sub(width 6)) add(y sub(height 5)) color 3)}
    display-centered(frame label-x label-w add(y add(height 5)) 1 0 reading w)

Def display-home-signal Fn {frame: display-frame mid: s64 y: s64 connected: bool}
  If connected
    Let {center: add(y 25)
         frame: display-arc(frame mid center 24 225 90 5 3)
         frame: display-arc(frame mid center 17 225 90 5 3)
         frame: display-arc(frame mid center 10 225 90 5 3)}
      display-box(frame 1 sub(mid 2) add(y 23) 5 5 5 3)
    Let {left: sub(mid 9)
         right: add(mid 9)
         top: add(y 4)
         bottom: add(y 22)
         frame: display-line(frame left top right bottom 6 3)}
      display-line(frame right top left bottom 6 3)

Def display-home-menu-hint Fn {frame: display-frame w: s64 h: s64}
  Let {bar-h: display-footer-h(w)
       y: sub(h bar-h)
       frame: display-box(frame 1 0 y w bar-h 1 0)
       frame: fold(Fn {acc: display-frame offset: s64}
         display-box(acc 1 2 add(y offset) 10 2 0 0)
         frame The list(s64) [6 11 16])
       frame: display-text(frame 15 y 0 0 "Space+q or")}
    display-colored-dot-grid(frame sub(w 12) add(y 2) 10 20 287 false 0)

Def display-home Fn {w: s64 h: s64 model: list(u8)}
  Let {flags: display-get(model 7 0)
       wide: display-wide(w)
       selection: display-get(model 15 255)
       target: display-target-label(selection)
       connection: display-get(model 16 0)
       status: Match connection [(1 "Offline") (2 "Connecting") (3 "Connected") (_ "Unknown")]
       battery-y: sub(h If wide 86 81)
       mid: div(w 2)
       left: If wide add(div(w 5) 4) div(w 4)
       right: sub(w left)
       frame: If gt(selection 6)
         display-centered(display-empty 0 w If wide 37 14 1 0 If wide "Awaiting target" "No target" w)
         Let {frame: display-centered(display-empty 0 w If wide 20 2 1 1 target w)}
           display-centered(frame 0 w If wide 62 27 1 0 status w)
       frame: display-home-signal(frame mid If wide 95 53 eq(connection 3))
       frame: display-home-battery(frame left battery-y w display-get(model 8 255) display-bit(flags 1))
       frame: display-home-battery(frame right battery-y w display-get(model 9 255) display-bit(flags 2))}
    If wide frame display-home-menu-hint(frame w h)

Def display-wrap Fn {text: string maximum: s64 viewport: s64}
  Let {font: display-font-size(viewport 0)
       units: div(mul(maximum 320) font)
       start: The display-wrapped {lines: [] pending: "" used: 0}
       wrapped: fold(Fn {acc: display-wrapped glyph: string}
         Match acc [({lines: lines pending: pending used: used}
           If eq(len(glyph) 0) acc
             Let {width: display-available-glyph-width(glyph)
                  next: add(used width)}
               If If gt(next units) gt(used 0) false
                 {lines: push(lines pending) pending: glyph used: width}
                 {lines: lines pending: str-cat(pending glyph) used: next})]
         start split(text ""))}
    Match wrapped [({lines: lines pending: pending used: used} push(lines pending))]

Def display-compact-text Fn {text: string w: s64}
  If le(display-text-width(text w 3) sub(w 16)) text
    str-cat(get(display-wrap(text sub(w 34) w) 0) "...")

Def display-anchored-top Fn {top: s64 bottom: s64 center: s64 height: s64}
  max(top min(sub(center div(height 2)) sub(bottom height)))

Def display-line-list Fn {frame: display-frame w: s64 first: s64 step: s64
                         lines: list(string) visible: s64}
  fold(Fn {acc: display-frame row: s64}
    Let {tail: If eq(row sub(visible 1)) gt(len(lines) visible) false
         line: If tail str-cat(get(lines row) "...") get(lines row)}
      display-centered(acc 0 w add(first mul(row step)) 1 0 line w)
    frame range(0 visible))

Def display-line-text Fn {frame: display-frame w: s64 top: s64 bottom: s64 center: s64
                         text: string body-width: s64}
  Let {available: sub(bottom top)
       body-height: If display-wide(w) 30 22
       large-height: If display-wide(w) 52 35
       max-width: sub(w 16)}
    If If ge(available large-height) le(display-text-width(text w 2) max-width) false
      display-centered(frame 0 w display-anchored-top(top bottom center large-height) 1 2 text w)
    If le(body-width max-width)
      display-centered(frame 0 w display-anchored-top(top bottom center body-height) 1 0 text w)
      Let {lines: display-wrap(text sub(w 28) w)
           gap: 2
           step: add(body-height gap)
           visible: min(len(lines) max(1 div(add(available gap) step)))
           height: sub(mul(visible step) gap)
           first: display-anchored-top(top bottom center height)}
        display-line-list(frame w first step lines visible)

Def display-typing Fn {w: s64 h: s64 model: list(u8) detail: string}
  Let {wide: display-wide(w)
       large-height: If wide 52 35
       large-descent: If wide 9 6
       body-height: If wide 30 22
       body-descent: If wide 5 4
       margin: 8
       gap: 6
       line-gap: 2
       body-width: If eq(len(detail) 0) 0 display-text-width(detail w 0)
       wrapped: gt(body-width sub(w 16))
       count: min(7 to-s64(display-get(model 10 0)))
       buffer-h: If wide 22 18
       buffer-y: sub(h add(buffer-h margin))
       bottom: If eq(count 0) sub(h margin) sub(buffer-y gap)
       ideal-dot-h: If wrapped sub(div(h 3) 12) sub(div(h 2) 8)
       minimum-preview: If wrapped body-height large-height
       maximum-dot-h: sub(bottom add(add(margin gap) minimum-preview))
       dot-h: mul(div(min(ideal-dot-h maximum-dot-h) 4) 4)
       dot-w: div(dot-h 2)
       x: div(sub(w dot-w) 2)
       step: add(body-height line-gap)
       lines: If wrapped display-wrap(detail sub(w 28) w) The list(string) []
       available: sub(bottom add(add(margin dot-h) gap))
       visible: min(len(lines) div(add(available line-gap) step))
       preview-h: If wrapped sub(mul(visible step) line-gap) large-height
       descent: If wrapped body-descent large-descent
       block-h: add(add(dot-h gap) preview-h)
       dot-y: max(margin min(div(sub(h sub(block-h descent)) 2) sub(bottom block-h)))
       preview-y: add(add(dot-y dot-h) gap)
       held: display-get-wide(model 3)
       frame: display-dot-grid(display-empty x dot-y dot-w dot-h held true)
       frame: If eq(count 0) frame
         Let {stride: min(21 div(sub(w 12) count)) start: div(sub(w mul(stride count)) 2)}
           fold(Fn {acc: display-frame index: s64}
             display-dots(acc add(start mul(stride index)) buffer-y
               min(15 sub(stride 2)) buffer-h display-get-wide(model add(15 mul(index 2))))
             frame range(0 count))}
    If eq(len(detail) 0) frame
    If wrapped display-line-list(frame w preview-y step lines visible)
    If le(display-text-width(detail w 2) sub(w 16))
      display-centered(frame 0 w preview-y 1 2 detail w)
      Let {inset: div(sub(sub(large-height large-descent) sub(body-height body-descent)) 2)}
        display-centered(frame 0 w add(preview-y inset) 1 0 detail w)

Def display-selection Fn {frame: display-frame x: s64 y: s64 w: s64 h: s64 wide: bool}
  display-box(frame If wide The u8 1 The u8 2 x y w h 8 3)

Def display-reference-row Fn {frame: display-frame section: s64 index: s64
                              x: s64 y: s64 w: s64 h: s64 ueb: bool selected: bool viewport: s64}
  Let {wide: display-wide(viewport)
       frame: If selected display-selection(frame x y w sub(h 1) wide)
                 If eq(rem(index 2) 0) display-box(frame 1 x y w sub(h 1) 7 2) frame}
    Match display-reference-entry(section index ueb) [({label: label cells: cells mnemonic: mnemonic}
      Let {compact: lt(section 4)
           stacked: If wide false ge(section 6)
           count: len(cells)
           glyph-width: display-text-width(label viewport 0)
           body-h: display-body-h(viewport)
           label-y: If stacked y add(y max(0 div(sub(h body-h) 2)))
           body-y: If stacked add(y body-h) label-y
           slot: div(w 2)
           label-x: If compact add(x max(0 div(sub(slot glyph-width) 2))) add(x 3)
           left: If compact slot If stacked 3 add(glyph-width 9)
           right-margin: If compact 4 6
           stride: max(8 min(If wide 22 14 div(sub(sub(w left) right-margin) max(count 1))))
           grid-width: mul(count stride)
           start: If compact add(add(x slot) div(sub(slot grid-width) 2)) sub(add(x w) add(grid-width 5))
           cell-w: sub(stride 1)
           dot-h: min(If wide 32 21 sub(h 1))
           dot-y: If stacked body-y add(y max(0 div(sub(h dot-h) 2)))
           frame: display-text(frame label-x label-y 1 0 label)}
        If gt(len(mnemonic) 0)
          display-text(frame sub(add(x w) add(display-text-width(mnemonic viewport 0) 5)) body-y 3 0 mnemonic)
          fold(Fn {acc: display-frame offset: s64}
            Let {cell: get(cells offset)
                 cell-x: add(start mul(offset stride))
                 letter: If ge(section 7) display-mnemonic(cell) ""}
              If gt(len(letter) 0)
                display-centered(acc cell-x stride body-y 3 0 letter viewport)
                display-dots(acc cell-x dot-y cell-w dot-h cell)
            frame range(0 count)))]

Def display-bar Fn {frame: display-frame w: s64 h: s64 screen: u8}
  Let {bar-h: display-footer-h(w)
       y: sub(h bar-h)
       wide: display-wide(w)
       frame: display-box(frame 1 0 y w bar-h 7 0)
       editor: If eq(screen 11) true eq(screen 12)
       prefix: display-text-width("(H)elp (" w 3)
       dot-w: If wide 15 11
       glyph-gap: If wide 6 4
       help-w: add(add(prefix dot-w) add(display-text-width(")" w 3) mul(2 glyph-gap)))
       gap: If wide 20 3
       tip: Match screen [
         (4 "N/P")
         (5 If wide "Esc Back" "")
         (11 If wide "Esc Back" "")
         (12 If wide "Save" "")
         (13 "N/P")
         (_ "")]
       tip-w: Match tip [
         ("N/P" If wide 54 38)
         ("Esc Back" 121)
         ("Save" 70)
         (_ 0)]
       show-tip: If gt(tip-w 0) le(add(add(help-w gap) tip-w) sub(w If wide 36 2)) false
       total: If show-tip add(add(help-w gap) tip-w) help-w
       start: max(1 div(sub(w total) 2))
       x: add(add(start prefix) glyph-gap)
       frame: display-text(frame start add(y 2) 1 3 "(H)elp (")
       frame: display-dots(frame x add(y 3) dot-w sub(bar-h 5) If editor The u16 275 The u16 19)
       frame: display-text(frame add(x add(dot-w glyph-gap)) add(y 2) 1 3 ")")}
    If show-tip display-text(frame add(start add(help-w gap)) add(y 2) 1 3 tip) frame

Def display-heading Fn {frame: display-frame w: s64 title: string}
  Let {wide: display-wide(w)
       compact: If wide gt(display-text-width(title w 1) sub(w 36)) false
       size: If compact The u8 0 The u8 1}
    display-centered(display-box(frame 1 0 0 w display-header-h(w) 3 0)
      0 w If compact 4 1 9 size title w)

Def display-grid Fn {w: s64 h: s64 model: list(u8) selected: s64}
  Let {section: div(selected 256)
       index: rem(selected 256)
       cols: renderer-columns(section w)
       rows: display-reference-rows(section w h)
       page: renderer-page(section w h)
       start: mul(div(index page) page)
       count: min(page max(0 sub(display-section-length(section) start)))
       cell-w: div(sub(w 8) cols)
       grid-y: add(display-header-h(w) 3)
       cell-h: If lt(section 4) div(sub(h add(add(grid-y display-footer-h(w)) 5)) rows)
         display-reference-row-h(section w)
       frame: display-heading(display-empty w display-section-title(section display-wide(w)))
       frame: If ge(section 6)
         display-text(frame 7 sub(h mul(2 display-footer-h(w))) 2 3 If display-wide(w) "Reference only" "Guide only") frame
       frame: fold(Fn {acc: display-frame offset: s64}
         Let {row: div(offset cols) col: rem(offset cols) i: add(start offset)}
           display-reference-row(acc section i
             add(4 mul(col cell-w)) add(grid-y mul(row cell-h)) sub(cell-w 1) cell-h
             display-bit(display-get(model 7 0) 8) eq(i index) w)
         frame range(0 count))}
    display-bar(frame w h 4)

Def display-detail Fn {w: s64 h: s64 model: list(u8) selected: s64}
  Let {section: min(div(selected 256) sub(display-section-count 1))
       index: min(rem(selected 256) sub(display-section-length(section) 1))
       frame: display-heading(display-empty w display-section-title(section display-wide(w)))}
    Match display-reference-entry(section index display-bit(display-get(model 7 0) 8)) [
      ({label: label cells: cells mnemonic: mnemonic}
        Let {count: max(1 len(cells))
             stride: min(37 div(sub(w 16) count))
             start: div(sub(w mul(stride count)) 2)
             top: max(58 sub(div(h 2) 14))
             frame: display-centered(frame 0 w add(display-header-h(w) 6) 1 0 label w)
             frame: fold(Fn {acc: display-frame offset: s64}
               Let {cell: get(cells offset) x: add(start mul(stride offset))
                    mnemonic: display-mnemonic(cell)
                    acc: display-dots(acc x top sub(stride 4) 42 cell)}
                 If eq(len(mnemonic) 0) acc
                   display-text(acc add(x div(stride 3)) add(top 44)
                     If ge(cell 256) The u8 4 The u8 3 3 mnemonic)
               frame range(0 len(cells)))}
          display-bar(frame w h 5))]

Def display-menu-list Fn {frame: display-frame screen: u8 w: s64 h: s64 selected: s64 flags: u8}
  Let {host-switch: display-bit(flags 32)
       rows: renderer-menu-rows(screen w h host-switch)
       start: mul(div(selected rows) rows)
       count: min(rows max(0 sub(display-menu-count(screen host-switch) start)))
       wide: display-wide(w)
       top: add(display-header-h(w) 3)
       row-h: display-menu-list-row-h(screen w h host-switch)
       text-offset: div(sub(row-h display-body-h(w)) 2)}
    fold(Fn {acc: display-frame offset: s64}
      Let {y: add(top mul(offset row-h))
           index: add(start offset)
           acc: If eq(index selected) display-selection(acc 1 y sub(w 2) sub(row-h 1) wide)
                  If eq(rem(index 2) 0) display-box(acc 1 1 y sub(w 2) sub(row-h 1) 7 2) acc}
        display-text(acc 8 add(y text-offset) 1 0 display-menu-label(screen index display-bit(flags 8) wide))
      frame range(0 count))

Def display-triggers Fn {frame: display-frame w: s64 y: s64 model: list(u8)}
  Let {cells: display-trigger-cells(model) count: len(cells)}
    If eq(count 0) frame
      Let {stride: min(28 div(sub(w 12) count))
           start: div(sub(w mul(count stride)) 2)}
        fold(Fn {acc: display-frame index: s64}
          display-dots(acc add(start mul(index stride)) y min(19 sub(stride 2)) 30
            get(cells index))
          frame range(0 count))

Def display-bootloader Fn {w: s64 h: s64 model: list(u8) selected: s64}
  Let {wide: display-wide(w)
       frame: display-heading(display-empty w display-menu-title(14 wide))
       top: add(display-header-h(w) 3)
       row-h: If wide 32 22
       available: display-get(model 15 0)
       devices: display-get(model 16 0)
       frame: fold(Fn {acc: display-frame index: s64}
         Let {y: add(top mul(index row-h))
              acc: If eq(index selected) display-selection(acc 1 y sub(w 2) sub(row-h 1) wide) acc
              label: display-menu-label(14 index false wide)
              text-y: add(y div(sub(row-h display-body-h(w)) 2))
              acc: display-text(acc 8 text-y 1 0 label)}
           If eq(index 3) acc
             Let {device: get(The list(s64) [1 2 4] index)
                  online: display-bit(available device)
                  chosen: display-bit(devices device)
                  status: display-boot-status(model index)
                  marker-x: sub(w 22)
                  marker-y: add(y 3)}
               If wide display-text(acc sub(w add(8 display-text-width(status w 3))) text-y 1 3 status)
               If online
                 Let {acc: display-box(acc 2 marker-x marker-y 16 16 1 2)}
                   If chosen display-box(acc 1 add(marker-x 4) add(marker-y 4) 8 8 1 1) acc
                 display-text(acc add(marker-x 2) text-y 1 3 "X")
         frame range(0 4))
       notice: display-screen-notice(14 model selected wide)
       frame: If eq(len(notice) 0) frame
         display-text(frame 8 sub(h add(add(display-footer-h(w) display-body-h(w)) 3)) 1 3 notice)}
    display-bar(frame w h 14)

Def display-menu Fn {screen: u8 w: s64 h: s64 model: list(u8) selected: s64 detail: string}
  Let {flags: display-get(model 7 0)
       wide: display-wide(w)
       frame: display-heading(display-empty w display-menu-title(screen wide))
       bar: display-footer-h(w)
       top: add(display-header-h(w) 7)
       step: add(display-body-h(w) 4)
       frame: Match screen [
         (8 Let {frame: display-menu-list(frame screen w h selected flags)
                  frame: display-triggers(frame w sub(h add(bar 52)) model)}
              display-text(frame 8 sub(h add(bar 19)) 2 3 If eq(len(detail) 0) "Empty slot" display-compact-text(detail w)))
         (9 Let {frame: display-text(frame 8 top 1 0 display-target-label(display-get(model 15 255)))
                  frame: display-text(frame 8 add(top step) 1 0 If display-bit(flags 1) If display-wide(w) "Left connected" "Left online" "Left offline")
                  frame: display-text(frame 8 add(top mul(step 2)) 1 0 If display-bit(flags 2) If display-wide(w) "Right connected" "Right online" "Right offline")
                  button-y: add(top mul(step 3))
                  frame: display-selection(frame 1 button-y sub(w 2) step wide)}
              display-text(frame 8 add(button-y 2) 1 0 If wide "UF2 Bootloader" "UF2 loader"))
         (11 Let {frame: display-text(frame 8 top 1 0 display-capture-progress(model))}
               display-triggers(frame w add(top step) model))
         (12 If eq(len(detail) 0) frame
               Let {end: sub(h add(bar 17))}
                 display-line-text(frame w div(end 2) end div(mul(end 3) 4)
                   detail display-text-width(detail w 0)))
         (_ display-menu-list(frame screen w h selected flags))]
       notice: display-screen-notice(screen model selected wide)
       settings-notice: If eq(screen 7) gt(len(notice) 0) false
       notice-y: sub(h If settings-notice bar mul(2 bar))
       frame: If eq(len(notice) 0) frame
         display-text(display-box(frame 1 0 notice-y w bar 0 0) 8 notice-y 4 3 notice)}
    If settings-notice frame If eq(screen 17) frame display-bar(frame w h screen)

Def display-touch-help Fn {w: s64 h: s64}
  Let {frame: display-heading(display-empty w "Touch Help")
       top: add(display-header-h(w) 8)
       step: add(display-body-h(w) 4)
       frame: display-text(frame 8 top 1 0 get(display-touch-instructions 0))
       frame: display-text(frame 8 add(top step) 1 0 get(display-touch-instructions 1))}
    display-text(frame 8 add(top mul(step 2)) 1 0 get(display-touch-instructions 2))

Def display-host-help Fn {w: s64 h: s64}
  Let {frame: display-heading(display-empty w "Host Target")
       top: add(display-header-h(w) 6)
       step: add(display-body-h(w) 2)
       frame: display-text(frame 7 top 1 0 get(display-host-help-lines 0))
       frame: display-text(frame 7 add(top step) 1 0 get(display-host-help-lines 1))
       frame: display-text(frame 7 add(top mul(step 2)) 1 0 get(display-host-help-lines 2))
       frame: display-text(frame 7 add(top mul(step 3)) 1 0 get(display-host-help-lines 3))}
    display-bar(frame w h 13)

Def display-help Fn {w: s64 h: s64 selected: s64}
  Let {frame: display-heading(display-empty w "Help")
       start: mul(div(min(selected sub(display-help-entry-count 1)) renderer-help-rows) renderer-help-rows)
       count: min(renderer-help-rows sub(display-help-entry-count start))
       top: add(display-header-h(w) 4)
       row-h: div(sub(h add(top mul(2 display-footer-h(w)))) renderer-help-rows)
       frame: fold(Fn {acc: display-frame i: s64}
         Let {index: add(start i)
              entry: display-help-entry(index display-wide(w))}
           Match entry [({label: label cells: cells mnemonic: mnemonic}
             Let {y: add(top mul(i row-h))
                  dot-w: If display-wide(w) 18 12
                  acc: display-text(acc 7 y 1 0 label)}
               display-dots(acc sub(w add(dot-w 9)) y dot-w sub(row-h 2) get(cells 0)))]
         frame range(0 count))}
    display-bar(frame w h 13)

Def display-shortcuts Fn {screen: u8 w: s64 h: s64 model: list(u8)}
  Let {choices: display-shortcut-choices(screen model)
       current: display-shortcut-current(screen model)
       wide: display-wide(w)
       frame: display-heading(display-empty w display-menu-title(screen wide))
       top: add(display-header-h(w) 3)
       step: div(display-row-space(w h) If gt(len(choices) 4) 3 4)
       cols: If gt(len(choices) 4) 2 1
       span: div(w cols)
       frame: fold(Fn {acc: display-frame i: s64}
         Let {choice: get(choices i)
              x: mul(rem(i cols) span)
              y: add(top mul(div(i cols) step))
              acc: If eq(choice current) display-selection(acc add(x 1) y sub(span 2) sub(step 1) wide) acc}
           display-centered(acc x span add(y div(sub(step display-body-h(w)) 2)) 1 0
             display-shortcut-label(screen choice) w)
         frame range(0 len(choices)))}
    display-centered(frame 0 w sub(h display-footer-h(w)) 1 0 display-shortcut-back w)

Def renderer-frame Fn {screen: u8 selected: s64 model: list(u8) detail: string width: u16 height: u16}
  Let {w: display-width(width) h: display-height(height)}
    Match screen [
      (0 display-home(w h model))
      (16 display-home(w h model))
      (1 display-typing(w h model detail))
      (4 display-grid(w h model selected))
      (5 display-detail(w h model selected))
      (13 If If ge(selected display-host-help-index) display-bit(display-get(model 7 0) 32) false
            display-host-help(w h)
            display-help(w h selected))
      (14 display-bootloader(w h model selected))
      (18 display-touch-help(w h))
      (19 display-shortcuts(screen w h model))
      (20 display-shortcuts(screen w h model))
      (_ display-menu(screen w h model selected detail))]
