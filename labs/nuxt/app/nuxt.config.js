export default defineNuxtConfig({
  compatibilityDate: '2026-12-01',
  srcDir: 'app',
  serverDir: 'server',
  buildId: 'lab',
  spaLoadingTemplate: false,
  telemetry: false,
  runtimeConfig: {
    public: { shopName: 'Loja Exemplo' },
  },
  routeRules: {
    '/cached-account': { swr: 60 },
    '/client-account': { ssr: false },
  },
});
