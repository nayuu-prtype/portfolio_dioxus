use dioxus::{html::img, prelude::*};

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[route("/")]
    Home {},

    #[route("/projects")]
    Projects {},

    #[route("/certifications")]
    Certifications {},

    #[route("/social_media")]
    SocialMedia {},

    #[route("/technology")]
    Technology {},

    #[route("/experience")]
    Experience {},

    #[route("/contact")]
    Contact {},
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }
        
        Router::<Route> {}
    }
}

#[component]
fn Home() -> Element {
    rsx! {
        main {
            class: "bg-[#27272a] min-h-screen p-4",

            style {
                "@import url('https://fonts.googleapis.com/css2?family=Press+Start+2P&display=swap');"

                "@keyframes scale-up-center {{ 
                    0% {{ transform: scale(0.5); opacity: 0; }} 
                    100% {{ transform: scale(1); opacity: 1; }} 
                }}"
    
                "@keyframes wobble-infinito {{
                    0% {{ transform: rotate(0deg); }}
                    10% {{ transform: rotate(-4deg); }} /* Balança para a esquerda */
                    20% {{ transform: rotate(4deg); }}  /* Balança para a direita */
                    30% {{ transform: rotate(0deg); }} /* Volta para o centro e para */
                    100% {{ transform: rotate(0deg); }} /* Fica congelada aqui até o fim do loop */
                }}"
                "@keyframes suave-pulse {{ 0%, 100% {{ opacity: 1; }} 50% {{ opacity: 0.4; }} }}"
                "@keyframes scale-in-up {{
                    0% {{
                        transform: scale(0.6) translateY(100px);
                        opacity: 0;
                    }}
                    100% {{
                        transform: scale(1) translateY(0);
                        opacity: 1;
                    }}
                }}"
            }

            header {
                class: "flex justify-center ",

                h1 { class: "text-white font-(ole) font-mono text-xl ", "Portfólio" }
            }

            div {
                class: "flex flex-row justify-between w-full gap-6",

                aside { 
                    class: "flex flex-col w-1/3 h-full items-center",

                    img { class: "flex size-110 rounded-[60px] border-4 border-purple-900 object-cover m-8 animate-[scale-up-center_1.2s_ease-out_both,_wobble-infinito_4s_infinite_ease-in-out_2s]",
                          src: asset!("/assets/portrait.jpg")
                    }

                    h2 { class: "text-white text-lg", "Hii guys, my name is Daniel Lucas," }

                    p { class: "text-white text-base w-120 animate-[suave-pulse_5s_infinite_ease-in-out]", 
                        "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum" }

                }

                section { 
                    class: "grid grid-cols-2 gap-6 pt-8 px-8 w-2/3 h-200 font-['Press_Start_2P'] text-4xl",

                    Link { class: "flex items-center bg-neutral-200 rounded-[15px] border-6 border-purple-900 hover:scale-95 transition-all animate-[scale-in-up_1.0s_cubic-bezier(0.25,0.46,0.45,0.94)_both]",
                    to: Route::Projects {},
                    img { class: "size-40", src: asset!("/assets/folder.png") } "Projects" }
                    Link { class: "flex items-center bg-neutral-200 rounded-[15px] border-6 border-purple-900 hover:scale-95 transition-all animate-[scale-in-up_1.0s_cubic-bezier(0.25,0.46,0.45,0.94)_both]",
                    to: Route::Certifications {},
                    img { class: "size-40", src: asset!("/assets/certificade.png")}"Certificade" }
                    Link { class: "flex items-center gap-11 p-10 justify-start bg-neutral-200 rounded-[15px] border-6 border-purple-900 hover:scale-95 transition-all animate-[scale-in-up_1.0s_cubic-bezier(0.25,0.46,0.45,0.94)_both]",
                    to: Route::SocialMedia {},
                    img { class: "size-20", src: asset!("/assets/social.png") }"Social" }
                    Link { class: "flex items-center bg-neutral-200 rounded-[15px] border-6 border-purple-900 hover:scale-95 transition-all animate-[scale-in-up_1.0s_cubic-bezier(0.25,0.46,0.45,0.94)_both]",
                    to: Route::Technology {},
                    img { class: "size-40", src: asset!("/assets/laptop.png") }"Technology" }
                    Link { class: "flex items-center bg-neutral-200 rounded-[15px] border-6 border-purple-900 hover:scale-95 transition-all animate-[scale-in-up_1.0s_cubic-bezier(0.25,0.46,0.45,0.94)_both]",
                    to: Route::Experience {},
                    img { class: "size-40", src: asset!("/assets/card.png") } "Experience" }
                    Link { class: "flex items-center bg-neutral-200 rounded-[15px] border-6 border-purple-900 hover:scale-95 transition-all animate-[scale-in-up_1.0s_cubic-bezier(0.25,0.46,0.45,0.94)_both]",
                    to: Route::Contact {},
                    img { class: "size-40", src: asset!("/assets/phone.png") }  "Contact" }
                }
            }

            footer {
                class: "absolute bottom-4 right-4 z-50 bg-[#27272a]",

                a { href: "https://github.com",
                    target: "_blank",
                    rel: "noopener noreferrer",

                img { class: "size-8", src: asset!("/assets/github.png") } }

            }
        }
    }
}

#[component]
fn Projects() -> Element {
    rsx! {}
}

#[component]
fn Certifications() -> Element {
    rsx! {}
}

#[component]
fn SocialMedia() -> Element {
    rsx! {}
}

#[component]
fn Technology() -> Element {
    rsx! {}
}

#[component]
fn Experience() -> Element {
    rsx! {}
}

#[component]
fn Contact() -> Element {
    rsx! {}
}
