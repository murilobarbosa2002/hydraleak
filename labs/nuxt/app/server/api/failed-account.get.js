export default defineEventHandler(() => {
  throw createError({ statusCode: 422, statusMessage: 'Conta recusada', data: { user } });
});
