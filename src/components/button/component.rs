use dioxus::prelude::*;

#[component]
pub fn Button(
    #[props(default = false)] disabled: bool,
    #[props(default = "".to_string())] button_type: String,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        style { {include_str!("./style.css")} }

        button {
            disabled: disabled,
            class: button_type,
            onclick: move |event| {
                if let Some(f) = &onclick {
                    f.call(event);
                }
            },
            {children}
        }
    }
}
