#![allow(non_snake_case)]

mod components {
    mod container;
    mod icons;

    pub use container::*;
    pub use icons::*;
}

mod pages {
    mod add_contact;
    mod chat;
    mod home;

    pub use add_contact::*;
    pub use chat::*;
    pub use home::*;
}

mod state {
    mod address_book;
    mod chats;
    mod user;

    pub use address_book::*;
    pub use chats::*;
    pub use user::*;
}

use dioxus::prelude::*;
use pages::*;
use state::*;

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/contacts/add")]
    AddContact {},
    #[route("/chats/:chat_id")]
    Chat { chat_id: String },
}

pub fn app() -> Element {
    use_context_provider(|| Signal::new(User::from_context()));
    use_context_provider(|| Signal::new(AddressBook::from_context()));
    use_context_provider(|| Signal::new(Chats::from_context()));

    rsx! { Router::<Route> {} }
}
