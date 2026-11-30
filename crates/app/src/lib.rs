use leptos::*;

pub mod components;
pub mod data_loader;
pub mod pages;

#[component]
pub fn App() -> impl IntoView {
    let path = leptos::window()
        .location()
        .pathname()
        .unwrap_or_else(|_| "/".to_string());
    let segments = path
        .trim_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();

    let page = match segments.as_slice() {
        ["products"] => view! { <pages::products::ProductsPage /> }.into_view(),
        ["demo"] => view! { <pages::demo::DemoPage /> }.into_view(),
        ["blog"] => view! { <pages::blog::BlogPage /> }.into_view(),
        ["blog", slug] => view! { <pages::blog::BlogPostPage slug=slug.to_string() /> }.into_view(),
        [_, "blog"] => view! { <pages::blog::BlogPage /> }.into_view(),
        [_, "blog", slug] => view! { <pages::blog::BlogPostPage slug=slug.to_string() /> }.into_view(),
        _ => view! { <pages::home::HomePage /> }.into_view(),
    };

    view! {
        <div class="app">
            {page}
        </div>
    }
}
