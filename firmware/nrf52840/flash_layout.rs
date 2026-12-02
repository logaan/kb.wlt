pub const FLASH_END: u32 = 0xe9000;
pub const STOCK_APPLICATION_START: u32 = 0x26000;

pub const fn application_end(origin: u32, paintbrush_half: bool) -> u32 {
    if paintbrush_half && origin == STOCK_APPLICATION_START {
        0xad000
    } else {
        FLASH_END
    }
}
