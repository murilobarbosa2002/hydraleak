export default defineEventHandler(() => ({
  user,
  orders: [{ ...order, customer: { ...user, is_admin: true } }],
}));
