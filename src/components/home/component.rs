use dioxus::prelude::*;
use crate::components::button::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        style { {include_str!("./style.css")} }
        
        div { 
            id: "home",
            class: "home",
            style: format!("background-image: url('{}')", asset!("/assets/bg.png")),
            img {
                class: "logo",
                src: asset!("/assets/logo.svg"),
                alt: "ClockWorks Logo",
                title: "ClockWorks Logo",
            }
            h2 {
                "Hey, je suis Simon"
            }
            h1 {
                "Head of Engineering / Consultant Dev & DevOps"
            }
            div {
                class: "buttons",
                a {
                    href: "#about",
                    Button {
                        "Plus d'infos"
                    }
                }
                a {
                    href: "#portfolio",
                    Button {
                        button_type: "accent".to_string(),
                        "Portfolio"
                    }
                }
            }
        }
    }
}
