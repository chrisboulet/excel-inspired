use crate::components::grid::Grid;
use excel_core::{Spreadsheet, CellAddress, CellValue};
use leptos::*;

#[component]
pub fn App() -> impl IntoView {
    let (spreadsheet, set_spreadsheet) = create_signal(Spreadsheet::new());
    let (selected_cell, set_selected_cell) = create_signal(CellAddress::new(0, 0));
    let (formula_bar_value, set_formula_bar_value) = create_signal(String::new());

    let update_cell = move |address: CellAddress, value: String| {
        set_spreadsheet.update(|sheet| {
            let cell_value = if value.starts_with('=') {
                CellValue::Formula(value)
            } else if let Ok(num) = value.parse::<f64>() {
                CellValue::Number(num)
            } else if value.is_empty() {
                CellValue::Empty
            } else {
                CellValue::Text(value)
            };
            sheet.set_cell(address, cell_value);
        });
    };

    view! {
        <div class="excel-app">
            <div class="toolbar">
                <button on:click=move |_| {
                    spreadsheet.with(|sheet| {
                        let mut sheet_clone = sheet.clone();
                        sheet_clone.copy_cells(&[(selected_cell.get(), selected_cell.get())]);
                        set_spreadsheet(sheet_clone);
                    });
                }>"Copy"</button>
                
                <button on:click=move |_| {
                    set_spreadsheet.update(|sheet| {
                        sheet.paste_cells(selected_cell.get());
                    });
                }>"Paste"</button>
                
                <button on:click=move |_| {
                    set_spreadsheet.update(|sheet| {
                        let addr = selected_cell.get();
                        sheet.fill_down(addr, addr.row + 10);
                    });
                }>"Fill Down"</button>
                
                <button on:click=move |_| {
                    set_spreadsheet.update(|sheet| {
                        let addr = selected_cell.get();
                        sheet.sort_range(
                            CellAddress::new(0, 0),
                            CellAddress::new(99, 99),
                            addr.col,
                            true
                        );
                    });
                }>"Sort Asc"</button>
                
                <button on:click=move |_| {
                    set_spreadsheet.update(|sheet| {
                        let addr = selected_cell.get();
                        sheet.sort_range(
                            CellAddress::new(0, 0),
                            CellAddress::new(99, 99),
                            addr.col,
                            false
                        );
                    });
                }>"Sort Desc"</button>
            </div>
            
            <div class="formula-bar">
                <span class="cell-reference">{move || selected_cell.get().to_a1()}</span>
                <input
                    type="text"
                    class="formula-input"
                    value=formula_bar_value
                    on:input=move |ev| {
                        set_formula_bar_value(event_target_value(&ev));
                    }
                    on:keydown=move |ev| {
                        if ev.key() == "Enter" {
                            update_cell(selected_cell.get(), formula_bar_value.get());
                        }
                    }
                />
            </div>
            
            <Grid
                spreadsheet=spreadsheet
                selected_cell=selected_cell
                set_selected_cell=set_selected_cell
                set_formula_bar_value=set_formula_bar_value
                update_cell=update_cell
            />
        </div>
    }
}