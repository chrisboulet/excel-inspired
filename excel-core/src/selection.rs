use crate::cell::CellAddress;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Selection {
    Single(CellAddress),
    Range(CellAddress, CellAddress),
    Multiple(Vec<(CellAddress, CellAddress)>),
}

impl Selection {
    pub fn new_single(address: CellAddress) -> Self {
        Selection::Single(address)
    }

    pub fn new_range(start: CellAddress, end: CellAddress) -> Self {
        Selection::Range(start, end)
    }

    pub fn contains(&self, address: &CellAddress) -> bool {
        match self {
            Selection::Single(addr) => addr == address,
            Selection::Range(start, end) => {
                address.row >= start.row && address.row <= end.row &&
                address.col >= start.col && address.col <= end.col
            }
            Selection::Multiple(ranges) => {
                ranges.iter().any(|(start, end)| {
                    address.row >= start.row && address.row <= end.row &&
                    address.col >= start.col && address.col <= end.col
                })
            }
        }
    }

    pub fn get_cells(&self) -> Vec<CellAddress> {
        match self {
            Selection::Single(addr) => vec![*addr],
            Selection::Range(start, end) => {
                let mut cells = Vec::new();
                for row in start.row..=end.row {
                    for col in start.col..=end.col {
                        cells.push(CellAddress::new(row, col));
                    }
                }
                cells
            }
            Selection::Multiple(ranges) => {
                let mut cells = Vec::new();
                for (start, end) in ranges {
                    for row in start.row..=end.row {
                        for col in start.col..=end.col {
                            cells.push(CellAddress::new(row, col));
                        }
                    }
                }
                cells
            }
        }
    }
}