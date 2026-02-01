use dioxus::prelude::*;

mod chat;
mod create_room;
mod home;
mod join_room;

pub use chat::Chat;
pub use create_room::CreateRoom;
pub use home::Home;
pub use join_room::JoinRoom;

#[derive(Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/create")]
    CreateRoom {},
    #[route("/join")]
    JoinRoom {},
    #[route("/chat/:room_id")]
    Chat { room_id: String },
}
