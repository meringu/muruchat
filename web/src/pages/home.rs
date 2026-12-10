use dioxus::prelude::*;

use crate::{Route, components::*, state::*};

#[component]
pub fn Home() -> Element {
    let user = use_context::<Signal<Option<User>>>();

    rsx! {
        div {
            class: "text-center pt-16 md:pt-32",
            h1 {
                class: "font-bold text-3xl md:text-5xl",
                "Welcome to MuruChat"
            }
        }
        match user() {
            Some(u) => rsx! {
                div {
                    class: "pt-8 md:pt-16 space-y-8 md:space-y-16 m-2 md:m-8",
                    KeyViewer {
                        secret_key: u.secret_key().to_string(),
                        public_key: u.public_key().to_string(),
                    }
                    Contacts {}
                    ChatList {}
                }
            },
            None => rsx! { Welcome {} },
        }
    }
}

#[component]
fn Welcome() -> Element {
    let mut user = use_context::<Signal<Option<User>>>();

    rsx! {
        div {
            class: "text-center pt-8 md:pt-16",
            p { "Generate or upload a private key to start chatting. (generating may take some time...)" }
        }
        div {
            class: "flex justify-center space-x-8 pt-2 md:pt-4",
            button {
                class: "relative bg-blue-600 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded-full",
                onclick: move |_| {
                    let u = User::generate();
                    u.save();
                    user.set(Some(u));
                },
                div { "generate key" }
            }
            button {
                class: "bg-blue-400 text-white font-bold py-2 px-4 rounded-full",
                "upload key"
            }
        }
    }
}

#[component]
fn KeyViewer(secret_key: String, public_key: String) -> Element {
    let mut user = use_context::<Signal<Option<User>>>();
    let mut address_book = use_context::<Signal<AddressBook>>();
    let mut chats = use_context::<Signal<Chats>>();

    let mut show_public_key = use_signal(|| false);
    let mut show_secret_key = use_signal(|| false);

    rsx! {
        div {
            div {
                class: "text-center",
                p { "Your encryption key is loaded" }
            }
            div {
                class: "flex justify-center space-x-8 mt-2 md:mt-4",
                button {
                    class: "bg-blue-600 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded-full flex",
                    onclick: move |_| {
                        if !show_public_key() {
                            show_secret_key.set(false);
                        }
                        show_public_key.toggle();
                    },
                    span {
                        class: "w-6 h-6",
                        if show_public_key() { ChevronUpIcon {} } else { ChevronDownIcon {} }
                    }
                    if show_public_key() { "hide public key" } else { "show public key" }
                }
                button {
                    class: "bg-blue-600 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded-full flex",
                    onclick: move |_| {
                        if !show_secret_key() {
                            show_public_key.set(false);
                        }
                        show_secret_key.toggle();
                    },
                    span {
                        class: "w-6 h-6",
                        if show_secret_key() { ChevronUpIcon {} } else { ChevronDownIcon {} }
                    }
                    if show_secret_key() { "hide secret key" } else { "show secret key" }
                }
                button {
                    class: "bg-red-600 hover:bg-red-700 text-white font-bold py-2 px-4 rounded-full",
                    onclick: move |_| {
                        let ok = web_sys::window().unwrap().confirm_with_message(
                            "Are you sure you want to delete your encryption key, contact, and chat lists? This won't delete messages in MuruChat, but you will need to add your key, contacts, and chats back to see any messages."
                        ).unwrap();
                        if ok {
                            if let Some(u) = user() {
                                u.delete();
                            }
                            user.set(None);

                            address_book.read().delete();
                            address_book.set(AddressBook::default());

                            chats.read().delete();
                            chats.set(Chats::default());
                        }
                    },
                    "clear session"
                }
            }
            if show_public_key() {
                KeyInspector { pem: public_key.clone() }
            }
            if show_secret_key() {
                KeyInspector { pem: secret_key.clone() }
            }
        }
    }
}

#[component]
fn Contacts() -> Element {
    let navigator = use_navigator();

    let address_book = use_context::<Signal<AddressBook>>();
    let mut chats = use_context::<Signal<Chats>>();

    let visible_count = 5;

    let contacts: Vec<_> = address_book
        .read()
        .iter()
        .take(visible_count)
        .map(|(public_key, nickname)| (public_key.clone(), nickname.clone()))
        .collect();

    rsx! {
        Container {
            div {
                class: "flex space-x-2",
                h2 {
                    class: "font-bold text-xl md:text-3xl",
                    "Contacts"
                }
                Link {
                    class: "h-6 w-6 text-blue-600",
                    to: Route::AddContact {},
                    PlusIcon {}
                }
            }
            ul {
                class: "pt-4 md:pt-8 space-y-4",
                for (public_key, nickname) in contacts {
                    li {
                        key: "{public_key}",
                        div {
                            class: "flex space-x-2",
                            div { "{nickname}" }
                            button {
                                class: "text-blue-600 hover:text-blue-700 font-bold flex",
                                onclick: move |_| {
                                    let mut new_chats = chats();

                                    let new_chat = Chat::from_public_key(public_key.clone());
                                    let chat_id = new_chat.id();

                                    // skip creating chat if it already exists.
                                    if new_chats.add_chat(chat_id.clone(), new_chat).is_ok() {
                                        new_chats.save();
                                        chats.set(new_chats);
                                    }
                                    navigator.push(Route::Chat { chat_id });
                                },
                                "Start chat"
                                div {
                                    class: "h-6 w-6",
                                    ChevronRightIcon {}
                                }
                            }
                        }
                    }
                }
                if address_book.read().len() > visible_count {
                    li { "Show more contacts..." }
                }
            }
        }
    }
}

#[component]
fn ChatList() -> Element {
    let chats = use_context::<Signal<Chats>>();
    let address_book = use_context::<Signal<AddressBook>>();

    let titles: Vec<(String, String)> = chats
        .read()
        .iter()
        .map(|(id, chat)| {
            let title = chat
                .iter()
                .map(|public_key| {
                    address_book
                        .read()
                        .who_is(public_key)
                        .unwrap_or_else(|| "Unknown".to_string())
                })
                .collect::<Vec<String>>()
                .join(", ");
            (id.clone(), title)
        })
        .collect();

    rsx! {
        Container {
            h2 {
                class: "font-bold text-xl md:text-3xl",
                "Chats"
            }
            ul {
                class: "pt-4 md:pt-8 space-y-4",
                if chats.read().none() {
                    li { "No chats yet!" }
                }
                for (id, title) in titles {
                    li {
                        key: "{id}",
                        div {
                            class: "flex space-x-2",
                            div { "{title}" }
                            Link {
                                class: "text-blue-600 hover:text-blue-700 font-bold flex",
                                to: Route::Chat { chat_id: id.clone() },
                                "Go to chat"
                                div {
                                    class: "h-6 w-6",
                                    ChevronRightIcon {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn KeyInspector(pem: String) -> Element {
    let copied = pem.clone();

    rsx! {
        div {
            class: "flex justify-center mt-4 md:mt-8",
            button {
                class: "m-2 h-6 w-6",
                onclick: move |_| {
                    // fire and forget
                    let _ = web_sys::window().unwrap().navigator().clipboard().write_text(&copied);
                },
                DuplicateIcon {}
            }
            div {
                class: "flex bg-gray-300 rounded-sm",
                div {
                    class: "p-2 font-mono",
                    for line in pem.split('\n') {
                        div { "{line}" }
                    }
                }
            }
        }
    }
}
