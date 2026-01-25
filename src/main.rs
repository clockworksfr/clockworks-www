use dioxus::prelude::*;

mod components;
use crate::components::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let aos_init = r#"setTimeout(function() {
        AOS.init({disable: 'phone'});
    }, 500);"#;

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: "https://unpkg.com/aos@2.3.1/dist/aos.css" }
        document::Script { src: "https://unpkg.com/aos@2.3.1/dist/aos.js" }
        MainComponent {}
        script {
            "{aos_init}"
        }
    }
}

#[component]
pub fn MainComponent() -> Element {
    rsx! {
        div {
            id: "app",
            Header {}
            Home {}
            About {}
            Skills {}
            Portfolio {}
            Contact {}
            Footer {}
        }
    }
}
