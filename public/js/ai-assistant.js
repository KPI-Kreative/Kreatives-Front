(function () {
  const language = window.location.pathname.split('/').filter(Boolean)[0];
  const copy = {
    fr: {
      open: 'Ouvrir l’assistant IA',
      title: 'Assistant Kreatives',
      close: 'Fermer',
      greeting: 'Bonjour! Comment puis-je vous aider à découvrir Kreatives?',
      placeholder: 'Posez votre question...',
      send: 'Envoyer',
      thinking: 'L’assistant réfléchit...',
      unavailable: 'L’assistant est temporairement indisponible. Réessayez dans un instant.',
      prompt: 'Répondez en français.'
    },
    es: {
      open: 'Abrir asistente de IA',
      title: 'Asistente de Kreatives',
      close: 'Cerrar',
      greeting: '¡Hola! ¿Cómo puedo ayudarte a conocer Kreatives?',
      placeholder: 'Escribe tu pregunta...',
      send: 'Enviar',
      thinking: 'El asistente está pensando...',
      unavailable: 'El asistente no está disponible temporalmente. Inténtalo de nuevo pronto.',
      prompt: 'Responde en español.'
    },
    en: {
      open: 'Open AI assistant',
      title: 'Kreatives Assistant',
      close: 'Close',
      greeting: 'Hello! How can I help you learn about Kreatives?',
      placeholder: 'Ask your question...',
      send: 'Send',
      thinking: 'The assistant is thinking...',
      unavailable: 'The assistant is temporarily unavailable. Please try again shortly.',
      prompt: 'Respond in English.'
    }
  };
  const text = copy[language] || copy.en;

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
      <small>Puter AI</small>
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
  const history = [];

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

  function extractResponse(response) {
    if (typeof response === 'string') {
      return response;
    }
    if (typeof response?.message?.content === 'string') {
      return response.message.content;
    }
    if (typeof response?.content === 'string') {
      return response.content;
    }
    if (typeof response?.text === 'string') {
      return response.text;
    }
    throw new Error('Unexpected Puter response');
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
    history.push(`Visitor: ${question}`);
    input.value = '';
    input.disabled = true;
    submitButton.disabled = true;
    const loadingMessage = addMessage(text.thinking, 'assistant loading');

    try {
      if (!window.puter?.ai?.chat) {
        throw new Error('Puter SDK unavailable');
      }

      const context = [
        'You are the Kreatives website assistant.',
        'Kreatives showcases creative technology products: browser/editor extensions, mobile apps, and data analytics.',
        'Be concise and helpful. Do not invent prices, availability, staff identities, or contact details.',
        'If a request needs a person, direct the visitor to the Get in Touch button or site contact information.',
        text.prompt,
        '',
        history.slice(-6).join('\n')
      ].join('\n');
      const response = extractResponse(await window.puter.ai.chat(context));
      history.push(`Assistant: ${response}`);
      loadingMessage.textContent = response;
      loadingMessage.classList.remove('loading');
    } catch (error) {
      console.error('Kreatives AI assistant error:', error);
      loadingMessage.textContent = text.unavailable;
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
