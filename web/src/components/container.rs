use dioxus::prelude::*;

#[component]
pub fn Container(children: Element) -> Element {
    rsx! {
        div {
            class: "pt-4 pb-8 md:pt-8 pl-2 pr-2 md:pl-8 md:pr-8 max-w-7xl mx-auto border border-gray-200 rounded-lg shadow-sm",
            {children}
        }
    }
}
