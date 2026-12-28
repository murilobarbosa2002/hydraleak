import { AccountScreen } from '../lib/AccountScreen';
import { orderWithTheCustomer, user } from '../lib/account';

export async function getServerSideProps() {
  return { props: { user, orders: [orderWithTheCustomer] } };
}

export default AccountScreen;
