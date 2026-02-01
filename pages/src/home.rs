use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        div { class: "flex flex-col items-center justify-center h-screen bg-gray-50",
            div { class: "max-w-md w-full mx-auto px-6",
                div { class: "text-center mb-8",
                    h1 { class: "text-4xl font-semibold text-gray-900 mb-2", "P2P Chat" }
                    p { class: "text-gray-600", "Secure peer-to-peer messaging" }
                }

                div { class: "space-y-4",
                    Link {
                        to: Route::CreateRoom {},
                        class: "block w-full px-6 py-4 bg-black text-white text-center font-medium rounded-lg hover:bg-gray-900 transition-colors",
                        "Create Room"
                    }
                    Link {
                        to: Route::JoinRoom {},
                        class: "block w-full px-6 py-4 bg-white text-black text-center font-medium rounded-lg border-2 border-black hover:bg-gray-100 transition-colors",
                        "Join Room"
                    }
                }
            }
        }
    }
}
