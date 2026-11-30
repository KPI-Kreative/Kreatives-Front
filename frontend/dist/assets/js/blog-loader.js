/**
 * Dynamic Blog Loader
 * Loads blog posts from /api/blog-posts and renders them
 */

async function loadBlogPosts() {
    try {
        const response = await fetch('/api/blog-posts');
        if (!response.ok) {
            throw new Error(`Failed to fetch blog posts: ${response.status}`);
        }

        const data = await response.json();
        const blogGrid = document.querySelector('.blog-grid');

        if (!blogGrid) {
            console.error('Blog grid container not found');
            return;
        }

        // Clear existing content
        blogGrid.innerHTML = '';

        if (!data.blog_posts || data.blog_posts.length === 0) {
            blogGrid.innerHTML = '<div class="no-posts">No blog posts found.</div>';
            return;
        }

        // Sort by date (newest first)
        const posts = data.blog_posts.sort((a, b) => 
            new Date(b.date) - new Date(a.date)
        );

        // Render each blog post
        posts.forEach(post => {
            const featured = post.featured ? 'featured' : '';
            const featuredBadge = post.featured ? '<span class="badge featured-badge">Featured</span>' : '';
            
            const tagsHtml = post.tags
                .map(tag => `<a href="/blog?tag=${tag}" class="tag">${tag}</a>`)
                .join('');

            const html = `
                <article class="blog-card ${featured}">
                    <div class="blog-card-header">
                        <h2>
                            <a href="/blog/${post.slug}">
                                ${post.title}
                            </a>
                        </h2>
                        ${featuredBadge}
                    </div>

                    <div class="blog-meta">
                        <span class="date">${post.date}</span>
                        <span class="category">
                            <a href="/blog?category=${post.category}">
                                ${post.category}
                            </a>
                        </span>
                    </div>

                    <p class="blog-excerpt">${post.excerpt}</p>

                    <div class="blog-tags">
                        ${tagsHtml}
                    </div>

                    <a href="/blog/${post.slug}" class="read-more">
                        Read More ...
                    </a>
                </article>
            `;

            blogGrid.insertAdjacentHTML('beforeend', html);
        });
    } catch (error) {
        console.error('Error loading blog posts:', error);
        const blogGrid = document.querySelector('.blog-grid');
        if (blogGrid) {
            blogGrid.innerHTML = '<div class="no-posts">Error loading blog posts. Please try again later.</div>';
        }
    }
}

// Load blog posts when DOM is ready
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', loadBlogPosts);
} else {
    loadBlogPosts();
}
