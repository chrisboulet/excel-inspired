use excel_core::{Spreadsheet, CellAddress, CellValue};
use leptos::*;
use web_sys::MouseEvent;

#[component]
pub fn CellComponent(
    address: CellAddress,
    spreadsheet: ReadSignal<Spreadsheet>,
    is_selected: impl Fn() -> bool + 'static,
    on_select: impl Fn() + Clone + 'static,
    on_update: impl Fn(String) + Clone + 'static,
) -> impl IntoView {
    let (editing, set_editing) = create_signal(false);
    let (edit_value, set_edit_value) = create_signal(String::new());

    let cell_value = move || {
        spreadsheet.with(|sheet| {
            sheet.get_cell(&address)
                .map(|cell| cell.get_display_value().to_display_string())
                .unwrap_or_default()
        })
    };

    let cell_class = move || {
        let mut classes = vec!["grid-cell"];
        if is_selected() {
            classes.push("selected");
        }
        if editing.get() {
            classes.push("editing");
        }
        classes.join(" ")
    };

    let handle_click = {
        let on_select = on_select.clone();
        move |_: MouseEvent| {
            on_select();
            if !editing.get() {
                set_edit_value(cell_value());
            }
        }
    };

    let handle_double_click = move |_: MouseEvent| {
        set_editing(true);
        set_edit_value(cell_value());
    };

    let handle_blur = {
        let on_update = on_update.clone();
        move || {
            if editing.get() {
                on_update(edit_value.get());
                set_editing(false);
            }
        }
    };

    let handle_keydown = {
        let on_update = on_update.clone();
        move |ev: web_sys::KeyboardEvent| {
            if ev.key() == "Enter" {
                on_update(edit_value.get());
                set_editing(false);
            } else if ev.key() == "Escape" {
                set_editing(false);
            }
        }
    };

    view! {
        <div 
            class=cell_class
            on:click=handle_click
            on:dblclick=handle_double_click
        >
            {move || {
                if editing.get() {
                    view! {
                        <input
                            type="text"
                            class="cell-editor"
                            value=edit_value
                            on:input=move |ev| set_edit_value(event_target_value(&ev))
                            on:blur=handle_blur
                            on:keydown=handle_keydown
                            autofocus
                        />
                    }.into_view()
                } else {
                    view! {
                        <span class="cell-value">{cell_value}</span>
                    }.into_view()
                }
            }}
        </div>
    }
}