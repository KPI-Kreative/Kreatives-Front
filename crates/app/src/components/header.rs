use leptos::*;
use crate::components::IconPlaceholder;

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="header">
            <nav class="navbar">
                <div class="logo">
                    <IconPlaceholder
                        logo_src=Some("/assets/logo3.png")
                        class_name="header-logo".to_string()
                    />
                    <h1><a href="/" style="color: inherit; text-decoration: none;">"Kreatives"</a></h1>
                </div>
                <ul class="nav-links">
                    <li><a href="/">"Home"</a></li>
                    <li><a href="/products">"Products"</a></li>
                    <li><a href="/demo">"Demo"</a></li>
                    <li><a href="/blog">"Blog"</a></li>
                    <li><a href="/portfolio">"Portfolio"</a></li>
                </ul>
            </nav>
        </header>
    }
}
