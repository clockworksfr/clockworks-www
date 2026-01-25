use dioxus::prelude::*;
use crate::components::button::*;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn Contact() -> Element {
    // Fonction pour télécharger le CV
    let download_resume = move |_| {
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Ok(link) = document.create_element("a") {
                    let link = link.dyn_into::<web_sys::HtmlAnchorElement>().unwrap();
                    link.set_href(&asset!("/assets/files/CV_Simon_Dupont.pdf").to_string());
                    link.set_download("CV_Simon_Dupont.pdf");
                    link.click();
                }
            }
        }
    };

    rsx! {
        style { {include_str!("./style.css")} }
        
        div { 
            id: "contact",
            class: "contact",
            
            div {
                h2 { "Contactez-moi !" }
                h3 { "Mes coordonnées sont dans mon CV :)" }
                div {
                    Button {
                        button_type: "accent".to_string(),
                        onclick: download_resume,
                        "Télécharger mon CV"
                    }
                }
            }
        }
    }
}
