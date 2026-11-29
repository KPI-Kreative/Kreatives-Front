use leptos::*;
use serde::{Deserialize, Serialize};
use crate::components::Header;
use crate::data_loader;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogPost {
    pub id: i32,
    pub title: String,
    pub slug: String,
    pub author: String,
    pub date: String,
    pub created_at: String,
    pub updated_at: String,
    pub excerpt: String,
    pub content: String,
    pub tags: Vec<String>,
    pub category: String,
    pub status: String,
    pub featured: bool,
    pub views: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogPostsData {
    pub blog_posts: Vec<BlogPost>,
}

#[component]
pub fn BlogPage() -> impl IntoView {
    let blog_posts = create_resource(
        || (),
        |_| async {
            let path = "data/json/blog-posts.json";
            match data_loader::load_json(path) {
                Ok(value) => {
                    match serde_json::from_value::<BlogPostsData>(value) {
                        Ok(data) => Ok(data.blog_posts),
                        Err(e) => {
                            eprintln!("Error deserializing blog posts: {}", e);
                            Err(format!("Failed to parse blog posts: {}", e))
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error loading blog posts: {}", e);
                    Err(format!("Failed to load blog posts: {}", e))
                }
            }
        }
    );

    view! {
        <div class="blog-page">
            <Header />
            
            <main class="blog-main">
                <section class="blog-hero">
                    <div class="blog-hero-content">
                        <h1>"Kreatives Blog"</h1>
                        <p>"Insights, tutorials, and stories about web development"</p>
                    </div>
                </section>

                <section class="blog-content">
                    <div class="blog-grid">
                        <Suspense
                            fallback=|| view! { <div class="blog-loading">"Loading blog posts..."</div> }
                        >
                            {move || {
                                match blog_posts.get() {
                                    None => view! { <div class="blog-loading">"Loading blog posts..."</div> }.into_view(),
                                    Some(Ok(posts)) => {
                                        posts.iter().map(|post| {
                                            view! {
                                                <BlogCard post=post.clone() />
                                            }
                                        }).collect::<Vec<_>>().into_view()
                                    },
                                    Some(Err(e)) => view! { <div class="blog-error">"Error: " {e}</div> }.into_view(),
                                }
                            }}
                        </Suspense>
                    </div>
                </section>
            </main>
        </div>
    }
}

#[component]
fn BlogCard(post: BlogPost) -> impl IntoView {
    let card_class = if post.featured { "blog-card featured" } else { "blog-card" };
    
    view! {
        <article class=card_class>
            <div class="blog-card-header">
                <h2>
                    <a href={format!("/blog/{}", post.slug)}>
                        {post.title.clone()}
                    </a>
                </h2>
                {if post.featured {
                    view! { <span class="badge featured-badge">"Featured"</span> }.into_view()
                } else {
                    view! { }.into_view()
                }}
            </div>

            <div class="blog-meta">
                <span class="date">{post.date.clone()}</span>
                <span class="category">
                    <a href={format!("/blog?category={}", post.category)}>
                        {post.category.clone()}
                    </a>
                </span>
            </div>

            <p class="blog-excerpt">{post.excerpt.clone()}</p>

            <div class="blog-tags">
                {post.tags.iter().map(|tag| {
                    view! {
                        <a href={format!("/blog?tag={}", tag)} class="tag">
                            {tag.clone()}
                        </a>
                    }
                }).collect::<Vec<_>>()}
            </div>

            <a href={format!("/blog/{}", post.slug)} class="read-more">
                "Read More ..."
            </a>
        </article>
    }
}
