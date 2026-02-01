use dioxus::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct HeaderProps {
    pub peer_id: String,
    pub is_connected: bool,
    pub on_connect_toggle: EventHandler<()>,
}

#[component]
pub fn Header(props: HeaderProps) -> Element {
    let status_class = if props.is_connected {
        "bg-black"
    } else {
        "bg-gray-400"
    };
    let button_text = if props.is_connected {
        "Disconnect"
    } else {
        "Connect"
    };

    rsx! {
        header { class: "bg-white border-b border-gray-200 px-6 py-4",
            div { class: "flex items-center justify-between",
                div { class: "flex items-center gap-3",
                    div { class: "w-3 h-3 rounded-full {status_class}"}
                    h1 { class: "text-xl font-semibold text-gray-900", "P2P Chat" }
                }
                div { class: "flex items-center gap-4",
                    span { class: "text-sm text-gray-600 font-mono", "{props.peer_id}" }
                    button {
                        class: "px-4 py-2 text-sm font-medium text-white bg-black rounded-lg hover:bg-gray-900 transition-colors",
                        onclick: move |_| props.on_connect_toggle.call(()),
                        "{button_text}"
                    }
                }
            }
        }
    }
}
