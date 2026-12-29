use crate::{S140_V7_APPLICATION_START, STOCK_APPLICATION_START};
use kb_component_build::products::{self, Product};

#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub name: &'static str,
    pub binary: &'static str,
    pub features: &'static str,
    pub product: Product,
    pub flash_origin: u32,
}

impl Target {
    pub fn flash_end(self, origin: u32) -> u32 {
        crate::application_end(origin, self.binary == "paintbrush-half")
    }

    pub fn source(self) -> &'static str {
        self.product.source()
    }
}

pub const TARGETS: &[Target] = &[
    Target {
        name: "toucan-left",
        binary: "toucan-half",
        features: "toucan,toucan-display",
        product: products::TOUCAN_LEFT,
        flash_origin: S140_V7_APPLICATION_START,
    },
    Target {
        name: "toucan-right",
        binary: "toucan-half",
        features: "toucan,toucan-right",
        product: products::TOUCAN_RIGHT,
        flash_origin: S140_V7_APPLICATION_START,
    },
    Target {
        name: "toucan-prospector",
        binary: "toucan-dongle",
        features: "toucan-dongle,usb,prospector-display",
        product: products::TOUCAN_PROSPECTOR,
        flash_origin: S140_V7_APPLICATION_START,
    },
    Target {
        name: "paintbrush-left",
        binary: "paintbrush-half",
        features: "split,paintbrush-left",
        product: products::PAINTBRUSH_HALF,
        flash_origin: STOCK_APPLICATION_START,
    },
    Target {
        name: "paintbrush-right",
        binary: "paintbrush-half",
        features: "split,paintbrush-right",
        product: products::PAINTBRUSH_HALF,
        flash_origin: STOCK_APPLICATION_START,
    },
    Target {
        name: "paintbrush-prospector",
        binary: "prospector-dongle",
        features: "usb,split,prospector-display",
        product: products::PAINTBRUSH_PROSPECTOR,
        flash_origin: S140_V7_APPLICATION_START,
    },
];

pub fn verify_release_names(names: &[String]) -> Result<(), String> {
    let expected = TARGETS
        .iter()
        .map(|target| format!("{}.uf2", target.name))
        .collect::<std::collections::BTreeSet<_>>();
    let actual = names
        .iter()
        .filter(|name| name.ends_with(".uf2"))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "release UF2 mismatch: expected {expected:?}, found {actual:?}"
        ))
    }
}

pub fn find(name: &str) -> Option<Target> {
    let name = match name {
        "prospector-pair" => "paintbrush-prospector",
        name => name,
    };
    TARGETS.iter().copied().find(|target| target.name == name)
}
