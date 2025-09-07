use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CellValue {
    Empty,
    Number(f64),
    Text(String),
    Formula(String),
    Boolean(bool),
    Error(String),
}

impl CellValue {
    pub fn to_display_string(&self) -> String {
        match self {
            CellValue::Empty => String::new(),
            CellValue::Number(n) => n.to_string(),
            CellValue::Text(s) => s.clone(),
            CellValue::Formula(f) => f.clone(),
            CellValue::Boolean(b) => b.to_string(),
            CellValue::Error(e) => format!("#ERR: {}", e),
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            CellValue::Number(n) => Some(*n),
            CellValue::Boolean(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CellAddress {
    pub row: usize,
    pub col: usize,
}

impl CellAddress {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    pub fn from_a1(a1: &str) -> Result<Self, String> {
        let mut col_str = String::new();
        let mut row_str = String::new();
        
        for ch in a1.chars() {
            if ch.is_ascii_alphabetic() {
                col_str.push(ch.to_ascii_uppercase());
            } else if ch.is_ascii_digit() {
                row_str.push(ch);
            }
        }
        
        let col = col_str.chars().fold(0, |acc, ch| {
            acc * 26 + (ch as usize - 'A' as usize + 1)
        }) - 1;
        
        let row = row_str.parse::<usize>()
            .map_err(|_| format!("Invalid row: {}", row_str))?
            .saturating_sub(1);
        
        Ok(Self { row, col })
    }

    pub fn to_a1(&self) -> String {
        let mut col_str = String::new();
        let mut col = self.col + 1;
        
        while col > 0 {
            col -= 1;
            col_str.insert(0, ((col % 26) as u8 + b'A') as char);
            col /= 26;
        }
        
        format!("{}{}", col_str, self.row + 1)
    }
}

impl fmt::Display for CellAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_a1())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    pub value: CellValue,
    pub computed_value: Option<CellValue>,
    pub style: CellStyle,
}

impl Cell {
    pub fn new(value: CellValue) -> Self {
        Self {
            value,
            computed_value: None,
            style: CellStyle::default(),
        }
    }

    pub fn empty() -> Self {
        Self::new(CellValue::Empty)
    }

    pub fn get_display_value(&self) -> &CellValue {
        self.computed_value.as_ref().unwrap_or(&self.value)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CellStyle {
    pub background_color: Option<String>,
    pub text_color: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl Default for TextAlign {
    fn default() -> Self {
        TextAlign::Left
    }
}