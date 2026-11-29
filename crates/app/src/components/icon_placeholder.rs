use leptos::*;

#[component]
pub fn IconPlaceholder(
    #[prop(default = "K".to_string())] text: String,
    #[prop(default = "icon-placeholder".to_string())] class_name: String,
    #[prop(default = None)] logo_src: Option<&'static str>,
) -> impl IntoView {
    if let Some(src) = logo_src {
        view! {
            <div class={format!("icon-placeholder icon-logo logo-animated {}", class_name)}>
                <img src=src alt="Kreatives Logo" class="icon-image" />
            </div>
        }
    } else {
        view! {
            <div class={format!("icon-placeholder {}", class_name)}>
                <div class="icon-content">
                    {text}
                </div>
            </div>
        }
    }
}
