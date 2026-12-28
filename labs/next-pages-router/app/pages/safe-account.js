import { AccountScreen } from '../lib/AccountScreen';
import { order, user } from '../lib/account';

export async function getServerSideProps() {
  return { props: { user: { name: user.name }, orders: [order] } };
}

export default AccountScreen;
