import { useRouter } from 'next/router';
import { orderWithTheCustomer } from '../../lib/account';

export function getStaticPaths() {
  return { paths: [], fallback: true };
}

export async function getStaticProps() {
  return { props: { order: orderWithTheCustomer } };
}

export default function Order({ order }) {
  const { isFallback } = useRouter();
  return <main>{isFallback ? 'Carregando' : order.note}</main>;
}
