use dioxus::prelude::*;

#[component]
fn Base(d: String) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            fill: "none",
            view_box: "0 0 24 24",
            stroke: "currentColor",
            stroke_width: "2",
            path {
                stroke_linecap: "round",
                stroke_linejoin: "round",
                d: "{d}",
            }
        }
    }
}

#[component]
pub fn ArrowLeftIcon() -> Element {
    rsx! { Base { d: "M10 19l-7-7m0 0l7-7m-7 7h18" } }
}

#[component]
pub fn ChevronDownIcon() -> Element {
    rsx! { Base { d: "M19 9l-7 7-7-7" } }
}

#[component]
pub fn ChevronRightIcon() -> Element {
    rsx! { Base { d: "M9 5l7 7-7 7" } }
}

#[component]
pub fn ChevronUpIcon() -> Element {
    rsx! { Base { d: "M5 15l7-7 7 7" } }
}

#[component]
pub fn DuplicateIcon() -> Element {
    rsx! { Base { d: "M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" } }
}

#[component]
pub fn PlusIcon() -> Element {
    rsx! { Base { d: "M12 4v16m8-8H4" } }
}
