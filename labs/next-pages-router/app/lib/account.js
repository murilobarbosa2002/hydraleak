export const user = {
  id: 7,
  name: 'Ana Exemplo',
  email: 'ana@loja.exemplo',
  document: '529.982.247-25',
  password: '$2y$12$KzOTNyrnp2V2ZiIpxTLHreZzhwCizqA.YeIuDy0Nm7f/dWABlQXoS',
  remember_token: 'token-ficticio-do-lab-do-next',
  is_admin: false,
};

export const order = {
  id: 104,
  total: 149.9,
  note: 'Entrega "expressa" & troca d\'água <manhã>',
};

export const orderWithTheCustomer = {
  ...order,
  customer: { ...user, is_admin: true },
};
