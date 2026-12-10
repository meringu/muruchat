use dioxus::prelude::*;
use std::str::FromStr;

use muruchat::pki::PublicKey;

use crate::{Route, components::*, state::*};

#[component]
pub fn AddContact() -> Element {
    let navigator = use_navigator();

    let user = use_context::<Signal<Option<User>>>();
    let mut address_book = use_context::<Signal<AddressBook>>();

    let mut nickname = use_signal(String::new);
    let mut public_key = use_signal(String::new);
    let mut error = use_signal(String::new);

    let create = move |_| {
        if nickname().is_empty() {
            return error.set("Please enter a nickname for the contact.".to_string());
        }

        if public_key().is_empty() {
            return error.set("Please enter a public key for the contact.".to_string());
        }

        let public_key = match PublicKey::from_str(&public_key()) {
            Ok(k) => k,
            Err(_) => return error.set("Failed to parse public key".to_string()),
        };

        if user().is_some_and(|u| u.public_key() == public_key) {
            return error.set("You can't add your own public key as a contact.".to_string());
        }

        let mut addrs = address_book();
        match addrs.add_contact(nickname(), public_key) {
            Ok(_) => {
                addrs.save();
                address_book.set(addrs);

                navigator.push(Route::Home {});
            }
            Err(e) => error.set(e),
        }
    };

    rsx! {
        div {
            class: "flex justify-center m-2 md:m-8",
            div {
                class: "pt-4 md:pt-8 space-y-8",
                div {
                    class: "flex",
                    Link {
                        class: "h-6 w-6 md:h-8 md:w-8 inline lg:left-8 lg:top-8 lg:absolute text-blue-600",
                        to: Route::Home {},
                        ArrowLeftIcon {}
                    }
                    h2 {
                        class: "font-bold text-xl md:text-3xl pl-2 md:pl-4 lg:pl-0",
                        "Add Contact"
                    }
                }
                div {
                    p { "Enter your contact's public key, and assign them a nickname to start chatting" }
                }
                div {
                    label {
                        class: "block text-gray-700 text-sm font-bold mb-2",
                        r#for: "nickname",
                        "Nickname"
                    }
                    input {
                        class: "shadow-sm border border-gray-200 rounded-sm w-full py-2 px-3 text-gray-700",
                        id: "nickname",
                        r#type: "text",
                        placeholder: "Enter a nickname",
                        value: "{nickname}",
                        oninput: move |evt| nickname.set(evt.value()),
                    }
                }
                div {
                    label {
                        class: "block text-gray-700 text-sm font-bold mb-2",
                        r#for: "public_key",
                        "Public Key"
                    }
                    input {
                        class: "shadow-sm border border-gray-200 rounded-sm w-full py-2 px-3 text-gray-700",
                        id: "public_key",
                        r#type: "text",
                        placeholder: "Enter a public key",
                        value: "{public_key}",
                        oninput: move |evt| public_key.set(evt.value()),
                    }
                }
                if !error().is_empty() {
                    p { class: "text-red-600", "{error}" }
                }
                div {
                    class: "flex justify-end",
                    button {
                        class: "relative bg-blue-600 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded-full",
                        onclick: create,
                        div { "Create Contact" }
                    }
                }
            }
        }
    }
}
