// Language Selection Handler
document.addEventListener('DOMContentLoaded', function() {
  const languageSelect = document.getElementById('language-select');
  
  if (languageSelect) {
    // Determine current language from URL
    const currentPath = window.location.pathname;
    const pathParts = currentPath.split('/').filter(p => p.length > 0);
    const supportedLanguages = ['en', 'es', 'fr'];
    let currentLang = 'en';
    
    // Check if first path segment is a language code
    if (pathParts.length > 0 && supportedLanguages.includes(pathParts[0])) {
      currentLang = pathParts[0];
    }
    
    // Set the select value to current language
    languageSelect.value = currentLang;
    localStorage.setItem('selectedLanguage', currentLang);
    
    // Update all navigation links with the current language prefix
    function updateNavLinks(lang) {
      const navLinks = document.querySelectorAll('.nav-links a, .logo-link');
      navLinks.forEach(link => {
        let href = link.getAttribute('href');
        if (href) {
          // Remove any existing language prefix and normalize slashes
          let cleanPath = href.replace(/^\/(en|es|fr)/, '').replace(/^\/+/, '/');
          
          // Add the new language prefix
          if (lang === 'en') {
            link.setAttribute('href', cleanPath === '/' ? '/' : cleanPath);
          } else {
            // Ensure no double slashes
            const newHref = '/' + lang + cleanPath;
            link.setAttribute('href', newHref.replace(/\/+/g, '/'));
          }
        }
      });
    }
    
    // Initial update
    updateNavLinks(currentLang);
    
    // Handle language change
    languageSelect.addEventListener('change', function(e) {
      const selectedLanguage = e.target.value;
      localStorage.setItem('selectedLanguage', selectedLanguage);
      
      // Build new URL with language prefix
      let pathSegments = currentPath.split('/').filter(p => p.length > 0);
      
      // Remove existing language prefix if present
      if (pathSegments.length > 0 && supportedLanguages.includes(pathSegments[0])) {
        pathSegments.shift();
      }
      
      // Build new path
      let newPath;
      if (selectedLanguage !== 'en') {
        newPath = '/' + selectedLanguage + (pathSegments.length > 0 ? '/' + pathSegments.join('/') : '');
      } else {
        newPath = pathSegments.length > 0 ? '/' + pathSegments.join('/') : '/';
      }
      
      // Navigate to new language page
      window.location.href = newPath;
    });
  }
});
