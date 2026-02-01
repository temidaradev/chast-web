use crate::Route;
use components::{MessageBubble, MessageInput};
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct Message {
    pub id: usize,
    pub content: String,
    pub sender: String,
    pub timestamp: String,
    pub is_own: bool,
}

#[component]
pub fn Chat(room_id: String) -> Element {
    let navigator = use_navigator();
    let mut message_input = use_signal(|| String::new());
    let mut messages = use_signal(|| {
        vec![Message {
            id: 1,
            content: format!("Connected to room: {}", room_id),
            sender: "System".to_string(),
            timestamp: get_current_time(),
            is_own: false,
        }]
    });
    let mut is_connected = use_signal(|| false);

    let send_message = move |_| {
        let content = message_input();
        if !content.is_empty() {
            let new_message = Message {
                id: messages().len() + 1,
                content: content.clone(),
                sender: "You".to_string(),
                timestamp: get_current_time(),
                is_own: true,
            };
            messages.write().push(new_message);
            message_input.set(String::new());
        }
    };

    let leave_room = move |_| {
        navigator.push(Route::Home {});
    };

    let status_class = if is_connected() {
        "bg-black"
    } else {
        "bg-gray-400"
    };

    let button_text = if is_connected() {
        "Disconnect"
    } else {
        "Connect"
    };

    rsx! {
        div { class: "flex flex-col h-screen bg-gray-50",

            header { class: "bg-white border-b border-gray-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-3",
                        button {
                            class: "text-gray-600 hover:text-black",
                            onclick: leave_room,
                            "← Leave"
                        }
                        div { class: "w-3 h-3 rounded-full {status_class}"}
                        h1 { class: "text-xl font-semibold text-gray-900", "P2P Chat" }
                    }
                    div { class: "flex items-center gap-4",
                        span { class: "text-sm text-gray-600 font-mono", "{room_id}" }
                        button {
                            class: "px-4 py-2 text-sm font-medium text-white bg-black rounded-lg hover:bg-gray-900 transition-colors",
                            onclick: move |_| is_connected.set(!is_connected()),
                            "{button_text}"
                        }
                    }
                }
            }

            main { class: "flex-1 overflow-y-auto px-6 py-4",
                div { class: "max-w-4xl mx-auto space-y-4",
                    for message in messages() {
                        MessageBubble {
                            content: message.content,
                            sender: message.sender,
                            timestamp: message.timestamp,
                            is_own: message.is_own,
                        }
                    }
                }
            }

            MessageInput {
                value: message_input(),
                on_input: move |value| message_input.set(value),
                on_send: send_message,
            }
        }
    }
}

fn get_current_time() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_namespace = Date)]
            fn now() -> f64;
        }
        let timestamp_ms = now();
        let timestamp_secs = (timestamp_ms / 1000.0) as u64;
        let hours = (timestamp_secs / 3600 % 24) as u32;
        let minutes = (timestamp_secs / 60 % 60) as u32;
        format!("{:02}:{:02}", hours, minutes)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let hours = (secs / 3600 % 24) as u32;
        let minutes = (secs / 60 % 60) as u32;
        format!("{:02}:{:02}", hours, minutes)
    }
}
