use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
    rsx! {
        style { {include_str!("./style.css")} }
        
        div { 
            id: "footer",
            class: "footer",
            
            div {
                "Copyright © 2026, Simon Dupont."
            }
            
            div {
                class: "icons",
                "Icons made by "
                a {
                    href: "https://www.flaticon.com/authors/freepik",
                    title: "Freepik",
                    "Freepik"
                }
                ", "
                a {
                    href: "https://www.flaticon.com/authors/eucalyp",
                    title: "Eucalyp",
                    "Eucalyp"
                }
                ", "
                a {
                    href: "https://www.flaticon.com/authors/pixel-perfect",
                    title: "Pixel perfect",
                    "Pixel perfect"
                }
                " and "
                a {
                    href: "https://www.flaticon.com/authors/kiranshastry",
                    title: "Kiranshastry",
                    "Kiranshastry"
                }
                " from "
                a {
                    href: "https://www.flaticon.com/",
                    title: "Flaticon",
                    "www.flaticon.com"
                }
            }

            div {
                class: "additional",
                span {
                    "Fait avec "
                    a {
                        href: "https://www.rust-lang.org/",
                        target: "_blank",
                        "Rust",
                    }
                    ", avec l'aide de "
                    a {
                        href: "https://dioxuslabs.com/",
                        target: "_blank",
                        "Dioxus",
                    }
                    "!"
                }
            }
        }
    }
}
