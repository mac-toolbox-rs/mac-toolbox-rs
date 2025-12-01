//! Resource fork builder with binary serialization.
//!
//! This module implements the Classic Mac OS resource fork binary format.
//! The format consists of:
//! - Header (256 bytes)
//! - Resource data section
//! - Resource map section

use std::collections::BTreeMap;
use std::io::{self, Cursor, Write};

use crate::format::WriteBigEndian;
use crate::resource::{Resource, TypeCode};

/// Builder for creating resource fork binary data.
#[derive(Debug, Default)]
pub struct ResourceFork {
    /// Resources grouped by type code.
    resources: BTreeMap<TypeCode, Vec<Resource>>,
}

impl ResourceFork {
    /// Create a new empty resource fork builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a resource to the fork.
    pub fn add(&mut self, resource: Resource) -> &mut Self {
        self.resources
            .entry(resource.type_code)
            .or_default()
            .push(resource);
        self
    }

    /// Add multiple resources to the fork.
    pub fn add_all(&mut self, resources: impl IntoIterator<Item = Resource>) -> &mut Self {
        for resource in resources {
            self.add(resource);
        }
        self
    }

    /// Build the binary resource fork data.
    pub fn build(&self) -> io::Result<Vec<u8>> {
        // First, build the data section and track offsets
        let mut data_section = Vec::new();
        let mut data_offsets: BTreeMap<(TypeCode, i16), u32> = BTreeMap::new();

        for (type_code, resources) in &self.resources {
            for resource in resources {
                let offset = data_section.len() as u32;
                data_offsets.insert((*type_code, resource.id), offset);

                // Each resource entry: 4-byte length + data
                data_section.write_u32(resource.data.len() as u32)?;
                data_section.write_all(&resource.data)?;
            }
        }

        // Build the name list and track name offsets
        let mut name_list = Vec::new();
        let mut name_offsets: BTreeMap<(TypeCode, i16), u16> = BTreeMap::new();

        for (type_code, resources) in &self.resources {
            for resource in resources {
                if let Some(name) = &resource.name {
                    let offset = name_list.len() as u16;
                    name_offsets.insert((*type_code, resource.id), offset);
                    name_list.write_pstring(name)?;
                }
            }
        }

        // Build the type list and reference lists
        let mut type_list = Vec::new();
        let mut ref_lists = Vec::new();

        // Number of types minus 1
        let num_types = self.resources.len() as u16;
        type_list.write_u16(num_types.wrapping_sub(1))?;

        // Calculate where reference lists start (after type list header + type entries)
        // Type list: 2 bytes (count) + 8 bytes per type
        let type_list_header_size = 2 + 8 * num_types as usize;

        let mut ref_list_offset = type_list_header_size as u16;

        for (type_code, resources) in &self.resources {
            // Type entry: 4 bytes type + 2 bytes count-1 + 2 bytes ref list offset
            type_list.write_all(type_code)?;
            type_list.write_u16((resources.len() as u16).wrapping_sub(1))?;
            type_list.write_u16(ref_list_offset)?;

            // Build reference list for this type
            for resource in resources {
                // Reference entry: 12 bytes total
                ref_lists.write_i16(resource.id)?;

                // Name offset (-1 if no name)
                let name_offset = name_offsets
                    .get(&(*type_code, resource.id))
                    .copied()
                    .map(|o| o as i16)
                    .unwrap_or(-1);
                ref_lists.write_i16(name_offset)?;

                // Attributes (1 byte) + data offset (3 bytes, 24-bit)
                ref_lists.write_u8(resource.attributes)?;
                let data_offset = data_offsets[&(*type_code, resource.id)];
                ref_lists.write_u24(data_offset)?;

                // Reserved (handle placeholder)
                ref_lists.write_u32(0)?;
            }

            ref_list_offset += (resources.len() * 12) as u16;
        }

        // Combine type list and reference lists
        let mut type_and_refs = type_list;
        type_and_refs.extend(ref_lists);

        // Build the resource map
        let mut map = Vec::new();

        // Map header (copied from file header, will be filled later)
        // We'll write placeholder values here, they get overwritten below
        map.write_zeroes(16)?; // Copy of header first 16 bytes
        map.write_u32(0)?; // Reserved (next resource map handle)
        map.write_u16(0)?; // File reference number
        map.write_u16(0)?; // Resource fork attributes

        // Offset to type list (from map start) - always 28
        let type_list_offset: u16 = 28;
        map.write_u16(type_list_offset)?;

        // Offset to name list (from map start)
        let name_list_offset = type_list_offset + type_and_refs.len() as u16;
        map.write_u16(name_list_offset)?;

        // Append type list, reference lists, and name list
        map.extend(type_and_refs);
        map.extend(name_list);

        // Now build the complete resource fork
        let data_offset: u32 = 256; // Header is always 256 bytes
        let map_offset: u32 = data_offset + data_section.len() as u32;
        let data_length: u32 = data_section.len() as u32;
        let map_length: u32 = map.len() as u32;

        // Update the map's copy of header
        let mut header_copy = Cursor::new(&mut map[0..16]);
        header_copy.write_u32(data_offset)?;
        header_copy.write_u32(map_offset)?;
        header_copy.write_u32(data_length)?;
        header_copy.write_u32(map_length)?;

        // Build final output
        let mut output = Vec::new();

        // Header (256 bytes)
        output.write_u32(data_offset)?;
        output.write_u32(map_offset)?;
        output.write_u32(data_length)?;
        output.write_u32(map_length)?;
        output.write_zeroes(240)?; // Reserved

        // Data section
        output.extend(data_section);

        // Map section
        output.extend(map);

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::types;

    #[test]
    fn test_empty_fork() {
        let fork = ResourceFork::new();
        let data = fork.build().unwrap();
        // Minimum size: 256 byte header + empty data + minimal map
        assert!(data.len() >= 256);
    }

    #[test]
    fn test_single_resource() {
        let mut fork = ResourceFork::new();
        fork.add(Resource::new(types::MENU, 128, vec![1, 2, 3, 4]));
        let data = fork.build().unwrap();

        // Verify header
        assert_eq!(&data[0..4], &[0, 0, 1, 0]); // Data offset = 256
    }

    #[test]
    fn test_resource_with_name() {
        let mut fork = ResourceFork::new();
        fork.add(Resource::with_name(
            types::MENU,
            128,
            "Apple Menu",
            vec![1, 2, 3, 4],
        ));
        let data = fork.build().unwrap();
        assert!(!data.is_empty());
    }

    #[test]
    fn test_multiple_types() {
        let mut fork = ResourceFork::new();
        fork.add(Resource::new(types::MENU, 128, vec![1, 2, 3, 4]));
        fork.add(Resource::new(types::MENU, 129, vec![5, 6, 7, 8]));
        fork.add(Resource::new(types::CFRG, 0, vec![9, 10, 11, 12]));
        let data = fork.build().unwrap();
        assert!(!data.is_empty());
    }
}
