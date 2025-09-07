use crate::cell::{CellAddress, CellValue, Cell};
use evalexpr::{eval_with_context, HashMapContext, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct FormulaEngine {
}

impl FormulaEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn evaluate(&self, formula: &str, cells: &HashMap<CellAddress, Cell>) -> Result<CellValue, String> {
        let formula = formula.trim();
        
        if !formula.starts_with('=') {
            return Err("Formula must start with =".to_string());
        }
        
        let expr = &formula[1..];
        let processed_expr = self.process_cell_references(expr, cells)?;
        
        let mut context = HashMapContext::new();
        
        match eval_with_context(&processed_expr, &context) {
            Ok(Value::Float(f)) => Ok(CellValue::Number(f)),
            Ok(Value::Int(i)) => Ok(CellValue::Number(i as f64)),
            Ok(Value::Boolean(b)) => Ok(CellValue::Boolean(b)),
            Ok(Value::String(s)) => Ok(CellValue::Text(s)),
            Ok(_) => Err("Unsupported formula result type".to_string()),
            Err(e) => Err(e.to_string()),
        }
    }

    fn process_cell_references(&self, expr: &str, cells: &HashMap<CellAddress, Cell>) -> Result<String, String> {
        let mut result = expr.to_string();
        
        let re = regex::Regex::new(r"[A-Z]+\d+").unwrap();
        
        for cap in re.find_iter(expr) {
            let cell_ref = cap.as_str();
            if let Ok(addr) = CellAddress::from_a1(cell_ref) {
                let value = cells.get(&addr)
                    .map(|c| c.get_display_value())
                    .unwrap_or(&CellValue::Empty);
                
                let replacement = match value {
                    CellValue::Number(n) => n.to_string(),
                    CellValue::Boolean(b) => b.to_string(),
                    CellValue::Text(s) => format!("\"{}\"", s),
                    CellValue::Empty => "0".to_string(),
                    _ => "0".to_string(),
                };
                
                result = result.replace(cell_ref, &replacement);
            }
        }
        
        Ok(result)
    }

    pub fn parse_dependencies(&self, formula: &str) -> Vec<CellAddress> {
        let mut deps = Vec::new();
        
        if !formula.starts_with('=') {
            return deps;
        }
        
        let expr = &formula[1..];
        let re = regex::Regex::new(r"[A-Z]+\d+").unwrap();
        
        for cap in re.find_iter(expr) {
            if let Ok(addr) = CellAddress::from_a1(cap.as_str()) {
                deps.push(addr);
            }
        }
        
        deps
    }
}

impl serde::Serialize for FormulaEngine {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_unit()
    }
}

impl<'de> serde::Deserialize<'de> for FormulaEngine {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct FormulaEngineVisitor;
        
        impl<'de> serde::de::Visitor<'de> for FormulaEngineVisitor {
            type Value = FormulaEngine;
            
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("unit")
            }
            
            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(FormulaEngine::new())
            }
        }
        
        deserializer.deserialize_unit(FormulaEngineVisitor)
    }
}