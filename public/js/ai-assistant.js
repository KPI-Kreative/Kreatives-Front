(function () {
  const language = window.location.pathname.split('/').filter(Boolean)[0];
  const copy = {
    fr: {
      open: 'Ouvrir l’assistant',
      title: 'Assistant Kreatives',
      close: 'Fermer',
      greeting: 'Bonjour ! Je peux répondre aux questions sur les pages, les produits et le contact.',
      placeholder: 'Posez votre question...',
      send: 'Envoyer',
      thinking: 'Un instant...',
      footerLabel: 'Assistant local',
      fallback: 'Je peux aider avec les pages, les produits, la démo, le blog et le contact. Essayez : "Comment vous contacter ?"'
    },
    es: {
      open: 'Abrir asistente',
      title: 'Asistente de Kreatives',
      close: 'Cerrar',
      greeting: '¡Hola! Puedo responder preguntas sobre páginas, productos y contacto.',
      placeholder: 'Escribe tu pregunta...',
      send: 'Enviar',
      thinking: 'Un momento...',
      footerLabel: 'Asistente local',
      fallback: 'Puedo ayudar con páginas, productos, demo, blog y contacto. Prueba: "¿Cómo los contacto?"'
    },
    en: {
      open: 'Open assistant',
      title: 'Kreatives Assistant',
      close: 'Close',
      greeting: 'Hello! I can answer questions about pages, products, and contact options.',
      placeholder: 'Ask your question...',
      send: 'Send',
      thinking: 'One moment...',
      footerLabel: 'Local assistant',
      fallback: 'I can help with pages, products, demo, blog, and contact. Try: "How do I contact you?"'
    }
  };
  const text = copy[language] || copy.en;

  const routePrefix = language === 'fr' || language === 'es' ? `/${language}` : '';
  const routes = {
    products: `${routePrefix}/products`,
    demo: `${routePrefix}/demo`,
    blog: `${routePrefix}/blog`,
    about: `${routePrefix}/about`,
    contact: 'mailto:hello@kreativity.ca?subject=Website%20Inquiry'
  };
  const responsesByLanguage = {
    fr: {
      products: `Nos produits planifiés sont : Extensions, Applications Mobiles et Analyse de Données. Voir : ${routes.products}`,
      demo: `La page démo regroupe tous les aperçus produits. Voir : ${routes.demo}`,
      blog: `Le blog partage des articles et mises à jour. Voir : ${routes.blog}`,
      about: `La page À Propos présente notre mission et l'équipe. Voir : ${routes.about}`,
      contact: `Vous pouvez nous écrire ici : ${routes.contact}`,
      pricing: 'Les prix ne sont pas publiés pour le moment. Utilisez le bouton "Nous Contacter" pour une demande personnalisée.',
      greeting: 'Bonjour ! Je peux vous guider sur les pages du site, les produits, la démo, le blog et le contact.'
    },
    es: {
      products: `Nuestros productos planificados son: Extensiones, Apps Móviles y Analítica de Datos. Ver: ${routes.products}`,
      demo: `La página de demo reúne todas las vistas previas. Ver: ${routes.demo}`,
      blog: `El blog comparte artículos y novedades. Ver: ${routes.blog}`,
      about: `La página Acerca de muestra nuestra misión y equipo. Ver: ${routes.about}`,
      contact: `Puedes escribirnos aquí: ${routes.contact}`,
      pricing: 'Aún no publicamos precios. Usa el botón "Contáctanos" para solicitar una cotización.',
      greeting: '¡Hola! Puedo ayudarte con páginas del sitio, productos, demo, blog y contacto.'
    },
    en: {
      products: `Our planned products are: Extensions, Mobile Apps, and Data Analytics. See: ${routes.products}`,
      demo: `The demo page groups all product previews. See: ${routes.demo}`,
      blog: `The blog shares articles and updates. See: ${routes.blog}`,
      about: `The About page explains our mission and team. See: ${routes.about}`,
      contact: `You can contact us here: ${routes.contact}`,
      pricing: 'Pricing is not publicly listed yet. Please use the Get in Touch button for a custom inquiry.',
      greeting: 'Hello! I can help with site pages, products, demo, blog, and contact.'
    }
  };
  const responses = responsesByLanguage[language] || responsesByLanguage.en;
  const intents = [
    { key: 'contact', tokens: ['contact', 'email', 'reach', 'touch', 'contacter', 'correo', 'mail', 'hello@'] },
    { key: 'products', tokens: ['product', 'products', 'extension', 'mobile', 'analytics', 'produit', 'produits', 'aplicaciones', 'datos'] },
    { key: 'demo', tokens: ['demo', 'preview', 'sample', 'exemple', 'muestra'] },
    { key: 'blog', tokens: ['blog', 'post', 'article', 'articles'] },
    { key: 'about', tokens: ['about', 'team', 'mission', 'vision', 'apropos', 'propos', 'acerca', 'equipo'] },
    { key: 'pricing', tokens: ['price', 'pricing', 'cost', 'quote', 'devis', 'prix', 'costo', 'precio'] },
    { key: 'greeting', tokens: ['hello', 'hi', 'hey', 'bonjour', 'salut', 'hola'] }
  ];

  const widget = document.createElement('section');
  widget.className = 'ai-assistant';
  widget.innerHTML = `
    <button class="ai-assistant-toggle" type="button" aria-expanded="false" aria-label="${text.open}">
      <span aria-hidden="true">K</span>
    </button>
    <div class="ai-assistant-panel" hidden>
      <div class="ai-assistant-header">
        <h2>${text.title}</h2>
        <button class="ai-assistant-close" type="button" aria-label="${text.close}">×</button>
      </div>
      <div class="ai-assistant-messages" aria-live="polite">
        <p class="ai-assistant-message assistant">${text.greeting}</p>
      </div>
      <form class="ai-assistant-form">
        <label class="visually-hidden" for="ai-assistant-input">${text.placeholder}</label>
        <input id="ai-assistant-input" type="text" maxlength="1000" autocomplete="off" placeholder="${text.placeholder}" required>
        <button type="submit">${text.send}</button>
      </form>
      <small>${text.footerLabel}</small>
    </div>
  `;
  document.body.appendChild(widget);

  const toggle = widget.querySelector('.ai-assistant-toggle');
  const panel = widget.querySelector('.ai-assistant-panel');
  const closeButton = widget.querySelector('.ai-assistant-close');
  const messages = widget.querySelector('.ai-assistant-messages');
  const form = widget.querySelector('.ai-assistant-form');
  const input = form.querySelector('input');
  const submitButton = form.querySelector('button');

  function setOpen(isOpen) {
    panel.hidden = !isOpen;
    toggle.setAttribute('aria-expanded', String(isOpen));
    widget.classList.toggle('open', isOpen);
    if (isOpen) {
      input.focus();
    }
  }

  function addMessage(content, role) {
    const message = document.createElement('p');
    message.className = `ai-assistant-message ${role}`;
    message.textContent = content;
    messages.appendChild(message);
    messages.scrollTop = messages.scrollHeight;
    return message;
  }

  function normalize(value) {
    return value
      .toLowerCase()
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '');
  }

  function getReply(question) {
    const normalized = normalize(question);
    let bestKey = '';
    let bestScore = 0;

    for (const intent of intents) {
      let score = 0;
      for (const token of intent.tokens) {
        if (normalized.includes(token)) {
          score += 1;
        }
      }
      if (score > bestScore) {
        bestScore = score;
        bestKey = intent.key;
      }
    }

    if (bestScore === 0 || !responses[bestKey]) {
      return text.fallback;
    }

    return responses[bestKey];
  }

  toggle.addEventListener('click', function () {
    setOpen(panel.hidden);
  });

  closeButton.addEventListener('click', function () {
    setOpen(false);
    toggle.focus();
  });

  form.addEventListener('submit', async function (event) {
    event.preventDefault();
    const question = input.value.trim();
    if (!question || submitButton.disabled) {
      return;
    }

    addMessage(question, 'user');
    input.value = '';
    input.disabled = true;
    submitButton.disabled = true;
    const loadingMessage = addMessage(text.thinking, 'assistant loading');

    try {
      await new Promise(function (resolve) {
        setTimeout(resolve, 200);
      });
      loadingMessage.textContent = getReply(question);
      loadingMessage.classList.remove('loading');
    } catch (error) {
      console.error('Kreatives local assistant error:', error);
      loadingMessage.textContent = text.fallback;
      loadingMessage.classList.remove('loading');
      loadingMessage.classList.add('error');
    } finally {
      input.disabled = false;
      submitButton.disabled = false;
      input.focus();
      messages.scrollTop = messages.scrollHeight;
    }
  });
})();
