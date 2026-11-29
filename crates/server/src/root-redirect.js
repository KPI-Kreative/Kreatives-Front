// Root redirect handler
document.addEventListener('DOMContentLoaded', function() {
    // Check if we're at the root (/)
    if (window.location.pathname === '/') {
        // Try to get language from localStorage
        const savedLang = localStorage.getItem('selectedLanguage') || 'en';
        // Redirect to default language
        window.location.href = `/${savedLang}`;
    }
});
