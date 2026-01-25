use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct PortfolioDetail {
    pub text: String,
    pub value: f32,
}

#[derive(Clone, PartialEq)]
pub struct PortfolioData {
    pub modal_title: String,
    pub modal_text: String,
    pub modal_details: Vec<PortfolioDetail>,
}

#[component]
pub fn PortfolioModal(
    modal_title: String,
    modal_text: String,
    modal_details: Vec<PortfolioDetail>,
    on_close: EventHandler<()>,
) -> Element {
    let mut animated = use_signal(|| false);
    
    // Déclencher l'animation après un court délai
    use_effect(move || {
        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(100).await;
            animated.set(true);
        });
    });
    
    rsx! {
        style { {include_str!("./style.css")} }
        
        div {
            id: "portfolio-modal",
            class: "modal-overlay",
            onclick: move |_| on_close.call(()),
            
            div {
                class: "portfolio-modal",
                onclick: move |e| e.stop_propagation(),
                
                h2 { "{modal_title}" }
                
                p {
                    dangerous_inner_html: "{modal_text}"
                }
                
                if !modal_details.is_empty() {
                    ul {
                        for detail in modal_details.iter() {
                            li {
                                list_style_image: format!("url({})", asset!("/assets/bullet.svg")),
                                div {
                                    class: "progress-container",
                                    div {
                                        class: "progress-text",
                                        "{detail.text}"
                                    }
                                    div {
                                        class: "progress-bar-container",
                                        div {
                                            class: "progress-bar",
                                            class: if animated() { "animated" },
                                            style: if animated() { 
                                                format!("width: {}%", detail.value * 100.0)
                                            } else { 
                                                "width: 0%".to_string() 
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
