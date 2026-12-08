// 規格與 Swagger UI 皆由本機後端提供；validatorUrl 設為 null，避免把規格送往外部驗證服務。
window.ui = SwaggerUIBundle({
    url: '/docs/openapi.json',
    dom_id: '#swagger-ui',
    deepLinking: true,
    validatorUrl: null,
    presets: [SwaggerUIBundle.presets.apis],
    layout: 'BaseLayout',
});
