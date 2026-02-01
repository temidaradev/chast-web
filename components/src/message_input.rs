use dioxus::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct MessageInputProps {
    pub value: String,
    pub on_input: EventHandler<String>,
    pub on_send: EventHandler<()>,
}

#[component]
pub fn MessageInput(props: MessageInputProps) -> Element {
    let is_empty = props.value.is_empty();

    rsx! {
        footer { class: "bg-white border-t border-gray-200 px-6 py-4",
            div { class: "max-w-4xl mx-auto",
                div { class: "flex gap-3",
                    input {
                        class: "flex-1 px-4 py-3 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-black focus:border-transparent",
                        r#type: "text",
                        placeholder: "Type a message...",
                        value: "{props.value}",
                        oninput: move |e| props.on_input.call(e.value()),
                        onkeydown: move |e| {
                            if e.key() == Key::Enter && !is_empty {
                                props.on_send.call(());
                            }
                        },
                    }
                    button {
                        class: "px-6 py-3 bg-black text-white font-medium rounded-lg hover:bg-gray-900 transition-colors disabled:bg-gray-300 disabled:cursor-not-allowed",
                        onclick: move |_| props.on_send.call(()),
                        disabled: is_empty,
                        "Send"
                    }
                }
            }
        }
    }
}
