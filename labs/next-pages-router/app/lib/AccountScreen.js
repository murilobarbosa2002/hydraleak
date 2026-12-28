export function AccountScreen({ user, orders }) {
  return (
    <main>
      <h1>{user.name}</h1>
      <ul>
        {orders.map((order) => (
          <li key={order.id}>{order.note}</li>
        ))}
      </ul>
    </main>
  );
}
