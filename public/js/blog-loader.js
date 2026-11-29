// Blog Loader - Dynamically load blog posts from JSON
document.addEventListener('DOMContentLoaded', function() {
  const blogGrid = document.querySelector('.blog-grid');
  
  if (blogGrid) {
    // Load blog posts from API
    fetch('/data/json/blog-posts.json')
      .then(response => {
        if (!response.ok) {
          throw new Error('Failed to load blog posts');
        }
        return response.json();
      })
      .then(data => {
        // Clear loading message
        blogGrid.innerHTML = '';
        
        // Render blog posts
        if (data.blog_posts && Array.isArray(data.blog_posts)) {
          data.blog_posts.forEach(post => {
            const article = createBlogArticle(post);
            blogGrid.appendChild(article);
          });
        } else if (data.posts && Array.isArray(data.posts)) {
          data.posts.forEach(post => {
            const article = createBlogArticle(post);
            blogGrid.appendChild(article);
          });
        } else {
          blogGrid.innerHTML = '<div class="error">No blog posts found</div>';
        }
      })
      .catch(error => {
        console.error('Error loading blog posts:', error);
        blogGrid.innerHTML = '<div class="error">Failed to load blog posts. ' + error.message + '</div>';
      });
  }
});

function createBlogArticle(post) {
  const article = document.createElement('article');
  article.className = 'blog-card' + (post.featured ? ' featured' : '');
  
  let html = '<div class="blog-card-header"><h2>';
  
  if (post.slug) {
    html += '<a href="/blog/' + post.slug + '">' + post.title + '</a>';
  } else {
    html += post.title;
  }
  
  html += '</h2>';
  
  if (post.featured) {
    html += '<span class="badge featured-badge">Featured</span>';
  }
  
  html += '</div>';
  
  html += '<div class="blog-meta">';
  if (post.date) {
    html += '<span class="date">' + post.date + '</span>';
  }
  if (post.category) {
    html += '<span class="category"><a href="/blog?category=' + post.category + '">' + post.category + '</a></span>';
  }
  html += '</div>';
  
  if (post.excerpt) {
    html += '<p class="blog-excerpt">' + post.excerpt + '</p>';
  }
  
  if (post.tags && Array.isArray(post.tags)) {
    html += '<div class="blog-tags">';
    post.tags.forEach(tag => {
      html += '<a href="/blog?tag=' + tag + '" class="tag">' + tag + '</a>';
    });
    html += '</div>';
  }
  
  if (post.slug) {
    html += '<a href="/blog/' + post.slug + '" class="read-more">Read More …</a>';
  }
  
  article.innerHTML = html;
  return article;
}
