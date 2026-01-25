use dioxus::prelude::*;
use dioxus::document::eval;

#[component]
pub fn Hexagon(
    hexagon_title: Vec<String>,
    hexagon_icon: Asset,
    hexagon_details: Vec<String>,
) -> Element {
    let mut is_visible = use_signal(|| false);
    
    // Observer pour animer l'hexagone quand il devient visible
    use_effect(move || {
        let mut eval_provider = eval(
            r#"
            const observer = new IntersectionObserver((entries) => {
                entries.forEach(entry => {
                    if (entry.target.classList.contains('hexagon')) {
                        dioxus.send(entry.isIntersecting);
                    }
                });
            }, {
                threshold: 0.1,
                rootMargin: '50px 0px 50px 0px'
            });
            
            setTimeout(() => {
                const hexagons = document.querySelectorAll('.hexagon');
                hexagons.forEach(hex => observer.observe(hex));
            }, 200);
            
            return () => observer.disconnect();
            "#
        );
        
        spawn(async move {
            loop {
                if let Ok(visible) = eval_provider.recv::<bool>().await {
                    is_visible.set(visible);
                }
            }
        });
    });
    
    rsx! {
        style { {include_str!("./style.css")} }
        
        div { 
            class: "hexagon",
            
            // Icon
            img {
                src: hexagon_icon,
                title: "Icon",
                alt: "Icon",
                "data-aos": "fade-up"
            }
            
            // Title SVG with animation
            div {
                class: "title",
                class: if is_visible() { "animate" },
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    version: "1.1",
                    x: "-0px",
                    y: "0px",
                    view_box: "-1 -1 204 236",
                    
                    path {
                        id: "line1",
                        fill_opacity: "0",
                        stroke_width: "0.5",
                        stroke: "#1A5F51",
                        style: "stroke-linejoin: round;",
                        d: "M101,0c-1.1,0-2.1,0.3-3.1,0.8L3.1,55.6C1.2,56.7,0,58.7,0,60.9v109.5c0,2.2,1.2,4.2,3.1,5.3l94.8,54.8c1,0.5,2,0.8,3.1,0.8s2.1-0.3,3.1-0.8l94.8-54.8c1.9-1.1,3.1-3.1,3.1-5.3V60.9c0-2.2-1.2-4.2-3.1-5.3L104.1,0.8C103.1,0.3,102.1,0,101,0L101,0z"
                    }
                    
                    // Title text lines
                    if hexagon_title.len() > 0 {
                        text {
                            fill: "#1A5F51",
                            text_anchor: "middle",
                            x: "102",
                            y: "150",
                            "{hexagon_title[0]}"
                        }
                    }
                    if hexagon_title.len() > 1 {
                        text {
                            fill: "#1A5F51",
                            text_anchor: "middle",
                            x: "102",
                            y: "165",
                            "{hexagon_title[1]}"
                        }
                    }
                    if hexagon_title.len() > 2 {
                        text {
                            fill: "#1A5F51",
                            text_anchor: "middle",
                            x: "102",
                            y: "180",
                            "{hexagon_title[2]}"
                        }
                    }
                }
            }
            
            // Details SVG (hover state)
            svg {
                class: "details",
                xmlns: "http://www.w3.org/2000/svg",
                version: "1.1",
                x: "-0px",
                y: "0px",
                view_box: "-1 -1 204 236",
                
                path {
                    id: "line1",
                    fill_opacity: "1",
                    fill: "#1A5F51",
                    stroke_width: "0.5",
                    stroke: "#1A5F51",
                    style: "stroke-linejoin: round;",
                    d: "M101,0c-1.1,0-2.1,0.3-3.1,0.8L3.1,55.6C1.2,56.7,0,58.7,0,60.9v109.5c0,2.2,1.2,4.2,3.1,5.3l94.8,54.8c1,0.5,2,0.8,3.1,0.8s2.1-0.3,3.1-0.8l94.8-54.8c1.9-1.1,3.1-3.1,3.1-5.3V60.9c0-2.2-1.2-4.2-3.1-5.3L104.1,0.8C103.1,0.3,102.1,0,101,0L101,0z"
                }
                
                // Details text lines
                for (i, detail) in hexagon_details.iter().enumerate() {
                    text {
                        fill: "#FFF",
                        text_anchor: "middle",
                        x: "102",
                        y: "{90 + i * 15}",
                        "{detail}"
                    }
                }
            }
        }
    }
}
