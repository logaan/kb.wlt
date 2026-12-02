Package "kb:braille-display@0.1.0"

Def oled-lines Fn {frame: display-frame y: s64 text: string rows: s64}
  Let {start: The display-wrapped {lines: [] pending: "" used: 0}
       wrapped: fold(Fn {acc: display-wrapped word: string}
         Match acc [({lines: lines pending: pending used: used}
           Let {wrap: If gt(used 0) gt(add(add(used 1) len(word)) 8) false
                before: If wrap {lines: push(lines pending) pending: "" used: The s64 0}
                  If gt(used 0) {lines: lines pending: str-cat(pending " ") used: add(used 1)} acc}
             fold(Fn {row: display-wrapped glyph: string}
               Match row [({lines: rows pending: line used: n}
                 If eq(len(glyph) 0) row
                   If eq(n 8) {lines: push(rows line) pending: glyph used: 1}
                   {lines: rows pending: str-cat(line glyph) used: add(n 1)})]
               before split(word "")))]
         start split(text " "))}
    Match wrapped [({lines: lines pending: pending used: used}
      Let {all: push(lines pending)}
        fold(Fn {acc: display-frame row: s64}
          display-text(acc 0 add(y mul(row 8)) 1 0 get(all row))
          frame range(0 min(rows len(all)))))]

Def oled-heading Fn {title: string}
  display-line(display-text(display-empty 0 2 1 0 title) 0 12 31 12 1 1)

Def oled-mode Fn {mode: u8}
  Match mode [(1 "Solo") (2 "Duo") (_ "Trio")]

Def oled-target Fn {target: u8 mode: u8}
  If eq(target 0) If eq(mode 2) "Left" "Dongle" display-target-label(target)

Def oled-battery Fn {frame: display-frame y: s64 side: string level: u8 online: bool}
  Let {label: If online If eq(level 255) "?" str-cat(to-string(min(level 100)) "%") "off"
       frame: display-text(frame 0 y 1 0 str-cat(side " " label))
       frame: display-box(frame 2 0 add(y 9) 28 6 1 0)
       frame: display-box(frame 1 28 add(y 11) 2 2 1 0)}
    If If online le(level 100) false
      display-box(frame 1 2 add(y 11) div(mul(to-s64(level) 24) 100) 2 1 0)
      frame

Def oled-keys Fn {frame: display-frame x: s64 y: s64 mask: u8}
  fold(Fn {acc: display-frame i: s64}
    If display-bit(mask get(The list(s64) [1 2 4 8 16 32 64 128] i))
      display-box(acc 1 add(x add(2 rem(i 4))) add(y add(2 div(i 4))) 1 1 1 0)
      acc
    display-box(frame 2 x y 8 6 1 0) range(0 8))

Def oled-menu-hints Fn {frame: display-frame mode: u8 side: u8}
  Let {solo: eq(mode 1)
       frame: fold(Fn {acc: display-frame y: s64} display-line(acc 2 y 8 y 1 1)
         frame The list(s64) [65 67 69])
       frame: If solo oled-keys(frame 12 64 If eq(side 1) The u8 222 The u8 183)
         oled-keys(oled-keys(frame 12 64 142) 22 64 3)
       frame: display-box(frame 2 3 75 5 5 1 1)
       frame: display-box(frame 1 5 77 1 1 1 0)
       frame: display-line(display-line(frame 5 74 5 75 1 1) 5 79 5 80 1 1)
       frame: display-line(display-line(frame 2 77 3 77 1 1) 7 77 8 77 1 1)}
    oled-keys(frame 12 74 If solo If eq(side 1) The u8 112 The u8 224 The u8 96)

Def oled-navigation Fn {frame: display-frame screen: u8 mode: u8 side: u8 count: s64}
  Let {browse: If gt(count 1) true If eq(screen 4) true If eq(screen 5) true eq(screen 13)
       open: If gt(count 0) true If eq(screen 4) true If eq(screen 9) true eq(screen 12)
       frame: display-line(frame 0 94 31 94 1 1)}
    fold(Fn {acc: display-frame row: s64}
      Let {label: get(The list(string) ["Prev" "Next" If eq(screen 12) "Save" "Open" "Back"] row)
           y: add(97 mul(row 8))}
        If Match row [(0 browse) (1 browse) (2 open) (_ true)]
          Let {letter: If gt(count 1) lt(row 2) false
               acc: display-text(acc 0 y 1 0 label)
               acc: If letter display-line(acc 0 add(y 6) 2 add(y 6) 1 1) acc}
            If eq(mode 1)
              oled-keys(acc 24 y If eq(side 1)
                If letter get(The list(u8) [142 202] row) get(The list(u8) [24 144 88 28] row)
                If letter get(The list(u8) [23 53] row) get(The list(u8) [129 144 161 131] row))
              oled-keys(oled-keys(acc 16 y If letter get(The list(u8) [14 10] row) get(The list(u8) [136 128 136 140] row))
                24 y If letter get(The list(u8) [1 3] row) get(The list(u8) [0 1 2 0] row))
          acc
      frame range(0 4))

Def oled-home Fn {model: list(u8) mode: u8 target: u8 connection: u8 side: u8}
  Let {frame: oled-heading(str-cat(oled-mode(mode) If eq(side 1) " L" " R"))
       frame: display-text(frame 0 18 1 1 oled-target(target mode))
       state: Match connection [(1 "Offline") (2 "Seeking") (3 "Online") (_ "?")]
       frame: display-text(frame 0 31 1 0 state)
       frame: If eq(connection 3)
         Let {frame: display-arc(frame 16 60 15 225 90 1 2)
              frame: display-arc(frame 16 60 10 225 90 1 2)
              frame: display-arc(frame 16 60 5 225 90 1 1)}
           display-box(frame 1 15 59 3 3 1 1)
         display-line(display-line(frame 8 46 23 61 1 2) 23 46 8 61 1 2)
       flags: display-get(model 7 0)
       frame: oled-menu-hints(frame mode side)
       frame: oled-battery(frame 86 "L" display-get(model 8 255) display-bit(flags 1))}
    oled-battery(frame 107 "R" display-get(model 9 255) display-bit(flags 2))

Def oled-cells Fn {frame: display-frame y: s64 cells: list(u16)}
  fold(Fn {acc: display-frame i: s64}
    display-dots(acc mul(rem(i 4) 8) add(y mul(div(i 4) 16)) 7 14 get(cells i))
    frame range(0 min(8 len(cells))))

Def oled-typing Fn {model: list(u8) detail: string}
  Let {count: min(7 to-s64(display-get(model 10 0)))
       frame: display-dot-grid(display-empty 6 2 20 40 display-get-wide(model 3) true)
       frame: If le(len(detail) 5)
         display-text(frame div(sub(32 mul(6 len(detail))) 2) 49 1 2 detail)
         oled-lines(frame 49 detail 5)
       cells: map(Fn {i: s64} display-get-wide(model add(15 mul(2 i))) range(0 count))}
    oled-cells(frame 94 cells)

Def oled-page-heading Fn {title: string hint: string}
  Let {frame: display-text(oled-heading(title) 0 15 1 0 hint)}
    display-line(display-line(frame 0 21 2 21 1 1) 8 21 10 21 1 1)

Def oled-reference Fn {model: list(u8) selected: s64 help: bool}
  Let {section: min(div(selected 256) sub(display-section-count 1))
       index: min(rem(selected 256) sub(display-section-length(section) 1))
       entry: If help Match selected [
         (8 display-entry-row("Back" [259])) (9 display-entry-row("Open" [273]))
         (_ display-navigation-entry(min(7 selected)))]
         display-reference-entry(section index display-bit(display-get(model 7 0) 8))
       title: If help "Help" "Ref."
       frame: oled-page-heading(title If help "P/N page" "P/N sect")
       frame: If help frame oled-lines(frame 24 display-section-title(section false) 2)}
    Match entry [({label: label cells: cells mnemonic: mnemonic}
      Let {frame: oled-lines(frame 40 label 3)
           frame: If eq(len(cells) 1) display-dots(frame 10 63 12 23 get(cells 0))
             oled-cells(frame 63 cells)}
        oled-lines(frame 87 mnemonic 1))]

Def oled-shortcut Fn {shortcut: u8 mode: u8 target: u8}
  Let {host: eq(shortcut 2)
       frame: oled-heading(If host "Host" "Mode")
       entries: If host The list(string) ["1 BT 1" "2 BT 2" "3 BT 3" "4 BT 4" "5 BT 5" "6 USB"]
         If eq(target 0) The list(string) ["1 Solo" "2 Duo" "3 Trio"]
           The list(string) ["1 Solo" "2 Duo" "3 Trio" "4 Host"]
       frame: fold(Fn {acc: display-frame i: s64}
         Let {active: eq(add(i 1) If host to-s64(target) to-s64(mode))
              y: add(18 mul(i 14))
              acc: If active display-box(acc 1 0 y 32 10 1 0) acc}
           display-text(acc 1 add(y 2) If active The u8 0 The u8 1 0 get(entries i))
         frame range(0 len(entries)))}
    display-text(frame 1 118 1 0 "8 Back")

Def oled-menu Fn {screen: u8 model: list(u8) selected: s64 detail: string}
  Let {flags: display-get(model 7 0)
       count: display-menu-count(screen display-bit(flags 32))
       title: Match screen [(2 "Braille") (3 "Ref.") (6 "Menu") (10 "Binding") (12 "Text")
         (14 "UF2") (15 "Host") (17 "Dongle") (18 "Touch") (_ display-menu-title(screen 32))]
       frame: oled-heading(title)
       label: Match screen [
         (9 "UF2 loader")
         (11 str-cat("Chord " to-string(min(display-get(model 14 0) add(1 display-get(model 13 0)))) "/" to-string(display-get(model 14 0))))
         (12 detail)
         (14 get(The list(string) ["Left" "Right" "Dongle" "Enter UF2"] min(3 selected)))
         (18 "Swipe to move. Tap to open. Hold to go back.")
         (_ If gt(count 0) display-menu-label(screen min(selected sub(count 1)) display-bit(flags 8) false) "")]
       frame: If gt(count 0)
         display-text(frame 0 18 1 0 str-cat(to-string(add(1 selected)) "/" to-string(count))) frame
       frame: oled-lines(frame 32 label 6)
       notice: If eq(screen 14) Match display-get(model 17 0) [
         (1 "Select a device") (2 "Offline") (3 "UF2 sent") (4 "Partial") (5 "Failed") (_ "")]
         display-notice(display-get(model 11 0))
       frame: If If eq(screen 11) true eq(screen 8)
         Let {offset: add(15 mul(2 min(to-s64(display-get(model 10 0)) 7)))
              cells: map(Fn {i: s64} display-get-wide(model add(add(offset 1) mul(2 i)))
                range(0 min(4 to-s64(display-get(model offset 0)))))}
           oled-cells(frame 53 cells) frame
       frame: If gt(len(notice) 0) oled-lines(frame 69 notice 3)
         If eq(screen 9)
         oled-lines(frame 60 display-target-label(display-get(model 15 255)) 2)
         If eq(screen 8) oled-lines(frame 69 detail 3)
         If eq(screen 14) If eq(selected 3) frame
           oled-lines(frame 72 If display-bit(display-get(model 16 0) get(The list(s64) [1 2 4] min(2 selected))) "Selected"
             If display-bit(display-get(model 15 0) get(The list(s64) [1 2 4] min(2 selected))) "Ready" "Offline" 1)
         frame}
    frame

Def oled-render Fn {screen: u8 model: list(u8) selected: s64 detail: string}
  Let {base: max(0 sub(len(model) 5))
       mode: display-get(model base 3) shortcut: display-get(model add(base 1) 0)
       side: display-get(model add(base 2) 1)
       target: display-get(model add(base 3) 0) connection: display-get(model add(base 4) 0)}
    If gt(shortcut 0) oled-shortcut(shortcut mode target)
      Let {frame: Match screen [
        (0 oled-home(model mode target connection side))
        (16 oled-home(model mode target connection side))
        (1 oled-typing(model detail))
        (4 oled-reference(model selected false))
        (5 oled-reference(model selected false))
        (13 If ge(selected display-host-help-index) oled-lines(oled-page-heading("Host" "P/N page") 26 "Gear: Mode. 4: Host. 1-5: BT. 6: USB." 8)
          oled-reference(model selected true))
        (_ oled-menu(screen model selected detail))]}
        If If lt(screen 2) true eq(screen 16) frame
          oled-navigation(frame screen mode side display-menu-count(screen display-bit(display-get(model 7 0) 32)))

Export {iface: "kb:firmware/display@0.1.0"
        name: render
        params: {width: u16 height: u16 model: list(u8) detail: string}
        result: tuple(list(command) list(string))}
Def render Fn {width: u16 height: u16 model: list(u8) detail: string}
  Match oled-render(display-get(model 0 0) model to-s64(display-get-wide(model 1)) detail) [
    ({commands: commands labels: labels} tuple2(commands labels))]
