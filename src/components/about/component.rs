use dioxus::prelude::*;
use crate::components::button::*;
use web_sys::wasm_bindgen::JsCast;
use dioxus::document::eval;

#[component]
pub fn About() -> Element {
    let mut line1_visible = use_signal(|| false);
    let mut line2_visible = use_signal(|| false);
    let mut line3_visible = use_signal(|| false);
    let mut line4_visible = use_signal(|| false);

    // Observer pour animer les lignes quand elles deviennent visibles
    use_effect(move || {
        let mut eval_provider = eval(
            r#"
            const observer = new IntersectionObserver((entries) => {
                entries.forEach(entry => {
                    const classList = Array.from(entry.target.classList);
                    let lineId = '';
                    
                    if (classList.includes('line1')) lineId = 'line1';
                    else if (classList.includes('line2')) lineId = 'line2';
                    else if (classList.includes('line3')) lineId = 'line3';
                    else if (classList.includes('line4')) lineId = 'line4';
                    
                    if (lineId) {
                        dioxus.send({
                            line: lineId,
                            visible: entry.isIntersecting
                        });
                    }
                });
            }, {
                threshold: 0.05,
                rootMargin: '50px 0px 50px 0px'
            });
            
            setTimeout(() => {
                const lines = document.querySelectorAll('#about .line');
                lines.forEach(line => {
                    observer.observe(line);
                });
            }, 200);
            
            return () => observer.disconnect();
            "#
        );
        
        spawn(async move {
            loop {
                if let Ok(data) = eval_provider.recv::<serde_json::Value>().await {
                    if let (Some(line), Some(visible)) = (
                        data.get("line").and_then(|v| v.as_str()),
                        data.get("visible").and_then(|v| v.as_bool())
                    ) {
                        match line {
                            "line1" => line1_visible.set(visible),
                            "line2" => line2_visible.set(visible),
                            "line3" => line3_visible.set(visible),
                            "line4" => line4_visible.set(visible),
                            _ => {}
                        }
                    }
                }
            }
        });
    });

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
            id: "about",
            class: "about",
            
            // Line 1
            div { 
                class: "line line1",
                class: if line1_visible() { "animate" },
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    version: "1.1",
                    x: "0px",
                    y: "0px",
                    view_box: "0 0 1000 1000",
                    path {
                        id: "line1",
                        fill_opacity: "0",
                        stroke_width: "0.5",
                        stroke: "#1A5F51",
                        d: "M0.5,30 0.5,0.5 200,0.5"
                    }
                }
            }
            div { 
                class: "lineText lineText1",
                "data-aos": "fade-left",
                "Simon Dupont"
                br {}
                "36 ans"
            }

            // Line 2
            div { 
                class: "line line2",
                class: if line2_visible() { "animate" },
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    version: "1.1",
                    x: "0px",
                    y: "0px",
                    view_box: "0 0 1000 1000",
                    path {
                        id: "line2",
                        fill_opacity: "0",
                        stroke_width: "0.5",
                        stroke: "#1A5F51",
                        d: "M0,0 85,48 85,180 120,180"
                    }
                }
            }
            div { 
                class: "lineText lineText2",
                "data-aos": "fade-left",
                "Head of Engineering"
                br {}
                "Gestion de projet & d'équipes"
                br {}
                "DevOps"
                br {}
                "Kubernetes, ArgoCD, Helm & more"
                br {}
                "Développeur Full-Stack"
                br {}
                "Angular, NestJS, Rust & more"
            }

            // Line 3
            div { 
                class: "line line3",
                class: if line3_visible() { "animate" },
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    version: "1.1",
                    x: "0px",
                    y: "0px",
                    view_box: "0 0 1000 1000",
                    path {
                        id: "line3",
                        fill_opacity: "0",
                        stroke_width: "0.5",
                        stroke: "#1A5F51",
                        d: "M70,0.5 0.5,40 0.5,60"
                    }
                }
            }
            div { 
                class: "lineText lineText3",
                "data-aos": "fade-up",
                "Basé à Biarritz, originaire de Lille !"
            }

            // Line 4
            div { 
                class: "line line4",
                class: if line4_visible() { "animate" },
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    version: "1.1",
                    x: "0px",
                    y: "0px",
                    view_box: "0 0 1000 1000",
                    path {
                        id: "line4",
                        fill_opacity: "0",
                        stroke_width: "0.5",
                        stroke: "#1A5F51",
                        d: "M120,172 65,140 65,0.5 40,0.5"
                    }
                }
            }
            div { 
                class: "lineText lineText4",
                "data-aos": "fade-right",
                Button {
                    button_type: "accent".to_string(),
                    onclick: download_resume,
                    "Télécharger mon CV"
                }
            }

            // Hexagone avec photo
            div {
                "data-aos": "fade-up",
                div { 
                    class: "hexagon",
                    div { 
                        class: "hexagon-in1",
                        div { 
                            class: "hexagon-in2",
                            style: format!("background-image: url('{}')", asset!("/assets/simon.jpg"))
                        }
                    }
                }
            }
        }
    }
}
