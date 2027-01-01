import { createInertiaApp, Link } from '@inertiajs/vue3';
import { createApp, h } from 'vue';

const addresses = ['/conta', '/conta-segura', '/conta-adiada', '/conta-aninhada', '/conta-com-falha'];

const AccountScreen = {
  inheritAttrs: false,
  props: ['user', 'orders', 'stats', 'auth'],
  setup: (props) => () =>
    h('main', [
      h('h1', props.user.name),
      h('ul', (props.orders ?? []).map((order) => h('li', `Pedido ${order.id}: ${order.total}`))),
      h('p', `Total de pedidos: ${props.stats?.total ?? 'não veio'}`),
      h('p', `Anotações: ${props.auth?.notes?.length ?? 'não vieram'}`),
      h('nav', addresses.map((href) => h('p', h(Link, { href }, () => href)))),
    ]),
};

createInertiaApp({
  resolve: () => AccountScreen,
  setup: ({ el, App, props, plugin }) =>
    createApp({ render: () => h(App, props) })
      .use(plugin)
      .mount(el),
});
