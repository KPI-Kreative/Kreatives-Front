use leptos::*;
use crate::components::{Header, Footer, IconPlaceholder};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="home-page">
            <Header />
            
            <main class="home-main">
                <section class="home-hero">
                    <p class="eyebrow">"WELCOME TO KREATIVES"</p>
                    <h1>"Empowering creative professionals worldwide."</h1>
                    <p class="hero-copy">
                        "Discover innovative tools and solutions designed to streamline your creative workflow and bring your ideas to life."
                    </p>
                    <div class="hero-actions">
                        <a class="primary-button" href="/products">"Explore Our Products"</a>
                        <a class="secondary-button" href="/about">"Learn Our Story"</a>
                    </div>
                </section>

                <section class="home-highlights">
                    <div class="highlights-heading">
                        <div>
                            <p class="eyebrow">"WHY CHOOSE KREATIVES"</p>
                            <h2>"Built for creators, by creators"</h2>
                        </div>
                        <p>"We understand the challenges creative professionals face, and we're committed to solving them."</p>
                    </div>
                    <div class="highlights-grid">
                        <article class="highlight-card">
                            <div class="highlight-icon">
                                <span>"✨"</span>
                            </div>
                            <div class="highlight-details">
                                <h3>"Innovation"</h3>
                                <p>"Cutting-edge technology designed with creativity in mind"</p>
                            </div>
                        </article>
                        <article class="highlight-card">
                            <div class="highlight-icon">
                                <span>"🚀"</span>
                            </div>
                            <div class="highlight-details">
                                <h3>"Performance"</h3>
                                <p>"Lightning-fast tools that keep up with your creative momentum"</p>
                            </div>
                        </article>
                        <article class="highlight-card">
                            <div class="highlight-icon">
                                <span>"🤝"</span>
                            </div>
                            <div class="highlight-details">
                                <h3>"Community"</h3>
                                <p>"Join a thriving community of designers, developers, and creators"</p>
                            </div>
                        </article>
                    </div>
                </section>

                <section class="home-cta">
                    <h2>"Ready to transform your creative process?"</h2>
                    <p>"Get early access to Kreatives and start building amazing things today."</p>
                    <a class="primary-button" href="/demo">"View Our Demo"</a>
                </section>
            </main>
            
            <Footer />
        </div>
    }
}

