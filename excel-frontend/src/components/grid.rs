use crate::components::cell::CellComponent;
use excel_core::{Spreadsheet, CellAddress};
use leptos::*;
use web_sys::KeyboardEvent;

#[component]
pub fn Grid(
    spreadsheet: ReadSignal<Spreadsheet>,
    selected_cell: ReadSignal<CellAddress>,
    set_selected_cell: WriteSignal<CellAddress>,
    set_formula_bar_value: WriteSignal<String>,
    update_cell: impl Fn(CellAddress, String) + Clone + 'static,
) -> impl IntoView {
    let visible_rows = 30;
    let visible_cols = 20;
    let (scroll_top, set_scroll_top) = create_signal(0);
    let (scroll_left, set_scroll_left) = create_signal(0);

    let handle_keydown = move |ev: KeyboardEvent| {
        let current = selected_cell.get();
        let new_addr = match ev.key().as_str() {
            "ArrowUp" if current.row > 0 => {
                CellAddress::new(current.row - 1, current.col)
            }
            "ArrowDown" => {
                CellAddress::new(current.row + 1, current.col)
            }
            "ArrowLeft" if current.col > 0 => {
                CellAddress::new(current.row, current.col - 1)
            }
            "ArrowRight" => {
                CellAddress::new(current.row, current.col + 1)
            }
            "Tab" => {
                CellAddress::new(current.row, current.col + 1)
            }
            "Enter" => {
                CellAddress::new(current.row + 1, current.col)
            }
            _ => return,
        };
        
        set_selected_cell(new_addr);
        
        spreadsheet.with(|sheet| {
            if let Some(cell) = sheet.get_cell(&new_addr) {
                set_formula_bar_value(cell.value.to_display_string());
            } else {
                set_formula_bar_value(String::new());
            }
        });
    };

    view! {
        <div 
            class="grid-container"
            tabindex="0"
            on:keydown=handle_keydown
        >
            <div class="grid-header">
                <div class="grid-corner"></div>
                {(0..visible_cols).map(|col| {
                    let col_index = col + scroll_left.get();
                    let addr = CellAddress::new(0, col_index);
                    view! {
                        <div class="grid-col-header">
                            {addr.to_a1().chars().filter(|c| c.is_alphabetic()).collect::<String>()}
                        </div>
                    }
                }).collect_view()}
            </div>
            
            <div class="grid-body">
                <div class="grid-row-headers">
                    {(0..visible_rows).map(|row| {
                        let row_index = row + scroll_top.get();
                        view! {
                            <div class="grid-row-header">{row_index + 1}</div>
                        }
                    }).collect_view()}
                </div>
                
                <div class="grid-cells">
                    {(0..visible_rows).map(|row| {
                        let row_index = row + scroll_top.get();
                        view! {
                            <div class="grid-row">
                                {(0..visible_cols).map(|col| {
                                    let col_index = col + scroll_left.get();
                                    let address = CellAddress::new(row_index, col_index);
                                    let update_cell_clone = update_cell.clone();
                                    
                                    view! {
                                        <CellComponent
                                            address=address
                                            spreadsheet=spreadsheet
                                            is_selected=move || selected_cell.get() == address
                                            on_select=move || {
                                                set_selected_cell(address);
                                                spreadsheet.with(|sheet| {
                                                    if let Some(cell) = sheet.get_cell(&address) {
                                                        set_formula_bar_value(cell.value.to_display_string());
                                                    } else {
                                                        set_formula_bar_value(String::new());
                                                    }
                                                });
                                            }
                                            on_update=move |value| update_cell_clone(address, value)
                                        />
                                    }
                                }).collect_view()}
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>
        </div>
    }
}