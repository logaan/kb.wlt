#![no_std]

use serde::{Deserialize, Serialize};
use trouble_host::prelude::{BondInformation, ClientAttTableView, Identity};

pub const MAX_BONDS: usize = 7;
pub const CLIENT_CAPACITY: usize = 32;
pub type Bonds = [Option<BondInformation>; MAX_BONDS];
type LegacyBonds = [Option<BondInformation>; 4];
const LEGACY_PREFIX: [u8; 4] = *b"KBB2";
const LEGACY_RECORD_PREFIX: [u8; 4] = *b"KBB3";
const PREFIX: [u8; 4] = *b"KBB4";
const UNNAMED_PREFIX: [u8; 4] = *b"KBB5";
const RECORD_PREFIX: [u8; 4] = *b"KBB6";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name([u8; 248]);

impl Default for Name {
    fn default() -> Self {
        Self([0; 248])
    }
}

impl Name {
    pub fn from_gap(bytes: &[u8]) -> Self {
        let mut name = Self::default();
        let Ok(text) = core::str::from_utf8(bytes) else {
            return name;
        };
        let text = text.trim_matches(|c: char| c.is_whitespace() || c.is_control());
        for (byte, ch) in name.0.iter_mut().zip(text.chars()) {
            *byte = match ch {
                ' '..='~' => ch as u8,
                '’' | '‘' => 39,
                c if c.is_control() || c.is_whitespace() => b' ',
                _ => b'?',
            };
        }
        name
    }

    pub fn as_str(&self) -> &str {
        let end = self.0.iter().position(|b| *b == 0).unwrap_or(248);
        core::str::from_utf8(&self.0[..end]).unwrap()
    }

    fn address(identity: Identity) -> Self {
        let mut name = Self::default();
        let hex = b"0123456789ABCDEF";
        for (pair, byte) in name
            .0
            .chunks_exact_mut(2)
            .zip(&identity.addr.to_bytes()[1..])
        {
            pair[0] = hex[usize::from(byte >> 4)];
            pair[1] = hex[usize::from(byte & 15)];
        }
        name
    }
}

impl Serialize for Name {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'a> Deserialize<'a> for Name {
    fn deserialize<D: serde::Deserializer<'a>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <&str>::deserialize(deserializer)?;
        Ok(Self::from_gap(text.as_bytes()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecError {
    BufferTooSmall,
    InvalidPayload,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientAttributes {
    schema: u32,
    length: u8,
    bytes: [u8; CLIENT_CAPACITY],
}

impl ClientAttributes {
    pub fn new(schema: u32, data: &[u8]) -> Result<Self, CodecError> {
        if data.len() > CLIENT_CAPACITY {
            return Err(CodecError::BufferTooSmall);
        }
        let table =
            ClientAttTableView::try_from_raw(data).map_err(|_| CodecError::InvalidPayload)?;
        if table.raw().len() != data.len() {
            return Err(CodecError::InvalidPayload);
        }
        let mut bytes = [0; CLIENT_CAPACITY];
        bytes[..data.len()].copy_from_slice(data);
        Ok(Self {
            schema,
            length: data.len() as u8,
            bytes,
        })
    }

    pub fn get(&self, schema: u32) -> Option<&[u8]> {
        if self.schema != schema || self.length == 0 {
            return None;
        }
        self.bytes.get(..usize::from(self.length))
    }

    fn valid(&self) -> bool {
        if self.length == 0 {
            return self.schema == 0;
        }
        self.get(self.schema).is_some_and(|data| {
            ClientAttTableView::try_from_raw(data).is_ok_and(|view| view.raw().len() == data.len())
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Records {
    pub bonds: Bonds,
    pub clients: [ClientAttributes; MAX_BONDS],
    pub names: [Name; MAX_BONDS],
}

impl Records {
    pub fn has_bond(&self, bond: &BondInformation) -> bool {
        self.bonds
            .iter()
            .flatten()
            .any(|old| old.ltk == bond.ltk && old.identity.match_identity(&bond.identity))
    }

    pub fn inserting(&self, bond: &BondInformation) -> Self {
        let mut next = self.clone();
        next.insert(bond);
        next
    }

    pub fn insert(&mut self, bond: &BondInformation) -> usize {
        let index = insertion_index(&self.bonds, bond);
        if !self.has_bond(bond) {
            self.clients[index] = ClientAttributes::default();
            self.names[index] = Name::default();
        }
        self.bonds[index] = Some(bond.clone());
        index
    }

    pub fn client(&self, identity: &Identity, schema: u32) -> Option<ClientAttributes> {
        let index = self.bonds.iter().position(|bond| {
            bond.as_ref()
                .is_some_and(|bond| bond.identity.match_identity(identity))
        })?;
        self.clients[index].get(schema)?;
        Some(self.clients[index])
    }

    pub fn label(&self, schema: u32) -> Name {
        for (index, client) in self.clients.iter().enumerate() {
            if client.get(schema).is_some()
                && let Some(bond) = &self.bonds[index]
            {
                let name = self.names[index];
                return if name.as_str().is_empty() {
                    Name::address(bond.identity)
                } else {
                    name
                };
            }
        }
        Name::default()
    }

    pub fn client_peer(&self, schema: u32) -> Option<Identity> {
        self.bonds
            .iter()
            .zip(&self.clients)
            .find_map(|(bond, attributes)| {
                attributes.get(schema)?;
                Some(bond.as_ref()?.identity)
            })
    }

    pub fn allows_client_peer(&self, schema: u32, identity: &Identity, known: bool) -> bool {
        if let Some(peer) = self.client_peer(schema) {
            return peer.match_identity(identity);
        }
        !known
            && !self
                .bonds
                .iter()
                .flatten()
                .any(|bond| bond.identity.match_identity(identity))
    }

    pub fn set_client(
        &mut self,
        identity: &Identity,
        schema: u32,
        data: &[u8],
    ) -> Result<bool, CodecError> {
        let Some(index) = self.bonds.iter().position(|bond| {
            bond.as_ref()
                .is_some_and(|bond| bond.identity.match_identity(identity))
        }) else {
            return Ok(false);
        };
        let attributes = ClientAttributes::new(schema, data)?;
        let changed = self.clients[index] != attributes;
        self.clients[index] = attributes;
        Ok(changed)
    }
}

pub fn encode_records<'a>(records: &Records, output: &'a mut [u8]) -> Result<&'a [u8], CodecError> {
    if output.len() < RECORD_PREFIX.len() {
        return Err(CodecError::BufferTooSmall);
    }
    output[..RECORD_PREFIX.len()].copy_from_slice(&RECORD_PREFIX);
    let length = postcard::to_slice(records, &mut output[RECORD_PREFIX.len()..])
        .map_err(|_| CodecError::BufferTooSmall)?
        .len();
    Ok(&output[..RECORD_PREFIX.len() + length])
}

pub fn decode_records(payload: &[u8]) -> Result<Records, CodecError> {
    let mut records = Records::default();
    records.restore_payload(payload)?;
    Ok(records)
}

impl Records {
    fn restore_payload(&mut self, payload: &[u8]) -> Result<(), CodecError> {
        let (bonds, clients, names): (Bonds, [ClientAttributes; MAX_BONDS], [&str; MAX_BONDS]) =
            if let Some(payload) = payload.strip_prefix(&RECORD_PREFIX) {
                exact(payload)?
            } else if let Some(payload) = payload.strip_prefix(&UNNAMED_PREFIX) {
                let (bonds, clients) = exact(payload)?;
                (bonds, clients, [""; MAX_BONDS])
            } else if let Some(payload) = payload.strip_prefix(&LEGACY_RECORD_PREFIX) {
                let (bonds, legacy): (LegacyBonds, [ClientAttributes; 4]) = exact(payload)?;
                let mut clients = [ClientAttributes::default(); MAX_BONDS];
                clients[..legacy.len()].copy_from_slice(&legacy);
                (expand(bonds), clients, [""; MAX_BONDS])
            } else {
                (
                    decode_without_clients(payload)?,
                    Default::default(),
                    [""; MAX_BONDS],
                )
            };
        if !clients.iter().all(ClientAttributes::valid) {
            return Err(CodecError::InvalidPayload);
        }
        self.bonds = bonds;
        self.clients = clients;
        for (slot, text) in self.names.iter_mut().zip(names) {
            *slot = Name::from_gap(text.as_bytes());
        }
        Ok(())
    }
}

pub fn encode<'a>(bonds: &Bonds, output: &'a mut [u8]) -> Result<&'a [u8], CodecError> {
    if output.len() < PREFIX.len() {
        return Err(CodecError::BufferTooSmall);
    }
    output[..PREFIX.len()].copy_from_slice(&PREFIX);
    let length = postcard::to_slice(bonds, &mut output[PREFIX.len()..])
        .map_err(|_| CodecError::BufferTooSmall)?
        .len();
    Ok(&output[..PREFIX.len() + length])
}

pub fn decode(payload: &[u8]) -> Result<Bonds, CodecError> {
    decode_records(payload).map(|records| records.bonds)
}

fn decode_without_clients(payload: &[u8]) -> Result<Bonds, CodecError> {
    if let Some(current) = payload.strip_prefix(&PREFIX) {
        return exact(current);
    }
    if let Some(legacy) = payload.strip_prefix(&LEGACY_PREFIX) {
        return exact(legacy).map(expand);
    }
    if payload.starts_with(b"KBB") {
        return Err(CodecError::InvalidPayload);
    }
    if let Ok(bonds) = exact(payload) {
        return Ok(expand(bonds));
    }
    let mut bonds: Bonds = Default::default();
    bonds[0] = Some(exact(payload)?);
    Ok(bonds)
}

fn expand(legacy: LegacyBonds) -> Bonds {
    let mut legacy = legacy.into_iter();
    core::array::from_fn(|_| legacy.next().flatten())
}

fn exact<'a, T: Deserialize<'a>>(payload: &'a [u8]) -> Result<T, CodecError> {
    let (value, remaining) =
        postcard::take_from_bytes::<T>(payload).map_err(|_| CodecError::InvalidPayload)?;
    if !remaining.is_empty() {
        return Err(CodecError::InvalidPayload);
    }
    Ok(value)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedBonds {
    pub slot: usize,
    pub generation: u32,
    pub bonds: Bonds,
    pub clients: [ClientAttributes; MAX_BONDS],
    pub names: [Name; MAX_BONDS],
}

impl Records {
    #[inline(never)]
    pub fn restore_page(&mut self, page: &[u8], current: Option<u32>) -> Option<u32> {
        let envelope = kb_core::storage::decode(page).ok()?;
        if current.is_some_and(|generation| {
            !kb_core::storage::generation_is_newer(envelope.generation, generation)
        }) {
            return None;
        }
        self.restore_payload(envelope.payload).ok()?;
        Some(envelope.generation)
    }
}

pub fn decode_pages(first: &[u8], second: &[u8]) -> Option<SavedBonds> {
    let mut records = Records::default();
    let mut selected = None;
    for (slot, page) in [first, second].into_iter().enumerate() {
        if let Some(generation) = records.restore_page(page, selected.map(|(_, g)| g)) {
            selected = Some((slot, generation));
        }
    }
    let (slot, generation) = selected?;
    Some(SavedBonds {
        slot,
        generation,
        bonds: records.bonds,
        clients: records.clients,
        names: records.names,
    })
}

pub fn inserting(bonds: &Bonds, bond: &BondInformation) -> Bonds {
    let mut updated = bonds.clone();
    let index = insertion_index(bonds, bond);
    updated[index] = Some(bond.clone());
    updated
}

fn insertion_index(bonds: &Bonds, bond: &BondInformation) -> usize {
    bonds
        .iter()
        .position(|entry| {
            entry
                .as_ref()
                .is_some_and(|old| old.identity.match_identity(&bond.identity))
        })
        .or_else(|| bonds.iter().position(Option::is_none))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::num::NonZeroU128;
    use kb_core::storage::MAX_PAYLOAD_LEN;
    use trouble_host::prelude::{
        Address, Identity, IdentityResolvingKey, LongTermKey, SecurityLevel,
    };

    fn bond(index: u8) -> BondInformation {
        BondInformation::new(
            Identity {
                addr: Address::random([index, 0xff, 0xff, 0xff, 0xff, 0xff]),
                irk: Some(IdentityResolvingKey(
                    NonZeroU128::new(u128::MAX - u128::from(index)).unwrap(),
                )),
            },
            LongTermKey(u128::MAX),
            SecurityLevel::Encrypted,
            true,
        )
    }

    #[test]
    fn seven_maximum_size_bonds_round_trip_within_flash_payload_budget() {
        let bonds = core::array::from_fn(|index| Some(bond(index as u8)));
        let mut bytes = [0; 512];
        let encoded = encode(&bonds, &mut bytes).unwrap();
        assert!(encoded.len() <= 512);
        assert_eq!(decode(encoded).unwrap(), bonds);
    }

    #[test]
    fn old_single_bond_and_array_records_migrate() {
        let old = bond(1);
        let mut bytes = [0; 512];
        let encoded = postcard::to_slice(&old, &mut bytes).unwrap();
        assert_eq!(
            decode(encoded).unwrap(),
            expand([Some(old.clone()), None, None, None])
        );
        let bonds = [Some(old), None, Some(bond(2)), None];
        let encoded = postcard::to_slice(&bonds, &mut bytes).unwrap();
        assert_eq!(decode(encoded).unwrap(), expand(bonds.clone()));
        bytes[..4].copy_from_slice(&LEGACY_PREFIX);
        let len = postcard::to_slice(&bonds, &mut bytes[4..]).unwrap().len() + 4;
        assert_eq!(decode(&bytes[..len]).unwrap(), expand(bonds));
    }

    #[test]
    fn trailing_bytes_and_truncated_records_are_rejected() {
        let bonds = expand([Some(bond(1)), None, None, None]);
        let mut bytes = [0; 512];
        let length = encode(&bonds, &mut bytes).unwrap().len();
        assert!(decode(&bytes[..length + 1]).is_err());
        for end in 0..length {
            assert!(
                decode(&bytes[..end]).is_err(),
                "accepted truncation at {end}"
            );
        }
    }

    #[test]
    fn unknown_version_is_not_decoded_as_a_legacy_bond() {
        assert!(decode(b"KBB6\0\0\0\0").is_err());
    }

    #[test]
    fn updating_a_peer_preserves_other_pairings() {
        let original = expand([Some(bond(1)), Some(bond(2)), None, None]);
        let mut changed = bond(1);
        changed.ltk = LongTermKey(42);
        let updated = inserting(&original, &changed);
        assert_eq!(updated, expand([Some(changed), Some(bond(2)), None, None]));
    }

    #[test]
    fn full_storage_evicts_one_peer() {
        let original = core::array::from_fn(|index| Some(bond(index as u8)));
        let updated = inserting(&original, &bond(9));
        assert_eq!(updated[0], Some(bond(9)));
        assert_eq!(updated[1..], original[1..]);
    }

    #[test]
    fn valid_older_pairings_survive_an_incompatible_newer_payload() {
        let bonds = expand([Some(bond(1)), None, None, None]);
        let mut payload = [0; 512];
        let encoded = encode(&bonds, &mut payload).unwrap();
        let mut first = [0; 528];
        let mut second = [0; 528];
        kb_core::storage::encode(encoded, 5, &mut first).unwrap();
        kb_core::storage::encode(b"KBB6new format", 6, &mut second).unwrap();
        let saved = decode_pages(&first, &second).unwrap();
        assert_eq!(saved.slot, 0);
        assert_eq!(saved.generation, 5);
        assert_eq!(saved.bonds, bonds);
    }

    #[test]
    fn reusing_one_page_buffer_preserves_names_when_a_newer_record_is_invalid() {
        let mut source = Records::default().inserting(&bond(1));
        source.names[0] = Name::from_gap(b"Paired phone");
        let mut payload = [0; MAX_PAYLOAD_LEN];
        let mut page = [0; kb_core::storage::MAX_ENCODED_LEN];
        kb_core::storage::encode(encode_records(&source, &mut payload).unwrap(), 5, &mut page)
            .unwrap();
        let mut restored = Records::default();
        let current = restored.restore_page(&page, None);
        assert_eq!(current, Some(5));
        kb_core::storage::encode(b"KBB6broken", 6, &mut page).unwrap();
        assert_eq!(restored.restore_page(&page, current), None);
        assert_eq!(restored, source);
    }

    #[test]
    fn generation_wrap_selects_the_last_committed_bonds() {
        let mut payload = [0; 512];
        let mut first = [0; 528];
        let mut second = [0; 528];
        let original = expand([Some(bond(1)), None, None, None]);
        let encoded = encode(&original, &mut payload).unwrap();
        kb_core::storage::encode(encoded, u32::MAX, &mut first).unwrap();
        let expected = expand([Some(bond(2)), None, None, None]);
        let encoded = encode(&expected, &mut payload).unwrap();
        kb_core::storage::encode(encoded, 0, &mut second).unwrap();
        assert_eq!(decode_pages(&first, &second).unwrap().bonds, expected);
    }

    #[test]
    fn committed_empty_record_clears_bonds_before_old_page_is_erased() {
        let mut payload = [0; 512];
        let mut first = [0xff; 528];
        let mut second = [0xff; 528];
        let records = Records::default().inserting(&bond(1));
        let encoded = encode_records(&records, &mut payload).unwrap();
        kb_core::storage::encode(encoded, 7, &mut first).unwrap();
        let cleared = Records::default();
        let encoded = encode_records(&cleared, &mut payload).unwrap();
        kb_core::storage::encode(encoded, 8, &mut second).unwrap();

        let selected = decode_pages(&first, &second).unwrap();
        assert_eq!(selected.bonds, cleared.bonds);
        assert_eq!(selected.clients, cleared.clients);

        second[..kb_core::storage::COMMIT_LEN].fill(0xff);
        assert_eq!(decode_pages(&first, &second).unwrap().bonds, records.bonds);
    }

    fn client_table() -> trouble_host::prelude::ClientAttTable {
        let mut builder = trouble_host::prelude::ClientAttTable::builder();
        for handle in [10, 20, 30, 40] {
            builder.push(handle, 3, false);
        }
        let mut table = builder.build();
        table.write(10, 0, &[1, 0, 0]).unwrap();
        table
    }

    #[test]
    fn all_bonds_and_full_client_tables_fit_the_flash_payload() {
        let mut records = Records::default();
        let table = client_table();
        assert_eq!(table.raw().len(), CLIENT_CAPACITY);
        for index in 0..MAX_BONDS {
            let bond = bond(index as u8);
            records = records.inserting(&bond);
            records.names[index] = Name::from_gap(&[b'W'; 248]);
            assert!(
                records
                    .set_client(&bond.identity, u32::MAX, table.raw())
                    .unwrap()
            );
        }
        let mut bytes = [0; MAX_PAYLOAD_LEN];
        let payload = encode_records(&records, &mut bytes).unwrap();
        assert_eq!(decode_records(payload).unwrap(), records);
        for end in 0..payload.len() {
            assert!(decode_records(&payload[..end]).is_err());
        }
    }

    #[test]
    fn unnamed_profiles_use_identity_addresses_until_paired_again() {
        let host = bond(10);
        let mut original = Records::default().inserting(&host);
        original
            .set_client(&host.identity, 17, client_table().raw())
            .unwrap();
        let mut bytes = [0; MAX_PAYLOAD_LEN];
        bytes[..4].copy_from_slice(&UNNAMED_PREFIX);
        let length = postcard::to_slice(&(original.bonds, original.clients), &mut bytes[4..])
            .unwrap()
            .len();
        let mut records = decode_records(&bytes[..4 + length]).unwrap();
        assert_eq!(records.label(17).as_str(), "FFFFFFFFFF0A");
        assert_eq!(records.label(18).as_str(), "");
        for input in [b"".as_slice(), b"  \0", &[0xff]] {
            records.names[0] = Name::from_gap(input);
            assert_eq!(records.label(17).as_str(), "FFFFFFFFFF0A");
        }
        records.names[0] = Name::from_gap("Logan’s Pixel 6 Pro".as_bytes());
        let records = decode_records(encode_records(&records, &mut bytes).unwrap()).unwrap();
        assert_eq!(
            records.inserting(&host).label(17).as_str(),
            "Logan's Pixel 6 Pro"
        );
        let mut replaced = bond(11);
        replaced.identity = host.identity;
        replaced.ltk = LongTermKey(42);
        assert!(records.has_bond(&host));
        assert!(!records.has_bond(&replaced));
        assert_eq!(records.inserting(&replaced).names[0], Name::default());
        assert_eq!(Name::from_gap(b"Phone").as_str(), "Phone");
    }

    #[test]
    fn numbered_clients_keep_independent_peers_and_reject_other_bonds() {
        const LEGACY_HID: u32 = 0x5443_4849;
        let mut records = Records::default();
        let table = client_table();
        for slot in 0..5 {
            let host = bond(slot);
            let schema = LEGACY_HID + u32::from(slot);
            assert!(records.allows_client_peer(schema, &host.identity, false));
            if slot > 0 {
                assert!(!records.allows_client_peer(schema, &bond(0).identity, true));
                assert!(!records.allows_client_peer(schema, &bond(0).identity, false));
            }
            records = records.inserting(&host);
            records
                .set_client(&host.identity, schema, table.raw())
                .unwrap();
        }
        let mut bytes = [0; kb_core::storage::MAX_PAYLOAD_LEN];
        let reloaded = decode_records(encode_records(&records, &mut bytes).unwrap()).unwrap();
        for slot in 0..5 {
            let schema = LEGACY_HID + u32::from(slot);
            for host in 0..5 {
                assert_eq!(
                    reloaded.allows_client_peer(schema, &bond(host).identity, true),
                    host == slot
                );
            }
            assert!(!reloaded.allows_client_peer(schema, &bond(7).identity, false));
        }
    }

    #[test]
    fn client_tables_are_bound_to_peer_identity_and_server_schema() {
        let mut records = Records::default().inserting(&bond(1)).inserting(&bond(2));
        let table = client_table();
        records
            .set_client(&bond(1).identity, 17, table.raw())
            .unwrap();
        assert_eq!(
            records.client(&bond(1).identity, 17).unwrap().get(17),
            Some(table.raw())
        );
        assert_eq!(records.client_peer(17), Some(bond(1).identity));
        assert_eq!(records.client_peer(18), None);
        assert!(records.client(&bond(2).identity, 17).is_none());
        assert!(records.client(&bond(1).identity, 18).is_none());
        let mut repaired = bond(1);
        repaired.ltk = LongTermKey(1);
        assert!(
            records
                .inserting(&repaired)
                .client(&repaired.identity, 17)
                .is_none()
        );
    }

    #[test]
    fn migration_preserves_bonds_and_starts_without_client_subscriptions() {
        let bonds = expand([Some(bond(1)), None, None, None]);
        let mut bytes = [0; 512];
        let payload = encode(&bonds, &mut bytes).unwrap();
        let migrated = decode_records(payload).unwrap();
        assert_eq!(migrated.bonds, bonds);
        assert!(
            migrated
                .clients
                .iter()
                .all(|client| *client == ClientAttributes::default())
        );
    }

    #[test]
    fn four_peer_records_keep_client_attributes_when_migrated() {
        let old = [Some(bond(1)), None, Some(bond(2)), None];
        let table = ClientAttributes::new(17, client_table().raw()).unwrap();
        let clients = [
            table,
            ClientAttributes::default(),
            table,
            ClientAttributes::default(),
        ];
        let mut bytes = [0; MAX_PAYLOAD_LEN];
        bytes[..4].copy_from_slice(&LEGACY_RECORD_PREFIX);
        let len = postcard::to_slice(&(old.clone(), clients), &mut bytes[4..])
            .unwrap()
            .len()
            + 4;
        let migrated = decode_records(&bytes[..len]).unwrap();
        assert_eq!(migrated.bonds, expand(old));
        assert_eq!(migrated.clients[..4], clients);
        assert_eq!(migrated.clients[4..], [ClientAttributes::default(); 3]);
    }

    #[test]
    fn invalid_or_trailing_client_tables_are_rejected() {
        assert!(ClientAttributes::new(1, &[0xff; 32]).is_err());
        assert!(ClientAttributes::new(1, &[0; 5]).is_err());
        let mut records = Records::default().inserting(&bond(1));
        records.clients[0].length = 33;
        let mut bytes = [0; 512];
        let payload = encode_records(&records, &mut bytes).unwrap();
        assert!(decode_records(payload).is_err());
    }
}
