use crate::Contract;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    None,
    Mip,
    Tft,
    Portrait,
    Preview,
}

impl Renderer {
    pub fn viewports(self) -> &'static [(u16, u16)] {
        match self {
            Self::None => &[],
            Self::Mip => &[(144, 168)],
            Self::Tft => &[(280, 240)],
            Self::Portrait => &[(32, 128)],
            Self::Preview => &[(144, 168), (280, 240)],
        }
    }

    pub(crate) fn sources(self) -> &'static [&'static str] {
        match self {
            Self::None => &[],
            Self::Mip => &[
                "display/paging.wlt",
                "display/standard.wlt",
                "display/mip.wlt",
            ],
            Self::Tft => &[
                "display/paging.wlt",
                "display/standard.wlt",
                "display/tft.wlt",
            ],
            Self::Portrait => &["ui/key_hints.wlt", "display/oled.wlt"],
            Self::Preview => &[
                "display/paging.wlt",
                "display/standard.wlt",
                "display/dual.wlt",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Product {
    pub contract: Contract,
    pub renderer: Renderer,
    pub directory: &'static str,
}

impl Product {
    pub const fn source(self) -> &'static str {
        match self.contract {
            Contract::Braille => "clients/components/braille/braille.wlt",
            Contract::Keyboard => "clients/components/toucan-keymap/toucan-keymap.wlt",
        }
    }
}

pub const TOUCAN_LEFT: Product = Product {
    contract: Contract::Keyboard,
    renderer: Renderer::Mip,
    directory: "toucan-left",
};

pub const TOUCAN_RIGHT: Product = Product {
    contract: Contract::Keyboard,
    renderer: Renderer::None,
    directory: "keyboard-composed/toucan-keymap",
};

pub const TOUCAN_PROSPECTOR: Product = Product {
    contract: Contract::Keyboard,
    renderer: Renderer::Tft,
    directory: "toucan-prospector",
};

pub const PAINTBRUSH_HALF: Product = Product {
    contract: Contract::Braille,
    renderer: Renderer::Portrait,
    directory: "paintbrush-half",
};

pub const PAINTBRUSH_PROSPECTOR: Product = Product {
    contract: Contract::Braille,
    renderer: Renderer::Tft,
    directory: "paintbrush-prospector",
};

pub const FIRMWARE: &[Product] = &[
    TOUCAN_LEFT,
    TOUCAN_RIGHT,
    TOUCAN_PROSPECTOR,
    PAINTBRUSH_HALF,
    PAINTBRUSH_PROSPECTOR,
];
