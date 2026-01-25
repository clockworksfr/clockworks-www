use dioxus::prelude::*;
use crate::components::portfolio_modal::*;

fn get_portfolio_data() -> Vec<(Asset, &'static str, &'static str, PortfolioData)> {
    vec![
        (
            asset!("/assets/portfolio/mydiabby.svg"),
            "myDiabby Healthcare",
            "MYDIABBY HEALTHCARE",
            PortfolioData {
                modal_title: "myDiabby Healthcare".to_string(),
                modal_text: "myDiabby Healthcare édite un dispositif médical de télésurveillance du diabète remboursé par l'assurance maladie. À partir de 2021, j'ai été Développeur Full-Stack puis DevOps et enfin actuellement Head of Engineering.<br/>Je suis responsable de l'équipe de développement, de l'infrastructure, des process de développement et du respect des normes et réglementations en vigueur dans le monde de la télémedcine.".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "AngularJS".to_string(), value: 0.9 },
                    PortfolioDetail { text: "Symfony 5+".to_string(), value: 0.9 },
                    PortfolioDetail { text: "Angular".to_string(), value: 0.6 },
                    PortfolioDetail { text: "NestJS".to_string(), value: 0.6 },
                    PortfolioDetail { text: "Administration système".to_string(), value: 0.9 },
                    PortfolioDetail { text: "Kubernetes".to_string(), value: 0.8 },
                    PortfolioDetail { text: "ArgoCD".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Helm".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Management / Responsable technique".to_string(), value: 1.0 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/nordnet.svg"),
            "Nordnet",
            "NORDNET",
            PortfolioData {
                modal_title: "Nordnet".to_string(),
                modal_text: "Depuis plus de deux ans, j'ai participé avec l'équipe front du développement et de la maintenance d'applications destinées à la relation client, tout en travaillant sur le décommissionnement de technologies obsolètes. La méthodologie y est Agile et y applique les concepts de sprint et de cérémonies.<br/>En parallèle, je participe également à la réalisation et la maintenance de microservices divers sous formes d'API.".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "AngularJS".to_string(), value: 0.4 },
                    PortfolioDetail { text: "Angular2+".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Symfony2".to_string(), value: 0.5 },
                    PortfolioDetail { text: "Symfony1".to_string(), value: 0.3 },
                    PortfolioDetail { text: "Symfony3+".to_string(), value: 0.2 },
                    PortfolioDetail { text: "Docker".to_string(), value: 0.5 },
                    PortfolioDetail { text: "Node.js/Nestjs".to_string(), value: 0.2 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/decathlon.svg"),
            "Decathlon",
            "DECATHLON",
            PortfolioData {
                modal_title: "Decathlon".to_string(),
                modal_text: "Durant plus d'un an dans cette entreprise, j'étais en charge du développement et de la maintenance de plusieurs sites internes : Un site de formation avec gestion de salles et de calendriers ainsi que des traitements analytiques pour générer des rapports statistiques.<br/>Un autre site était lui dédié à la communication interne sur les projets menés à travers toute l'entreprise dans le monde, il a été réalisé de zéro à partir des maquettes fournies.<br/>Enfin j'étais en charge de la maintenance et d'évolutions sur un outil utilisé par les équipes logistiques.<br/>J'ai également procédé à la maintenance d'affichages électroniques de salles de formation.".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "AngularJS".to_string(), value: 0.8 },
                    PortfolioDetail { text: "Symfony2".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Zend V1".to_string(), value: 0.1 },
                    PortfolioDetail { text: "Docker".to_string(), value: 0.2 },
                    PortfolioDetail { text: "Gestion de projet".to_string(), value: 0.3 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/whitedev.png"),
            "WhiteDev",
            "WHITEDEV",
            PortfolioData {
                modal_title: "WhiteDev".to_string(),
                modal_text: "C'est grâce à WhiteDev que j'en suis là aujourd'hui. Ils m'ont formé et accompagné durant mes premières années d'expérience, et m'ont trouvé des missions qui me correspondent parfaitement !".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "Angular".to_string(), value: 0.4 },
                    PortfolioDetail { text: "Docker".to_string(), value: 0.8 },
                    PortfolioDetail { text: "Workshops divers".to_string(), value: 0.5 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/lockated.svg"),
            "Lockated",
            "LOCKATED",
            PortfolioData {
                modal_title: "Lockated".to_string(),
                modal_text: "En collaboration avec Dyade et NSA, j'ai pris en charge le développement et la mise en ligne d'applications Angular et NestJS. Lockated est une application de jeux entièrement numériques et adaptable aux quiz, escape games ou encore blind tests !".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "Angular".to_string(), value: 0.8 },
                    PortfolioDetail { text: "NestJS".to_string(), value: 0.8 },
                    PortfolioDetail { text: "Administration système".to_string(), value: 0.6 },
                    PortfolioDetail { text: "Docker / Portainer / Traefik".to_string(), value: 0.7 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/antoine.svg"),
            "Classement Officiel et Scientifique des Villes de France",
            "ANTOINE",
            PortfolioData {
                modal_title: "Classement Officiel et Scientifique des Villes de France".to_string(),
                modal_text: "Site réalisé bénévolement pour les streams de classement des villes de France d'Antoine Daniel sur Twitch.".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "Angular".to_string(), value: 0.8 },
                    PortfolioDetail { text: "NestJS".to_string(), value: 0.8 },
                    PortfolioDetail { text: "Administration système".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Docker / Portainer / Traefik".to_string(), value: 0.7 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/curiosities.svg"),
            "Dr. Clockwork's Cabinet of Curiosities",
            "CURIOSITIES",
            PortfolioData {
                modal_title: "Dr.Clockworks's Cabinet of Curiosities".to_string(),
                modal_text: "Des curiosités ! <a href=\"https://curiosities.clockworks.fr\">Accessibles ici !</a>".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "Angular".to_string(), value: 0.8 },
                    PortfolioDetail { text: "Administration système".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Docker / Portainer / Traefik".to_string(), value: 0.7 },
                ],
            },
        ),
        (
            asset!("/assets/portfolio/celestin.png"),
            "Célestin",
            "CELESTIN",
            PortfolioData {
                modal_title: "Célestin".to_string(),
                modal_text: "Brasserie artisanale lilloise, CÉLESTIN me fait confiance depuis plusieurs années maintenant pour administrer, maintenir et mettre à jour le site web de vitrine et de vente en ligne. Je propose également mes services d'accompagnement et de conseil aux outils numériques.".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "Wordpress".to_string(), value: 0.5 },
                    PortfolioDetail { text: "Conseil et accompagnement".to_string(), value: 0.4 },
                    PortfolioDetail { text: "Formations".to_string(), value: 0.2 },
                    PortfolioDetail { text: "Docker / Portainer / Traefik".to_string(), value: 0.7 },
                ],
            },
        ),
        (
            asset!("/assets/logo.svg"),
            "ClockWorks",
            "CLOCKWORKS",
            PortfolioData {
                modal_title: "ClockWorks (ce site)".to_string(),
                modal_text: "J'ai réalisé ce site sur mon temps libre grâce à des maquettes réalisées par Julie Legrand, c'était l'occasion pour moi de découvrir le framework VueJS (la première version) puis Dioxus et Rust actuellement !<br/>En parallèle, à titre personnel, j'administre également deux serveurs comportant plusieurs applications personnelles ou pour mes proches, ce qui m'a permis d'en apprendre plus sur d'autres langages et aspects du monde du web.".to_string(),
                modal_details: vec![
                    PortfolioDetail { text: "VueJS".to_string(), value: 0.2 },
                    PortfolioDetail { text: "Dioxus".to_string(), value: 0.3 },
                    PortfolioDetail { text: "Rust".to_string(), value: 0.3 },
                    PortfolioDetail { text: "Angular".to_string(), value: 0.7 },
                    PortfolioDetail { text: "NestJS".to_string(), value: 0.7 },
                    PortfolioDetail { text: "Administration système".to_string(), value: 0.8 },
                    PortfolioDetail { text: "TrueNAS".to_string(), value: 0.7 },
                ],
            },
        ),
    ]
}

#[component]
pub fn Portfolio() -> Element {
    let mut selected_project = use_signal(|| None::<PortfolioData>);
    
    let portfolio_items = get_portfolio_data();
    
    rsx! {
        style { {include_str!("./style.css")} }
        
        div { 
            id: "portfolio",
            class: "portfolio",
            
            for (image, title, _key, data) in portfolio_items.iter() {
                img {
                    src: *image,
                    title: "{title}",
                    alt: "{title}",
                    onclick: {
                        let data = data.clone();
                        move |_| {
                            selected_project.set(Some(data.clone()));
                        }
                    }
                }
            }
            
            if let Some(project) = selected_project() {
                PortfolioModal {
                    modal_title: project.modal_title.clone(),
                    modal_text: project.modal_text.clone(),
                    modal_details: project.modal_details.clone(),
                    on_close: move |_| {
                        selected_project.set(None);
                    }
                }
            }
        }
    }
}
