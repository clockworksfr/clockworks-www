use dioxus::{document::eval, prelude::*};

#[derive(Clone, PartialEq)]
pub struct ActiveLinks {
    pub about: bool,
    pub skills: bool,
    pub portfolio: bool,
    pub contact: bool,
}

#[component]
pub fn Header() -> Element {
    let mut show_header = use_signal(|| false);
    let mut active_links = use_signal(|| ActiveLinks {
        about: true,
        skills: false,
        portfolio: false,
        contact: false,
    });
    
    // Effet pour écouter le scroll et afficher/masquer le header
    use_effect(move || {
        let mut eval_provider = eval(
            r#"
            const handler = () => {
                const shouldShow = window.pageYOffset > window.innerHeight * 0.65;
                dioxus.send(shouldShow);
            };
            window.addEventListener('scroll', handler);
            return () => window.removeEventListener('scroll', handler);
            "#
        );
        
        spawn(async move {
            loop {
                if let Ok(value) = eval_provider.recv::<bool>().await {
                    show_header.set(value);
                }
            }
        });
    });
    
    // Effet pour détecter quelle section est visible
    use_effect(move || {
        let mut eval_provider = eval(
            r#"
            const sections = ['about', 'skills', 'portfolio', 'contact'];
            const observer = new IntersectionObserver((entries) => {
                entries.forEach(entry => {
                    if (entry.isIntersecting) {
                        dioxus.send(entry.target.id);
                    }
                });
            }, {
                threshold: 0.3,
                rootMargin: '-100px 0px -200px 0px'
            });
            
            sections.forEach(id => {
                const element = document.getElementById(id);
                if (element) {
                    observer.observe(element);
                }
            });
            
            return () => observer.disconnect();
            "#
        );
        
        spawn(async move {
            loop {
                if let Ok(section_id) = eval_provider.recv::<String>().await {
                    active_links.write().about = section_id == "about";
                    active_links.write().skills = section_id == "skills";
                    active_links.write().portfolio = section_id == "portfolio";
                    active_links.write().contact = section_id == "contact";
                }
            }
        });
    });
    
    let links = active_links();
    
    rsx! {
        style { {include_str!("./style.css")} }
        
        div {
            id: "header",
            
            // Header fixe (toujours visible)
            div {
                class: "header",
                div {
                    class: "links",
                    div {
                        class: "link",
                        a {
                            href: "#contact",
                            title: "Contact",
                            "Contact"
                        }
                    }
                }
            }
            
            // Header sliding (apparaît au scroll)
            div {
                class: "header sliding",
                class: if !show_header() { "hidden" },
                
                div {
                    class: "logo",
                    a {
                        href: "#home",
                        img {
                            src: asset!("/assets/logo.svg"),
                            alt: "logo",
                            title: "logo",
                        }
                    }
                }
                
                div {
                    class: "links",
                    div {
                        class: "link",
                        a {
                            href: "#about",
                            title: "À propos",
                            class: if links.about && !links.skills { "active" },
                            "À propos"
                        }
                    }
                    div {
                        class: "link",
                        a {
                            href: "#skills",
                            title: "Compétences",
                            class: if links.skills && !links.portfolio { "active" },
                            "Compétences"
                        }
                    }
                    div {
                        class: "link",
                        a {
                            href: "#portfolio",
                            title: "Portfolio",
                            class: if links.portfolio && !links.contact { "active" },
                            "Portfolio"
                        }
                    }
                    div {
                        class: "link",
                        a {
                            href: "#contact",
                            title: "Contact",
                            class: if links.contact { "active" },
                            "Contact"
                        }
                    }
                }
            }
        }
    }
}
