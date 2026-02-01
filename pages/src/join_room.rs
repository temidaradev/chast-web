use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn JoinRoom() -> Element {
    let navigator = use_navigator();
    let mut room_id = use_signal(|| String::new());

    let join_room = move |_| {
        let id = room_id();
        if !id.is_empty() {
            navigator.push(Route::Chat { room_id: id });
        }
    };

    let is_empty = room_id().is_empty();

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
                    h2 { class: "text-2xl font-semibold text-gray-900 mb-4", "Join Room" }

                    div { class: "mb-6",
                        label { class: "block text-sm font-medium text-gray-700 mb-2", "Room ID" }
                        input {
                            class: "w-full px-4 py-3 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-black focus:border-transparent font-mono text-sm",
                            r#type: "text",
                            placeholder: "Enter room ID...",
                            value: "{room_id}",
                            oninput: move |e| room_id.set(e.value()),
                            onkeydown: move |e| {
                                if e.key() == Key::Enter && !is_empty {
                                    join_room(());
                                }
                            },
                        }
                        p { class: "text-xs text-gray-500 mt-2", "Get the room ID from the person who created it" }
                    }

                    button {
                        class: "w-full px-6 py-3 bg-black text-white font-medium rounded-lg hover:bg-gray-900 transition-colors disabled:bg-gray-300 disabled:cursor-not-allowed",
                        onclick: move |_| join_room(()),
                        disabled: is_empty,
                        "Join Room"
                    }
                }
            }
        }
    }
}
