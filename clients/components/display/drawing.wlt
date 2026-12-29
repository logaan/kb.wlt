Package "kb:braille-display@0.1.0"

DefType command {opcode: u8 x: u16 y: u16 w: u16 h: u16 first: u8 second: u8 third: u8}
DefType display-frame {commands: list(command) labels: list(string)}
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

DefType display-wrapped {lines: list(string) pending: string used: s64}
