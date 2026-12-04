Package "kb:braille-display@0.1.0"

DefType command {opcode: u8 x: u16 y: u16 w: u16 h: u16 first: u8 second: u8 third: u8}
DefType display-frame {commands: list(command) labels: list(string)}
DefType display-entry {label: string cells: list(u16) mnemonic: string}

Def display-empty {commands: The list(command) [] labels: The list(string) []}

Def display-box Fn {frame: display-frame opcode: u8 x: s64 y: s64 w: s64 h: s64 color: u8 radius: u8}
  Match frame [({commands: commands labels: labels}
    {commands: push(commands {opcode: opcode x: to-u16(x) y: to-u16(y)
                              w: to-u16(w) h: to-u16(h) first: color second: radius third: 0})
     labels: labels})]

Def display-text Fn {frame: display-frame x: s64 y: s64 color: u8 size: u8 text: string}
  Match frame [({commands: commands labels: labels}
    {commands: push(commands {opcode: 3 x: to-u16(x) y: to-u16(y)
                              w: 0 h: 0 first: color second: size third: to-u8(len(labels))})
     labels: push(labels text)})]

Def display-dot-bit Fn {cell: s64 from: s64 to: s64}
  mul(rem(div(cell from) 2) to)

Def display-dot-mask Fn {cell: s64}
  Let {row-one: add(display-dot-bit(cell 1 1) display-dot-bit(cell 8 2))
       row-two: add(display-dot-bit(cell 2 4) display-dot-bit(cell 16 8))
       row-three: add(display-dot-bit(cell 4 16) display-dot-bit(cell 32 32))
       row-four: mul(rem(div(cell 64) 4) 64)}
    to-u8(add(add(row-one row-two) add(row-three row-four)))

Def display-colored-dot-grid Fn {frame: display-frame x: s64 y: s64 w: s64 h: s64 cell: u16 extra-gap: bool color: u8}
  Let {bits: to-s64(cell)
       style: add(to-s64(color) If eq(rem(div(bits 256) 2) 1) 128 0)}
    Match frame [({commands: commands labels: labels}
      {commands: push(commands {opcode: 4 x: to-u16(x) y: to-u16(y)
                                w: to-u16(w) h: to-u16(h)
                                first: display-dot-mask(bits)
                                second: to-u8(add(style If extra-gap 64 0)) third: 66})
       labels: labels})]

Def display-dot-grid Fn {frame: display-frame x: s64 y: s64 w: s64 h: s64 cell: u16 extra-gap: bool}
  display-colored-dot-grid(frame x y w h cell extra-gap If ge(cell 256) The u8 4 The u8 3)

Def display-dots Fn {frame: display-frame x: s64 y: s64 w: s64 h: s64 cell: u16}
  display-dot-grid(frame x y w h cell false)

Def display-get Fn {model: list(u8) index: s64 fallback: u8}
  If lt(index len(model)) get(model index) fallback

Def display-get-wide Fn {model: list(u8) index: s64}
  to-u16(add(to-s64(display-get(model index 0)) mul(256 to-s64(display-get(model add(index 1) 0)))))

Def display-bit Fn {flags: u8 bit: s64}
  eq(rem(div(to-s64(flags) bit) 2) 1)

DefType viewport {width: u16 height: u16 host-switch: bool}

Def display-width Fn {width: u16} to-s64(max(128 width))
Def display-height Fn {height: u16} to-s64(max(144 height))
Def display-wide Fn {w: s64} ge(w 220)
Def display-header-h Fn {w: s64} If display-wide(w) 40 25
Def display-footer-h Fn {w: s64} If display-wide(w) 34 25
Def display-menu-row-h Fn {w: s64} If display-wide(w) 34 23
Def display-line Fn {frame: display-frame x: s64 y: s64 end-x: s64 end-y: s64 color: u8 width: u8}
  Match frame [({commands: commands labels: labels}
    {commands: push(commands {opcode: 5 x: to-u16(x) y: to-u16(y) w: to-u16(end-x) h: to-u16(end-y)
                              first: color second: width third: 0})
     labels: labels})]

Def display-arc Fn {frame: display-frame x: s64 y: s64 radius: u16 start: u16 sweep: u8 color: u8 width: u8}
  Match frame [({commands: commands labels: labels}
    {commands: push(commands {opcode: 6 x: to-u16(x) y: to-u16(y) w: radius h: start
                              first: color second: width third: sweep})
     labels: labels})]

Def display-target-label Fn {target: u8}
  Match target [
    (0 "Prospector") (1 "BT 1") (2 "BT 2") (3 "BT 3") (4 "BT 4") (5 "BT 5") (6 "USB")
    (_ "No target")]

DefType display-wrapped {lines: list(string) pending: string used: s64}

Def display-section-count The s64 8

Def display-section-title Fn {section: s64 wide: bool}
  Match section [
    (0 "Lowercase")
    (1 "Capitals")
    (2 "Punctuation")
    (3 "Digits")
    (4 "Navigation")
    (5 "Editing")
    (6 If wide "UEB Wordsigns" "Wordsigns")
    (7 If wide "UEB Shortforms" "Shortforms")
    (_ "Reference")]

Def display-letter-cell Fn {index: s64}
  get(The list(u16) [1 3 9 25 17 11 27 19 10 26 5 7 13 29 21 15 31 23 14 30 37 39 58 45 61 53] index)

Def display-entry-row Fn {label: string cells: list(u16)}
  The display-entry {label: label cells: cells mnemonic: ""}

Def display-contraction-row Fn {label: string cells: list(u16) mnemonic: string}
  The display-entry {label: label cells: cells mnemonic: mnemonic}

Def display-section-length Fn {section: s64}
  Match section [(0 26) (1 26) (2 32) (3 10) (4 8) (5 14) (6 23) (7 75) (_ 0)]

Def display-symbol Fn {index: s64 ueb: bool}
  Match index [
    (0 display-entry-row("!" If ueb [22] [46]))
    (1 display-entry-row("\"" If ueb [32 54] [16]))
    (2 display-entry-row("#" If ueb [56 57] [60]))
    (3 display-entry-row("$" If ueb [8 14] [43]))
    (4 display-entry-row("%" If ueb [40 52] [41]))
    (5 display-entry-row("&" If ueb [8 47] [47]))
    (6 display-entry-row("'" If ueb [4] [4]))
    (7 display-entry-row("(" If ueb [16 35] [55]))
    (8 display-entry-row(")" If ueb [16 28] [62]))
    (9 display-entry-row("*" If ueb [16 20] [33]))
    (10 display-entry-row("+" If ueb [16 22] [44]))
    (11 display-entry-row("," If ueb [2] [32]))
    (12 display-entry-row("-" If ueb [36] [36]))
    (13 display-entry-row("." If ueb [50] [40]))
    (14 display-entry-row("/" If ueb [56 12] [12]))
    (15 display-entry-row(":" If ueb [18] [49]))
    (16 display-entry-row(";" If ueb [6] [48]))
    (17 display-entry-row("<" If ueb [8 35] [35]))
    (18 display-entry-row(">" If ueb [8 28] [28]))
    (19 display-entry-row("=" If ueb [16 54] [63]))
    (20 display-entry-row("?" If ueb [48 38] [57]))
    (21 display-entry-row("@" If ueb [8 1] [72]))
    (22 display-entry-row("[" If ueb [40 35] [106]))
    (23 display-entry-row("]" If ueb [40 28] [123]))
    (24 display-entry-row("\\" If ueb [56 33] [115]))
    (25 display-entry-row("^" If ueb [8 34] [88]))
    (26 display-entry-row("_" If ueb [40 36] [56]))
    (27 display-entry-row("`" If ueb [40 33] [8]))
    (28 display-entry-row("{" If ueb [56 35] [42]))
    (29 display-entry-row("}" If ueb [56 28] [59]))
    (30 display-entry-row("|" If ueb [56 51] [51]))
    (31 display-entry-row("~" If ueb [8 20] [24]))
    (_ display-entry-row("" []))]

Def display-wordsign Fn {index: s64}
  Match index [
    (0 display-contraction-row("as" [53] "z"))
    (1 display-contraction-row("but" [3] "b"))
    (2 display-contraction-row("can" [9] "c"))
    (3 display-contraction-row("do" [25] "d"))
    (4 display-contraction-row("every" [17] "e"))
    (5 display-contraction-row("from" [11] "f"))
    (6 display-contraction-row("go" [27] "g"))
    (7 display-contraction-row("have" [19] "h"))
    (8 display-contraction-row("it" [45] "x"))
    (9 display-contraction-row("just" [26] "j"))
    (10 display-contraction-row("knowledge" [5] "k"))
    (11 display-contraction-row("like" [7] "l"))
    (12 display-contraction-row("more" [13] "m"))
    (13 display-contraction-row("not" [29] "n"))
    (14 display-contraction-row("people" [15] "p"))
    (15 display-contraction-row("quite" [31] "q"))
    (16 display-contraction-row("rather" [23] "r"))
    (17 display-contraction-row("so" [14] "s"))
    (18 display-contraction-row("that" [30] "t"))
    (19 display-contraction-row("us" [37] "u"))
    (20 display-contraction-row("very" [39] "v"))
    (21 display-contraction-row("will" [58] "w"))
    (22 display-contraction-row("you" [61] "y"))
    (_ display-entry-row("" []))]

Def display-shortform Fn {index: s64}
  Match index [
    (0 display-contraction-row("about" [1 3] "ab"))
    (1 display-contraction-row("above" [1 3 39] "abv"))
    (2 display-contraction-row("according" [1 9] "ac"))
    (3 display-contraction-row("across" [1 9 23] "acr"))
    (4 display-contraction-row("after" [1 11] "af"))
    (5 display-contraction-row("afternoon" [1 11 29] "afn"))
    (6 display-contraction-row("afterward" [1 11 58] "afw"))
    (7 display-contraction-row("again" [1 27] "ag"))
    (8 display-entry-row("against" [1 27 12]))
    (9 display-contraction-row("almost" [1 7 13] "alm"))
    (10 display-contraction-row("already" [1 7 23] "alr"))
    (11 display-contraction-row("also" [1 7] "al"))
    (12 display-entry-row("although" [1 7 57]))
    (13 display-contraction-row("altogether" [1 7 30] "alt"))
    (14 display-contraction-row("always" [1 7 58] "alw"))
    (15 display-entry-row("because" [6 9]))
    (16 display-entry-row("before" [6 11]))
    (17 display-entry-row("behind" [6 19]))
    (18 display-entry-row("below" [6 7]))
    (19 display-entry-row("beneath" [6 29]))
    (20 display-entry-row("beside" [6 14]))
    (21 display-entry-row("between" [6 30]))
    (22 display-entry-row("beyond" [6 61]))
    (23 display-contraction-row("blind" [3 7] "bl"))
    (24 display-contraction-row("braille" [3 23 7] "brl"))
    (25 display-entry-row("children" [33 29]))
    (26 display-entry-row("conceive" [18 9 39]))
    (27 display-entry-row("conceiving" [18 9 39 27]))
    (28 display-contraction-row("could" [9 25] "cd"))
    (29 display-contraction-row("deceive" [25 9 39] "dcv"))
    (30 display-contraction-row("deceiving" [25 9 39 27] "dcvg"))
    (31 display-contraction-row("declare" [25 9 7] "dcl"))
    (32 display-contraction-row("declaring" [25 9 7 27] "dclg"))
    (33 display-contraction-row("either" [17 10] "ei"))
    (34 display-entry-row("first" [11 12]))
    (35 display-contraction-row("friend" [11 23] "fr"))
    (36 display-contraction-row("good" [27 25] "gd"))
    (37 display-contraction-row("great" [27 23 30] "grt"))
    (38 display-entry-row("herself" [19 59 11]))
    (39 display-contraction-row("him" [19 13] "hm"))
    (40 display-contraction-row("himself" [19 13 11] "hmf"))
    (41 display-contraction-row("immediate" [10 13 13] "imm"))
    (42 display-contraction-row("its" [45 14] "xs"))
    (43 display-contraction-row("itself" [45 11] "xf"))
    (44 display-contraction-row("letter" [7 23] "lr"))
    (45 display-contraction-row("little" [7 7] "ll"))
    (46 display-entry-row("much" [13 33]))
    (47 display-entry-row("must" [13 12]))
    (48 display-contraction-row("myself" [13 61 11] "myf"))
    (49 display-contraction-row("necessary" [29 17 9] "nec"))
    (50 display-contraction-row("neither" [29 17 10] "nei"))
    (51 display-entry-row("oneself" [16 21 11]))
    (52 display-entry-row("ourselves" [51 23 39 14]))
    (53 display-contraction-row("paid" [15 25] "pd"))
    (54 display-entry-row("perceive" [15 59 9 39]))
    (55 display-entry-row("perceiving" [15 59 9 39 27]))
    (56 display-entry-row("perhaps" [15 59 19]))
    (57 display-contraction-row("quick" [31 5] "qk"))
    (58 display-contraction-row("receive" [23 9 39] "rcv"))
    (59 display-contraction-row("receiving" [23 9 39 27] "rcvg"))
    (60 display-contraction-row("rejoice" [23 26 9] "rjc"))
    (61 display-contraction-row("rejoicing" [23 26 9 27] "rjcg"))
    (62 display-contraction-row("said" [14 25] "sd"))
    (63 display-entry-row("should" [41 25]))
    (64 display-entry-row("such" [14 33]))
    (65 display-entry-row("themselves" [46 13 39 14]))
    (66 display-entry-row("thyself" [57 61 11]))
    (67 display-contraction-row("today" [30 25] "td"))
    (68 display-contraction-row("together" [30 27 23] "tgr"))
    (69 display-contraction-row("tomorrow" [30 13] "tm"))
    (70 display-contraction-row("tonight" [30 29] "tn"))
    (71 display-contraction-row("would" [58 25] "wd"))
    (72 display-contraction-row("your" [61 23] "yr"))
    (73 display-contraction-row("yourself" [61 23 11] "yrf"))
    (74 display-contraction-row("yourselves" [61 23 39 14] "yrvs"))
    (_ display-entry-row("" []))]

Def display-navigation-entry Fn {index: s64}
  Match index [
    (0 display-entry-row("Left" [257]))
    (1 display-entry-row("Right" [264]))
    (2 display-entry-row("Up" [260]))
    (3 display-entry-row("Down" [288]))
    (4 display-entry-row("Home" [263]))
    (5 display-entry-row("End" [312]))
    (6 display-entry-row("Page Up" [316]))
    (7 display-entry-row("Page Down" [313]))
    (_ display-entry-row("" []))]

Def display-editing-entry Fn {index: s64}
  Match index [
    (0 display-entry-row("Space" [256]))
    (1 display-entry-row("Tab" [286]))
    (2 display-entry-row("Return" [273]))
    (3 display-entry-row("Escape" [259]))
    (4 display-entry-row("Backspace" [281]))
    (5 display-entry-row("Backspace" [64]))
    (6 display-entry-row("Return" [128]))
    (7 display-entry-row("Return" [320]))
    (8 display-entry-row("Return" [384]))
    (9 display-entry-row("Shift" [328]))
    (10 display-entry-row("Control" [324]))
    (11 display-entry-row("Option" [322]))
    (12 display-entry-row("Command" [321]))
    (13 display-entry-row("Globe" [336]))
    (_ display-entry-row("" []))]

Def display-reference-entry Fn {section: s64 index: s64 ueb: bool}
  Match section [
    (0 display-entry-row(str-cat(to-char(add(97 index))) [display-letter-cell(index)]))
    (1 display-entry-row(str-cat(to-char(add(65 index)))
         If ueb [32 display-letter-cell(index)] [to-u16(add(64 to-s64(display-letter-cell(index))))]))
    (2 display-symbol(index ueb))
    (3 display-entry-row(str-cat(to-char(add(48 index)))
         If ueb [60 get(The list(u16) [26 1 3 9 25 17 11 27 19 10] index)]
           [get(The list(u16) [52 2 6 18 50 34 22 54 38 20] index)]))
    (4 display-navigation-entry(index))
    (5 display-editing-entry(index))
    (6 display-wordsign(index))
    (7 display-shortform(index))
    (_ display-entry-row("" []))]

Def display-reference-cols Fn {section: s64 wide: bool}
  If lt(section 4) If wide 4 3 1

Def display-reference-row-h Fn {section: s64 w: s64}
  If display-wide(w) 35 If ge(section 6) 44 24

Def display-row-space Fn {w: s64 h: s64}
  sub(h add(add(display-header-h(w) display-footer-h(w)) 6))

Def display-reference-rows Fn {section: s64 w: s64 h: s64}
  If lt(section 4) 4
    Let {legend: If ge(section 6) display-footer-h(w) 0}
      max(1 min(6 div(sub(display-row-space(w h) legend) display-reference-row-h(section w))))

Def display-reference-page Fn {section: s64 w: s64 h: s64}
  mul(display-reference-cols(section display-wide(w)) display-reference-rows(section w h))

Def display-menu-count Fn {screen: u8 host-switch: bool}
  Match screen [(2 If host-switch 5 4) (3 display-section-count) (6 If host-switch 5 4)
    (7 If host-switch 4 3) (8 12) (10 6) (14 4) (15 7) (17 3) (_ 0)]

Def display-menu-title Fn {screen: u8 w: s64}
  Match screen [
    (2 "Braille Menu")
    (3 "Reference")
    (6 "Main Menu")
    (7 If display-wide(w) "Configuration" "Settings")
    (8 "Bindings")
    (9 "Debug")
    (10 "Edit Binding")
    (11 If display-wide(w) "Capture Chord" "Capture")
    (12 "Expansion")
    (13 "Help")
    (15 "Host Target")
    (17 "Prospector")
    (_ "")]

Def display-menu-label Fn {screen: u8 index: s64 ueb: bool wide: bool}
  Match screen [
    (3 display-section-title(index wide))
    (7 Match index [
      (0 If ueb "UEB Grade 1" "Computer 8")
      (1 "Reconnect")
      (2 If wide "Clear pairings" "Clear bonds")
      (3 "(T)arget")
      (_ "")])
    (8 str-cat("Slot " to-string(add(index 1))))
    (10 Match index [
      (0 "One chord")
      (1 "Two chords")
      (2 "Three chords")
      (3 "Four chords")
      (4 If wide "Edit expansion" "Edit text")
      (5 If wide "Delete binding" "Delete")
      (_ "")])
    (15 display-target-label(to-u8(index)))
    (17 get(The list(string) ["Reference" "Debug" "Touch Help"] index))
    (_ Match index [
      (0 "(R)eference")
      (1 If wide "(C)onfiguration" "(C)onfig")
      (2 "(B)indings")
      (3 "(D)ebug")
      (4 "(T)arget")
      (_ "")])]

Def display-menu-preview-h Fn {screen: u8} If eq(screen 8) 50 0

Def display-menu-list-row-h Fn {screen: u8 w: s64 h: s64 host-switch: bool}
  If If eq(screen 2) true eq(screen 6)
    If If display-wide(w) true host-switch
      div(display-row-space(w h) display-menu-count(screen host-switch))
      display-menu-row-h(w)
    display-menu-row-h(w)

Def display-menu-rows Fn {screen: u8 w: s64 h: s64 host-switch: bool}
  Let {available: sub(display-row-space(w h) display-menu-preview-h(screen))}
    max(1 min(If eq(screen 15) 4 8 div(available display-menu-list-row-h(screen w h host-switch))))

Def display-notice Fn {notice: u8}
  Match notice [
    (1 "Applied")
    (2 "Deleted")
    (3 "Busy")
    (4 "Invalid text")
    (5 "Text is full")
    (6 "Enter expansion")
    (7 "Trigger is in use")
    (8 "Reserved chord")
    (9 "Empty slot")
    (10 "Queued")
    (_ "")]

Def display-help-rows The s64 4
Def display-help-entry-count The s64 10
Def display-host-help-index
  mul(div(add(display-help-entry-count sub(display-help-rows 1)) display-help-rows) display-help-rows)

Def display-result Fn {screen: u8 selected: u16 action: u8}
  to-u32(add(add(to-s64(screen) mul(to-s64(selected) 256)) mul(to-s64(action) 16777216)))

Def display-command Fn {cell: u16}
  Match cell [
    (257 1)
    (264 2)
    (260 3)
    (288 4)
    (263 5)
    (312 6)
    (316 7)
    (313 8)
    (259 9)
    (273 10)
    (128 10)
    (320 10)
    (384 10)
    (_ 0)]

Def display-menu-shortcut Fn {cell: u16}
  Match rem(to-s64(cell) 256) [
    (23 3)
    (9 7)
    (3 8)
    (25 9)
    (30 15)
    (_ 0)]

Def display-menu-open Fn {screen: u8 selected: u16}
  Match screen [
    (2 display-result(get(The list(u8) [3 7 8 9 15] min(selected 4)) 0 0))
    (3 display-result(4 to-u16(mul(min(to-s64(selected) sub(display-section-count 1)) 256)) 0))
    (6 display-result(get(The list(u8) [3 7 8 9 15] min(selected 4)) 0 0))
    (7 If eq(selected 3) display-result(15 0 0) display-result(screen selected 1))
    (8 display-result(10 selected 1))
    (9 display-result(14 0 0))
    (10 display-result(screen selected 1))
    (12 display-result(screen selected 1))
    (14 display-result(screen selected 1))
    (15 display-result(16 0 1))
    (17 display-result(get(The list(u8) [3 9 18] min(selected 2)) 0 0))
    (_ display-result(screen selected 0))]

Def display-menu-back Fn {screen: u8 selected: u16}
  Match screen [
    (2 display-result(1 0 2))
    (3 display-result(6 0 2))
    (6 display-result(1 0 2))
    (7 display-result(6 1 2))
    (8 display-result(6 2 2))
    (9 display-result(6 3 2))
    (10 display-result(8 selected 2))
    (11 display-result(10 0 2))
    (12 display-result(8 0 2))
    (13 display-result(6 0 2))
    (14 display-result(9 0 2))
    (15 display-result(6 4 2))
    (17 display-result(1 0 2))
    (18 display-result(17 2 2))
    (_ display-result(6 0 2))]

Def display-menu-move Fn {screen: u8 selected: u16 command: s64 page: s64 host-switch: bool}
  Let {last: max(0 sub(display-menu-count(screen host-switch) 1))
       index: Match command [
         (1 sub(to-s64(selected) 1)) (2 add(to-s64(selected) 1))
         (3 sub(to-s64(selected) 1)) (4 add(to-s64(selected) 1))
         (5 0) (6 last)
         (7 sub(to-s64(selected) page)) (8 add(to-s64(selected) page))
         (_ to-s64(selected))]}
    display-result(screen to-u16(min(last max(0 index))) 0)

Def display-letter-index Fn {cell: u16 fallback: s64}
  Match cell [
    (1 0) (3 1) (9 2) (25 3) (17 4) (11 5) (27 6) (19 7)
    (10 8) (26 9) (5 10) (7 11) (13 12) (29 13) (21 14) (15 15)
    (31 16) (23 17) (14 18) (30 19) (37 20) (39 21) (58 22) (45 23)
    (61 24) (53 25) (_ fallback)]

Def display-reference-move Fn {screen: u8 selected: u16 command: s64 cell: u16 w: s64 h: s64}
  Let {section: min(div(to-s64(selected) 256) sub(display-section-count 1)) index: rem(to-s64(selected) 256)
       last: sub(display-section-length(section) 1)
       cols: If If eq(w 32) true eq(screen 5) 1 display-reference-cols(section display-wide(w))
       page: If If eq(w 32) true eq(screen 5) 1 display-reference-page(section w h)
       moved: Match command [
         (1 sub(index 1)) (2 add(index 1))
         (3 sub(index cols)) (4 add(index cols))
         (5 0) (6 last)
         (7 sub(index page)) (8 add(index page))
         (_ If lt(section 2) display-letter-index(cell index) index)]}
    Match command [
      (9 If eq(screen 5) display-result(4 selected 0) display-result(3 to-u16(section) 0))
      (10 display-result(5 selected 0))
      (_ If eq(cell 29) display-result(screen to-u16(mul(256 rem(add(section 1) display-section-count))) 0)
         If eq(cell 15) display-result(screen to-u16(mul(256 rem(add(section sub(display-section-count 1)) display-section-count))) 0)
         display-result(screen to-u16(add(mul(section 256) max(0 min(last moved)))) 0))]

Def display-help-move Fn {selected: u16 command: s64 cell: u16 host-switch: bool}
  Let {last-entry: sub(display-help-entry-count 1)
       last: If host-switch display-host-help-index last-entry
       current: to-s64(selected)
       page: display-help-rows
       next: If eq(cell 29) add(current page)
             If eq(cell 15) sub(current page)
             Match command [
               (1 sub(current 1)) (2 add(current 1))
               (3 sub(current 1)) (4 add(current 1))
               (5 0) (6 last)
               (7 sub(current page)) (8 add(current page))
               (_ current)]
       next: If If gt(next last-entry) lt(next display-host-help-index) false
         If gt(next current) display-host-help-index last-entry
         next}
    If eq(command 9) display-menu-back(13 selected)
      display-result(13 to-u16(min(last max(0 next))) 0)

Export {iface: "kb:firmware/display@0.1.0"
        name: navigate
        params: {screen: u8 selected: u16 cell: u16 view: viewport}
        result: u32}
Def navigate Fn {screen: u8 selected: u16 cell: u16 view: viewport}
  If eq(cell 0) display-result(screen selected 0)
    display-navigate(screen selected display-command(cell) cell view)

DefType navigation [up down left right enter escape]

Export {iface: "kb:firmware/display@0.1.0"
        name: navigate-action
        params: {screen: u8 selected: u16 action: navigation view: viewport}
        result: u32}
Def navigate-action Fn {screen: u8 selected: u16 action: navigation view: viewport}
  If If lt(screen 2) true eq(screen 16)
    display-result(2 0 6)
    Let {command: Match action [(up 3) (down 4) (left 1) (right 2) (enter 10) (escape 9)]}
      display-navigate(screen selected command 0 view)

Def display-navigate Fn {screen: u8 selected: u16 command: s64 cell: u16 view: viewport}
  Match view [({width: width height: height host-switch: host-switch}
  Let {w: If eq(width 32) 32 display-width(width) h: display-height(height)
       shortcut: display-menu-shortcut(cell)
       editor: If eq(screen 11) true eq(screen 12)}
    If lt(screen 2)
      If eq(cell 287) display-result(2 0 6) display-result(screen selected 0)
    If eq(screen 13) display-help-move(selected command cell host-switch)
    If If editor eq(cell 275) eq(cell 19)
      display-result(13 0 4)
    If eq(cell 287)
      If eq(screen 2) display-result(6 0 0) display-result(2 0 6)
    If eq(screen 4) display-reference-move(screen selected command cell w h)
    If eq(screen 5) display-reference-move(screen selected command cell w h)
    If eq(command 9) display-menu-back(screen selected)
    If editor
      If If eq(command 10) If eq(screen 12) true eq(cell 0) false
        display-menu-open(screen selected)
        display-result(screen selected If eq(cell 0) 0 3)
    If If eq(screen 7) If host-switch eq(cell 30) false false display-result(15 0 0)
    If If If eq(shortcut 15) host-switch gt(shortcut 0) If eq(screen 2) true eq(screen 6) false
      display-result(shortcut 0 0)
    If eq(command 10) display-menu-open(screen selected)
    If eq(cell 29) display-menu-move(screen selected 2 1 host-switch)
    If eq(cell 15) display-menu-move(screen selected 1 1 host-switch)
      display-menu-move(screen selected command If eq(w 32) 1 display-menu-rows(screen w h host-switch) host-switch))]
