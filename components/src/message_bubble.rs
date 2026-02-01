use dioxus::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct MessageBubbleProps {
    pub content: String,
    pub sender: String,
    pub timestamp: String,
    pub is_own: bool,
}

#[component]
pub fn MessageBubble(props: MessageBubbleProps) -> Element {
    let justify_class = if props.is_own {
        "justify-end"
    } else {
        "justify-start"
    };
    let bubble_class = if props.is_own {
        "bg-black text-white"
    } else {
        "bg-white text-gray-900 border border-gray-300"
    };

    rsx! {
        div { class: "flex {justify_class}",
            div { class: "max-w-xl",
                div { class: "flex items-baseline gap-2 mb-1 {justify_class}",
                    span { class: "text-sm font-medium text-gray-900", "{props.sender}" }
                    span { class: "text-xs text-gray-500", "{props.timestamp}" }
                }
                div {
                    class: "px-4 py-3 rounded-lg {bubble_class}",
                    "{props.content}"
                }
            }
        }
    }
}
