use core::{
    cell::Cell,
    sync::atomic::{AtomicBool, AtomicU32, Ordering},
};
use embassy_sync::blocking_mutex::{
    Mutex,
    raw::{CriticalSectionRawMutex, RawMutex},
};
use kb_bond_storage::{ClientAttributes, Name, Records};
use kb_core::storage::{COMMIT_LEN, MAX_ENCODED_LEN, MAX_PAYLOAD_LEN, encode};
use nrf_mpsl::{Flash, FlashError};
use trouble_host::prelude::{
    AttributeServer, BondInformation, ClientAttTableView, Connection, Identity, PacketPool,
};

#[cfg(feature = "toucan-display")]
pub(crate) const HID_SCHEMA: u32 = 0x5443_4849;
#[cfg(not(feature = "toucan-display"))]
pub(crate) const HID_SCHEMA: u32 = 0x5042_4849;

static REVISION: AtomicU32 = AtomicU32::new(0);

pub fn revision() -> u32 {
    REVISION.load(Ordering::Relaxed)
}

static LABELS: Mutex<CriticalSectionRawMutex, Cell<Option<[Name; 5]>>> =
    Mutex::new(Cell::new(None));

pub fn with_labels<T>(f: impl FnOnce([&str; 5]) -> T) -> T {
    let labels = LABELS.lock(Cell::get);
    f(labels
        .as_ref()
        .map_or([""; 5], |names| names.each_ref().map(Name::as_str)))
}

fn publish(records: &Records) {
    let names = core::array::from_fn(|i| records.label(HID_SCHEMA + i as u32));
    LABELS.lock(|labels| labels.set(Some(names)));
    REVISION.fetch_add(1, Ordering::Relaxed);
}

static STORAGE_FAILED: AtomicBool = AtomicBool::new(false);

pub fn storage_failed() -> bool {
    STORAGE_FAILED.load(Ordering::Relaxed)
}

pub const PAINTBRUSH_LINK_SCHEMA: u32 = 0x5042_0001;
pub const TOUCAN_LINK_SCHEMA: u32 = 0x5443_0001;

const PAGES: [u32; 2] = [0xf2000, 0xf3000];
const CONFIG_PAGES: [u32; 2] = [0xf0000, 0xf1000];

#[repr(align(4))]
struct AlignedBuffer([u8; MAX_ENCODED_LEN]);

#[derive(Debug)]
pub enum Error {
    Flash(FlashError),
    Serialization,
}

impl From<FlashError> for Error {
    fn from(error: FlashError) -> Self {
        Self::Flash(error)
    }
}

pub struct BondStore<'d> {
    flash: Flash<'d>,
    slot: Option<usize>,
    generation: u32,
    records: Records,
    encoded: AlignedBuffer,
    records_loaded: bool,
    config_slot: Option<usize>,
    config_generation: u32,
}

impl<'d> BondStore<'d> {
    pub fn new(flash: Flash<'d>) -> Self {
        Self {
            flash,
            slot: None,
            generation: 0,
            records: Records::default(),
            encoded: AlignedBuffer([0; MAX_ENCODED_LEN]),
            records_loaded: false,
            config_slot: None,
            config_generation: 0,
        }
    }

    pub fn load(&mut self) -> Result<Option<BondInformation>, Error> {
        Ok(self.load_all()?.into_iter().flatten().next())
    }

    pub fn load_all(&mut self) -> Result<kb_bond_storage::Bonds, Error> {
        if !self.records_loaded {
            let mut pages = [[0; MAX_ENCODED_LEN]; 2];
            self.flash.read(PAGES[0], &mut pages[0])?;
            self.flash.read(PAGES[1], &mut pages[1])?;
            if let Some(selected) = kb_bond_storage::decode_pages(&pages[0], &pages[1]) {
                self.records = Records {
                    bonds: selected.bonds,
                    clients: selected.clients,
                    names: selected.names,
                };
                self.slot = Some(selected.slot);
                self.generation = selected.generation;
            }
            publish(&self.records);
            self.records_loaded = true;
        }
        Ok(self.records.bonds.clone())
    }

    pub fn load_config(&mut self, output: &mut [u8]) -> Result<Option<usize>, Error> {
        let mut pages = [[0; MAX_ENCODED_LEN]; 2];
        self.flash.read(CONFIG_PAGES[0], &mut pages[0])?;
        self.flash.read(CONFIG_PAGES[1], &mut pages[1])?;
        let Some(selected) = kb_core::storage::select_newest(&pages[0], &pages[1]) else {
            return Ok(None);
        };
        let payload = selected.envelope.payload;
        if output.len() < payload.len() {
            return Err(Error::Serialization);
        }
        output[..payload.len()].copy_from_slice(payload);
        self.config_slot = Some(selected.slot);
        self.config_generation = selected.envelope.generation;
        Ok(Some(payload.len()))
    }

    pub async fn save_config(&mut self, payload: &[u8]) -> Result<(), Error> {
        let generation = self.config_generation.wrapping_add(1);
        let encoded = &mut self.encoded;
        let len = encode(payload, generation, &mut encoded.0).map_err(|_| Error::Serialization)?;
        let slot = self.config_slot.map_or(0, |slot| slot ^ 1);
        self.flash
            .erase(CONFIG_PAGES[slot], CONFIG_PAGES[slot] + 4096)
            .await?;
        self.flash
            .write(
                CONFIG_PAGES[slot] + COMMIT_LEN as u32,
                &encoded.0[COMMIT_LEN..len],
            )
            .await?;
        self.flash
            .write(CONFIG_PAGES[slot], &encoded.0[..COMMIT_LEN])
            .await?;
        self.config_slot = Some(slot);
        self.config_generation = generation;
        Ok(())
    }

    pub async fn remember(&mut self, bond: &BondInformation) {
        self.records.insert(bond);
        self.persist_best_effort().await;
    }

    #[cfg(any(
        feature = "toucan-display",
        feature = "paintbrush-left",
        feature = "paintbrush-right"
    ))]
    pub fn client_peer(&self, schema: u32) -> Option<Identity> {
        self.records.client_peer(schema)
    }

    #[cfg(any(
        feature = "toucan-display",
        feature = "paintbrush-left",
        feature = "paintbrush-right"
    ))]
    pub fn allows_client_peer(&self, schema: u32, identity: &Identity, known: bool) -> bool {
        self.records.allows_client_peer(schema, identity, known)
    }

    #[cfg(any(
        feature = "toucan-display",
        feature = "paintbrush-left",
        feature = "paintbrush-right"
    ))]
    pub async fn remember_with_client(&mut self, bond: &BondInformation, schema: u32, data: &[u8]) {
        if let Ok(client) = ClientAttributes::new(schema, data) {
            let index = self.records.insert(bond);
            self.records.clients[index] = client;
            self.persist_best_effort().await;
        } else {
            STORAGE_FAILED.store(true, Ordering::Relaxed);
        }
    }

    pub fn has_bond(&self, bond: &BondInformation) -> bool {
        self.records.has_bond(bond)
    }

    pub async fn save_name(&mut self, identity: &Identity, schema: u32, name: Name) {
        if let Some(index) = self.records.bonds.iter().position(|bond| {
            bond.as_ref()
                .is_some_and(|b| b.identity.match_identity(identity))
        }) && self.records.clients[index].get(schema).is_some()
            && self.records.names[index] != name
        {
            self.records.names[index] = name;
            self.persist_best_effort().await;
        }
    }

    pub fn client(&self, identity: &Identity, schema: u32) -> Option<ClientAttributes> {
        self.records.client(identity, schema)
    }

    pub fn restore_client_table<M: RawMutex, P: PacketPool, const AT: usize, const CN: usize>(
        &self,
        server: &AttributeServer<'_, M, P, AT, CN>,
        connection: &Connection<'_, P>,
        schema: u32,
    ) {
        if !connection.is_bonded_peer() {
            return;
        }
        if let Some(attributes) = self.client(&connection.peer_identity(), schema) {
            if let Some(data) = attributes.get(schema) {
                if let Ok(view) = ClientAttTableView::try_from_raw(data) {
                    server.set_client_att_table(connection, &view);
                }
            }
        }
    }

    pub async fn remember_client_table<
        M: RawMutex,
        P: PacketPool,
        const AT: usize,
        const CN: usize,
    >(
        &mut self,
        server: &AttributeServer<'_, M, P, AT, CN>,
        connection: &Connection<'_, P>,
        schema: u32,
    ) {
        if connection.is_bonded_peer() {
            if let Some(table) = server.get_client_att_table(connection) {
                self.remember_client(&connection.peer_identity(), schema, table.raw())
                    .await;
            }
        }
    }

    pub async fn remember_client(&mut self, identity: &Identity, schema: u32, data: &[u8]) {
        match self.records.set_client(identity, schema, data) {
            Ok(true) => self.persist_best_effort().await,
            Ok(false) if storage_failed() => self.persist_best_effort().await,
            Ok(false) => {}
            Err(_) => STORAGE_FAILED.store(true, Ordering::Relaxed),
        }
    }

    async fn persist_best_effort(&mut self) {
        publish(&self.records);
        STORAGE_FAILED.store(true, Ordering::Relaxed);
        let failed = self.persist().await.is_err();
        STORAGE_FAILED.store(failed, Ordering::Relaxed);
    }

    pub async fn forget(&mut self) {
        let loaded = self.load_all().is_ok();
        self.records = Records::default();
        publish(&self.records);
        self.records_loaded = true;
        STORAGE_FAILED.store(true, Ordering::Relaxed);
        if loaded {
            STORAGE_FAILED.store(self.clear().await.is_err(), Ordering::Relaxed);
        }
    }

    async fn persist(&mut self) -> Result<(), Error> {
        let mut payload = [0; MAX_PAYLOAD_LEN];
        let payload = kb_bond_storage::encode_records(&self.records, &mut payload)
            .map_err(|_| Error::Serialization)?;
        let generation = self.generation.wrapping_add(1);
        let encoded = &mut self.encoded;
        let len = encode(payload, generation, &mut encoded.0).map_err(|_| Error::Serialization)?;
        let slot = self.slot.map_or(0, |slot| slot ^ 1);
        self.flash.erase(PAGES[slot], PAGES[slot] + 4096).await?;
        self.flash
            .write(PAGES[slot] + COMMIT_LEN as u32, &encoded.0[COMMIT_LEN..len])
            .await?;
        self.flash
            .write(PAGES[slot], &encoded.0[..COMMIT_LEN])
            .await?;
        self.slot = Some(slot);
        self.generation = generation;
        Ok(())
    }

    async fn clear(&mut self) -> Result<(), Error> {
        let stale = PAGES[self.slot.unwrap_or(1)];
        self.persist().await?;
        self.flash.erase(stale, stale + 4096).await?;
        Ok(())
    }
}
