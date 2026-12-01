// Language selector with URL prefix redirection
document.addEventListener('DOMContentLoaded', function() {
    const languageSelect = document.getElementById('language-select');
    
    if (!languageSelect) {
        console.warn('Language selector not found');
        return;
    }
    
    // Get current language from URL path
    const pathParts = window.location.pathname.split('/').filter(part => part !== '');
    const currentLang = ['en', 'fr', 'es'].includes(pathParts[0]) ? pathParts[0] : 'en';
    
    // Save current language to localStorage
    localStorage.setItem('selectedLanguage', currentLang);
    
    // Set the select value to current language
    languageSelect.value = currentLang;
    
    // Listen for language changes
    languageSelect.addEventListener('change', function(e) {
        const selectedLang = e.target.value;
        
        // Save selected language to localStorage
        localStorage.setItem('selectedLanguage', selectedLang);
        
        // Get current page (without language prefix)
        let currentPage = window.location.pathname;
        
        // Remove language prefix if it exists
        if (['en', 'fr', 'es'].includes(pathParts[0])) {
            currentPage = '/' + pathParts.slice(1).join('/');
        }
        
        // Normalize path (remove double slashes)
        currentPage = currentPage.replace(/\/+/g, '/');
        
        // If we're on the root, make sure it ends with slash or is just /
        if (!currentPage || currentPage === '') {
            currentPage = '/';
        }
        
        // Build new URL with language prefix
        let newUrl;
        if (selectedLang === 'en') {
            newUrl = currentPage === '/' ? '/' : currentPage;
        } else {
            newUrl = `/${selectedLang}${currentPage === '/' ? '' : currentPage}`;
        }
        
        // Normalize the final URL to prevent double slashes
        newUrl = newUrl.replace(/\/+/g, '/');
        
        // Redirect to new language URL
        window.location.href = newUrl;
    });
});

