use crate::cell::{Cell, CellAddress, CellValue};
use crate::formula::FormulaEngine;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spreadsheet {
    cells: HashMap<CellAddress, Cell>,
    columns: Vec<Column>,
    rows: Vec<Row>,
    formula_engine: FormulaEngine,
    #[serde(skip)]
    clipboard: Option<ClipboardData>,
}

impl Spreadsheet {
    pub fn new() -> Self {
        let mut columns = Vec::new();
        let mut rows = Vec::new();
        
        for i in 0..100 {
            columns.push(Column::new(i, 100));
            rows.push(Row::new(i, 25));
        }
        
        Self {
            cells: HashMap::new(),
            columns,
            rows,
            formula_engine: FormulaEngine::new(),
            clipboard: None,
        }
    }

    pub fn get_cell(&self, address: &CellAddress) -> Option<&Cell> {
        self.cells.get(address)
    }

    pub fn get_cell_mut(&mut self, address: &CellAddress) -> Option<&mut Cell> {
        self.cells.get_mut(address)
    }

    pub fn set_cell(&mut self, address: CellAddress, value: CellValue) {
        let cell = self.cells.entry(address).or_insert_with(Cell::empty);
        cell.value = value.clone();
        
        if let CellValue::Formula(formula) = &value {
            match self.formula_engine.evaluate(formula, &self.cells) {
                Ok(result) => cell.computed_value = Some(result),
                Err(e) => cell.computed_value = Some(CellValue::Error(e)),
            }
        } else {
            cell.computed_value = None;
        }
        
        self.recalculate_dependents(address);
    }

    pub fn copy_cells(&mut self, selection: &[(CellAddress, CellAddress)]) {
        let mut data = Vec::new();
        
        for (start, end) in selection {
            let mut range_data = Vec::new();
            for row in start.row..=end.row {
                let mut row_data = Vec::new();
                for col in start.col..=end.col {
                    let addr = CellAddress::new(row, col);
                    let cell = self.cells.get(&addr).cloned().unwrap_or_else(Cell::empty);
                    row_data.push(cell);
                }
                range_data.push(row_data);
            }
            data.push(range_data);
        }
        
        self.clipboard = Some(ClipboardData { data });
    }

    pub fn paste_cells(&mut self, target: CellAddress) {
        if let Some(clipboard) = &self.clipboard {
            for (range_idx, range) in clipboard.data.iter().enumerate() {
                for (row_idx, row) in range.iter().enumerate() {
                    for (col_idx, cell) in row.iter().enumerate() {
                        let addr = CellAddress::new(
                            target.row + row_idx,
                            target.col + col_idx
                        );
                        self.cells.insert(addr, cell.clone());
                    }
                }
            }
            self.recalculate_all();
        }
    }

    pub fn fill_down(&mut self, start: CellAddress, end_row: usize) {
        if let Some(cell) = self.cells.get(&start).cloned() {
            for row in (start.row + 1)..=end_row {
                let addr = CellAddress::new(row, start.col);
                let mut new_cell = cell.clone();
                
                if let CellValue::Formula(formula) = &cell.value {
                    new_cell.value = CellValue::Formula(
                        self.adjust_formula_references(formula, row - start.row)
                    );
                }
                
                self.cells.insert(addr, new_cell);
            }
            self.recalculate_all();
        }
    }

    pub fn sort_range(&mut self, start: CellAddress, end: CellAddress, col: usize, ascending: bool) {
        let mut rows_data: Vec<Vec<Cell>> = Vec::new();
        
        for row in start.row..=end.row {
            let mut row_data = Vec::new();
            for col in start.col..=end.col {
                let addr = CellAddress::new(row, col);
                row_data.push(self.cells.get(&addr).cloned().unwrap_or_else(Cell::empty));
            }
            rows_data.push(row_data);
        }
        
        rows_data.sort_by(|a, b| {
            let sort_col_idx = col - start.col;
            let a_val = &a.get(sort_col_idx).map(|c| c.get_display_value()).unwrap_or(&CellValue::Empty);
            let b_val = &b.get(sort_col_idx).map(|c| c.get_display_value()).unwrap_or(&CellValue::Empty);
            
            let cmp = match (a_val, b_val) {
                (CellValue::Number(a), CellValue::Number(b)) => a.partial_cmp(b).unwrap(),
                (CellValue::Text(a), CellValue::Text(b)) => a.cmp(b),
                _ => std::cmp::Ordering::Equal,
            };
            
            if ascending { cmp } else { cmp.reverse() }
        });
        
        for (row_idx, row_data) in rows_data.iter().enumerate() {
            for (col_idx, cell) in row_data.iter().enumerate() {
                let addr = CellAddress::new(start.row + row_idx, start.col + col_idx);
                self.cells.insert(addr, cell.clone());
            }
        }
    }

    fn recalculate_dependents(&mut self, _changed: CellAddress) {
        self.recalculate_all();
    }

    fn recalculate_all(&mut self) {
        for cell in self.cells.values_mut() {
            if let CellValue::Formula(formula) = &cell.value {
                match self.formula_engine.evaluate(formula, &self.cells) {
                    Ok(result) => cell.computed_value = Some(result),
                    Err(e) => cell.computed_value = Some(CellValue::Error(e)),
                }
            }
        }
    }

    fn adjust_formula_references(&self, formula: &str, row_offset: usize) -> String {
        formula.to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Column {
    index: usize,
    width: u32,
}

impl Column {
    fn new(index: usize, width: u32) -> Self {
        Self { index, width }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Row {
    index: usize,
    height: u32,
}

impl Row {
    fn new(index: usize, height: u32) -> Self {
        Self { index, height }
    }
}

#[derive(Debug, Clone)]
struct ClipboardData {
    data: Vec<Vec<Vec<Cell>>>,
}