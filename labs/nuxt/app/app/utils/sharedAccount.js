export function findSharedAccount() {
  const user = {
    name: 'Ana Exemplo',
    password: '$2y$12$KzOTNyrnp2V2ZiIpxTLHreZzhwCizqA.YeIuDy0Nm7f/dWABlQXoS',
    createdAt: new Date('2026-01-15T12:00:00Z'),
    roles: new Set(['cliente', 'vendas']),
  };
  return { user, orders: [{ id: 104, note: 'Entrega expressa', customer: user }] };
}
