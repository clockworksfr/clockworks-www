use dioxus::prelude::*;
use crate::components::hexagon::*;

#[component]
pub fn Skills() -> Element {
    rsx! {
        style { {include_str!("./style.css")} }
        
        div { 
            id: "skills",
            class: "skills",
            
            // Première rangée
            div {
                class: "row",
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "Gestion de projet".to_string(),
                            "& d'équipes".to_string()
                        ],
                        hexagon_details: vec![
                            "Management d'équipe".to_string(),
                            "Process & qualité".to_string(),
                            "Scrum, Kanban".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/scrum.svg")
                    }
                }
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "Développement Web".to_string()
                        ],
                        hexagon_details: vec![
                            "Angular".to_string(),
                            "VueJS".to_string(),
                            "Node.js".to_string(),
                            "Dioxus (Rust)".to_string(),
                            "Symfony".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/coding.svg")
                    }
                }
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "API".to_string()
                        ],
                        hexagon_details: vec![
                            "NestJS".to_string(),
                            "Dioxus (Rust)".to_string(),
                            "Symfony".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/api.svg")
                    }
                }
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "Administration".to_string(),
                            "Système".to_string()
                        ],
                        hexagon_details: vec![
                            "Serveurs Linux".to_string(),
                            "Kubernetes".to_string(),
                            "ArgoCD".to_string(),
                            "Helm".to_string(),
                            "Terraform".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/server.svg")
                    }
                }
            }
            
            // Deuxième rangée
            div {
                class: "row",
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "Docker".to_string()
                        ],
                        hexagon_details: vec![
                            "Docker Compose".to_string(),
                            "Docker Swarm".to_string(),
                            "Portainer".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/docker.svg")
                    }
                }
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "Bases de données".to_string()
                        ],
                        hexagon_details: vec![
                            "PostgreSQL".to_string(),
                            "MySQL".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/database.svg")
                    }
                }
                div {
                    Hexagon {
                        hexagon_title: vec![
                            "Accompagnement".to_string(),
                            "&".to_string(),
                            "Maintenance".to_string()
                        ],
                        hexagon_details: vec![
                            "Conseils, mises à jour".to_string(),
                            "et administration".to_string(),
                            "d'outils numériques".to_string(),
                            "...".to_string()
                        ],
                        hexagon_icon: asset!("/assets/icons/fix.svg")
                    }
                }
            }
        }
    }
}
