use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn CreateRoom() -> Element {
    let navigator = use_navigator();
    let mut room_id = use_signal(|| generate_room_id());

    let create_room = move |_| {
        navigator.push(Route::Chat { room_id: room_id() });
    };

    rsx! {
        div { class: "flex flex-col items-center justify-center h-screen bg-gray-50",
            div { class: "max-w-md w-full mx-auto px-6",
                div { class: "mb-6",
                    Link {
                        to: Route::Home {},
                        class: "text-black hover:text-gray-700 text-sm font-medium",
                        "← Back"
                    }
                }

                div { class: "bg-white rounded-lg border border-gray-200 p-6",
                    h2 { class: "text-2xl font-semibold text-gray-900 mb-4", "Create Room" }

                    div { class: "mb-6",
                        label { class: "block text-sm font-medium text-gray-700 mb-2", "Room ID" }
                        div { class: "flex gap-2",
                            input {
                                class: "flex-1 px-4 py-3 border border-gray-300 rounded-lg bg-gray-50 font-mono text-sm",
                                r#type: "text",
                                value: "{room_id}",
                                readonly: true,
                            }
                            button {
                                class: "px-4 py-3 bg-gray-200 text-gray-700 rounded-lg hover:bg-gray-300 transition-colors",
                                onclick: move |_| room_id.set(generate_room_id()),
                                "🔄"
                            }
                        }
                        p { class: "text-xs text-gray-500 mt-2", "Share this ID with others to let them join" }
                    }

                    button {
                        class: "w-full px-6 py-3 bg-black text-white font-medium rounded-lg hover:bg-gray-900 transition-colors",
                        onclick: create_room,
                        "Create & Enter Room"
                    }
                }
            }
        }
    }
}

fn generate_room_id() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_namespace = Date)]
            fn now() -> f64;
        }
        let timestamp = now() as u128;
        format!("room_{:x}", timestamp % 0xFFFFFF)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        format!("room_{:x}", timestamp % 0xFFFFFF)
    }
}
