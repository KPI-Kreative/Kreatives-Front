// Language Selection Handler
document.addEventListener('DOMContentLoaded', function() {
  const languageSelect = document.getElementById('language-select');
  
  if (languageSelect) {
    // Load saved language preference from localStorage
    const savedLanguage = localStorage.getItem('selectedLanguage') || 'en';
    languageSelect.value = savedLanguage;
    
    // Handle language change
    languageSelect.addEventListener('change', function(e) {
      const selectedLanguage = e.target.value;
      localStorage.setItem('selectedLanguage', selectedLanguage);
      
      // Here you can add logic to change the page language
      // For now, we'll just log the selection
      console.log('Language changed to:', selectedLanguage);
      
      // You could implement translation logic here
      // Example: loadTranslations(selectedLanguage);
    });
  }
});
