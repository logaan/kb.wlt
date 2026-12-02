Package "kb:braille-display@0.1.0"

Export {iface: "kb:firmware/display@0.1.0"
        name: render
        params: {width: u16 height: u16 model: list(u8) detail: string}
        result: tuple(list(command) list(string))}
Def render Fn {width: u16 height: u16 model: list(u8) detail: string}
  display-main(width height model detail)
